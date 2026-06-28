use std::{ffi::CString, mem::offset_of};

use ultraviolet::Vec2;

use crate::graphics::{Shader, texture::Texture};

pub struct Vertex {
    pub position: Vec2,
    pub coord: Vec2,
}
impl Vertex {
    pub fn new(position: Vec2, coord: Vec2) -> Self {
        Self { position, coord }
    }
}

impl Default for Vertex {
    fn default() -> Self {
        Self {
            position: Vec2::zero(),
            coord: Vec2::zero(),
        }
    }
}

pub trait Directional {
    fn front(&self) -> Vec2;

    fn right(&self) -> Vec2 {
        let front = self.front();
        Vec2::new(front.x, -front.y)
    }
}

pub struct Sprite {
    vao: u32,
    vbo: u32,
    ebo: u32,

    pub texture: Texture,
    pub rotation: f32,
    pub z_index: i32,
    pub position: Vec2,
    pub scale: Vec2,
}
impl Sprite {
    pub fn new(position: Vec2, rotation: f32, scale: Vec2, z_index: i32, texture: Texture) -> Self {
        let mut sprite = Self {
            rotation,
            position,
            z_index,
            scale,
            texture,
            vao: 0,
            vbo: 0,
            ebo: 0,
        };

        sprite.gen_buffers();
        sprite
    }

    pub fn new_from_texture(texture: Texture) -> Self {
        Self::new(Vec2::zero(), 0.0, Vec2::one(), 0, texture)
    }

    fn gen_buffers(&mut self) {
        let verts = Self::square_vertices();
        let indices = Self::square_indices();

        unsafe {
            gl::GenVertexArrays(1, &mut self.vao);
            assert_ne!(self.vao, 0);
            gl::GenBuffers(1, &mut self.vbo);
            gl::GenBuffers(1, &mut self.ebo);
            gl::BindVertexArray(self.vao);

            assert_ne!(self.vbo, 0);
            assert_ne!(self.ebo, 0);

            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                size_of_val(&verts).cast_signed(),
                verts.as_ptr().cast(),
                gl::STATIC_DRAW,
            );

            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, self.ebo);
            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                size_of_val(&indices).cast_signed(),
                indices.as_ptr().cast(),
                gl::STATIC_DRAW,
            );
            gl::VertexAttribPointer(
                0,
                2,
                gl::FLOAT,
                gl::FALSE,
                size_of::<Vertex>() as i32,
                offset_of!(Vertex, position) as *const _,
            );
            gl::EnableVertexAttribArray(0);

            gl::VertexAttribPointer(
                1,
                2,
                gl::FLOAT,
                gl::FALSE,
                size_of::<Vertex>() as i32,
                offset_of!(Vertex, coord) as *const _,
            );
            gl::EnableVertexAttribArray(1);

            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindVertexArray(0);
        }
    }

    pub fn draw(&self, shader: &Shader) {
        let rotation_name = CString::new("rotation").unwrap();
        let scale_name = CString::new("scale").unwrap();
        let position_name = CString::new("position").unwrap();
        let zindex_name = CString::new("z_index").unwrap();

        unsafe {
            shader.use_prog();

            gl::Uniform1f(shader.get_uniform_location(&rotation_name), self.rotation);
            gl::Uniform2f(
                shader.get_uniform_location(&scale_name),
                self.scale.x,
                self.scale.y,
            );
            gl::Uniform2f(
                shader.get_uniform_location(&position_name),
                self.position.x,
                self.position.y,
            );

            gl::Uniform1i(shader.get_uniform_location(&zindex_name), self.z_index);
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.texture.0);

            gl::BindVertexArray(self.vao);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
        }
    }

    pub fn square_vertices() -> [Vertex; 4] {
        [
            Vertex::new(Vec2::new(0.5, 0.5), Vec2::one()),
            Vertex::new(Vec2::new(0.5, -0.5), Vec2::unit_x()),
            Vertex::new(Vec2::new(-0.5, -0.5), Vec2::zero()),
            Vertex::new(Vec2::new(-0.5, 0.5), Vec2::unit_y()),
        ]
    }

    pub fn square_indices() -> [u32; 6] {
        [0, 1, 3, 1, 2, 3]
    }

    pub fn vao(&self) -> u32 {
        self.vao
    }

    pub fn vbo(&self) -> u32 {
        self.vbo
    }

    pub fn ebo(&self) -> u32 {
        self.ebo
    }
}

impl Directional for Sprite {
    fn front(&self) -> Vec2 {
        Vec2::new(self.rotation.sin(), self.rotation.cos())
    }

    fn right(&self) -> Vec2 {
        use std::f32::consts::PI;

        Vec2::new(
            (self.rotation + PI / 2.0).sin(),
            (self.rotation + PI / 2.0).cos(),
        )
    }
}

impl Drop for Sprite {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
            gl::DeleteBuffers(1, &self.ebo);
        }
    }
}
