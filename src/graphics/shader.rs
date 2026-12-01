//! A OpenGL shader program that draws data to the window.
use std::{
    ffi::{CStr, CString},
    fmt, ptr,
    sync::OnceLock,
};

use crate::tile::{atlas::TILEMESH_LENGTH, mesh::TILEMESH_SCALE};
use prisma::Rgb;
use ultraviolet::{IVec2, Mat3, Mat4, Vec2};

/// Errors when compiling shaders.
#[derive(Debug)]
pub struct ShaderError(String);

impl fmt::Display for ShaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<*mut std::ffi::c_char> for ShaderError {
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn from(value: *mut std::ffi::c_char) -> Self {
        Self(unsafe { CStr::from_ptr(value).to_string_lossy().to_string() })
    }
}

impl From<String> for ShaderError {
    fn from(value: String) -> Self {
        println!("BEEP");
        Self(value)
    }
}

impl std::error::Error for ShaderError {}

fn compile_sprite_shader() -> Result<Shader, ShaderError> {
    let frag_source = CString::new(include_str!("shader/sprite/sprite.frag"))
        .expect("sprite frag shader failed to compile");
    let vert_source = CString::new(include_str!("shader/sprite/sprite.vert"))
        .expect("sprite vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source)?;
    shader.use_prog();
    shader.set_uniform(c"texture0", &0);

    Ok(shader)
}

fn compile_tilemap_shader() -> Result<Shader, ShaderError> {
    let frag_source = CString::new(include_str!("shader/tile/tile.frag"))
        .expect("tile frag shader failed to compile");
    let vert_source = CString::new(include_str!("shader/tile/tile.vert"))
        .expect("tile vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source)?;
    shader.use_prog();
    shader.set_uniform(c"atlas", &0);
    shader.set_uniform(c"transparency", &1);
    shader.set_uniform(c"tilemap", &2);
    shader.set_uniform(c"tile_length", &TILEMESH_LENGTH);
    shader.set_uniform(c"scale", &TILEMESH_SCALE);
    shader.set_uniform(c"flat_light", &false);

    Ok(shader)
}

fn compile_text_shader() -> Result<Shader, ShaderError> {
    let frag_source = CString::new(include_str!("shader/text/text.frag"))
        .expect("text frag shader failed to compile");
    let vert_source = CString::new(include_str!("shader/text/text.vert"))
        .expect("text vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source)?;
    shader.use_prog();
    shader.set_uniform(c"text", &0);

    Ok(shader)
}

fn compile_ui_shader() -> Result<Shader, ShaderError> {
    let frag_source =
        CString::new(include_str!("shader/ui/ui.frag")).expect("ui frag shader failed to compile");
    let vert_source =
        CString::new(include_str!("shader/ui/ui.vert")).expect("ui vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source)?;
    shader.use_prog();
    shader.set_uniform(c"texture0", &0);

    Ok(shader)
}

fn compile_lighting_shader() -> Result<Shader, ShaderError> {
    let frag_source = CString::new(include_str!("shader/defered_lighting/lighting.frag"))
        .expect("lighting frag shader failed to compile");
    let vert_source = CString::new(include_str!("shader/defered_lighting/lighting.vert"))
        .expect("lighting vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source)?;
    shader.use_prog();
    shader.set_uniform(c"gColor", &0);
    shader.set_uniform(c"gTransparency", &1);

    Ok(shader)
}

fn compile_particle_shader() -> Result<Shader, ShaderError> {
    let frag_source = CString::new(include_str!("shader/particle/particle.frag"))
        .expect("particle frag shader failed to compile");
    let vert_source = CString::new(include_str!("shader/particle/particle.vert"))
        .expect("particle vert shader failed to compile");

    let shader = Shader::new(&frag_source, &vert_source)?;
    shader.use_prog();
    shader.set_uniform(c"gPosition", &0);
    shader.set_uniform(c"gColor", &1);
    shader.set_uniform(c"gTransparency", &2);
    shader.set_uniform(c"particle.texture", &3);

    Ok(shader)
}

/// A shader; A program used to draw pixels from a mesh.
#[derive(Debug)]
pub struct Shader(pub u32);

impl Shader {
    fn compile_shader(source: &CStr, shader_type: gl::types::GLenum) -> Result<u32, ShaderError> {
        let mut success = 0;

        unsafe {
            let shader = gl::CreateShader(shader_type);
            gl::ShaderSource(shader, 1, &source.as_ptr(), std::ptr::null());
            gl::CompileShader(shader);

            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &raw mut success);
            if success == 0 {
                let mut info_log: [i8; 512] = [0; 512];
                gl::GetShaderInfoLog(
                    shader,
                    info_log.len() as i32,
                    ptr::null_mut(),
                    info_log.as_mut_ptr(),
                );
                Err(info_log.as_mut_ptr().into())
            } else {
                Ok(shader)
            }
        }
    }

    /// Creates a new shader from the fragment and vertex source code.
    /// # Parameters
    /// - `frag_source`: the fragment source code,
    /// - `vert_shader`: the vertex source code
    /// # Errors
    /// Returns errors about compiling GLSL shaders.
    /// # Returns
    /// `Self`
    pub fn new(frag_source: &CStr, vert_source: &CStr) -> Result<Self, ShaderError> {
        let mut success = 0;

        unsafe {
            // vert
            println!("compiling vertex shader");
            let vert_shader = Self::compile_shader(vert_source, gl::VERTEX_SHADER)?;

            // frag
            println!("compiling fragment shader");
            let frag_shader = Self::compile_shader(frag_source, gl::FRAGMENT_SHADER)?;

            // program
            println!("linking shader program");
            let shader_program = gl::CreateProgram();
            gl::AttachShader(shader_program, vert_shader);
            gl::AttachShader(shader_program, frag_shader);
            gl::LinkProgram(shader_program);

            gl::GetProgramiv(shader_program, gl::LINK_STATUS, &raw mut success);
            if success == 0 {
                let mut info_log: [i8; 512] = [0; 512];
                gl::GetProgramInfoLog(
                    shader_program,
                    info_log.len() as i32,
                    ptr::null_mut(),
                    info_log.as_mut_ptr(),
                );
                return Err(info_log.as_mut_ptr().into());
            }

            gl::DeleteShader(vert_shader);
            gl::DeleteShader(frag_shader);

            Ok(Self(shader_program))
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

    /// Sets the uniform (`name`) to `value`.
    /// # Parameters
    /// - `name`: the name of the uniform
    /// - `value`: the new value
    pub fn set_uniform(&self, name: &CStr, value: &impl ShaderUniform) {
        value.set_to_uniform_named(self, name);
    }

    /// Sets the uniform (`location`) to `value`.
    /// # Parameters
    /// - `location`: the location of the uniform
    /// - `value`: the new value
    pub fn set_uniform_loc(&self, location: gl::types::GLint, value: &impl ShaderUniform) {
        value.set_to_uniform(location);
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.0);
        }
    }
}

/// Marks a value that can be assigned to a [`Shader`]'s uniform.
/// # Note
/// Using the [`Shader::set_uniform`] and [`Shader::set_uniform_loc`], is prefered than uses the
/// trait functions directly.
pub trait ShaderUniform {
    /// Sets the uniform (`location`) to `self`.
    /// # Parameters
    /// - `location`: the location of the uniform
    fn set_to_uniform(&self, location: gl::types::GLint);

    /// Sets the uniform (`location`) to `self`.
    /// # Parameters
    /// - `name`: the name of the uniform
    fn set_to_uniform_named(&self, shader: &Shader, name: &CStr) {
        self.set_to_uniform(shader.get_uniform_location(name));
    }
}

impl ShaderUniform for i32 {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::Uniform1i(location, *self);
        }
    }
}

impl ShaderUniform for u32 {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::Uniform1ui(location, *self);
        }
    }
}

impl ShaderUniform for f32 {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::Uniform1f(location, *self);
        }
    }
}

impl ShaderUniform for bool {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::Uniform1i(location, i32::from(*self));
        }
    }
}

impl ShaderUniform for Vec2 {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::Uniform2f(location, self.x, self.y);
        }
    }
}

impl ShaderUniform for IVec2 {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::Uniform2i(location, self.x, self.y);
        }
    }
}

impl ShaderUniform for Mat4 {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::UniformMatrix4fv(location, 1, gl::FALSE, self.as_ptr());
        }
    }
}

impl ShaderUniform for Mat3 {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::UniformMatrix3fv(location, 1, gl::FALSE, self.as_ptr());
        }
    }
}

impl ShaderUniform for Rgb<f32> {
    fn set_to_uniform(&self, location: gl::types::GLint) {
        unsafe {
            gl::Uniform3f(location, self.red(), self.green(), self.blue());
        }
    }
}

macro_rules! shaders {
    ($($shader:ident, $compiler:ident);*) => {
        /// Shader programs used in game.
        #[derive(Debug)]
        pub struct Shaders {
            $(
                #[allow(missing_docs)]
                pub $shader: Shader
            ),*
        }

        impl Shaders {
            fn new() -> Result<Self, ShaderError> {
                println!("compiling shaders");
                $(
                    println!("\n {} shader:", stringify!($shader));
                    let $shader = $compiler()?;
                )*

                Ok(Self {$($shader),*})
            }
        }

        /// Different shaders for every renderable object.
        pub mod types {
            $(
                with_builtin_macros::with_eager_expansions! {
                    #[allow(missing_docs)]
                    pub fn #{ concat_idents!($shader, _shader)} () -> &'static super::Shader { &super::get_shaders().$shader }
                }
            )*
        }
   };
}

/// Gets a the loaded [`Shaders`].
/// # Panics
/// Panics when shaders fail to compile.
#[must_use]
pub fn get_shaders() -> &'static Shaders {
    static SHADERS: OnceLock<Shaders> = OnceLock::new();

    SHADERS.get_or_init(|| {
        Shaders::new().unwrap_or_else(|e| {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Couldn't compile shader")
                .set_buttons(rfd::MessageButtons::Ok)
                .set_description(format!("{e:?}"))
                .show();
            panic!("couldn't compile shader: {e:?}")
        })
    })
}

shaders!(
    sprite, compile_sprite_shader;
    tilemap, compile_tilemap_shader;
    text, compile_text_shader;
    ui, compile_ui_shader;
    lighting, compile_lighting_shader;
    particle, compile_particle_shader
);
