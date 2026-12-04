//! A light that illminates a circle on the game map.
use prisma::Rgb;
use ultraviolet::Vec2;

use crate::graphics::Positional;

/// A light that illminates a circle on the game map.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct PointLight {
    /// The global position of the light
    pub position: Vec2,
    /// Color of the light
    pub color: Rgb<f32>,
    /// The radius of the light
    pub radius: f32,
    /// How bright the light is.
    pub intensity: f32,
}

impl PointLight {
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

impl Default for PointLight {
    fn default() -> Self {
        Self {
            position: Vec2::zero(),
            color: Rgb::new(1.0, 1.0, 1.0),
            radius: 1.0,
            intensity: 0.5,
        }
    }
}

impl Positional for PointLight {
    fn position(&self) -> Vec2 {
        self.position
    }

    fn set_position(&mut self, pos: Vec2) {
        self.position = pos;
    }
}
