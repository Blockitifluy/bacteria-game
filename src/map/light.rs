//! Lights that update in realtime.
//! Used for lighting Sprites and Tiles.

use std::{
    ffi::CStr,
    fmt::Write,
    ops::{Deref, DerefMut},
};

use prisma::Rgb;
use ultraviolet::Vec2;

use crate::{graphics::prelude::*, map::prelude::*};

/// A light in the [`super::Map`].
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

/// A mutable smart borrow with [`Light`].
pub struct LightRef<'a> {
    light: &'a mut Light,
    index: usize,
}

impl Drop for LightRef<'_> {
    fn drop(&mut self) {
        let _ = Lights::load_light_to_uniform(self.index, self.light);
    }
}

impl Deref for LightRef<'_> {
    type Target = Light;

    fn deref(&self) -> &Self::Target {
        self.light
    }
}

impl DerefMut for LightRef<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.light
    }
}

/// The lights collection
#[derive(Debug, Default)]
pub struct Lights(Vec<Light>);
impl Lights {
    /// Removes light at `index`.
    /// # Returns
    /// The light removed
    pub fn remove(&mut self, index: usize) -> Option<Light> {
        if !(0..self.0.len()).contains(&index) {
            return None;
        }
        let light = self.0.swap_remove(index);
        self.load_lights_to_uniform();
        Some(light)
    }

    /// Appends a new light.
    /// # Parameters
    /// - `light`: the added light
    pub fn insert(&mut self, light: Light) {
        self.0.push(light);
        self.load_lights_to_uniform();
    }

    /// Gets all of the lights in the map.
    /// # Returns
    /// Lights as a slice
    #[inline]
    #[must_use]
    pub fn get_lights(&self) -> &[Light] {
        &self.0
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
        self.0.get_mut(index).map(|light| LightRef { light, index })
    }

    /// Mutable and unrestricted access the light vector.
    /// # Safety
    /// This is considered unsafe because it doesn't automatically update the lights to the GPU.
    /// # Returns
    /// A vector of [`Light`].
    #[must_use]
    pub const unsafe fn light_access(&mut self) -> &mut Vec<Light> {
        &mut self.0
    }

    /// The maximum of lights that can be loaded into the `lighting` shader.
    pub const MAX_LIGHTS: usize = 32;

    #[inline]
    fn set_active_lights(shader: &Shader, active: usize) {
        let len = active.min(Self::MAX_LIGHTS);
        shader.set_uniform(c"active_lights", &(len as i32));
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
        let mut uniform_name = String::with_capacity(32);

        let shader = lighting_shader();
        shader.use_prog();
        for (i, light) in self.0.iter().enumerate().take(Self::MAX_LIGHTS) {
            let _ = write!(&mut uniform_name, "lights[{i}].position\0");
            unsafe {
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.position,
                );
                uniform_name.clear();
                let _ = write!(&mut uniform_name, "lights[{i}].color\0");
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.color,
                );
                uniform_name.clear();
                let _ = write!(&mut uniform_name, "lights[{i}].radius\0");
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.radius,
                );
                uniform_name.clear();
                let _ = write!(&mut uniform_name, "lights[{i}].intensity\0");
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.intensity,
                );
                uniform_name.clear();
            }
        }

        Self::set_active_lights(shader, self.0.len());
    }

    /// Loads a `light` to the GPU to `index`.
    /// # Parameters
    /// - `shader`: the shader loaded to, in most cases it's [`lighting_shader`],
    /// - `index`: the index to,
    /// - `light`: the light reference
    /// # Errors
    /// Returns [`MapError::LightOutRange`] if the `index` >= [`Self::MAX_LIGHTS`].
    /// # Returns
    /// `()`
    pub fn load_light_to_uniform(index: usize, light: &Light) -> Result<(), MapError> {
        if !(0..Self::MAX_LIGHTS).contains(&index) {
            return Err(MapError::LightOutRange(index));
        }

        let mut uniform_name = String::with_capacity(32);
        let shader = lighting_shader();
        let _ = write!(&mut uniform_name, "lights[{index}].position\0");
        shader.use_prog();
        unsafe {
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.position,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "lights[{index}].color\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.color,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "lights[{index}].radius\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.radius,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "lights[{index}].intensity\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.intensity,
            );
            uniform_name.clear();
        }

        Ok(())
    }
}

impl From<Vec<Light>> for Lights {
    fn from(value: Vec<Light>) -> Self {
        Self(value)
    }
}

impl Deref for Lights {
    type Target = [Light];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
