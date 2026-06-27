use std::ffi::{CStr, CString};

pub struct Shader(u32);

impl Shader {
    const FRAG_SOURCE: &str = include_str!("frag.glsl");
    const VERT_SOURCE: &str = include_str!("vert.glsl");

    pub fn new() -> Self {
        let mut success = 0;
        let mut info_log: [u8; 512] = [0; 512];

        let vert_source_c = CString::new(Self::VERT_SOURCE).unwrap();
        let frag_source_c = CString::new(Self::FRAG_SOURCE).unwrap();

        let shader_program: u32;
        let vert_shader: u32;
        let frag_shader: u32;

        unsafe {
            // vert
            println!("compiling vertex shader");
            vert_shader = gl::CreateShader(gl::VERTEX_SHADER);
            gl::ShaderSource(vert_shader, 1, &vert_source_c.as_ptr(), std::ptr::null());
            gl::CompileShader(vert_shader);
            gl::GetShaderiv(vert_shader, gl::COMPILE_STATUS, &mut success as *mut i32);
            if success == 0 {
                gl::GetProgramInfoLog(
                    vert_shader,
                    512,
                    std::ptr::null_mut(),
                    info_log.as_mut_ptr() as *mut i8,
                );
                println!(
                    "vertex shader compile error: {}",
                    String::from_utf8_lossy(info_log.as_slice())
                );
            }

            // frag
            println!("compiling fragment shader");
            frag_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
            gl::ShaderSource(frag_shader, 1, &frag_source_c.as_ptr(), std::ptr::null());
            gl::CompileShader(frag_shader);
            gl::GetShaderiv(frag_shader, gl::COMPILE_STATUS, &mut success as *mut i32);
            if success == 0 {
                gl::GetProgramInfoLog(
                    frag_shader,
                    512,
                    std::ptr::null_mut(),
                    info_log.as_mut_ptr() as *mut i8,
                );
                println!(
                    "fragment shader compile error: {}",
                    String::from_utf8_lossy(info_log.as_slice())
                );
            }

            // program
            println!("linking shader program");
            shader_program = gl::CreateProgram();
            gl::AttachShader(shader_program, vert_shader);
            gl::AttachShader(shader_program, frag_shader);
            gl::LinkProgram(shader_program);

            gl::GetProgramiv(shader_program, gl::LINK_STATUS, &mut success as *mut i32);
            if success == 0 {
                gl::GetProgramInfoLog(
                    shader_program,
                    512,
                    std::ptr::null_mut(),
                    info_log.as_mut_ptr() as *mut i8,
                );
                println!(
                    "shader program link error: {}",
                    String::from_utf8_lossy(info_log.as_slice())
                );
            }

            gl::DeleteShader(vert_shader);
            gl::DeleteShader(frag_shader);
        }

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
