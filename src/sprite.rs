//! A sprite used for rendering objects that can act with the use of [`crate::controller::Controller`]s.
use std::{ptr, sync::Arc};

use prisma::{Rgb, Rgba};
use ultraviolet::{Mat4, Vec2, Vec3};

use crate::{
    graphics::{
        drawable::{Drawable, Mesh},
        shader::sprite_shader,
        texture::Texture,
    },
    map::{self, Prop},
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

/// 2D position for [`self`].
pub trait Positional {
    /// Gets the position.
    fn position(&self) -> Vec2;
    /// Sets the position to `pos`.
    fn set_position(&mut self, pos: Vec2);
}

/// A special texture used for [`Sprite`]s.
///
/// Textures are tiled horizontally to have frames, which are alternate or the sprite at different rotations.
#[derive(Debug, Clone)]
pub struct SpriteTexture {
    /// The size of each frame in width
    pub frame_width: i32,
    /// The texture that the image is using.
    pub texture: Arc<Texture>,
}

impl SpriteTexture {
    /// The amount of frames in `self`.
    #[must_use]
    pub fn frame_count(&self) -> i32 {
        let size = self.texture.get_texture_size();

        size.x / self.frame_width
    }
}

/// The sprite object. Used for objects that can move.
#[derive(Debug)]
pub struct Sprite {
    mesh: Mesh,

    light_color: Rgb<f32>,

    /// The texture.
    pub texture: SpriteTexture,
    /// The rotation (in radians).
    pub rotation: f32,
    /// The current frame.
    ///
    /// See more at [`SpriteTexture`].
    pub frame: u32,
    /// The depth of the sprite.
    ///
    /// Lower indexes render at the top.
    pub z_index: i32,
    /// The 2D position of the [`Sprite`].
    pub position: Vec2,
    /// The 2D scale transformation of the [`Sprite`].
    pub scale: Vec2,
}

impl Sprite {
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
        texture: SpriteTexture,
    ) -> Self {
        let mesh = Mesh::create_quad(Vec2::one());

        Self {
            rotation,
            position,
            z_index,
            scale,
            frame: 0,
            texture,
            light_color: Rgb::new(1.0, 1.0, 1.0),
            mesh,
        }
    }

    /// Creates a new sprite with only setting the texture.
    ///
    /// With `position`, `scale`, etc. being set to it's default values.
    /// # Parameters
    /// - `texture`: the set texture
    /// # Returns
    /// `Self`
    #[must_use]
    pub fn new_from_texture(texture: Arc<Texture>, frame_width: i32) -> Self {
        let s_texture = SpriteTexture {
            frame_width,
            texture,
        };
        Self::new(Vec2::zero(), 0.0, Vec2::one(), 1, s_texture)
    }

    /// Updates brightness for the sprite.
    /// # Parameters
    /// - `map`: game map
    pub fn update_brightness(&mut self, map: &map::Map) {
        let light_color: Rgba<f32> = map
            .tile_manager
            .get_color_from_light(self.position, &map.lights);

        let final_color = Rgb::new(
            light_color.red() * light_color.alpha(),
            light_color.green() * light_color.alpha(),
            light_color.blue() * light_color.alpha(),
        );

        self.light_color = final_color;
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

impl Drawable for Sprite {
    fn draw(&self, (): ()) {
        let sprite_shader = sprite_shader();

        sprite_shader.use_prog();
        sprite_shader.set_uniform(c"z_index", &self.z_index);

        let scale = Vec3::new(self.scale.x, self.scale.y, 1.0);
        let transformation = Mat4::from_translation(self.position.xyz())
            * Mat4::from_rotation_z(self.rotation)
            * Mat4::from_nonuniform_scale(scale);
        sprite_shader.set_uniform(c"model", &transformation);
        sprite_shader.set_uniform(c"light_color", &self.light_color);
        sprite_shader.set_uniform(c"frame.width", &self.texture.frame_width);
        sprite_shader.set_uniform(c"frame.current", &self.frame);

        unsafe {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.texture.texture.0);

            gl::BindVertexArray(self.mesh.vao);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
        }
    }
}

impl Positional for Sprite {
    fn position(&self) -> Vec2 {
        self.position
    }

    fn set_position(&mut self, pos: Vec2) {
        self.position = pos;
    }
}

impl From<Prop> for Sprite {
    fn from(value: Prop) -> Self {
        value.inner
    }
}
