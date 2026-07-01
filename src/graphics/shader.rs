use std::ffi::CStr;

use gl::types;
use ultraviolet::Vec2;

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

            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success);
            shader_err!(shader, "shader compile error: {}", success, info_log);

            shader
        }
    }

    #[must_use]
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

            gl::GetProgramiv(shader_program, gl::LINK_STATUS, &mut success);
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

    pub fn use_prog(&self) {
        unsafe {
            gl::UseProgram(self.0);
        }
    }

    #[must_use]
    pub fn get_uniform_location(&self, name: &CStr) -> i32 {
        unsafe { gl::GetUniformLocation(self.0, name.as_ptr()) }
    }

    #[inline]
    pub fn uniformi_name(&self, name: &CStr, value: i32) {
        unsafe {
            gl::Uniform1i(self.get_uniform_location(name), value);
        }
    }

    #[inline]
    pub fn uniformf_name(&self, name: &CStr, value: f32) {
        unsafe {
            gl::Uniform1f(self.get_uniform_location(name), value);
        }
    }

    #[inline]
    pub fn uniform2f_name(&self, name: &CStr, value: Vec2) {
        unsafe {
            gl::Uniform2f(self.get_uniform_location(name), value.x, value.y);
        }
    }
}
