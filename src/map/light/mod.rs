//! A light that illimates sprites and the game map.
use std::ops::{Deref, DerefMut};

use prisma::Rgb;
use serde::{Deserialize, Serialize};
use ultraviolet::Vec2;

use crate::{
    graphics::{Positional, shader::types::lighting_shader},
    map::light::gpu::LightUniform,
};
pub use pointlight::PointLight;
pub use spotlight::SpotLight;

mod gpu;
pub mod pointlight;
pub mod spotlight;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename = "#content", rename_all = "kebab-case")]
/// A light that illimates sprites and the game map.
pub enum Light {
    /// A [`SpotLight`]
    Spot(SpotLight),
    /// A [`PointLight`]
    Point(PointLight),
}

impl Light {
    /// Converts `self` into a [`PointLight`], if `self` is a [`Self::Point`].
    #[must_use]
    pub const fn point(self) -> Option<PointLight> {
        match self {
            Self::Point(point) => Some(point),
            Self::Spot(_) => None,
        }
    }

    /// Converts `self` into a [`SpotLight`], if `self` is a [`Self::Spot`].
    #[must_use]
    pub const fn spot(self) -> Option<SpotLight> {
        match self {
            Self::Spot(spot) => Some(spot),
            Self::Point(_) => None,
        }
    }

    /// Gets the reference of [`PointLight`] from `self`, if `self` is a [`Self::Point`].
    #[must_use]
    pub const fn point_ref(&self) -> Option<&PointLight> {
        match self {
            Self::Point(point) => Some(point),
            Self::Spot(_) => None,
        }
    }

    /// Gets the reference of [`SpotLight`] from `self`, if `self` is a [`Self::Spot`].
    #[must_use]
    pub const fn spot_ref(&self) -> Option<&SpotLight> {
        match self {
            Self::Spot(spot) => Some(spot),
            Self::Point(_) => None,
        }
    }

    /// Gets the color of `self`.
    #[must_use]
    pub const fn color(self) -> Rgb<f32> {
        match self {
            Self::Spot(spot) => spot.color,
            Self::Point(point) => point.color,
        }
    }

    /// Gets the radius of `self`.
    #[must_use]
    pub const fn radius(self) -> f32 {
        match self {
            Self::Spot(spot) => spot.radius,
            Self::Point(point) => point.radius,
        }
    }

    /// Gets the intensity of `self`.
    #[must_use]
    pub const fn intensity(self) -> f32 {
        match self {
            Self::Spot(spot) => spot.intensity,
            Self::Point(point) => point.intensity,
        }
    }
}

impl Positional for Light {
    fn position(&self) -> Vec2 {
        match self {
            Self::Spot(spot) => spot.position(),
            Self::Point(point) => point.position(),
        }
    }

    fn set_position(&mut self, pos: Vec2) {
        match self {
            Self::Spot(spot) => spot.set_position(pos),
            Self::Point(point) => point.set_position(pos),
        }
    }
}

impl From<SpotLight> for Light {
    fn from(value: SpotLight) -> Self {
        Self::Spot(value)
    }
}

impl From<PointLight> for Light {
    fn from(value: PointLight) -> Self {
        Self::Point(value)
    }
}

/// A mutable smart borrow with [`Light`].
pub struct LightRef<'a> {
    lights: &'a mut Lights,
    index: usize,
}

impl Drop for LightRef<'_> {
    fn drop(&mut self) {
        let () = self.lights.load_lights_to_uniform();
    }
}

impl Deref for LightRef<'_> {
    type Target = Light;

    fn deref(&self) -> &Self::Target {
        &self.lights[self.index]
    }
}

impl DerefMut for LightRef<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.lights.lights.get_mut(self.index).unwrap()
    }
}

/// The lights collection
#[derive(Debug, Default)]
pub struct Lights {
    pub(super) lights: Vec<Light>,
    uniform: LightUniform,
}
impl Lights {
    /// Removes light at `index`.
    /// # Returns
    /// The light removed
    pub fn remove(&mut self, index: usize) -> Option<Light> {
        if !(0..self.len()).contains(&index) {
            return None;
        }
        let light = self.lights.swap_remove(index);
        self.load_lights_to_uniform();
        Some(light)
    }

    /// Appends a new light.
    /// # Parameters
    /// - `light`: the added light
    pub fn insert(&mut self, light: Light) {
        self.lights.push(light);
        self.load_lights_to_uniform();
    }

    /// Gets a light at `index`.
    /// # Parameters
    /// - `index`: index of the light
    /// # Returns
    /// [`Light`], if not found then [`None`].
    #[inline]
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Light> {
        self.lights.get(index)
    }

    /// Gets light as a mutable borrow at `index`.
    /// # Parameters
    /// - `index`: index of the light
    /// # Returns
    /// [`LightRef`], which is a smart pointer of [`Light`], if not found then [`None`].
    #[inline]
    #[must_use]
    pub fn get_mut(&mut self, index: usize) -> Option<LightRef<'_>> {
        if !(0..self.len()).contains(&index) {
            return None;
        }

        Some(LightRef {
            lights: self,
            index,
        })
    }

    /// Mutable and unrestricted access the light vector.
    /// # Safety
    /// This is considered unsafe because it doesn't automatically update the lights to the GPU.
    /// # Returns
    /// A vector of [`Light`].
    #[must_use]
    pub const unsafe fn light_access(&mut self) -> &mut Vec<Light> {
        &mut self.lights
    }

    /// Loads all lights in the map into the lights array, and loads the size into `active_lights`.
    /// # Parameters
    /// - `shader`: the shader with the `lights` and `active_lights` uniform.
    /// # Notes
    /// This function can only load [`Self::MAX_LIGHTS`] of lights.
    /// # Safety
    /// Uses unsafe [`CStr`] operations such as [`CStr::from_bytes_with_nul_unchecked`], however
    /// safety won't vary between calls.
    pub fn load_lights_to_uniform(&self) {
        let points = self.iter().filter_map(Light::point_ref).copied();
        let spots = self.iter().filter_map(Light::spot_ref).copied();

        let shader = lighting_shader();
        shader.use_prog();
        self.uniform.set_spotlights(spots);
        self.uniform.set_pointlights(points);
    }
}

impl From<Vec<Light>> for Lights {
    fn from(lights: Vec<Light>) -> Self {
        Self {
            lights,
            uniform: LightUniform::new(),
        }
    }
}

impl Deref for Lights {
    type Target = [Light];

    fn deref(&self) -> &Self::Target {
        &self.lights
    }
}
