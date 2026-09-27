//! Private modules that initalises:
//! - `glfw`,
//! - `freetype`
use std::{ffi::CStr, os::raw::c_void, ptr, rc::Rc};

use freetype::{Face, FtResult, Library, face::LoadFlag};
use glfw::{Context, Glfw, GlfwReceiver, PWindow, WindowEvent};
use prisma::Rgb;
use rfd::MessageDialog;
use ultraviolet::IVec2;

use crate::{
    game::{GameMode, GameState},
    graphics::{
        Texture,
        text::{CharFont, FontMap, TextBuilder, TextHandle},
        texture::get_texture,
    },
    ui::{Textbox, UDim2, Visibility, gui::UIHandle, textbox::TextboxBuilder},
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
    glfw.window_hint(WindowHint::Samples(Some(4)));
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
            .set_description(format!("Couldn't create window"))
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
    let Some(ptr) = glfw.get_proc_address_raw(s) else {
        MessageDialog::new()
            .set_title("GLFW error!")
            .set_level(rfd::MessageLevel::Error)
            .set_buttons(rfd::MessageButtons::Ok)
            .set_description(format!("Couldn't load {s}"))
            .show();
        panic!("glfw: couldn't load {s}");
    };

    ptr as *const c_void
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

macro_rules! add_ui {
    ($game_state:expr, $handle:expr, $ui:expr) => {
        $game_state.gui.interfaces.insert($handle, $ui);
    };
}

fn load_light_text(editor_root: &TextboxBuilder, game_state: &mut GameState) {
    use crate::UIType::Textbox as TBox;

    let mut paint_red = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 0.0, 0.0))
        .placeholder_text("red")
        .build_u();
    paint_red.set_visibility(false);
    let mut paint_green = editor_root
        .clone()
        .text_color(Rgb::new(0.0, 1.0, 0.0))
        .placeholder_text("green")
        .pos(UDim2::from_offset(0.9, 40.0))
        .build_u();
    paint_green.set_visibility(false);
    let mut paint_blue = editor_root
        .clone()
        .text_color(Rgb::new(0.0, 0.0, 1.0))
        .placeholder_text("blue")
        .pos(UDim2::from_offset(0.0, 80.0))
        .build_u();
    paint_blue.set_visibility(false);

    let mut light_range = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("range")
        .pos(UDim2::from_offset(0.0, 120.0))
        .build_u();
    light_range.set_visibility(false);
    let mut light_intensity = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("intensity")
        .pos(UDim2::from_offset(0.0, 160.0))
        .build_u();
    light_intensity.set_visibility(false);

    add_ui!(game_state, UIHandle::LightRed, TBox(Box::new(paint_red)));
    add_ui!(
        game_state,
        UIHandle::LightGreen,
        TBox(Box::new(paint_green))
    );
    add_ui!(game_state, UIHandle::LightBlue, TBox(Box::new(paint_blue)));
    add_ui!(
        game_state,
        UIHandle::LightRange,
        TBox(Box::new(light_range))
    );
    add_ui!(
        game_state,
        UIHandle::LightIntensity,
        TBox(Box::new(light_intensity))
    );
}

fn load_prop_text(editor_root: &TextboxBuilder, game_state: &mut GameState) {
    use crate::UIType::Textbox as TBox;

    let mut prop_texture = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("texture")
        .build_u();
    prop_texture.set_visibility(false);
    let mut prop_x = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("scale x")
        .pos(UDim2::from_offset(0.0, 40.0))
        .build_u();
    prop_x.set_visibility(false);
    let mut prop_y = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("scale y")
        .pos(UDim2::from_offset(0.0, 80.0))
        .build_u();
    prop_y.set_visibility(false);
    let mut prop_rotation = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("rotation")
        .pos(UDim2::from_offset(0.0, 120.0))
        .build_u();
    prop_rotation.set_visibility(false);
    let mut prop_zindex = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("z-index")
        .pos(UDim2::from_offset(0.0, 160.0))
        .build_u();
    prop_zindex.set_visibility(false);
    let mut prop_frame = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("frame")
        .pos(UDim2::from_offset(0.0, 200.0))
        .build_u();
    prop_frame.set_visibility(false);

    add_ui!(
        game_state,
        UIHandle::PropTexture,
        TBox(Box::new(prop_texture))
    );
    add_ui!(game_state, UIHandle::PropScaleX, TBox(Box::new(prop_x)));
    add_ui!(game_state, UIHandle::PropScaleY, TBox(Box::new(prop_y)));
    add_ui!(
        game_state,
        UIHandle::PropRotation,
        TBox(Box::new(prop_rotation))
    );
    add_ui!(
        game_state,
        UIHandle::PropZIndex,
        TBox(Box::new(prop_zindex))
    );
    add_ui!(game_state, UIHandle::PropFrame, TBox(Box::new(prop_frame)));
}

pub fn load_text(game_state: &mut GameState, gamemode: GameMode) {
    if gamemode == GameMode::Editor {
        let editor_root = Textbox::builder()
            .size(UDim2::from_offset(100.0, 30.0))
            .text_scale(0.75)
            .texture(get_texture("transparent"))
            .z_index(0.0);

        load_light_text(&editor_root, game_state);
        load_prop_text(&editor_root, game_state);

        TextBuilder::new()
            .text("Brush ID: 0".to_owned())
            .xy(500.0, 0.0)
            .rgb(0.7, 0.0, 0.0)
            .add(
                borrow_dodge!(&raw mut game_state.text_handler),
                TextHandle::TileBrush,
            );

        TextBuilder::new()
            .text("Brush".to_owned())
            .xy(500.0, 50.0)
            .rgb(0.7, 0.0, 0.0)
            .add(
                borrow_dodge!(&raw mut game_state.text_handler),
                TextHandle::DirectorMode,
            );
    }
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
