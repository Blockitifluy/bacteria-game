//! `GBuffer` for Tile Meshes
use std::ptr;

use ultraviolet::IVec2;

/// The `GBuffer` for Tile Meshes
#[derive(Debug)]
pub struct GBuffer {
    /// Framebuffer
    pub buffer: u32,
    /// Position Texture, location 0
    pub position: u32,
    /// Color Texture, location 1
    pub color: u32,
    /// Transparency Texture, location 2
    pub transparency: u32,
    /// The depth stencil
    pub depth_stencil: u32,
}

impl GBuffer {
    /// Creates a new [`self`].
    /// # Panics
    /// Panics when frame buffer is incomplete
    /// # Parameters
    /// - `screen_size`: the inital screen size
    #[must_use]
    pub fn new(screen_size: IVec2) -> Self {
        let mut buffer = Self {
            buffer: 0,
            position: 0,
            color: 0,
            transparency: 0,
            depth_stencil: 0,
        };

        unsafe {
            gl::GenFramebuffers(1, &raw mut buffer.buffer);
            assert_ne!(buffer.buffer, 0);
            gl::BindFramebuffer(gl::FRAMEBUFFER, buffer.buffer);

            buffer.position = Self::gen_texture(
                screen_size,
                gl::RGBA32F.cast_signed(),
                gl::FLOAT,
                gl::COLOR_ATTACHMENT0,
                gl::RGBA,
            );
            buffer.color = Self::gen_texture(
                screen_size,
                gl::RGB16F.cast_signed(),
                gl::UNSIGNED_BYTE,
                gl::COLOR_ATTACHMENT1,
                gl::RGB,
            );
            buffer.transparency = Self::gen_texture(
                screen_size,
                gl::R16F.cast_signed(),
                gl::UNSIGNED_BYTE,
                gl::COLOR_ATTACHMENT2,
                gl::RED,
            );

            gl::GenRenderbuffers(1, &raw mut buffer.depth_stencil);
            assert_ne!(buffer.depth_stencil, 0);
            gl::BindRenderbuffer(gl::RENDERBUFFER, buffer.depth_stencil);
            gl::RenderbufferStorage(
                gl::RENDERBUFFER,
                gl::DEPTH24_STENCIL8,
                screen_size.x,
                screen_size.y,
            );
            gl::FramebufferRenderbuffer(
                gl::FRAMEBUFFER,
                gl::DEPTH_STENCIL_ATTACHMENT,
                gl::RENDERBUFFER,
                buffer.depth_stencil,
            );

            let attachments = [
                gl::COLOR_ATTACHMENT0,
                gl::COLOR_ATTACHMENT1,
                gl::COLOR_ATTACHMENT2,
            ];

            gl::DrawBuffers(3, attachments.as_ptr());

            let status = gl::CheckFramebufferStatus(gl::FRAMEBUFFER);
            assert!(
                status == gl::FRAMEBUFFER_COMPLETE,
                "framebuffer incomplete {status}"
            );

            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
            gl::BindRenderbuffer(gl::RENDERBUFFER, 0);
            gl::BindTexture(gl::TEXTURE_2D, 0);

            buffer
        }
    }
    fn gen_texture(
        screen_size: IVec2,
        format: i32,
        type_: u32,
        attachment: u32,
        interal_format: u32,
    ) -> u32 {
        unsafe {
            let mut texture = 0;

            gl::GenTextures(1, &raw mut texture);
            assert_ne!(texture, 0);
            gl::BindTexture(gl::TEXTURE_2D, texture);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                format,
                screen_size.x,
                screen_size.y,
                0,
                interal_format,
                type_,
                ptr::null(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::NEAREST.cast_signed(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MAG_FILTER,
                gl::NEAREST.cast_signed(),
            );
            gl::FramebufferTexture2D(gl::FRAMEBUFFER, attachment, gl::TEXTURE_2D, texture, 0);

            texture
        }
    }

    fn reattach_texture(
        texture: u32,
        new_size: IVec2,
        internal_format: u32,
        format: u32,
        type_: u32,
        attachment: u32,
    ) {
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, texture);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                internal_format.cast_signed(),
                new_size.x,
                new_size.y,
                0,
                format,
                type_,
                ptr::null(),
            );
            gl::FramebufferTexture2D(gl::FRAMEBUFFER, attachment, gl::TEXTURE_2D, texture, 0);
        }
    }

    /// Resizes the [`self`]'s textures based on the resized window size.
    /// # Parameters
    /// - `new_size`: the new window size
    /// # Panics
    /// Panics when a new fbo can't be assigned or framebuffer is incomplete.
    /// # Safety
    /// Opengl calls
    pub fn on_window_resize(&mut self, new_size: IVec2) {
        unsafe {
            let mut new_fbo = 0;
            gl::GenFramebuffers(1, &raw mut new_fbo);
            assert_ne!(new_fbo, 0);
            gl::BindFramebuffer(gl::FRAMEBUFFER, new_fbo);

            Self::reattach_texture(
                self.position,
                new_size,
                gl::RGBA32F,
                gl::RGBA,
                gl::FLOAT,
                gl::COLOR_ATTACHMENT0,
            );
            Self::reattach_texture(
                self.color,
                new_size,
                gl::RGB16F,
                gl::RGB,
                gl::UNSIGNED_BYTE,
                gl::COLOR_ATTACHMENT1,
            );
            Self::reattach_texture(
                self.transparency,
                new_size,
                gl::R16F,
                gl::RED,
                gl::UNSIGNED_BYTE,
                gl::COLOR_ATTACHMENT2,
            );

            gl::BindRenderbuffer(gl::RENDERBUFFER, self.depth_stencil);
            gl::RenderbufferStorage(
                gl::RENDERBUFFER,
                gl::DEPTH24_STENCIL8,
                new_size.x,
                new_size.y,
            );

            gl::FramebufferRenderbuffer(
                gl::FRAMEBUFFER,
                gl::DEPTH_STENCIL_ATTACHMENT,
                gl::RENDERBUFFER,
                self.depth_stencil,
            );

            let attachments = [
                gl::COLOR_ATTACHMENT0,
                gl::COLOR_ATTACHMENT1,
                gl::COLOR_ATTACHMENT2,
            ];

            gl::DrawBuffers(3, attachments.as_ptr());

            let status = gl::CheckFramebufferStatus(gl::FRAMEBUFFER);
            assert!(
                status == gl::FRAMEBUFFER_COMPLETE,
                "framebuffer incomplete {status}"
            );

            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
            gl::BindRenderbuffer(gl::RENDERBUFFER, 0);
            gl::BindTexture(gl::TEXTURE_2D, 0);

            gl::DeleteFramebuffers(1, &raw const self.buffer);
            self.buffer = new_fbo;
        }
    }

    /// Binds the framebuffer object.
    pub fn bind_fbo(&self) {
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.buffer);
        }
    }

    /// Binds and activates the textures.
    pub fn bind_textures(&self) {
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.position);
            gl::ActiveTexture(gl::TEXTURE1);
            gl::BindTexture(gl::TEXTURE_2D, self.color);
            gl::ActiveTexture(gl::TEXTURE2);
            gl::BindTexture(gl::TEXTURE_2D, self.transparency);
        }
    }

    /// Unbinds the current framebuffer object.
    pub fn unbind_fbo() {
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
        }
    }
}

impl Drop for GBuffer {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteFramebuffers(1, &raw const self.buffer);
            gl::DeleteRenderbuffers(1, &raw const self.depth_stencil);
            gl::DeleteTextures(2, [self.position, self.color].as_ptr());
        }
    }
}
