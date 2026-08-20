//! A UI image.TextButton
use crate::{
    graphics::{Drawable, Shader, Texture},
    ui::{Texture as UITexture, Transform, UDim2, Visibility, button::ImageButtonBuilder},
};
use std::{ptr, sync::Arc};
use ultraviolet::Vec2;

/// A UI image
#[derive(Debug)]
pub struct Image {
    pub(super) position: UDim2,
    pub(super) size: UDim2,
    pub(super) z_index: f32,
    pub(super) anchor_point: Vec2,
    /// UI Texture
    pub texture: Arc<Texture>,
    pub(super) visible: bool,

    pub(super) vao: u32,
    pub(super) vbo: u32,
    pub(super) ebo: u32,
}

impl Image {
    /// The builder for `self`.
    #[must_use]
    #[inline]
    pub fn builder() -> ImageBuilder {
        ImageBuilder::new()
    }

    pub(super) fn gen_buffers(&mut self) {
        const INDICES: [u32; 6] = [0, 1, 3, 1, 2, 3];

        unsafe {
            gl::GenVertexArrays(1, &raw mut self.vao);
            gl::GenBuffers(1, &raw mut self.vbo);
            gl::GenBuffers(1, &raw mut self.ebo);

            assert_ne!(self.vao, 0);
            assert_ne!(self.vbo, 0);
            assert_ne!(self.ebo, 0);

            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);

            gl::VertexAttribPointer(
                0,
                2,
                gl::FLOAT,
                gl::FALSE,
                size_of::<Vec2>() as i32 * 2,
                ptr::null(),
            );
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                1,
                2,
                gl::FLOAT,
                gl::FALSE,
                size_of::<Vec2>() as i32 * 2,
                size_of::<Vec2>() as *const _,
            );
            gl::EnableVertexAttribArray(1);

            gl::BufferData(
                gl::ARRAY_BUFFER,
                size_of::<[f32; 16]>().cast_signed(),
                ptr::null(),
                gl::DYNAMIC_DRAW,
            );

            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, self.ebo);
            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                size_of_val(&INDICES).cast_signed(),
                INDICES.as_ptr().cast(),
                gl::STATIC_DRAW,
            );

            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindVertexArray(0);
        }
    }
}

impl Visibility for Image {
    fn visable(&self) -> bool {
        self.visible
    }
    fn set_visibility(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl Drawable<Vec2> for Image {
    fn draw(&self, shader: &Shader, screen_size: Vec2) {
        if !self.visable() {
            return;
        }
        shader.use_prog();
        shader.set_uniform(c"z_index", &self.z_index);

        let abs_size = self.absolute_size(screen_size);
        let abs_pos = self.absolute_position(screen_size);

        let abs_corn = abs_pos + abs_size;

        let vertices = [
            abs_corn.x, abs_corn.y, 1.0, 1.0, abs_corn.x, abs_pos.y, 1.0, 0.0, abs_pos.x,
            abs_pos.y, 0.0, 0.0, abs_pos.x, abs_corn.y, 0.0, 1.0,
        ];

        unsafe {
            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferSubData(
                gl::ARRAY_BUFFER,
                0,
                size_of_val(&vertices).cast_signed(),
                vertices.as_ptr().cast(),
            );

            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.texture.0);

            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());

            gl::BindVertexArray(0);
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);

            gl::BindTexture(gl::TEXTURE_2D, self.texture.0);
        }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &raw const self.vao);
            gl::DeleteBuffers(1, &raw const self.ebo);
            gl::DeleteBuffers(1, &raw const self.vbo);
        }
    }
}

impl Transform for Image {
    fn anchor_point(&self) -> Vec2 {
        self.anchor_point
    }
    fn position(&self) -> UDim2 {
        self.position
    }
    fn size(&self) -> UDim2 {
        self.size
    }
    fn z_index(&self) -> f32 {
        self.z_index
    }

    fn set_anchor_point(&mut self, a: Vec2) {
        self.anchor_point = a;
    }
    fn set_position(&mut self, p: UDim2) {
        self.position = p;
    }
    fn set_size(&mut self, size: UDim2) {
        self.size = size;
    }
    fn set_z_index(&mut self, z: f32) {
        self.z_index = z;
    }
}

impl UITexture for Image {
    fn texture(&self) -> &Arc<Texture> {
        &self.texture
    }
    fn set_texture(&mut self, texture: Arc<Texture>) {
        self.texture = texture;
    }
}

/// Builder for [`Image`].
pub struct ImageBuilder {
    position: UDim2,
    size: UDim2,
    z_index: f32,
    texture: Option<Arc<Texture>>,
    anchor_point: Vec2,
}

impl ImageBuilder {
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn pos(mut self, p: UDim2) -> Self {
        self.position = p;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn size(mut self, s: UDim2) -> Self {
        self.size = s;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn z_index(mut self, z: f32) -> Self {
        self.z_index = z;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn anchor_point(mut self, a: Vec2) -> Self {
        self.anchor_point = a;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn texture(mut self, t: Arc<Texture>) -> Self {
        self.texture = Some(t);
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn remove_texture(mut self) -> Self {
        self.texture = None;
        self
    }

    /// Instead of building into [`Image`], build as [`super::ImageButton`].
    #[must_use]
    #[inline]
    pub const fn to_button(self) -> ImageButtonBuilder {
        ImageButtonBuilder { inner: self }
    }

    /// Builds `self` to an [`Image`].
    /// # Returns
    /// The [`Image`], returns [`None`] when `texture` isn't set.
    #[must_use]
    pub fn build(&self) -> Option<Image> {
        self.texture.as_ref().map(|texture| {
            let mut image = Image {
                position: self.position,
                size: self.size,
                texture: texture.clone(),
                z_index: self.z_index,
                anchor_point: self.anchor_point,
                visible: true,

                vao: 0,
                vbo: 0,
                ebo: 0,
            };

            image.gen_buffers();
            image
        })
    }

    /// Shorthand to `self.build().unwrap()`.
    /// See more at [`Self::build`].
    /// # Panics
    /// Panics when the texture isn't set.
    /// # Returns
    /// [`Image`]
    #[must_use]
    pub fn build_u(&self) -> Image {
        self.build().unwrap()
    }
}

impl Default for ImageBuilder {
    fn default() -> Self {
        Self {
            position: UDim2::default(),
            size: UDim2::default(),
            z_index: 0.0,
            texture: None,
            anchor_point: Vec2::zero(),
        }
    }
}
