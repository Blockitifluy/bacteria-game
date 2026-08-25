//! Trait used for rendering to a screen.
//!
//! In addition, has utility functions to create a VAO for a quad [`create_quad_vao`].
use std::{mem::offset_of, ptr};

use crate::graphics::Shader;
use ultraviolet::{Vec2, Vec4};

/// Vertices of a square mesh.
#[must_use]
pub fn square_vertices(scale: Vec2) -> [Vertex; 4] {
    [
        Vertex::new(Vec2::new(0.5, 0.5) * scale, Vec2::one()),
        Vertex::new(Vec2::new(0.5, -0.5) * scale, Vec2::unit_x()),
        Vertex::new(Vec2::new(-0.5, -0.5) * scale, Vec2::zero()),
        Vertex::new(Vec2::new(-0.5, 0.5) * scale, Vec2::unit_y()),
    ]
}

/// Indices of a square mesh
#[must_use]
pub const fn square_indices() -> [u32; 6] {
    [0, 1, 3, 1, 2, 3]
}

/// A mesh of any type.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Mesh {
    /// Vertex Array Object
    pub vao: u32,
    /// Vertex Buffer Object
    pub vbo: u32,
    /// Element Buffer Object
    pub ebo: u32,
}

impl Mesh {
    /// Creates a square connected with triangles
    /// # Panics
    /// Panics when GL can't generate buffers or vertex arrays.
    #[must_use]
    pub fn create_quad(scale: Vec2) -> Self {
        let mut mesh = Self::default();
        let verts = square_vertices(scale);
        let indices = square_indices();

        unsafe {
            gl::GenVertexArrays(1, &raw mut mesh.vao);
            assert_ne!(mesh.vao, 0);
            gl::GenBuffers(1, &raw mut mesh.vbo);
            gl::GenBuffers(1, &raw mut mesh.ebo);
            gl::BindVertexArray(mesh.vao);

            assert_ne!(mesh.vbo, 0);
            assert_ne!(mesh.ebo, 0);

            gl::BindBuffer(gl::ARRAY_BUFFER, mesh.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                size_of_val(&verts).cast_signed(),
                verts.as_ptr().cast(),
                gl::STATIC_DRAW,
            );

            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, mesh.ebo);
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

        mesh
    }

    /// Creates a text mesh.
    /// # Panics
    /// Panics when GL can't generate buffers or vertex arrays.
    #[must_use]
    pub fn create_text() -> Self {
        let mut mesh = Self::default();

        unsafe {
            gl::GenVertexArrays(1, &raw mut mesh.vao);
            gl::GenBuffers(1, &raw mut mesh.vbo);

            assert_ne!(mesh.vao, 0);
            assert_ne!(mesh.vbo, 0);

            gl::BindVertexArray(mesh.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, mesh.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (size_of::<Vec4>() * 6).cast_signed(),
                ptr::null(),
                gl::DYNAMIC_DRAW,
            );
            gl::VertexAttribPointer(
                0,
                4,
                gl::FLOAT,
                gl::FALSE,
                size_of::<Vec4>() as i32,
                ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindVertexArray(0);
        }

        mesh
    }

    /// Creates a user interface mesh.
    /// # Panics
    /// Panics when GL can't generate buffers or vertex arrays.
    #[must_use]
    pub fn create_ui() -> Self {
        const INDICES: [u32; 6] = [0, 1, 3, 1, 2, 3];

        let mut mesh = Self::default();

        unsafe {
            gl::GenVertexArrays(1, &raw mut mesh.vao);
            gl::GenBuffers(1, &raw mut mesh.vbo);
            gl::GenBuffers(1, &raw mut mesh.ebo);

            assert_ne!(mesh.vao, 0);
            assert_ne!(mesh.vbo, 0);
            assert_ne!(mesh.ebo, 0);

            gl::BindVertexArray(mesh.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, mesh.vbo);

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

            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, mesh.ebo);
            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                size_of_val(&INDICES).cast_signed(),
                INDICES.as_ptr().cast(),
                gl::STATIC_DRAW,
            );

            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindVertexArray(0);
        }

        mesh
    }
}

impl Drop for Mesh {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &raw const self.vao);
            gl::DeleteBuffers(1, &raw const self.vbo);
            if self.ebo != 0 {
                gl::DeleteBuffers(1, &raw const self.ebo);
            }
        }
    }
}

/// A vertex used for rendering a sprite.
pub struct Vertex {
    /// The 2D position of the vertex.
    pub position: Vec2,
    /// The coordinate for a texture.
    pub coord: Vec2,
}

impl Vertex {
    /// Creates a new `self`.
    /// # Parameters
    /// - `position`: the 2D position of the vertex
    /// - `coord`: the coordinate for a texture
    #[must_use]
    pub const fn new(position: Vec2, coord: Vec2) -> Self {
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

/// Used for drawing an object using a shader.
pub trait Drawable<P = ()> {
    /// Draws `self` using the provided [`Shader`].
    /// # Parameters
    /// - `shader`: the shader program
    fn draw(&self, shader: &Shader, p: P);
}
