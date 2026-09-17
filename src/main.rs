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
    fmt::Write,
    fs,
    io::{Cursor, Write as IOWrite},
    ptr,
    sync::Arc,
};

use clap::Parser;
use glfw::{Context, Glfw, GlfwReceiver, Key, Window, WindowEvent};
use kira::sound::static_sound::StaticSoundData;
use prisma::Rgb;
use ultraviolet::{IVec2, Vec2};

use crate::{
    controller::{BACTERIA_ID, PLAYER_ID, bacteria::create_bacteria, player::create_player},
    game::{GameContext, GameMode, GameState},
    graphics::{
        Drawable,
        drawable::Mesh,
        gbuffer::GBuffer,
        shader::{Shaders, get_shaders, ui_shader},
        text::TextJustify,
        texture::{Texture, get_texture},
    },
    init::{init_freetype, init_glfw, load_text},
    input::InputManager,
    map::{
        editor::director::{DIRECTOR_ID, create_director},
        loader::{export_map, load_map, load_map_from_file},
    },
    tile::{atlas::Atlas, def::load_atlas},
    ui::{
        UDim2, UIType,
        gui::{GUI, UIHandle},
        label::Label,
    },
};
use bacteria_derive::load_sounds_macro;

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

pub use camera::Camera;
pub use graphics::texture::TextureCollection;

pub mod camera;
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
    pub mod gbuffer;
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
    pub use prop::Prop;

    mod lib;
    /// For editing maps
    pub mod editor {
        pub mod director;
    }
    pub mod loader;
    pub mod prop;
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

load_sounds_macro!("resources/sounds");

const WINDOW_SIZE: IVec2 = IVec2::new(900, 900);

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

    let atlas = Arc::new(load_atlas(
        get_texture("ship_atlas"),
        get_texture("ship_atlas_transparency"),
    ));

    println!("loading font");
    let font_map = Arc::new(init_freetype()?);

    let test_texture = get_texture("test");
    let bacteria_texture = get_texture("bacteria_enemy");

    let sounds = load_sounds();
    let game_context = GameContext {
        sound_data: sounds,
        font_map: font_map.clone(),
        input: InputManager::new(WINDOW_SIZE.into()),
        ..Default::default()
    };

    let fps_label = Label::builder()
        .size(UDim2::from_offset(100.0, 25.0))
        .pos(UDim2::new(1.0, -10.0, 1.0, 0.0))
        .texture(get_texture("transparent"))
        .text("fps")
        .text_scale(0.75)
        .text_color(Rgb::new(0.5, 0.8, 0.2))
        .anchor_point(Vec2::one())
        .text_h_justify(TextJustify::Right)
        .build_u();

    let game_state = GameState::build()
        .map(get_map_from_mode(gamemode, map_path, atlas)?)
        .add_ui(UIHandle::FPS, UIType::Label(Box::new(fps_label)))
        .gamemode(gamemode)
        .add_controller_mode(Main, PLAYER_ID, || create_player(test_texture))
        .add_controller_mode(Main, BACTERIA_ID, || create_bacteria(bacteria_texture))
        .add_controller_mode(Editor, DIRECTOR_ID, || create_director())
        .build(font_map, game_context.input.window_size);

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

    load_text(&mut game_state, gamemode);

    let mut lighting = GBuffer::new(WINDOW_SIZE);

    let shaders = get_shaders();
    let render_quad = Mesh::create_quad(Vec2::one() * 2.0);

    prep_shaders(&game_state, shaders);

    while !window.should_close() {
        game_context.current_time = glfw.get_time();
        game_context.delta = game_context.current_time - last_time;

        // Inputs
        handle_inputs(
            &mut glfw,
            &events,
            &mut window,
            &mut game_state,
            &mut game_context,
            &mut lighting,
        );

        // Lighting & controller updates / draws
        lighting.bind_fbo();
        clear_buffer();

        update_controllers(&game_context, &mut game_state);
        game_state.map.draw(());

        GBuffer::unbind_fbo();

        // Rendering
        lighting.bind_textures();
        shaders.lighting.use_prog();
        shaders
            .lighting
            .set_uniform(c"flatlight", &game_state.flatlight);
        unsafe {
            gl::BindVertexArray(render_quad.vao);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
            gl::BindVertexArray(0);
        }

        // UI draw / updating
        update_fps_counter(game_context.delta as f32, &mut game_state.gui);
        draw_ui(&game_state, &game_context);

        last_time = game_context.current_time;
        game_state.clear_deletions();

        reset_buffers(&mut window);
    }

    game_close(gamemode, &game_state)?;

    Ok(())
}

fn update_fps_counter(delta: f32, gui: &mut GUI) {
    let fps = 1.0 / delta;

    let fps_counter = gui.get_as_mut::<Label>(&UIHandle::FPS).unwrap();
    fps_counter.text.clear();
    let _ = write!(&mut fps_counter.text, "FPS: {}", fps.floor());
}

fn update_controllers(context: &GameContext, state: &mut GameState) {
    let state_ptr = ptr::from_mut(state);
    for controller in state.get_controllers_mut() {
        controller.update(context, borrow_dodge!(state_ptr)); // Don't worry it's safe
        controller.draw(());
    }
}

fn prep_shaders(game_state: &GameState, shaders: &Shaders) {
    game_state.camera.bind_to_shader(&shaders.lighting);
    game_state.camera.bind_to_shader(&shaders.tilemap);
    game_state.camera.bind_to_shader(&shaders.sprite);
    game_state.camera.bind_to_shader(&shaders.text);
    game_state.camera.bind_to_shader(&shaders.ui);

    shaders.lighting.use_prog();
    shaders
        .lighting
        .set_uniform(c"ambient.fog_of_war_color", &Rgb::new(0.02, 0.02, 0.02));
    shaders
        .lighting
        .set_uniform(c"ambient.light", &Rgb::new(0.05, 0.05, 0.05));
    game_state.map.load_lights_to_uniform(&shaders.lighting);
}

// Rendering

fn clear_buffer() {
    unsafe {
        gl::ClearColor(0.0, 0.0, 0.0, 1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
    }
}

fn handle_inputs(
    glfw: &mut Glfw,
    events: &GlfwReceiver<(f64, WindowEvent)>,
    window: &mut Window,
    state: &mut GameState,
    context: &mut GameContext,
    gbuffer: &mut GBuffer,
) {
    context
        .input
        .handle_events(glfw, events, &mut state.camera, gbuffer);
    if context.input.key_held(Key::Escape) {
        window.set_should_close(true);
    }

    state.gui.update(context);
    let textbox_focus = state.gui.focus_textbox.is_some();
    if textbox_focus || state.gui.focus_button.is_some() {
        context.input.ui_subtract(textbox_focus);
    }
}

fn reset_buffers(window: &mut Window) {
    window.swap_buffers();

    unsafe {
        gl::ClearColor(0.0, 0.0, 0.0, 1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
    }
}

fn draw_ui(game_state: &GameState, game_context: &GameContext) {
    // Draw on top
    unsafe {
        gl::Clear(gl::DEPTH_BUFFER_BIT);
    }

    ui_shader().use_prog();
    for ui in game_state.gui.interfaces.values() {
        ui.draw(game_context);
    }

    game_state.text_handler.draw(());
}
