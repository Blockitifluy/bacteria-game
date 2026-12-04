use std::ptr;

use bytemuck::{Pod, Zeroable};

use crate::map::light::{PointLight, SpotLight};

// Pointlight GPU layout:
// 0-7: vec2 position
// 8-15: IMPLICIT PADDING
// 16-27: vec3 color
// 28-31: float radius
// 32-35: float intensity
// 36-39: float angle
// 40-43: float spread
pub const SPOTLIGHT_UNIFORM_BIND: u32 = 1;

// Pointlight GPU layout:
// 0-7: vec2 position
// 8-15: IMPLICIT PADDING
// 16-27: vec3 color
// 28-31: float radius
// 32-35: float intensity
pub const POINTLIGHT_UNIFORM_BIND: u32 = 2;
pub const MAX_LIGHTS: usize = 256;

#[repr(C, align(16))]
#[derive(Pod, Zeroable, Clone, Copy)]
struct PointLightGPU {
    /// The global position of the light
    pub position: ultraviolet::Vec2,
    _pad0: [u32; 2],
    /// Color of the light
    pub color: [f32; 3],
    /// The radius of the light
    pub radius: f32,
    /// How bright the light is.
    pub intensity: f32,
    _pad1: [u32; 3],
}

impl From<PointLight> for PointLightGPU {
    fn from(value: PointLight) -> Self {
        Self {
            position: value.position,
            color: [value.color.red(), value.color.green(), value.color.blue()],
            _pad0: Default::default(),
            _pad1: Default::default(),
            radius: value.radius,
            intensity: value.intensity,
        }
    }
}

#[repr(C, align(16))]
#[derive(Pod, Zeroable, Clone, Copy)]
struct SpotLightGPU {
    position: ultraviolet::Vec2,
    _pad0: [u32; 2],
    color: [f32; 3],
    radius: f32,
    intensity: f32,
    angle: f32,
    spread: f32,
    _pad1: [u32; 1],
}

impl From<SpotLight> for SpotLightGPU {
    fn from(value: SpotLight) -> Self {
        Self {
            position: value.position,
            color: [value.color.red(), value.color.green(), value.color.blue()],
            radius: value.radius,
            intensity: value.intensity,
            angle: value.angle,
            spread: value.spread,
            _pad0: Default::default(),
            _pad1: Default::default(),
        }
    }
}

#[derive(Debug)]
pub struct LightUniform {
    spotlight_ssbo: u32,
    pointlight_ssbo: u32,
}

impl LightUniform {
    const DATA_OFFSET: isize = 16;

    #[must_use]
    pub fn new() -> Self {
        let (mut spot_ssbo, mut point_ssbo) = (0u32, 0u32);
        unsafe {
            gl::GenBuffers(1, &raw mut spot_ssbo);
            gl::GenBuffers(1, &raw mut point_ssbo);

            assert_ne!(spot_ssbo, 0);
            assert_ne!(point_ssbo, 0);

            // Spotlights
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, spot_ssbo);
            gl::BufferData(
                gl::SHADER_STORAGE_BUFFER,
                (MAX_LIGHTS * size_of::<SpotLightGPU>()).cast_signed() + Self::DATA_OFFSET,
                ptr::null(),
                gl::DYNAMIC_DRAW,
            );
            gl::BindBufferBase(gl::SHADER_STORAGE_BUFFER, SPOTLIGHT_UNIFORM_BIND, spot_ssbo);

            // Pointlights
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, point_ssbo);
            gl::BufferData(
                gl::SHADER_STORAGE_BUFFER,
                (MAX_LIGHTS * size_of::<PointLightGPU>()).cast_signed() + Self::DATA_OFFSET,
                ptr::null(),
                gl::DYNAMIC_DRAW,
            );
            gl::BindBufferBase(
                gl::SHADER_STORAGE_BUFFER,
                POINTLIGHT_UNIFORM_BIND,
                point_ssbo,
            );

            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, 0);
        }

        Self {
            spotlight_ssbo: spot_ssbo,
            pointlight_ssbo: point_ssbo,
        }
    }

    pub fn set_pointlights<Iter>(&self, point_lights: Iter)
    where
        Iter: Iterator<Item = PointLight>,
    {
        let gpu_data: Vec<PointLightGPU> = point_lights.take(MAX_LIGHTS).map(Into::into).collect();
        unsafe {
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, self.pointlight_ssbo);
            let len = gpu_data.len() as u32;
            // Load amount
            gl::BufferSubData(
                gl::SHADER_STORAGE_BUFFER,
                0,
                size_of::<u32>().cast_signed(),
                (&raw const len).cast(),
            );
            // Load lights
            gl::BufferSubData(
                gl::SHADER_STORAGE_BUFFER,
                Self::DATA_OFFSET,
                size_of_val(gpu_data.as_slice()).cast_signed(),
                bytemuck::cast_slice::<PointLightGPU, u8>(&gpu_data)
                    .as_ptr()
                    .cast(),
            );
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, 0);
        }
    }

    pub fn set_spotlights<Iter>(&self, spot_lights: Iter)
    where
        Iter: Iterator<Item = SpotLight>,
    {
        let gpu_data: Vec<SpotLightGPU> = spot_lights.take(MAX_LIGHTS).map(Into::into).collect();

        unsafe {
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, self.spotlight_ssbo);
            let len = gpu_data.len() as u32;
            // Load amount
            gl::BufferSubData(
                gl::SHADER_STORAGE_BUFFER,
                0,
                size_of::<u32>().cast_signed(),
                (&raw const len).cast(),
            );
            // Load lights
            gl::BufferSubData(
                gl::SHADER_STORAGE_BUFFER,
                Self::DATA_OFFSET,
                size_of_val(gpu_data.as_slice()).cast_signed(),
                bytemuck::cast_slice::<SpotLightGPU, u8>(&gpu_data)
                    .as_ptr()
                    .cast(),
            );
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, 0);
        }
    }
}

impl Default for LightUniform {
    fn default() -> Self {
        Self::new()
    }
}
