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
use glfw::{Context, Key};
use kira::sound::static_sound::StaticSoundData;
use prisma::Rgb;
use ultraviolet::{UVec2, Vec2};

use crate::{
    controller::{BACTERIA_ID, PLAYER_ID, bacteria::create_bacteria, player::create_player},
    game::{GameContext, GameMode, GameShader, GameState},
    graphics::{
        Drawable, Shader,
        text::{TextBuilder, TextHandle},
        texture::Texture,
    },
    init::{init_freetype, init_glfw},
    input::InputManager,
    map::{
        editor::director::{DIRECTOR_ID, create_director},
        loader::{export_map, load_map, load_map_from_file},
    },
    sprite::Sprite,
    tile::{atlas::Atlas, def::load_atlas},
    ui::{Textbox, UDim2, UIType, Visibility, gui::UIHandle, label::Label},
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
pub mod input;
pub mod light;
pub mod raycast;
pub mod sprite;
/// User interface
pub mod ui {
    pub use lib::*;
    pub use udim::*;

    pub use button::{ImageButton, TextButton};
    pub use image::Image;
    pub use label::Label;
    pub use textbox::Textbox;

    pub mod button;
    pub mod gui;
    pub mod image;
    pub mod label;
    pub mod textbox;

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

fn get_map_from_mode(
    gamemode: GameMode,
    map_path: Option<&str>,
    atlas: Arc<Atlas>,
) -> Result<map::Map, Box<dyn Error>> {
    if let Some(path) = map_path {
        return load_map_from_file(path, atlas);
    }

    if gamemode == GameMode::Main {
        load_map(include_str!("resources/map.xml"), atlas)
    } else {
        Ok(map::Map::one_tile(atlas)?)
    }
}

fn context_and_state(
    gamemode: GameMode,
    map_path: Option<&str>,
) -> Result<(GameContext, GameState), Box<dyn Error>> {
    use GameMode::{Editor, Main};

    println!("loading textures");
    let textures = load_textures();

    let atlas = Arc::new(load_atlas(textures["ship_atlas"].clone()));
    let mut test_prop = Sprite::new_from_texture(textures["filing_cabinet"].clone(), 32);
    test_prop.frame = 2;
    test_prop.scale = Vec2::one() * 0.2;

    println!("loading font");
    let font_map = Arc::new(init_freetype()?);

    let test_texture = textures["test"].clone();
    let bacteria_texture = textures["bacteria_enemy"].clone();

    let sounds = load_sounds();
    let game_context = GameContext {
        sound_data: sounds,
        font_map: font_map.clone(),
        input: InputManager::new(WINDOW_SIZE.into()),
        textures,
        ..Default::default()
    };

    let fps_label = Label::builder()
        .size(UDim2::from_offset(100, 25))
        .pos(UDim2::from_scale(1.0, 1.0))
        .texture(game_context.textures["transparent"].clone())
        .text("fps")
        .text_scale(0.75)
        .text_color(Rgb::new(0.5, 0.8, 0.2))
        .anchor_point(Vec2::one())
        .build_u();

    let mut game_state = GameState::build()
        .map(get_map_from_mode(gamemode, map_path, atlas)?)
        .add_ui(UIHandle::FPS, UIType::Label(Box::new(fps_label)))
        .gamemode(gamemode)
        .add_controller_mode(Main, PLAYER_ID, || create_player(test_texture))
        .add_controller_mode(Main, BACTERIA_ID, || create_bacteria(bacteria_texture))
        .add_controller_mode(Editor, DIRECTOR_ID, || create_director())
        .build(font_map, game_context.input.window_size);

    game_state.map.props.push(test_prop);

    Ok((game_context, game_state))
}

/// Bacteria Game
#[derive(Parser, Debug)]
pub struct Args {
    /// Sets the game mode to editor
    #[arg(long)]
    pub editor: bool,
    /// The map to load, leave empty to load default map
    #[arg(long, short)]
    pub map: Option<String>,
}

fn load_text(game_state: &mut GameState, game_context: &GameContext, gamemode: GameMode) {
    use UIType::Textbox as TBox;

    if gamemode == GameMode::Editor {
        let paint_root = Textbox::builder()
            .size(UDim2::from_offset(100, 30))
            .text_scale(0.75)
            .texture(game_context.textures["transparent"].clone())
            .z_index(0.0);

        let mut paint_red = paint_root
            .clone()
            .text_color(Rgb::new(1.0, 0.0, 0.0))
            .placeholder_text("red")
            .build_u();
        paint_red.set_visibility(false);
        let mut paint_green = paint_root
            .clone()
            .text_color(Rgb::new(0.0, 1.0, 0.0))
            .placeholder_text("green")
            .pos(UDim2::from_offset(0, 40))
            .build_u();
        paint_green.set_visibility(false);
        let mut paint_blue = paint_root
            .clone()
            .text_color(Rgb::new(0.0, 0.0, 1.0))
            .placeholder_text("blue")
            .pos(UDim2::from_offset(0, 80))
            .build_u();
        paint_blue.set_visibility(false);

        let mut light_range = paint_root
            .clone()
            .text_color(Rgb::new(1.0, 1.0, 1.0))
            .placeholder_text("range")
            .pos(UDim2::from_offset(0, 120))
            .build_u();
        light_range.set_visibility(false);
        let mut light_intensity = paint_root
            .text_color(Rgb::new(1.0, 1.0, 1.0))
            .placeholder_text("intensity")
            .pos(UDim2::from_offset(0, 160))
            .build_u();
        light_intensity.set_visibility(false);

        game_state
            .gui
            .interfaces
            .insert(UIHandle::LightRed, TBox(Box::new(paint_red)));
        game_state
            .gui
            .interfaces
            .insert(UIHandle::LightGreen, TBox(Box::new(paint_green)));
        game_state
            .gui
            .interfaces
            .insert(UIHandle::LightBlue, TBox(Box::new(paint_blue)));
        game_state
            .gui
            .interfaces
            .insert(UIHandle::LightRange, TBox(Box::new(light_range)));
        game_state
            .gui
            .interfaces
            .insert(UIHandle::LightIntensity, TBox(Box::new(light_intensity)));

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

fn game_close(gamemode: GameMode, game_state: &GameState) -> Result<(), Box<dyn Error>> {
    if gamemode == GameMode::Editor {
        save_map_to_file(&game_state.map)?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    println!("glfw init");
    let (mut glfw, mut window, events) = init_glfw(WINDOW_SIZE);

    let gamemode = GameMode::mode_from_args(&args);

    let mut last_time = glfw.get_time();
    let (mut game_context, mut game_state) = context_and_state(gamemode, args.map.as_deref())?;

    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    load_text(&mut game_state, &game_context, gamemode);
    game_state.map.update_lighting(false);

    let GameShader {
        tilemap: tilemap_shader,
        sprite: sprite_shader,
        text: text_shader,
        ui: ui_shader,
    } = GameShader::new()?;

    while !window.should_close() {
        game_context.current_time = glfw.get_time();
        let delta = game_context.current_time - last_time;

        game_context.delta = delta;

        window.swap_buffers();

        unsafe {
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }

        game_context
            .input
            .handle_events(&mut glfw, &events, &mut game_state.camera);
        if game_context.input.key_held(Key::Escape) {
            window.set_should_close(true);
        }

        game_state.gui.update(&game_context);
        let textbox_focus = game_state.gui.focus_textbox.is_some();
        if textbox_focus || game_state.gui.focus_button.is_some() {
            game_context.input.ui_subtract(textbox_focus);
        }

        let projection = game_state.camera.projection();

        draw_tiles(&tilemap_shader, &sprite_shader, &mut game_state);

        sprite_shader.use_prog();
        sprite_shader.set_uniform(c"view", &game_state.camera.view);
        sprite_shader.set_uniform(c"proj", &projection);

        let state_ptr = &raw mut game_state;
        for controller in game_state.get_controllers_mut() {
            controller.update(&game_context, borrow_dodge!(state_ptr)); // Don't worry it's safe
            controller.draw(&sprite_shader, ());
        }

        let fps = 1.0 / game_context.delta as f32;
        game_state
            .gui
            .get_as_mut::<Label>(&UIHandle::FPS)
            .unwrap()
            .text = format!("FPS: {}", fps.floor());

        draw_ui(&ui_shader, &text_shader, &game_state, &game_context);

        last_time = game_context.current_time;
        game_state.clear_deletions();
    }

    game_close(gamemode, &game_state)?;

    Ok(())
}

// Rendering

fn draw_tiles(tilemap_shader: &Shader, sprite_shader: &Shader, game_state: &mut GameState) {
    tilemap_shader.use_prog();
    tilemap_shader.set_uniform(c"view", &game_state.camera.view);
    tilemap_shader.set_uniform(c"proj", &game_state.camera.projection());
    tilemap_shader.set_uniform(c"flat_light", &game_state.flatlight);

    game_state.map.update_lighting(false);
    game_state.map.draw(tilemap_shader, sprite_shader);
}

fn draw_ui(
    ui_shader: &Shader,
    text_shader: &Shader,
    game_state: &GameState,
    game_context: &GameContext,
) {
    // Draw on top
    unsafe {
        gl::Clear(gl::DEPTH_BUFFER_BIT);
    }

    text_shader.use_prog();
    text_shader.set_uniform(c"projection", &game_state.camera.screen_projection());

    ui_shader.use_prog();
    ui_shader.set_uniform(c"projection", &game_state.camera.screen_projection());
    for ui in game_state.gui.interfaces.values() {
        ui.draw(ui_shader, (game_context, text_shader));
    }

    game_state.text_handler.draw(text_shader, ());
}
