//! Lights that update in realtime.
//! Used for lighting Sprites and Tiles.

use std::{
    ffi::CStr,
    fmt::Write,
    ops::{Deref, DerefMut},
};

use prisma::Rgb;
use serde::{Deserialize, Serialize};
use ultraviolet::Vec2;

use crate::{
    graphics::prelude::*, map::light_load::{LightUniform, MAX_LIGHTS, POINTLIGHT_SIZE, SPOTLIGHT_SIZE},
}

pub trait LightTrait: Positional {
    fn load_to_uniform(&self, shader: &Shader, uniform_base: &str);
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename = "#content", rename_all = "kebab-case")]
pub enum Light {
    Spot(SpotLight),
    Point(PointLight),
}

impl Light {
    #[must_use]
    pub fn point(self) -> Option<PointLight> {
        match self {
            Self::Point(point) => Some(point),
            Self::Spot(_) => None,
        }
    }

    #[must_use]
    pub fn spot(self) -> Option<SpotLight> {
        match self {
            Self::Spot(spot) => Some(spot),
            Self::Point(_) => None,
        }
    }

    pub fn point_ref(&self) -> Option<&PointLight> {
        match self {
            Self::Point(point) => Some(point),
            Self::Spot(_) => None,
        }
    }

    pub fn spot_ref(&self) -> Option<&SpotLight> {
        match self {
            Self::Spot(spot) => Some(spot),
            Self::Point(_) => None,
        }
    }

    pub fn color(self) -> Rgb<f32> {
        match self {
            Self::Spot(spot) => spot.color,
            Self::Point(point) => point.color,
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Self::Spot(spot) => spot.radius,
            Self::Point(point) => point.radius,
        }
    }

    pub fn intensity(self) -> f32 {
        match self {
            Self::Spot(spot) => spot.intensity,
            Self::Point(point) => point.intensity,
        }
    }
}

impl LightTrait for Light {
    fn load_to_uniform(&self, shader: &Shader, uniform_base: &str) {
        match self {
            Self::Spot(spot) => spot.load_to_uniform(shader, &uniform_base),
            Self::Point(point) => point.load_to_uniform(shader, &uniform_base),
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

macro_rules! load_prop_to_uniform {
    ($shader:expr, $base:expr, $name:expr, $($pname:literal: $value:expr),+) => {
        $shader.use_prog();
        $(
        let _ = write!(&mut $name, "{}.{}\0", $base, $pname);
        $shader.set_uniform(
            CStr::from_bytes_with_nul_unchecked($name.as_bytes()),
            &$value
        );
        $name.clear();
        )+
    };
}

#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(C)]
pub struct SpotLight {
    pub position: Vec2,
    pub color: Rgb<f32>,
    pub radius: f32,
    pub intensity: f32,
    pub angle: f32,
    pub spread: f32,
}

impl SpotLight {
    pub fn to_gpu_data(self) -> [u8; SPOTLIGHT_SIZE] {
        todo!()
    }
}

impl LightTrait for SpotLight {
    fn load_to_uniform(&self, shader: &Shader, uniform_base: &str) {
        let mut uniform_name = String::new();

        unsafe {
            load_prop_to_uniform!(shader, uniform_base, uniform_name,
                "position": self.position,
                "color": self.color,
                "radius": self.radius,
                "intensity": self.intensity,
                "angle": self.angle,
                "spread": self.spread
            );
        }
    }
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
            spread: std::f32::consts::FRAC_PI_2, // 90 degrees
        }
    }
}

/// A pointlight in the [`super::Map`].
#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(C)]
pub struct PointLight {
    /// The global position of the light
    pub position: Vec2,
    /// The light color
    pub color: Rgb<f32>,
    /// The light radius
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

    /// Loads [`self`] into the uniform `uniform_base`.
    /// # Parameters
    /// - `shader`: the shader with the uniform,
    /// - `uniform_base`: the name of the uniform
    /// # Safety
    /// Uses unsafe [`CStr`] operations such as [`CStr::from_bytes_with_nul_unchecked`], however
    /// safety won't vary between calls.
    pub fn load_to_uniform(&self, shader: &Shader, uniform_base: &str) {
        let mut uniform_name = String::new();

        unsafe {
            load_prop_to_uniform!(shader, uniform_base, uniform_name,
                "position": self.position,
                "color": self.color,
                "radius": self.radius,
                "intensity": self.intensity
            );
        }
    }

    pub fn to_gpu_data(self) -> [u8; POINTLIGHT_SIZE] {
        todo!()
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

/// A mutable smart borrow with [`Light`].
pub struct LightRef<'a> {
    lights: &'a mut Lights,
    index: usize,
}

impl Drop for LightRef<'_> {
    fn drop(&mut self) {
        let _ = self.lights.load_lights_to_uniform();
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

    /// Gets all of the lights in the map.
    /// # Returns
    /// Lights as a slice
    #[inline]
    #[must_use]
    pub fn get_lights(&self) -> &[Light] {
        &self.lights
    }

    /// Gets a light at `index`.
    /// # Parameters
    /// - `index`: index of the light
    /// # Returns
    /// [`Light`], if not found then [`None`].
    #[inline]
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Light> {
        self.get_lights().get(index)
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

    /// The maximum of lights that can be loaded into the `lighting` shader.
    pub const MAX_LIGHTS: usize = 32;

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
        dbg!(&points);
        self.uniform.set_pointlights(points);
        self.uniform.set_spotlights(&spots);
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
