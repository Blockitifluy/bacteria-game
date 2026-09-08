use std::ptr;

use ultraviolet::IVec2;

/// The GBuffer for TileMeshes
#[derive(Debug)]
pub struct GBuffer {
    /// Framebuffer
    pub buffer: u32,
    /// Position Texture, location 0
    pub position: u32,
    /// Transparency Texture, location 1
    pub transparency: u32,
    /// Color Texture, location 2
    pub color: u32,
}

impl GBuffer {
    /// Creates a new [`self`].
    /// # Parameters
    /// - `screen_size`: the inital screen size
    #[must_use]
    pub fn new(screen_size: IVec2) -> Self {
        let mut buffer = Self {
            buffer: 0,
            position: 0,
            transparency: 0,
            color: 0,
        };

        unsafe {
            gl::GenFramebuffers(1, &raw mut buffer.buffer);
            gl::BindFramebuffer(gl::FRAMEBUFFER, buffer.buffer);

            // Position color buffer
            gl::GenTextures(1, &raw mut buffer.position);
            gl::BindTexture(gl::TEXTURE_2D, buffer.position);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA16F.cast_signed(),
                screen_size.x,
                screen_size.y,
                0,
                gl::RGBA,
                gl::FLOAT,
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
            gl::FramebufferTexture2D(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                buffer.position,
                0,
            );

            // Transparency color buffer
            gl::GenTextures(1, &raw mut buffer.transparency);
            gl::BindTexture(gl::TEXTURE_2D, buffer.transparency);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RED.cast_signed(),
                screen_size.x,
                screen_size.y,
                0,
                gl::RED,
                gl::FLOAT,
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
            gl::FramebufferTexture2D(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                buffer.transparency,
                0,
            );

            // Color color buffer
            gl::GenTextures(1, &raw mut buffer.color);
            gl::BindTexture(gl::TEXTURE_2D, buffer.color);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA.cast_signed(),
                screen_size.x,
                screen_size.y,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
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
            gl::FramebufferTexture2D(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                buffer.position,
                0,
            );

            gl::DrawBuffers(
                3,
                [buffer.position, buffer.transparency, buffer.color].as_ptr(),
            );

            buffer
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
            gl::BindTexture(gl::TEXTURE_2D, self.transparency);
            gl::ActiveTexture(gl::TEXTURE2);
            gl::BindTexture(gl::TEXTURE_2D, self.color);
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
            gl::DeleteTextures(3, [self.position, self.transparency, self.color].as_ptr());
        }
    }
}
