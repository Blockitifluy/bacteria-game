use std::ffi::{CStr, CString};

use gl::types;

pub struct Shader(u32);

macro_rules! shader_err {
    ($shader:expr, $pre:literal, $success:expr, $info_log:expr) => {
        if $success == 0 {
            gl::GetProgramInfoLog(
                $shader,
                512,
                std::ptr::null_mut(),
                $info_log.as_mut_ptr() as *mut i8,
            );
            println!($pre, String::from_utf8_lossy($info_log.as_slice()));
        }
    };
}
impl Shader {
    const FRAG_SOURCE: &str = include_str!("shader/frag.glsl");
    const VERT_SOURCE: &str = include_str!("shader/vert.glsl");

    fn compile_shader(source: &CStr, shader_type: types::GLenum) -> u32 {
        let mut success = 0;
        let mut info_log: [u8; 512] = [0; 512];

        unsafe {
            let shader = gl::CreateShader(shader_type);
            gl::ShaderSource(shader, 1, &source.as_ptr(), std::ptr::null());
            gl::CompileShader(shader);

            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success as *mut i32);
            shader_err!(shader, "shader compile error: {}", success, info_log);

            shader
        }
    }

    pub fn new() -> Self {
        let mut success = 0;
        let mut info_log: [u8; 512] = [0; 512];

        let vert_source_c = CString::new(Self::VERT_SOURCE).unwrap();
        let frag_source_c = CString::new(Self::FRAG_SOURCE).unwrap();

        let shader_program = unsafe {
            // vert
            println!("compiling vertex shader");
            let vert_shader = Self::compile_shader(&vert_source_c, gl::VERTEX_SHADER);

            // frag
            println!("compiling fragment shader");
            let frag_shader = Self::compile_shader(&frag_source_c, gl::FRAGMENT_SHADER);

            // program
            println!("linking shader program");
            let shader_program = gl::CreateProgram();
            gl::AttachShader(shader_program, vert_shader);
            gl::AttachShader(shader_program, frag_shader);
            gl::LinkProgram(shader_program);

            gl::GetProgramiv(shader_program, gl::LINK_STATUS, &mut success as *mut i32);
            shader_err!(
                shader_program,
                "shader compile error: {}",
                success,
                info_log
            );

            gl::DeleteShader(vert_shader);
            gl::DeleteShader(frag_shader);
            shader_program
        };

        Shader(shader_program)
    }

    pub fn use_prog(&self) {
        unsafe {
            gl::UseProgram(self.0);
        }
    }

    pub fn get_uniform_location(&self, name: &CStr) -> i32 {
        unsafe { gl::GetUniformLocation(self.0, name.as_ptr()) }
    }
}

impl Default for Shader {
    fn default() -> Self {
        Self::new()
    }
}
