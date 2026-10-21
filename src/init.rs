//! Private modules that initalises:
//! - `glfw`,
//! - `freetype`
use std::{ffi::CStr, os::raw::c_void, ptr, rc::Rc};

use freetype::{Face, FtResult, Library, face::LoadFlag};
use glfw::{Context, Glfw, GlfwReceiver, PWindow, WindowEvent};
use ultraviolet::IVec2;

use crate::graphics::{
    Texture,
    text::{CharFont, FontMap},
};

/// Initalises GLFW.
/// # Parameters
/// - `window_size`: the inital window size
/// # Returns
/// (`GLFW` struct, Window and event handler)
pub fn init_glfw(window_size: IVec2) -> (Glfw, PWindow, GlfwReceiver<(f64, WindowEvent)>) {
    use glfw::{WindowHint, fail_on_errors};
    let mut glfw = match glfw::init(fail_on_errors!()) {
        Ok(glfw) => glfw,
        Err(e) => {
            rfd::MessageDialog::new()
                .set_title("GLFW error!")
                .set_buttons(rfd::MessageButtons::Ok)
                .set_level(rfd::MessageLevel::Error)
                .set_description(format!("Couldn't initalise glfw: {e:?}"))
                .show();
            panic!("glfw init error: {e:?}");
        }
    };
    glfw.window_hint(WindowHint::ContextVersion(3, 3));
    // glfw.window_hint(WindowHint::Samples(Some(4)));
    glfw.window_hint(WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Compat));

    let Some((mut window, events)) = glfw.create_window(
        window_size.x as u32,
        window_size.y as u32,
        "Bacteria",
        glfw::WindowMode::Windowed,
    ) else {
        rfd::MessageDialog::new()
            .set_title("GLFW error!")
            .set_buttons(rfd::MessageButtons::Ok)
            .set_level(rfd::MessageLevel::Error)
            .set_description("Couldn't create window")
            .show();
        panic!("glfw couldn't create window");
    };

    window.make_current();
    window.set_key_polling(true);
    window.set_cursor_pos_polling(true);
    window.set_mouse_button_polling(true);
    window.set_size_polling(true);
    window.set_scroll_polling(true);
    window.set_char_polling(true);
    gl::load_with(|s| load_proc(&glfw, s));

    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    unsafe {
        gl::Enable(gl::TEXTURE_2D);
        gl::Enable(gl::DEBUG_OUTPUT);
        gl::Enable(gl::DEBUG_OUTPUT_SYNCHRONOUS);
        gl::Enable(gl::MULTISAMPLE);

        gl::Enable(gl::BLEND);
        gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);

        gl::DebugMessageCallback(Some(debug_callback), ptr::null_mut());
        gl::Enable(gl::DEPTH_TEST);
    }

    (glfw, window, events)
}

fn load_proc(glfw: &Glfw, s: &str) -> *const c_void {
    glfw.get_proc_address_raw(s)
        .map_or(ptr::null(), |x| x as *const c_void)
}
fn load_characters(face: &Face) -> FtResult<FontMap> {
    let mut font_map = FontMap::with_capacity(128);

    unsafe {
        gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);

        for c in 0..128u8 {
            face.load_char(c as usize, LoadFlag::RENDER)?;

            let mut texture_id = 0;
            gl::GenTextures(1, &raw mut texture_id);
            gl::BindTexture(gl::TEXTURE_2D, texture_id);

            let glyph = face.glyph();
            let bitmap = glyph.bitmap();
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RED.cast_signed(),
                bitmap.width(),
                bitmap.rows(),
                0,
                gl::RED,
                gl::UNSIGNED_BYTE,
                bitmap.buffer().as_ptr().cast(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_WRAP_S,
                gl::CLAMP_TO_EDGE.cast_signed(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_WRAP_T,
                gl::CLAMP_TO_EDGE.cast_signed(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::LINEAR.cast_signed(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MAG_FILTER,
                gl::LINEAR.cast_signed(),
            );

            let texture = Texture::from_id(texture_id);

            gl::BindTexture(gl::TEXTURE_2D, 0);

            let char_font = CharFont {
                texture,
                size: IVec2::new(bitmap.width(), bitmap.rows()),
                bearing: IVec2::new(glyph.bitmap_left(), glyph.bitmap_top()),
                advance: glyph.advance().x as i32,
            };
            font_map.insert(c as char, char_font);
        }

        Ok(font_map)
    }
}

/// Initalises freetype.
/// # Returns
/// A [`FontMap`] with a [`char`] as keys and [`FontChar`] values.
pub fn init_freetype() -> FtResult<FontMap> {
    let lib = Library::init()?;

    let font_bytes: Rc<Vec<u8>> = Rc::new(include_bytes!("resources/Roboto-Regular.ttf").to_vec());
    let face = lib.new_memory_face(font_bytes, 0)?;
    face.set_char_size(40 * 64, 0, 50, 0)?;

    load_characters(&face)
}

extern "system" fn debug_callback(
    source: gl::types::GLenum,
    gltype: gl::types::GLenum,
    id: gl::types::GLuint,
    severity: gl::types::GLenum,
    _length: gl::types::GLsizei,
    message: *const gl::types::GLchar,
    _user_param: *mut c_void,
) {
    if severity == gl::DEBUG_SEVERITY_NOTIFICATION {
        return;
    }

    let message_str = unsafe { CStr::from_ptr(message).to_str().unwrap_or("Invalid UTF-8") };

    let source_str = match source {
        gl::DEBUG_SOURCE_API => "API",
        gl::DEBUG_SOURCE_WINDOW_SYSTEM => "Window System",
        gl::DEBUG_SOURCE_SHADER_COMPILER => "Shader Compiler",
        gl::DEBUG_SOURCE_THIRD_PARTY => "Third Party",
        gl::DEBUG_SOURCE_APPLICATION => "Application",
        gl::DEBUG_SOURCE_OTHER => "Other",
        _ => "Unknown",
    };

    let type_str = match gltype {
        gl::DEBUG_TYPE_ERROR => "ERROR",
        gl::DEBUG_TYPE_DEPRECATED_BEHAVIOR => "Deprecated",
        gl::DEBUG_TYPE_UNDEFINED_BEHAVIOR => "Undefined",
        gl::DEBUG_TYPE_PORTABILITY => "Portability",
        gl::DEBUG_TYPE_PERFORMANCE => "Performance",
        gl::DEBUG_TYPE_OTHER => "Other",
        gl::DEBUG_TYPE_MARKER => "Marker",
        gl::DEBUG_TYPE_PUSH_GROUP => "Push Group",
        gl::DEBUG_TYPE_POP_GROUP => "Pop Group",
        _ => "Unknown",
    };

    let severity_str = match severity {
        gl::DEBUG_SEVERITY_HIGH => "HIGH",
        gl::DEBUG_SEVERITY_MEDIUM => "MEDIUM",
        gl::DEBUG_SEVERITY_LOW => "LOW",
        gl::DEBUG_SEVERITY_NOTIFICATION => "NOTIFICATION",
        _ => "Unknown",
    };

    // Print to console
    eprintln!(
        "[GL Debug] Source: {source_str}, Type: {type_str}, Severity: {severity_str}, ID: {id}, Message: {message_str}"
    );

    // Optionally break on errors (set a breakpoint here in debugger)
    if severity == gl::DEBUG_SEVERITY_HIGH || gltype == gl::DEBUG_TYPE_ERROR {
        // panic!("OpenGL error: {}", message_str);
    }
}
