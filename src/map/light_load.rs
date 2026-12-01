use std::ptr;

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
pub const SPOTLIGHT_SIZE: usize = 43;

// Pointlight GPU layout:
// 0-7: vec2 position
// 8-15: IMPLICIT PADDING
// 16-27: vec3 color
// 28-31: float radius
// 32-35: float intensity
pub const POINTLIGHT_UNIFORM_BIND: u32 = 2;
pub const POINTLIGHT_SIZE: usize = 35;

pub const MAX_LIGHTS: isize = 1024;

#[derive(Debug)]
pub struct LightUniform {
    spotlight_ssbo: u32,
    pointlight_ssbo: u32,
}

impl LightUniform {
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
                MAX_LIGHTS,
                ptr::null(),
                gl::DYNAMIC_DRAW,
            );
            gl::BindBufferBase(gl::SHADER_STORAGE_BUFFER, SPOTLIGHT_UNIFORM_BIND, spot_ssbo);

            // Pointlights
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, point_ssbo);
            gl::BufferData(
                gl::SHADER_STORAGE_BUFFER,
                MAX_LIGHTS,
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
        let gpu_data: Vec<_> = point_lights.map(PointLight::to_gpu_data).collect();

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
                size_of::<u32>().cast_signed(),
                size_of_val(gpu_data.as_slice()).cast_signed(),
                gpu_data.as_ptr().cast(),
            );
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, 0);
        }
    }

    pub fn set_spotlights(&self, spot_lights: &[SpotLight]) {
        unsafe {
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, self.spotlight_ssbo);
            let len = spot_lights.len() as u32;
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
                size_of::<u32>().cast_signed(),
                size_of_val(spot_lights).cast_signed(),
                spot_lights.as_ptr().cast(),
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
