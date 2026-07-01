use std::{mem::offset_of, ptr};

use ultraviolet::Vec2;

use crate::graphics::{Shader, texture::Texture};

#[must_use]
pub fn square_vertices() -> [Vertex; 4] {
    [
        Vertex::new(Vec2::new(0.5, 0.5), Vec2::one()),
        Vertex::new(Vec2::new(0.5, -0.5), Vec2::unit_x()),
        Vertex::new(Vec2::new(-0.5, -0.5), Vec2::zero()),
        Vertex::new(Vec2::new(-0.5, 0.5), Vec2::unit_y()),
    ]
}

/// Indices of a square mesh
#[must_use]
pub const fn square_indices() -> [u32; 6] {
    [0, 1, 3, 1, 2, 3]
}

pub struct Vertex {
    pub position: Vec2,
    pub coord: Vec2,
}
impl Vertex {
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

pub trait Drawable {
    /// Draws `self` using the provided [`Shader`].
    /// # Parameters
    /// - `shader`: the shader program
    fn draw(&self, shader: &Shader);
}

/// Trait used for getting the directional values of a rotation.
pub trait Directional {
    /// The forward direction
    fn front(&self) -> Vec2;
    /// The backward direction
    fn back(&self) -> Vec2 {
        -self.front()
    }

    /// The right direction
    fn right(&self) -> Vec2;
    /// The left direction
    fn left(&self) -> Vec2 {
        -self.right()
    }
}

pub struct Sprite<'a> {
    vao: u32,
    vbo: u32,
    ebo: u32,

    pub texture: &'a Texture,
    pub rotation: f32,
    pub z_index: i32,
    pub position: Vec2,
    pub scale: Vec2,
}
impl<'a> Sprite<'a> {
    /// Creates a new sprite.
    /// # Parameters
    /// - `position`
    /// - `rotation`
    /// - `scale`
    /// - `z_index`
    /// - `texture`
    /// # Returns
    /// `Self`
    #[must_use]
    pub fn new(
        position: Vec2,
        rotation: f32,
        scale: Vec2,
        z_index: i32,
        texture: &'a Texture,
    ) -> Self {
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

    /// Creates a new sprite with only setting the texture.
    ///
    /// With `position`, `scale`, ect. being set to it's default values.
    /// # Parameters
    /// - `texture`: the set texture
    /// # Returns
    /// `Self`
    #[must_use]
    pub fn new_from_texture(texture: &'a Texture) -> Self {
        Self::new(Vec2::zero(), 0.0, Vec2::one(), 0, texture)
    }

    fn gen_buffers(&mut self) {
        let verts = square_vertices();
        let indices = square_indices();

        unsafe {
            gl::GenVertexArrays(1, &raw mut self.vao);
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

    /// Vertices of a square mesh
    /// Gets the `vao`.
    #[must_use]
    pub const fn vao(&self) -> u32 {
        self.vao
    }

    /// Gets the `vbo`.
    #[must_use]
    pub const fn vbo(&self) -> u32 {
        self.vbo
    }

    /// Gets the `ebo`.
    #[must_use]
    pub const fn ebo(&self) -> u32 {
        self.ebo
    }
}

impl Directional for Sprite<'_> {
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

impl Drawable for Sprite<'_> {
    fn draw(&self, shader: &Shader) {
        unsafe {
            shader.use_prog();

            shader.uniformf_name(c"rotation", self.rotation);
            shader.uniform2f_name(c"scale", self.scale);
            shader.uniform2f_name(c"position", self.position);
            shader.uniformi_name(c"z_index", self.z_index);

            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.texture.0);

            gl::BindVertexArray(self.vao);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
        }
    }
}

impl Drop for Sprite<'_> {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &raw const self.vao);
            gl::DeleteBuffers(1, &raw const self.vbo);
            gl::DeleteBuffers(1, &raw const self.ebo);
        }
    }
}
