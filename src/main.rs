//! Bacteria is a single player top-down survival game, where you are on a mission to rescue a ship with an anomaly roaming the area. Your mission: eliminate it or take it with you.
#![warn(clippy::complexity)]
#![warn(clippy::correctness)]
#![warn(clippy::nursery)]
#![warn(clippy::pedantic)]
#![warn(clippy::style)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::struct_excessive_bools)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_possible_wrap)]
#![warn(missing_docs)]
extern crate gl;
extern crate glfw;

use std::{
    collections::HashMap,
    ffi::{CStr, CString, c_void},
    ptr,
};

use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use ultraviolet::{UVec2, Vec2};

use crate::{
    controller::{Controller, player::create_player},
    graphics::{Drawable, Shader, texture::Texture},
    sprite::Sprite,
    tile::{
        tiledef::{Atlas, TileDef},
        tilemesh::{TILEMESH_AREA, TILEMESH_LENGTH, TileID, TileMesh},
    },
};

/// Game camera
pub mod camera;
/// Collision hitbox
pub mod hitbox;
/// A sprite used for rendering moving objects.
pub mod sprite;
/// Module related to rendering graphics.
pub mod graphics {
    pub use drawable::Drawable;
    pub use shader::Shader;
    pub use texture::Texture;

    /// A trait used for drawing objects to the window.
    pub mod drawable;
    /// A shader; a program used for drawing objects to a screen.
    pub mod shader;
    /// A 2D texture
    pub mod texture;
}
/// Module relating controlling sprites
pub mod controller {
    pub use lib::*;

    mod lib;
    /// Controlling the player sprite
    pub mod player;
}
/// Tile related objects.
pub mod tile {
    /// Definitions for an object and an tile atlas texture.
    pub mod tiledef;
    /// The tilemesh. Used to render tiles.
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
    println!(
        "[GL Debug] Source: {source_str}, Type: {type_str}, Severity: {severity_str}, ID: {id}, Message: {message_str}"
    );

    // Optionally break on errors (set a breakpoint here in debugger)
    if severity == gl::DEBUG_SEVERITY_HIGH || gltype == gl::DEBUG_TYPE_ERROR {
        // panic!("OpenGL error: {}", message_str);
    }
}

const WINDOW_SIZE: UVec2 = UVec2::new(900, 900);

fn init_glfw() -> (Glfw, PWindow, GlfwReceiver<(f64, WindowEvent)>) {
    use glfw::fail_on_errors;
    let mut glfw = glfw::init(fail_on_errors!()).unwrap();
    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));

    let (mut window, events) = glfw
        .create_window(
            WINDOW_SIZE.x,
            WINDOW_SIZE.y,
            "Bacteria",
            glfw::WindowMode::Windowed,
        )
        .expect("failed to create GLFW window");

    window.make_current();
    window.set_key_polling(true);
    window.set_cursor_pos_polling(true);
    window.set_size_polling(true);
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

fn load_atlas(atlas_texture: &Texture) -> (Atlas<'_>, HashMap<String, TileDef>) {
    let atlas = Atlas::from_texture(atlas_texture, TILEMESH_LENGTH, TILEMESH_LENGTH);

    let defs = HashMap::from([
        (
            "empty".to_owned(),
            TileDef {
                atlas_index: 0,
                is_collidable: false,
            },
        ),
        (
            "test_blue".to_owned(),
            TileDef {
                atlas_index: 1,
                is_collidable: false,
            },
        ),
    ]);

    (atlas, defs)
}

fn make_sprite_shader() -> Shader {
    let frag_source = CString::new(include_str!("graphics/shader/sprite.frag"))
        .expect("sprite frag shader failed to compile");
    let vert_source = CString::new(include_str!("graphics/shader/sprite.vert"))
        .expect("sprite vert shader failed to compile");

    let sprite_shader = Shader::new(&frag_source, &vert_source);
    sprite_shader.use_prog();
    sprite_shader.uniformi_name(c"texture0", 0);

    sprite_shader
}

fn make_tilemap_shader() -> Shader {
    let frag_source = CString::new(include_str!("graphics/shader/tile.frag"))
        .expect("tile frag shader failed to compile");
    let vert_source = CString::new(include_str!("graphics/shader/tile.vert"))
        .expect("tile vert shader failed to compile");

    let tilemap_shader = Shader::new(&frag_source, &vert_source);
    tilemap_shader.use_prog();

    tilemap_shader
}

fn gen_checker() -> Vec<TileID> {
    let mut checker = Vec::with_capacity(TILEMESH_AREA as usize);

    for i in 0..TILEMESH_AREA {
        checker.push((i % 2 + 1) as TileID);
    }

    checker
}

/// The current context of the game.
///
/// Shouldn't be changed by a [`Controller`].
pub struct GameContext {
    /// The time between frames
    pub delta: f64,
    /// The current events of the frame.
    ///
    /// Including: keyboard inputs
    pub window_events: Vec<WindowEvent>,
    /// The current size of the window
    pub window_size: UVec2,
}

fn main() {
    let (mut glfw, mut window, events) = init_glfw();

    println!("compiling shaders");
    // Loading textures
    let test_texture = Texture::from_bytes(include_bytes!("resources/test.png"), false)
        .expect("couldn't load texture");

    let atlas_texture =
        Texture::from_bytes(include_bytes!("resources/ship_atlas.png"), true).unwrap();
    let (atlas, _tile_defs) = load_atlas(&atlas_texture);

    // Sprite
    println!("\n sprite shader:");
    let sprite_shader = make_sprite_shader();

    // Tilemap
    println!("\n tilemap shader:");
    let tilemap_shader = make_tilemap_shader();

    let tilemesh = TileMesh::new(&atlas, gen_checker()).expect("couldn't generate tilemesh");

    // Loading Sprites
    let mut player = create_player(&test_texture);

    let mut test_object = Sprite::new_from_texture(&test_texture);
    test_object.z_index = 1;
    test_object.scale = Vec2::new(0.2, 0.2);

    // Camera
    let mut time = glfw.get_time();
    let mut game_context = GameContext {
        delta: 0.0,
        window_events: Vec::<WindowEvent>::new(),
        window_size: WINDOW_SIZE,
    };

    while !window.should_close() {
        let current_time = glfw.get_time();
        let delta = current_time - time;
        time = current_time;

        game_context.delta = delta;

        window.swap_buffers();

        unsafe {
            gl::ClearColor(1.0, 0.0, 1.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }

        sprite_shader.use_prog();
        sprite_shader.uniform_mat4_name(c"view", player.camera.view);

        test_object.draw(&sprite_shader);
        player.draw(&sprite_shader);

        tilemap_shader.use_prog();
        tilemap_shader.uniform_mat4_name(c"view", player.camera.view);
        tilemesh.draw(&tilemap_shader);

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            use WindowEvent::Key as WKey;
            match event {
                WKey(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);
                }
                WindowEvent::Size(width, height) => unsafe {
                    gl::Viewport(0, 0, width, height);
                    game_context.window_size =
                        UVec2::new(width.cast_unsigned(), height.cast_unsigned());
                },
                key => {
                    game_context.window_events.push(key);
                }
            }
        }

        player.update(&game_context);
        game_context.window_events.clear();
    }
}
