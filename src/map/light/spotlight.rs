//! Lights that illiminates an minor arc on the game map.
use prisma::Rgb;
use ultraviolet::Vec2;

use crate::graphics::{Directional, Positional};

/// A light that illminates an arc on the game map.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct SpotLight {
    /// The global position of the light
    pub position: Vec2,
    /// Color of the light
    pub color: Rgb<f32>,
    /// The radius of the light
    pub radius: f32,
    /// How bright the light is.
    pub intensity: f32,
    /// The angle (in radiants) which the light is facing.
    pub angle: f32,
    /// The minor arc of the light. This is the part that is illiminated.
    pub spread: f32,
}

impl Positional for SpotLight {
    fn position(&self) -> Vec2 {
        self.position
    }

    fn set_position(&mut self, pos: Vec2) {
        self.position = pos;
    }
}

impl Directional for SpotLight {
    fn rotation(&self) -> f32 {
        self.angle
    }

    fn set_rotation(&mut self, rot: f32) {
        self.angle = rot;
    }
}

impl Default for SpotLight {
    fn default() -> Self {
        Self {
            position: Vec2::zero(),
            color: Rgb::new(1.0, 1.0, 1.0),
            radius: 1.0,
            intensity: 0.5,
            angle: 0.0,
            spread: std::f32::consts::FRAC_PI_4, // 45 degrees
        }
    }
}
