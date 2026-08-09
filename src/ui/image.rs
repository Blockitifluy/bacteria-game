//! A UI Image.
use crate::{
    graphics::{Shader, Texture, UIDrawable},
    ui::UDim2,
};
use std::{ptr, sync::Arc};
use ultraviolet::{UVec2, Vec2};

/// A UI image
pub struct Image {
    /// Position of frame
    pub position: UDim2,
    /// Size of frame
    pub size: UDim2,
    /// Z index
    pub z_index: f32,

    texture: Arc<Texture>,
    vao: u32,
    vbo: u32,
    ebo: u32,
}

impl Image {
    /// Creates
    #[must_use]
    pub fn new(position: UDim2, size: UDim2, z_index: f32, texture: Arc<Texture>) -> Self {
        let mut frame = Self {
            position,
            size,
            texture,
            z_index,

            vao: 0,
            vbo: 0,
            ebo: 0,
        };

        frame.gen_buffers();
        frame
    }

    fn gen_buffers(&mut self) {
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

impl UIDrawable for Image {
    fn draw(&self, shader: &Shader, screen_size: UVec2) {
        shader.use_prog();
        shader.set_uniform(c"z_index", &self.z_index);

        let abs_pos = self.position.absolute_size_viewport(screen_size);
        let abs_size = self.size.absolute_size_viewport(screen_size);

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
            gl::DeleteBuffers(1, &raw const self.ebo);
            gl::DeleteBuffers(1, &raw const self.vbo);
            gl::DeleteVertexArrays(1, &raw const self.vbo);
        }
    }
}
