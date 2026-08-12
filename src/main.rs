#![windows_subsystem = "windows"]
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

use std::{
    collections::HashMap,
    error::Error,
    fs,
    io::{Cursor, Write},
    sync::Arc,
};

use clap::Parser;
use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use kira::{AudioManager, AudioManagerSettings, sound::static_sound::StaticSoundData};
use ultraviolet::{UVec2, Vec2};

use crate::{
    controller::{
        BACTERIA_ID, Controller, ControllerID, PLAYER_ID,
        bacteria::create_bacteria,
        player::{Camera, create_player},
    },
    game::{GameContext, GameShader, GameState},
    graphics::{
        Drawable,
        text::{FontMap, TextBuilder, TextHandle, TextHandler},
        texture::Texture,
    },
    init::{init_freetype, init_glfw},
    map::{
        editor::director::{DIRECTOR_ID, create_director},
        loader::{export_map, load_map, load_map_from_file},
    },
    tile::{atlas::Atlas, def::load_atlas},
    ui::{UDim2, image::Image, label::Label},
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

pub mod game;
pub mod hitbox;
mod init;
pub mod light;
pub mod raycast;
pub mod sprite;
/// User interface
pub mod ui {
    pub use lib::*;
    pub use udim::*;

    pub mod image;
    pub mod label;
    mod lib;
    mod udim;
}
/// Module related to rendering graphics.
pub mod graphics {
    pub use drawable::Drawable;
    pub use shader::Shader;
    pub use texture::Texture;

    pub mod drawable;
    pub mod shader;
    pub mod text;
    pub mod texture;
}
/// Module relating controlling [`Sprite`]s
pub mod controller {
    pub use lib::*;

    pub mod bacteria;
    mod lib;
    pub mod player;
}
/// Map handling
pub mod map {
    pub use lib::*;

    mod lib;
    /// For editing maps
    pub mod editor {
        pub mod director;
    }
    pub mod loader;
}
/// Tile mesh related module
pub mod tile {
    pub mod atlas;
    pub mod def;
    pub mod manager;
    pub mod mesh;
    pub mod pathfind;
    pub mod util;
}

load_textures_macro!("resources/textures");
load_sounds_macro!("resources/sounds");

const WINDOW_SIZE: UVec2 = UVec2::new(900, 900);

fn context_and_state<'a>(
    atlas: Arc<Atlas>,
    textures: &HashMap<&str, Arc<Texture>>,
    font_map: &'a FontMap,
    gamemode: GameMode,
    map_path: Option<&str>,
) -> Result<(GameContext, GameState<'a>), Box<dyn Error>> {
    let test_texture = textures["test"].clone();
    let bacteria_texture = textures["bacteria_enemy"].clone();

    let sounds = load_sounds();
    let game_context = GameContext {
        window_size: WINDOW_SIZE,
        sound_data: sounds,
        ..Default::default()
    };

    let mut camera = Camera::default();
    camera.update_projection(game_context.window_size.into());

    let audio_manager = AudioManager::new(AudioManagerSettings::default())?;

    let mut controllers: HashMap<ControllerID, Box<dyn Controller>> = HashMap::new();

    let game_map = if gamemode == GameMode::Main {
        controllers.insert(PLAYER_ID, Box::new(create_player(test_texture)));
        controllers.insert(BACTERIA_ID, Box::new(create_bacteria(bacteria_texture)));

        if let Some(path) = map_path {
            load_map_from_file(path, atlas)?
        } else {
            load_map(include_str!("resources/map.xml"), atlas)?
        }
    } else {
        controllers.insert(DIRECTOR_ID, Box::new(create_director()));

        if let Some(path) = map_path {
            load_map_from_file(path, atlas)?
        } else {
            map::Map::one_tile(atlas)?
        }
    };

    let text_handler = TextHandler::new(font_map);

    let game_state = GameState::new(game_map, controllers, camera, audio_manager, text_handler);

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

/// Bacteria Game
#[derive(Parser, Debug)]
struct Args {
    /// Sets the game mode to editor
    #[arg(long)]
    pub editor: bool,
    /// The map to load, leave empty to load default map
    #[arg(long, short)]
    pub map: Option<String>,
}

#[derive(Debug, Default, PartialEq, Clone, Copy)]
enum GameMode {
    #[default]
    Main,
    Editor,
}

fn load_text(game_state: &mut GameState, gamemode: GameMode) {
    TextBuilder::new().xy(0.0, 50.0).rgb(0.0, 0.8, 1.0).add(
        borrow_dodge!(&raw mut game_state.text_handler),
        TextHandle::FPSMin,
    );

    TextBuilder::new().xy(0.0, 0.0).rgb(0.5, 0.8, 0.2).add(
        borrow_dodge!(&raw mut game_state.text_handler),
        TextHandle::FPS,
    );

    if gamemode != GameMode::Editor {
        return;
    }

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

fn save_map_to_file(map: &map::Map) -> Result<(), Box<dyn Error>> {
    use rfd::FileDialog;

    let file = FileDialog::new()
        .set_file_name("map.xml")
        .add_filter("Map XML", &["xml"])
        .save_file();

    if let Some(f) = file {
        let mut f = fs::File::create(f)?;

        let b = export_map(map)?;

        f.write_all(b.as_bytes())?;
    }

    Ok(())
}

fn game_close(gamemode: GameMode, game_state: &mut GameState) -> Result<(), Box<dyn Error>> {
    if gamemode == GameMode::Editor {
        save_map_to_file(&game_state.map)?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    println!("glfw init");
    let (mut glfw, mut window, events) = init_glfw(WINDOW_SIZE);

    println!("loading font");
    let font_map = init_freetype()?;

    println!("loading textures");
    let texture_map = load_textures();

    let atlas = Arc::new(load_atlas(texture_map["ship_atlas"].clone()));

    let gamemode = if args.editor {
        GameMode::Editor
    } else {
        GameMode::Main
    };

    let mut last_time = glfw.get_time();
    let (mut game_context, mut game_state) = context_and_state(
        atlas,
        &texture_map,
        &font_map,
        gamemode,
        args.map.as_deref(),
    )?;

    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    let mut fps_min = f32::INFINITY;
    load_text(&mut game_state, gamemode);
    game_state.map.update_lighting(false);

    let GameShader {
        tilemap: tilemap_shader,
        sprite: sprite_shader,
        text: text_shader,
        ui: ui_shader,
    } = GameShader::new()?;

    if gamemode == GameMode::Editor {
        tilemap_shader.use_prog();
        tilemap_shader.set_uniform(c"flat_light", &true);
    }

    let frame = Image::builder()
        .size(UDim2::from_offset(100, 100))
        .pos(UDim2::from_offset(200, 200))
        .texture(texture_map["ui_frame"].clone())
        .build_u();

    let label = Label::builder()
        .size(UDim2::from_scale(0.1, 0.1))
        .pos(UDim2::from_scale(0.2, 0.05))
        .texture(texture_map["ui_frame"].clone())
        .text("test")
        .text_scale(1.5)
        .build_u();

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

        game_state.map.tile_manager.draw(&tilemap_shader, ());

        sprite_shader.use_prog();
        sprite_shader.set_uniform(c"view", &game_state.camera.view);
        sprite_shader.set_uniform(c"proj", &projection);

        let state_ptr = &raw mut game_state;
        for controller in game_state.get_controllers_mut() {
            controller.update(&game_context, borrow_dodge!(state_ptr)); // Don't worry it's safe
            controller.draw(&sprite_shader, ());
        }

        unsafe {
            gl::Clear(gl::DEPTH_BUFFER_BIT);
        }

        text_shader.use_prog();
        text_shader.set_uniform(c"projection", &game_state.camera.screen_projection());

        fps_min = fps_min.min(1.0 / game_context.delta as f32);
        game_state.text_handler.set_text(
            &TextHandle::FPS,
            &format!("FPS: {}", (1.0 / game_context.delta).round()),
        );
        game_state.text_handler.set_text(
            &TextHandle::FPSMin,
            &format!("MIN FPS: {}", fps_min.round()),
        );

        ui_shader.use_prog();
        ui_shader.set_uniform(c"projection", &game_state.camera.screen_projection());
        frame.draw(&ui_shader, game_context.window_size);
        label.draw(
            &ui_shader,
            (game_context.window_size, &text_shader, &font_map),
        );

        game_state.map.update_lighting(false);
        game_state.text_handler.draw(&text_shader, ());

        last_time = game_context.current_time;
        game_state.clear_deletions();
        game_context.reset();
    }

    game_close(gamemode, &mut game_state)?;

    Ok(())
}
