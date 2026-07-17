#![doc = include_str!("../README.md")]
#![warn(
    clippy::complexity,
    clippy::correctness,
    clippy::suspicious,
    clippy::nursery,
    clippy::pedantic,
    clippy::style,
    missing_docs
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::struct_excessive_bools,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]
extern crate gl;
extern crate glfw;

use std::{
    ffi::{CStr, c_void},
    ptr,
};

use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use ultraviolet::{UVec2, Vec2};

use crate::{
    controller::{Controller, bacteria::create_bacteria, player::create_player},
    graphics::{
        Drawable,
        shader::{compile_sprite_shader, compile_tilemap_shader},
        texture::Texture,
    },
    sprite::Sprite,
    tile::{
        atlas::{TILEMESH_AREA, TILEMESH_LENGTH, TileID},
        def::{FLOOR, WALL, load_atlas},
        mesh::TileMesh,
        util::i_to_xy,
    },
};

/// Defines hitboxes / AABB (axis aligned bounding box) used for collisions.
pub mod hitbox;
/// A sprite used for rendering interactable objects that can move with the use of [`Controller`]s.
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
/// Module relating controlling [`Sprite`]s
pub mod controller {
    pub use lib::*;

    macro_rules! speed_cont_impl {
        ($t:ty) => {
            impl SpeedCont for $t {
                fn accelerate(&mut self, dir: Vec2, f_delta: f32) {
                    self.current_speed = if dir == Vec2::zero() {
                        0f32.max(self.acceleration.mul_add(-f_delta, self.current_speed))
                    } else {
                        self.max_speed
                            .min(self.acceleration.mul_add(f_delta, self.current_speed))
                    }
                }

                fn current_speed(&self) -> f32 {
                    self.current_speed
                }
            }
        };
    }

    /// Controlling the bacteria sprite
    pub mod bacteria;
    mod lib;
    /// Controlling the player sprite
    pub mod player;
}
/// Tile related objects.
pub mod tile {
    /// an tile atlas texture.
    pub mod atlas;
    /// Definitions for an object
    pub mod def;
    /// The tilemesh. Used to render tiles.
    pub mod mesh;
    /// The finding paths in tile meshes.
    pub mod pathfind;
    /// Utility functions.
    pub mod util;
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
        gl::Enable(gl::TEXTURE_2D);
        gl::Enable(gl::DEBUG_OUTPUT);
        gl::Enable(gl::DEBUG_OUTPUT_SYNCHRONOUS);
        gl::DebugMessageCallback(Some(debug_callback), ptr::null_mut());
        gl::Enable(gl::DEPTH_TEST);
    }

    (glfw, window, events)
}

fn gen_tile() -> Vec<TileID> {
    let mut tile_data = Vec::with_capacity(TILEMESH_AREA as usize);

    for i in 0..TILEMESH_AREA {
        let (x, y) = i_to_xy(i as usize, TILEMESH_LENGTH);
        let id = if x == TILEMESH_LENGTH / 2 && (1..9).contains(&y) {
            WALL
        } else {
            FLOOR
        };
        tile_data.push(id);
    }

    tile_data
}

/// The current context of the game.
///
/// Shouldn't be changed by a [`Controller`].
pub struct GameContext<'a> {
    /// The time between frames
    pub delta: f64,
    /// The current events of the frame.
    ///
    /// Including: keyboard inputs
    pub window_events: Vec<WindowEvent>,
    /// The current size of the window
    pub window_size: UVec2,
    /// The current tile mesh.
    pub tilemesh: TileMesh<'a>,
}

impl GameContext<'_> {
    /// Resets the game context for a new frame.
    pub fn reset(&mut self) {
        self.window_events.clear();
    }
}

fn main() {
    let (mut glfw, mut window, events) = init_glfw();

    println!("compiling shaders");
    // Loading textures
    let test_texture = Texture::from_bytes(include_bytes!("resources/test.png"), false)
        .expect("couldn't load texture");

    let atlas_texture =
        Texture::from_bytes(include_bytes!("resources/ship_atlas.png"), true).unwrap();
    let atlas = load_atlas(&atlas_texture);

    // Sprite
    println!("\n sprite shader:");
    let sprite_shader = compile_sprite_shader();

    // Tilemap
    println!("\n tilemap shader:");
    let tilemap_shader = compile_tilemap_shader();

    let tilemesh = TileMesh::new(&atlas, gen_tile()).expect("couldn't generate tilemesh");

    // Loading Sprites
    let mut player = create_player(&test_texture);
    let mut bacteria = create_bacteria(&test_texture);

    let mut test_object = Sprite::new_from_texture(&test_texture);
    test_object.z_index = 1;
    test_object.scale = Vec2::new(0.2, 0.2);

    // Camera
    let mut time = glfw.get_time();
    let mut game_context = GameContext {
        delta: 0.0,
        window_events: Vec::<WindowEvent>::new(),
        window_size: WINDOW_SIZE,
        tilemesh,
    };
    bacteria.pathfind(Vec2::new(0.7, 0.5), &game_context);

    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    while !window.should_close() {
        let current_time = glfw.get_time();
        let delta = current_time - time;
        time = current_time;

        game_context.delta = delta;

        window.swap_buffers();

        unsafe {
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }

        sprite_shader.use_prog();
        sprite_shader.set_uniform(c"view", player.camera.view);

        test_object.draw(&sprite_shader);
        player.draw(&sprite_shader);
        bacteria.draw(&sprite_shader);

        tilemap_shader.use_prog();
        tilemap_shader.set_uniform(c"view", player.camera.view);
        game_context.tilemesh.draw(&tilemap_shader);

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
        bacteria.update(&game_context);
        game_context.reset();
    }
}
