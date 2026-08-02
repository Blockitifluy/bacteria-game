#![doc = include_str!("../README.md")]
#![warn(
    clippy::complexity,
    clippy::correctness,
    clippy::suspicious,
    clippy::nursery,
    clippy::pedantic,
    clippy::style,
    clippy::todo,
    missing_docs
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::struct_excessive_bools,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]
extern crate freetype;
extern crate gl;
extern crate glfw;
extern crate prisma;

use std::{collections::HashMap, error::Error, io::Cursor, sync::Arc};

use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use kira::{AudioManager, AudioManagerSettings, sound::static_sound::StaticSoundData};
use prisma::Rgb;
use ultraviolet::{UVec2, Vec2};

use crate::{
    controller::{
        BACTERIA_ID, Controller, PLAYER_ID,
        bacteria::create_bacteria,
        player::{Camera, create_player},
    },
    game::{GameContext, GameState},
    graphics::{
        Drawable,
        shader::{compile_sprite_shader, compile_text_shader, compile_tilemap_shader},
        text::Text,
        texture::Texture,
    },
    init::{init_freetype, init_glfw},
    map::loader::load_map,
    tile::{atlas::Atlas, def::load_atlas},
};
use bacteria_derive::{load_sounds_macro, load_textures_macro};

/// Use when borrow checker is being stupid about mutable borrows
/// # Unsafe
/// EXETREMELY UNSAFE, ONLY USE WHEN POLONIUS WOULD MARK IT CORRECT
#[macro_export]
macro_rules! borrow_dodge {
    ($e:expr) => {{
        let e = $e;
        unsafe { &mut *e }
    }};
}

/// Has the game `context` and `state`s.
pub mod game;
/// Defines hitboxes / AABB (axis aligned bounding box) used for collisions.
pub mod hitbox;
/// Initalising `GLFW`.
mod init;
/// Scene lights
pub mod light;
/// Raycasting
pub mod raycast;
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
    /// Text rendering
    pub mod text;
    /// A 2D texture
    pub mod texture;
}
/// Module relating controlling [`Sprite`]s
pub mod controller {
    pub use lib::*;

    /// Controlling the bacteria sprite
    pub mod bacteria;
    mod lib;
    /// Controlling the player sprite
    pub mod player;
}
/// Map handling
pub mod map {
    pub use lib::*;
    mod lib;
    /// Loads maps
    pub mod loader;
}
/// Tile related objects.
pub mod tile {
    /// An tile atlas texture.
    pub mod atlas;
    /// Definitions for an object
    pub mod def;
    /// Handles tile placement
    pub mod manager;
    /// The tilemesh. Used to render tiles.
    pub mod mesh;
    /// The finding paths in tile meshes.
    pub mod pathfind;
    /// Utility functions for tiles.
    pub mod util;
}

load_textures_macro!("resources/textures");
load_sounds_macro!("resources/sounds");

const WINDOW_SIZE: UVec2 = UVec2::new(900, 900);

fn context_and_state(
    atlas: Arc<Atlas>,
    player_texture: Arc<Texture>,
    bacteria_texture: Arc<Texture>,
) -> Result<(GameContext, GameState), Box<dyn Error>> {
    let sounds = load_sounds();
    let test_sound =
        StaticSoundData::from_cursor(Cursor::new(include_bytes!("resources/sounds/laugh.mp3")))?;
    let game_context = GameContext {
        window_size: WINDOW_SIZE,
        sound_data: sounds,
        ..Default::default()
    };

    let mut camera = Camera::default();
    camera.update_projection(game_context.window_size.into());

    let game_map = load_map(include_str!("resources/map.xml"), atlas)?;

    let player = create_player(player_texture);
    let bacteria = create_bacteria(bacteria_texture);

    let audio_manager = AudioManager::new(AudioManagerSettings::default())?;

    let game_state = GameState::new(
        game_map,
        HashMap::from([
            (PLAYER_ID, Box::new(player) as Box<dyn Controller>),
            (BACTERIA_ID, Box::new(bacteria) as Box<dyn Controller>),
        ]),
        camera,
        audio_manager,
    );

    Ok((game_context, game_state))
}

fn update_events(
    glfw: &mut Glfw,
    window: &mut PWindow,
    events: &GlfwReceiver<(f64, WindowEvent)>,
    context: &mut GameContext,
    state: &mut GameState,
) {
    glfw.poll_events();
    for (_, event) in glfw::flush_messages(events) {
        use WindowEvent::Key as WKey;
        match event {
            WKey(Key::Escape, _, Action::Press, _) => {
                window.set_should_close(true);
            }
            WindowEvent::Size(width, height) => unsafe {
                gl::Viewport(0, 0, width, height);
                context.window_size = UVec2::new(width.cast_unsigned(), height.cast_unsigned());
                state.camera.update_projection(context.window_size.into());
            },
            WindowEvent::CursorPos(x, y) => {
                context.mouse_pos = Vec2::new(x as f32, y as f32);
            }
            key => {
                context.window_events.push(key);
            }
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("glfw init");
    let (mut glfw, mut window, events) = init_glfw(WINDOW_SIZE);

    println!("loading font");
    let font_map = init_freetype()?;

    println!("loading textures");
    let texture_map = load_textures();

    // Loading textures
    let test_texture = texture_map["test"].clone();
    let bacteria_texture = texture_map["bacteria_enemy"].clone();
    let atlas_texture = texture_map["ship_atlas"].clone();
    let atlas = Arc::new(load_atlas(atlas_texture));

    // Sprite
    println!("compiling shaders");
    println!("\n sprite shader:");
    let sprite_shader = compile_sprite_shader()?;

    // Tilemap
    println!("\n tilemap shader:");
    let tilemap_shader = compile_tilemap_shader()?;

    println!("\n text shader:");
    let text_shader = compile_text_shader()?;

    // Loading Sprites
    let mut last_time = glfw.get_time();
    let (mut game_context, mut game_state) =
        context_and_state(atlas, test_texture, bacteria_texture)?;

    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    let mut fps_min = f32::INFINITY;
    let mut fps_min_text = Text::from_text(String::default(), &font_map);
    fps_min_text.pos = Vec2::new(0.0, 50.0);
    fps_min_text.color = Rgb::new(0.0, 0.8, 1.0);
    let mut fps_text = Text::from_text(String::default(), &font_map);
    fps_text.pos = Vec2::new(0.0, 0.0);
    fps_text.color = Rgb::new(0.5, 0.8, 0.2);

    game_state.map.update_lighting(false);

    while !window.should_close() {
        game_context.current_time = glfw.get_time();
        let delta = game_context.current_time - last_time;

        game_context.delta = delta;

        window.swap_buffers();

        unsafe {
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }

        update_events(
            &mut glfw,
            &mut window,
            &events,
            &mut game_context,
            &mut game_state,
        );

        let projection = game_state.camera.projection();

        tilemap_shader.use_prog();
        tilemap_shader.set_uniform(c"view", &game_state.camera.view);
        tilemap_shader.set_uniform(c"proj", &projection);
        game_state.map.tile_manager.draw(&tilemap_shader);

        sprite_shader.use_prog();
        sprite_shader.set_uniform(c"view", &game_state.camera.view);
        sprite_shader.set_uniform(c"proj", &projection);

        let state_ptr = &raw mut game_state;
        for controller in game_state.get_controllers_mut() {
            controller.update(&game_context, borrow_dodge!(state_ptr)); // Don't worry it's safe
            controller.draw(&sprite_shader);
        }

        unsafe {
            gl::Clear(gl::DEPTH_BUFFER_BIT);
        }
        text_shader.use_prog();
        text_shader.set_uniform(c"projection", &game_state.camera.screen_projection());

        fps_min = fps_min.min(1.0 / game_context.delta as f32);
        format!("FPS: {}", (1.0 / game_context.delta).round()).clone_into(&mut fps_text.text);
        format!("MIN FPS: {}", fps_min.round()).clone_into(&mut fps_min_text.text);

        game_state.map.update_lighting(false);
        fps_text.draw(&text_shader);
        fps_min_text.draw(&text_shader);

        last_time = game_context.current_time;
        game_state.clear_deletions();
        game_context.reset();
    }

    Ok(())
}
