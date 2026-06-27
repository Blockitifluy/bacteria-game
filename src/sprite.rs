use std::ffi::CString;

use ultraviolet::Vec2;

use crate::shaders::Shader;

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

    pub rotation: f32,
    pub z_index: i32,
    pub position: Vec2,
    pub scale: Vec2,
}
impl Sprite {
    pub fn new(position: Vec2, rotation: f32, scale: Vec2, z_index: i32) -> Self {
        let mut sprite = Self {
            rotation,
            position,
            z_index,
            scale,
            vao: 0,
            vbo: 0,
            ebo: 0,
        };

        sprite.make_buffers();
        sprite
    }

    fn make_buffers(&mut self) {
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
                (2 * size_of::<f32>()).try_into().unwrap(),
                std::ptr::null(),
            );
            gl::EnableVertexAttribArray(0);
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
            gl::BindVertexArray(self.vao);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());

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
        }
    }

    pub fn square_vertices() -> [Vec2; 4] {
        [
            Vec2::new(0.5, 0.5),
            Vec2::new(0.5, -0.5),
            Vec2::new(-0.5, -0.5),
            Vec2::new(-0.5, 0.5),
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

impl Default for Sprite {
    fn default() -> Self {
        Self::new(Vec2::zero(), 0.0, Vec2::one(), 0)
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
