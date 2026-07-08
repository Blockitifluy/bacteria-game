use std::ffi::{CStr, CString};

use gl::types;
use ultraviolet::{Mat4, Vec2};

use crate::tile::tilemesh::TILEMESH_LENGTH;

/// Compiles the sprite [`Shader`].
/// # Panics
/// When the any shader fails to compile.
/// # Returns
/// The compiled shader program
#[must_use]
pub fn compile_sprite_shader() -> Shader {
    let frag_source = CString::new(include_str!("shader/sprite.frag"))
        .expect("sprite frag shader failed to compile");
    let vert_source = CString::new(include_str!("shader/sprite.vert"))
        .expect("sprite vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source);
    shader.use_prog();
    shader.uniformi_name(c"texture0", 0);

    shader
}

/// Compiles the tilemap [`Shader`].
/// # Panics
/// When the any shader fails to compile.
/// # Returns
/// The compiled shader program
#[must_use]
pub fn compile_tilemap_shader() -> Shader {
    let frag_source =
        CString::new(include_str!("shader/tile.frag")).expect("tile frag shader failed to compile");
    let vert_source =
        CString::new(include_str!("shader/tile.vert")).expect("tile vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source);
    shader.use_prog();
    shader.uniformi_name(c"atlas", 0);
    shader.uniformi_name(c"tilemap", 1);
    shader.uniformi_name(c"tile_length", TILEMESH_LENGTH);

    shader
}

/// A shader; A program used to draw pixels from a mesh.
pub struct Shader(u32);

macro_rules! shader_err {
    ($shader:expr, $pre:literal, $success:expr, $info_log:expr) => {
        if $success == 0 {
            gl::GetProgramInfoLog(
                $shader,
                512,
                std::ptr::null_mut(),
                $info_log.as_mut_ptr().cast(),
            );
            println!($pre, String::from_utf8_lossy($info_log.as_slice()));
        }
    };
}

impl Shader {
    fn compile_shader(source: &CStr, shader_type: types::GLenum) -> u32 {
        let mut success = 0;
        let mut info_log: [u8; 512] = [0; 512];

        unsafe {
            let shader = gl::CreateShader(shader_type);
            gl::ShaderSource(shader, 1, &source.as_ptr(), std::ptr::null());
            gl::CompileShader(shader);

            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &raw mut success);
            shader_err!(shader, "shader compile error: {}", success, info_log);

            shader
        }
    }

    #[must_use]
    /// Creates a new shader from the fragment and vertex source code.
    /// # Parameters
    /// - `frag_source`: the fragment source code,
    /// - `vert_shader`: the vertex source code
    /// # Self
    /// `Self`
    pub fn new(frag_source: &CStr, vert_source: &CStr) -> Self {
        let mut success = 0;
        let mut info_log: [u8; 512] = [0; 512];

        unsafe {
            // vert
            println!("compiling vertex shader");
            let vert_shader = Self::compile_shader(vert_source, gl::VERTEX_SHADER);

            // frag
            println!("compiling fragment shader");
            let frag_shader = Self::compile_shader(frag_source, gl::FRAGMENT_SHADER);

            // program
            println!("linking shader program");
            let shader_program = gl::CreateProgram();
            gl::AttachShader(shader_program, vert_shader);
            gl::AttachShader(shader_program, frag_shader);
            gl::LinkProgram(shader_program);

            gl::GetProgramiv(shader_program, gl::LINK_STATUS, &raw mut success);
            shader_err!(
                shader_program,
                "shader compile error: {}",
                success,
                info_log
            );

            gl::DeleteShader(vert_shader);
            gl::DeleteShader(frag_shader);

            Self(shader_program)
        }
    }

    /// Uses the shader program.
    pub fn use_prog(&self) {
        unsafe {
            gl::UseProgram(self.0);
        }
    }

    /// Gets the uniform location of the `name`.
    /// # Parameters
    /// - `name`: the name of the uniform
    /// # Returns
    /// The uniform location
    #[must_use]
    #[inline]
    pub fn get_uniform_location(&self, name: &CStr) -> i32 {
        unsafe { gl::GetUniformLocation(self.0, name.as_ptr()) }
    }

    /// Sets the integer uniform (`name`) to `value`.
    /// # Parameters
    /// - `name`: the name of the uniform
    /// - `value`: the value that to uniform is set to
    #[inline]
    pub fn uniformi_name(&self, name: &CStr, value: i32) {
        unsafe {
            gl::Uniform1i(self.get_uniform_location(name), value);
        }
    }

    /// Sets the float uniform (`name`) to `value`.
    /// # Parameters
    /// - `name`: the name of the uniform
    /// - `value`: the value that to uniform is set to
    #[inline]
    pub fn uniformf_name(&self, name: &CStr, value: f32) {
        unsafe {
            gl::Uniform1f(self.get_uniform_location(name), value);
        }
    }

    /// Sets the [`Vec2`] uniform (`name`) to `value`.
    /// # Parameters
    /// - `name`: the name of the uniform
    /// - `value`: the value that to uniform is set to
    #[inline]
    pub fn uniform2f_name(&self, name: &CStr, value: Vec2) {
        unsafe {
            gl::Uniform2f(self.get_uniform_location(name), value.x, value.y);
        }
    }

    #[inline]
    /// Sets the integer uniform (`name`) to `value`.
    /// # Parameters
    /// - `name`: the name of the uniform
    /// - `value`: the value that to uniform is set to
    pub fn uniform_mat4_name(&self, name: &CStr, value: Mat4) {
        unsafe {
            gl::UniformMatrix4fv(
                self.get_uniform_location(name),
                1,
                gl::FALSE,
                value.as_ptr(),
            );
        }
    }
}
