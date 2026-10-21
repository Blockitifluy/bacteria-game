//! The game camera
use std::ptr;

use ultraviolet::{Mat4, Vec2, projection::orthographic_gl};

use crate::graphics::Shader;

/// The index of [`Camera::matrix_ubo`].
pub const CAMERA_UNIFORM_BIND: u32 = 0;

/// The game camera.
#[derive(Debug, PartialEq)]
pub struct Camera { 
    view: Mat4,
    screen_projection: Mat4,
    scaled_projection: Mat4,

    matrix_ubo: u32,
}

impl Camera {
    const MATRIX_SIZE: isize = size_of::<Mat4>().cast_signed();

    /// Creates a new [`self`], where every matrix is set to it's identity.
    /// # Panics
    /// Panics when GL can't generate buffers.
    /// # Returns
    /// [`self`]
    #[must_use]
    pub fn new() -> Self {
        let mut matrix_ubo = 0;
        unsafe {
            gl::GenBuffers(1, &raw mut matrix_ubo);
            assert_ne!(matrix_ubo, 0);
            gl::BindBuffer(gl::UNIFORM_BUFFER, matrix_ubo);
            gl::BufferData(
                gl::UNIFORM_BUFFER,
                3 * Self::MATRIX_SIZE,
                ptr::null(),
                gl::STATIC_DRAW,
            );
            gl::BindBuffer(gl::UNIFORM_BUFFER, 0);
            gl::BindBufferBase(gl::UNIFORM_BUFFER, CAMERA_UNIFORM_BIND, matrix_ubo);
        }

        Self {
            view: Mat4::default(),
            screen_projection: Mat4::default(),
            scaled_projection: Mat4::default(),
            matrix_ubo,
        }
    }

    fn reset_ubo(&self) {
        unsafe {
            gl::BindBuffer(gl::UNIFORM_BUFFER, self.matrix_ubo);
            gl::BufferSubData(
                gl::UNIFORM_BUFFER,
                0,
                Self::MATRIX_SIZE,
                self.view.as_ptr().cast(),
            );

            gl::BufferSubData(
                gl::UNIFORM_BUFFER,
                Self::MATRIX_SIZE,
                Self::MATRIX_SIZE,
                self.scaled_projection.as_ptr().cast(),
            );

            gl::BufferSubData(
                gl::UNIFORM_BUFFER,
                Self::MATRIX_SIZE * 2,
                Self::MATRIX_SIZE,
                self.screen_projection.as_ptr().cast(),
            );
            gl::BindBuffer(gl::UNIFORM_BUFFER, 0);
        }
    }

    /// Updates the projection for the camera.
    /// # Parameters
    /// - `dim`: window dimensions
    pub fn update_projection(&mut self, dim: Vec2) {
        const DIM_SCALE_DOWN: f32 = 400.0;
        self.screen_projection = orthographic_gl(0.0, dim.x, 0.0, dim.y, -1.0, 1.0);
        let dim = dim / DIM_SCALE_DOWN;
        self.scaled_projection = orthographic_gl(
            -dim.x / 2.0,
            dim.x / 2.0,
            -dim.y / 2.0,
            dim.y / 2.0,
            -10.0,
            10.0,
        );

        self.reset_ubo();
    }

    /// The camera's transformation
    #[must_use]
    pub const fn view(&self) -> Mat4 {
        self.view
    }

    /// Sets the view matrix of [`self`].
    /// # Parameters
    /// - `view`: the camera's new transformation
    pub fn set_view(&mut self, view: Mat4) {
        self.view = view;
        self.reset_ubo();
    }

    /// The scaled projection matrix
    #[must_use]
    pub const fn projection(&self) -> Mat4 {
        self.scaled_projection
    }

    /// The screen projection matrix
    #[must_use]
    pub const fn screen_projection(&self) -> Mat4 {
        self.screen_projection
    }

    /// Binds the `Camera` uniform buffer to `shader`.
    /// # Parameters
    /// The shader to bind to
    pub fn bind_to_shader(&self, shader: &Shader) {
        unsafe {
            let matrix_index = gl::GetUniformBlockIndex(shader.0, c"Camera".as_ptr());
            gl::UniformBlockBinding(shader.0, matrix_index, CAMERA_UNIFORM_BIND);
        }
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteBuffers(1, &raw const self.matrix_ubo);
        }
    }
}
