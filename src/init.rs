//! Private modules that initalises:
//! - `glfw`,
use std::{ffi::CStr, os::raw::c_void, ptr};

use glfw::{Context, Glfw, GlfwReceiver, PWindow, WindowEvent};
use ultraviolet::IVec2;

/// Initalises GLFW.
/// # Parameters
/// - `window_size`: the inital window size
/// # Returns
/// (`GLFW` struct, Window and event handler)
pub fn init_glfw(window_size: IVec2) -> (Glfw, PWindow, GlfwReceiver<(f64, WindowEvent)>) {
    use glfw::{WindowHint, fail_on_errors};
    let mut glfw = glfw::init(fail_on_errors!()).unwrap_or_else(|e| {
        rfd::MessageDialog::new()
            .set_title("GLFW error!")
            .set_buttons(rfd::MessageButtons::Ok)
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("Couldn't initalise glfw: {e:?}"))
            .show();
        panic!("glfw init error: {e:?}");
    });

    glfw.window_hint(WindowHint::ContextVersion(3, 3));
    glfw.window_hint(WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Compat));

    let (mut window, events) = glfw
        .create_window(
            window_size.x as u32,
            window_size.y as u32,
            "Bacteria",
            glfw::WindowMode::Windowed,
        )
        .unwrap_or_else(|| {
            rfd::MessageDialog::new()
                .set_title("GLFW error!")
                .set_buttons(rfd::MessageButtons::Ok)
                .set_level(rfd::MessageLevel::Error)
                .set_description("Couldn't create window")
                .show();
            panic!("glfw couldn't create window");
        });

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
        rfd::MessageDialog::new()
            .set_title("Critical OpenGL Error")
            .set_description(message_str)
            .set_buttons(rfd::MessageButtons::Ok)
            .set_level(rfd::MessageLevel::Error)
            .show();
        panic!("OpenGL error: {message_str}");
    }
}
