use std::{mem::offset_of, ptr};

use ultraviolet::Vec2;

use crate::{
    graphics::Shader,
    sprite::{Drawable, Vertex, square_indices, square_vertices},
    tile::tiledef::Atlas,
};

pub const TILEMESH_DIMESIONS: Vec2 = Vec2::new(32.0, 32.0);
pub const TILEMESH_AREA: usize = 32 * 32;

pub struct TileMesh<'a> {
    pub atlas: &'a Atlas<'a>,
    pub tiledata: [i32; TILEMESH_AREA],
    vao: u32,
    vbo: u32,
    ebo: u32,
}

impl<'a> TileMesh<'a> {
    pub fn new(atlas: &'a Atlas<'a>, tiledata: [i32; TILEMESH_AREA]) -> Self {
        let mut mesh = Self {
            atlas,
            tiledata,
            vao: 0,
            vbo: 0,
            ebo: 0,
        };
        mesh.assign_buffers();

        mesh
    }

    fn assign_buffers(&mut self) {
        let verts = square_vertices();
        let indices = square_indices();

        unsafe {
            gl::GenVertexArrays(1, &mut self.vao);
            assert_ne!(self.vao, 0);
            gl::GenBuffers(1, &raw mut self.vbo);
            gl::GenBuffers(1, &raw mut self.ebo);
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
                // Some wasted bytes for assigning Vertex with the coord propetry
                size_of::<Vertex>() as i32,
                offset_of!(Vertex, position) as *const _,
            );
            gl::EnableVertexAttribArray(0);

            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindVertexArray(0)
        }
    }
}

impl Drawable for TileMesh<'_> {
    fn draw(&self, shader: &Shader) {
        shader.use_prog();

        unsafe {
            shader.use_prog();
            gl::Uniform1iv(
                shader.get_uniform_location(c"tilemap"),
                TILEMESH_AREA as i32,
                self.tiledata.as_ptr(),
            );
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.atlas.texture.0);

            gl::BindVertexArray(self.vao);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
        }
    }
}
