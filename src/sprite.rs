use std::ptr;

use ultraviolet::Vec2;

use crate::graphics::{
    Shader,
    drawable::{Drawable, create_quad_vao},
    texture::Texture,
};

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

/// The sprite object. Used for objects that can move.
#[derive(Debug)]
pub struct Sprite<'a> {
    vao: u32,
    vbo: u32,
    ebo: u32,

    /// The texture that the image is using.
    pub texture: &'a Texture,
    /// The rotation of the sprite.
    pub rotation: f32,
    /// The depth of the sprite.
    ///
    /// Lower indexes render at the top.
    pub z_index: i32,
    /// The 2D position of the [`Sprite`].
    pub position: Vec2,
    /// The 2D scale transformation of the [`Sprite`].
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
    /// With `position`, `scale`, etc. being set to it's default values.
    /// # Parameters
    /// - `texture`: the set texture
    /// # Returns
    /// `Self`
    #[must_use]
    pub fn new_from_texture(texture: &'a Texture) -> Self {
        Self::new(Vec2::zero(), 0.0, Vec2::one(), 0, texture)
    }

    fn gen_buffers(&mut self) {
        let quad = create_quad_vao(Vec2::one());
        self.vao = quad.vao;
        self.vbo = quad.vbo;
        self.ebo = quad.ebo;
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

            shader.set_uniform(c"rotation", self.rotation);
            shader.set_uniform(c"scale", self.scale);
            shader.set_uniform(c"position", self.position);
            shader.set_uniform(c"z_index", self.z_index);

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
