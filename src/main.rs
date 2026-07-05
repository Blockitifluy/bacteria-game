#![warn(clippy::complexity)]
#![warn(clippy::correctness)]
#![warn(clippy::nursery)]
// #![warn(clippy::pedantic)]
// #![warn(clippy::perf)]
// #![warn(clippy::style)]
// #![warn(clippy::suspicious)]
extern crate gl;
extern crate glfw;

use std::{
    collections::HashMap,
    ffi::{CStr, CString, c_void},
    ptr,
};

use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use ultraviolet::Vec2;

use crate::{
    graphics::{Drawable, Shader, texture::Texture},
    sprite::Sprite,
    tile::{
        tiledef::{Atlas, TileDef},
        tilemesh::TileMesh,
    },
};

pub mod sprite;
pub mod graphics {
    pub use drawable::Drawable;
    pub use shader::Shader;
    pub use texture::Texture;

    pub mod drawable;
    pub mod shader;
    pub mod texture;
}
pub mod tile {
    pub mod tiledef;
    pub mod tilemesh;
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
    // Skip noisy messages if desired
    // if severity == gl::DEBUG_SEVERITY_NOTIFICATION { return; }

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
    println!(
        "[GL Debug] Source: {}, Type: {}, Severity: {}, ID: {}, Message: {}",
        source_str, type_str, severity_str, id, message_str
    );

    // Optionally break on errors (set a breakpoint here in debugger)
    if severity == gl::DEBUG_SEVERITY_HIGH || gltype == gl::DEBUG_TYPE_ERROR {
        panic!("OpenGL error: {}", message_str);
    }
}

fn bool_to_f32(x: bool) -> f32 {
    i32::from(x) as f32
}

fn init_glfw() -> (Glfw, PWindow, GlfwReceiver<(f64, WindowEvent)>) {
    use glfw::fail_on_errors;
    let mut glfw = glfw::init(fail_on_errors!()).unwrap();

    let (mut window, events) = glfw
        .create_window(900, 900, "Bacteria", glfw::WindowMode::Windowed)
        .expect("failed to create GLFW window");

    window.make_current();
    window.set_key_polling(true);
    window.set_cursor_pos_polling(true);
    gl::load_with(|s| glfw.get_proc_address_raw(s).unwrap() as *const std::os::raw::c_void);

    unsafe {
        window.set_framebuffer_size_callback(|_, width, height| gl::Viewport(0, 0, width, height));
        gl::Enable(gl::TEXTURE_2D);
        gl::Enable(gl::DEBUG_OUTPUT);
        gl::Enable(gl::DEBUG_OUTPUT_SYNCHRONOUS);
        gl::DebugMessageCallback(Some(debug_callback), ptr::null_mut());
        gl::Enable(gl::DEPTH_TEST);
    }

    (glfw, window, events)
}

fn load_atlas<'a>(atlas_texture: &'a Texture) -> (Atlas<'a>, HashMap<String, TileDef>) {
    let atlas = Atlas::from_texture(atlas_texture, 32, 32);

    let defs = HashMap::from([
        ("empty".to_owned(), TileDef { atlas_index: 0 }),
        ("test_blue".to_owned(), TileDef { atlas_index: 1 }),
    ]);

    (atlas, defs)
}

#[derive(Default)]
struct MoveDir {
    forward: bool,
    backward: bool,
    right: bool,
    left: bool,
}

fn make_sprite_shader() -> Shader {
    let frag_source = CString::new(include_str!("graphics/shader/sprite.frag")).unwrap();
    let vert_source = CString::new(include_str!("graphics/shader/sprite.vert")).unwrap();

    let sprite_shader = Shader::new(&frag_source, &vert_source);
    sprite_shader.use_prog();
    sprite_shader.uniformi_name(c"texture0", 0);

    sprite_shader
}

fn make_tilemap_shader() -> Shader {
    let frag_source = CString::new(include_str!("graphics/shader/tile.frag")).unwrap();
    let vert_source = CString::new(include_str!("graphics/shader/tile.vert")).unwrap();

    let tilemap_shader = Shader::new(&frag_source, &vert_source);
    tilemap_shader.use_prog();

    tilemap_shader
}

fn main() {
    let (mut glfw, mut window, events) = init_glfw();

    println!("compiling shaders");
    // Loading textures
    let test_texture =
        Texture::from_bytes(include_bytes!("resources/test.png")).expect("couldn't load texture");

    let atlas_texture = Texture::from_bytes(include_bytes!("resources/ship_atlas.png")).unwrap();
    let (atlas, _tile_defs) = load_atlas(&atlas_texture);

    // Sprite
    println!("\n sprite shader:");
    let sprite_shader = make_sprite_shader();

    // Tilemap
    println!("\n tilemap shader:");
    let tilemap_shader = make_tilemap_shader();

    let tilemesh = TileMesh::new(&atlas, [1; 1024].to_vec()).unwrap();

    // Loading Sprites
    let mut player = Sprite::new_from_texture(&test_texture);
    player.scale = Vec2::new(0.5, 0.5);

    let mut test_object = Sprite::new_from_texture(&test_texture);
    test_object.z_index = 1;
    test_object.scale = Vec2::new(0.2, 0.2);

    let speed = 1.0;

    let mut move_dir = MoveDir::default();

    let mut time = glfw.get_time();

    while !window.should_close() {
        let current_time = glfw.get_time();
        let delta = current_time - time;
        time = current_time;

        window.swap_buffers();

        unsafe {
            gl::ClearColor(1.0, 0.0, 1.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }

        test_object.draw(&sprite_shader);
        player.draw(&sprite_shader);
        tilemesh.draw(&tilemap_shader);

        // let mut cursor_pos = Vec2::zero();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            use WindowEvent::Key as WKey;
            match event {
                WKey(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);
                }
                WKey(Key::R, _, Action::Press, _) => {
                    player.rotation += 45f32.to_radians();
                }
                WKey(Key::W, _, action, _) => {
                    move_dir.forward = action == Action::Press;
                }
                WKey(Key::S, _, action, _) => {
                    move_dir.backward = action == Action::Press;
                }
                WKey(Key::A, _, action, _) => {
                    move_dir.left = action == Action::Press;
                }
                WKey(Key::D, _, action, _) => {
                    move_dir.right = action == Action::Press;
                }
                // WindowEvent::CursorPos(x, y) => {
                //     cursor_pos = Vec2::new(x as f32, y as f32);
                // }
                _ => {}
            }
        }

        let total_forward = bool_to_f32(move_dir.forward) - bool_to_f32(move_dir.backward);
        let total_right = bool_to_f32(move_dir.right) - bool_to_f32(move_dir.left);

        let direction = Vec2::new(total_right, total_forward);

        if direction != Vec2::zero() {
            player.position += direction.normalized() * speed * delta as f32;
        }
    }
}
