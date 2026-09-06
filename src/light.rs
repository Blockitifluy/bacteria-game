//! Lights that update in realtime.
//! Used for lighting Sprites and Tiles.
use prisma::Rgb;
use ultraviolet::Vec2;

use crate::sprite::Positional;

/// A light in the scene.
#[derive(Debug, PartialEq)]
pub struct Light {
    /// The global position of the light
    pub position: Vec2,
    /// The light color
    pub color: Rgb<f32>,
    /// The light radius
    pub radius: f32,
    /// How bright the light is.
    pub intensity: f32,
}

impl Light {
    /// Creates a new [`Light`].
    /// # Parameters
    /// - `position`: light position,
    /// - `color`: light color,
    /// - `radius`: light radius
    #[must_use]
    pub const fn new(position: Vec2, color: Rgb<f32>, radius: f32, intensity: f32) -> Self {
        Self {
            position,
            color,
            radius,
            intensity,
        }
    }
}

impl Default for Light {
    fn default() -> Self {
        Self {
            position: Vec2::zero(),
            color: Rgb::new(1.0, 1.0, 1.0),
            radius: 1.0,
            intensity: 0.5,
        }
    }
}

impl Positional for Light {
    fn position(&self) -> Vec2 {
        self.position
    }

    fn set_position(&mut self, pos: Vec2) {
        self.position = pos;
    }
}
