//! Trait used for rendering to a screen.
//!
//! In addition, has utility functions to create a VAO for a quad [`create_quad_vao`].
use std::mem::offset_of;

use crate::graphics::Shader;
use ultraviolet::{UVec2, Vec2};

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

/// The return type for [`create_quad_vao`].
#[derive(Default)]
pub struct Quad {
    /// Vertex Array Object
    pub vao: u32,
    /// Vertex Buffer Object
    pub vbo: u32,
    /// Element Buffer Object
    pub ebo: u32,
}

/// Creates a new quad vao.
/// # Panics
/// Panics when either vao, vbo and ebo aren't set correctly.
/// # Returns
/// vao, vbo, ebo
#[must_use]
pub fn create_quad_vao(scale: Vec2) -> Quad {
    let mut quad = Quad::default();
    let verts = square_vertices(scale);
    let indices = square_indices();

    unsafe {
        gl::GenVertexArrays(1, &raw mut quad.vao);
        assert_ne!(quad.vao, 0);
        gl::GenBuffers(1, &raw mut quad.vbo);
        gl::GenBuffers(1, &raw mut quad.ebo);
        gl::BindVertexArray(quad.vao);

        assert_ne!(quad.vbo, 0);
        assert_ne!(quad.ebo, 0);

        gl::BindBuffer(gl::ARRAY_BUFFER, quad.vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            size_of_val(&verts).cast_signed(),
            verts.as_ptr().cast(),
            gl::STATIC_DRAW,
        );

        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, quad.ebo);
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

    quad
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
pub trait Drawable {
    /// Draws `self` using the provided [`Shader`].
    /// # Parameters
    /// - `shader`: the shader program
    fn draw(&self, shader: &Shader);
}

/// Used for drawing a UI element using a shader.
pub trait UIDrawable {
    /// Draws `self` using the provided [`Shader`].
    /// # Parameters
    /// - `shader`: the shader program,
    /// - `screen_size`: the current size of the screen.
    fn draw(&self, shader: &Shader, screen_size: UVec2);
}
