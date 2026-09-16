//! Lights that update in realtime.
//! Used for lighting Sprites and Tiles.

use std::{ffi::CStr, fmt::Write};

use prisma::Rgb;
use ultraviolet::Vec2;

use crate::{graphics::Shader, sprite::Positional};

/// A light in the scene.
#[derive(Debug, PartialEq, Clone, Copy)]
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

    /// Loads [`self`] into the uniform `uniform_base`.
    /// # Parameters
    /// - `shader`: the shader with the uniform,
    /// - `uniform_base`: the name of the uniform
    /// # Safety
    /// Uses unsafe [`CStr`] operations such as [`CStr::from_bytes_with_nul_unchecked`], however
    /// safety won't vary between calls.
    pub fn load_to_uniform(&self, shader: &Shader, uniform_base: &str) {
        let mut uniform_name = format!("{uniform_base}.position\0");

        unsafe {
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &self.position,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "{uniform_base}.color\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &self.color,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "{uniform_base}.radius\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &self.radius,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "{uniform_base}.intensity\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &self.intensity,
            );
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
