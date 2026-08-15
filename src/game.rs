//! [`GameContext`] and [`GameState`] holds the current state of the game.
//! # Game Context
//! Is immutable and it's changes are non-reflective, such as: frame rate and window size.
//! # Game State
//! The mutable state of the game such as: [`Controller`]s and playing audio.
use std::{
    collections::{HashMap, hash_map},
    io::{Write, stdout},
    sync::Arc,
};

use glfw::WindowEvent;
use kira::{
    AudioManager, AudioManagerSettings,
    sound::static_sound::{StaticSoundData, StaticSoundHandle},
};
use ultraviolet::{Mat4, UVec2, Vec2, Vec4};

use crate::{
    Args,
    controller::{Controller, ControllerID, player::Camera},
    graphics::{
        Shader, Texture,
        shader::{
            compile_sprite_shader, compile_text_shader, compile_tilemap_shader, compile_ui_shader,
        },
        text::{FontMap, TextHandler},
    },
    map,
    ui::{
        UIType,
        gui::{GUI, UIHandle},
    },
};

/// The current mode the game is in this includes:
/// - `Main`: the standard gameplay,
/// - `Editor`: the map editor
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum GameMode {
    /// Standard Gameplay
    #[default]
    Main,
    /// Map Editor
    Editor,
}

impl GameMode {
    /// Gets the mode based on the programs arguements
    /// # Parameters
    /// - `args`: the incoming arguements
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn mode_from_args(args: &Args) -> Self {
        if args.editor {
            Self::Editor
        } else {
            Self::Main
        }
    }

    /// Is tile lighting turned off in this gamemode by default.
    /// # Parameters
    /// `false` if tile lighting is enabled
    #[must_use]
    pub const fn fullbright(self) -> bool {
        match self {
            Self::Main => false,
            Self::Editor => true,
        }
    }
}

/// The current context of the game. Shouldn't be changed by a [`Controller`].
#[derive(Debug, Default)]
pub struct GameContext {
    /// The mouse position in screen space.
    pub mouse_pos: Vec2,
    /// The current time since the window has been opened.
    pub current_time: f64,
    /// The time between frames
    pub delta: f64,
    /// The current events of the frame.
    ///
    /// Including: keyboard inputs
    pub window_events: Vec<WindowEvent>,
    /// The current size of the window
    pub window_size: UVec2,
    /// All the texture created when the game opens
    pub textures: HashMap<&'static str, Arc<Texture>>,
    /// All the audio that can be played.
    pub sound_data: HashMap<&'static str, StaticSoundData>,
    /// Font Map
    pub font_map: Arc<FontMap>,
}

impl GameContext {
    /// The time of the last frame.
    #[must_use]
    pub fn last_frame(&self) -> f64 {
        self.current_time - self.delta
    }

    /// The mouse position normalised to the bottom left corner of the screen.
    #[must_use]
    pub fn mouse_pos_normalised(&self) -> Vec2 {
        self.mouse_pos / Vec2::from(self.window_size)
    }

    /// The mouse position normalised centered at the center of the screen.
    #[must_use]
    pub fn mouse_dir(&self) -> Vec2 {
        let mut dir = (self.mouse_pos_normalised() - Vec2::one() * 0.5) * 2.0;
        dir.x = -dir.x;
        dir
    }

    /// Projects the mouse position to the camera's projection matrix.
    /// # Note
    /// This doesn't translate to world space (instead it's view space).
    /// # Returns
    /// The mouse position in view space
    #[must_use]
    pub fn mouse_pos_to_screen(&self, mat: Mat4) -> Vec2 {
        let norm = self.mouse_dir();

        let v4 = Vec4::new(norm.x, norm.y, 0.0, 1.0);
        let dir = mat * v4;
        dir.xy()
    }

    /// Projects the mouse position to the camera's projection matrix and view.
    /// # Note
    /// This doesn't translate to world space (instead it's view space).
    /// # Returns
    /// The mouse position in world space.
    #[must_use]
    pub fn mouse_pos_to_world(&self, projection: Mat4, view: Mat4) -> Vec2 {
        let dir = self.mouse_dir();
        let v4 = Vec4::new(dir.x, dir.y, 0.0, 1.0);

        (view * projection.inversed() * v4).xy()
    }

    /// Resets the game context for a new frame.
    pub fn reset(&mut self) {
        self.window_events.clear();
    }
}

/// A [`Controller`] in a `dyn Box`.
pub type ControllerBox = Box<dyn Controller + 'static>;

/// The current state of the game.
///
/// Can be changed by a [`Controller`].
pub struct GameState {
    /// Game map
    pub map: map::Map,
    /// The main game camera.
    pub camera: Camera,
    /// The audio manager
    pub audio_manager: AudioManager,
    /// Handles text
    pub text_handler: TextHandler,
    /// Has all UIs drawn
    pub gui: GUI,
    /// A hash map to [`Sprite`]s.
    /// # Examples
    /// To get a reference or mutable reference, use the following:
    /// ## Reference
    /// To get a reference for example ([`PLAYER_ID`]):
    /// ```ignore
    /// let state: GameState = todo!() /* access from Controller::update */;
    /// if let Some(cont) = state.controllers.get(&PLAYER_ID) {
    ///     let player: &PlayerController = cont.as_any().downcast_ref().unwrap();
    ///     println!("{}", player.max_speed);
    /// }
    /// ```
    /// ## Mutable Reference
    /// ```ignore
    /// let mut state: GameState = todo!() /* access from Controller::update */;
    /// if let Some(cont) = state.controllers.get_mut(&PLAYER_ID) {
    ///     let player: &mut PlayerController = cont.as_mut_any().downcast_mut().unwrap();
    ///     player.max_speed = -1.0;
    /// }
    /// ```
    controllers: HashMap<ControllerID, ControllerBox>,
    for_deletion: Vec<ControllerID>,
}

impl GameState {
    /// Returns the builder for [`GameState`].
    #[must_use]
    pub fn build() -> GameStateBuilder {
        GameStateBuilder::new()
    }

    /// Gets every controller as a mutable reference.
    pub fn get_controllers_mut(&mut self) -> hash_map::ValuesMut<'_, ControllerID, ControllerBox> {
        self.controllers.values_mut()
    }

    /// Gets every controller as a reference.
    #[must_use]
    pub fn get_controllers(&self) -> hash_map::Values<'_, ControllerID, ControllerBox> {
        self.controllers.values()
    }

    /// Deletes the controller with the id.
    /// # Parameters
    /// - `id`: id of the controller to be deleted
    /// # Note
    /// This doesn't delete the controller immeditately, only before the next frame.
    /// # Returns
    /// If there is a controller with the id to be deleted.
    pub fn delete_controller(&mut self, id: ControllerID) -> bool {
        if self.controllers.contains_key(&id) {
            self.for_deletion.push(id);
            true
        } else {
            false
        }
    }

    /// Deletes a controller by force.
    /// # Parameters
    /// - `id`: id of the controller to be deleted.
    /// # Safety
    /// As opposed to [`GameState::delete_controller`], this deletes the controller immeditately;
    /// without the need of [`GameState::clear_deletions`].
    pub unsafe fn delete_controller_force(&mut self, id: &ControllerID) {
        self.controllers.remove(id);
    }

    /// Gets the controller with `id`.
    /// # Parameters
    /// - `id`: id of the controller
    /// # Returns
    /// A reference to a controller; can be [`None`].
    #[must_use]
    pub fn get_controller(&self, id: &ControllerID) -> Option<&(dyn Controller + 'static)> {
        self.controllers.get(id).map(std::convert::AsRef::as_ref)
    }

    /// Gets the controller with `id`.
    /// # Parameters
    /// - `id`: id of the controller
    /// # Returns
    /// A mutable reference to a controller; can be [`None`].
    pub fn get_controller_mut(
        &mut self,
        id: &ControllerID,
    ) -> Option<&mut (dyn Controller + 'static)> {
        self.controllers
            .get_mut(id)
            .map(std::convert::AsMut::as_mut)
    }

    /// Clears every controller from [`GameState::for_deletion`].
    /// # Note
    /// This shouldn't be called for a [`Controller`].
    pub fn clear_deletions(&mut self) {
        let mut lock = stdout().lock();
        for id in self.for_deletion.drain(..) {
            writeln!(lock, "deleted controller: {id}").unwrap();
            self.controllers.remove(&id);
        }
    }
}

impl GameState {
    /// Plays audio `name`.
    /// # Parameters
    /// - `context`: game context,
    /// - `name`: the audio name
    /// # Returns
    /// A [`StaticSoundHandle`], can be [`None`].
    pub fn play_audio(&mut self, context: &GameContext, name: &str) -> Option<StaticSoundHandle> {
        let sound = context.sound_data.get(name);

        let Some(sound_inner) = sound else {
            eprintln!("sound '{name}' couldn't found");
            return None;
        };

        self.audio_manager
            .play(sound_inner.clone())
            .inspect_err(|e| eprintln!("sound play error {e}"))
            .ok()
    }
}

/// Builder for [`GameState`].
#[derive(Default)]
pub struct GameStateBuilder {
    map: Option<map::Map>,
    gui: GUI,
    controllers: HashMap<ControllerID, ControllerBox>,
    gamemode: GameMode,
}

impl GameStateBuilder {
    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn map(mut self, map: map::Map) -> Self {
        self.map = Some(map);
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn add_ui(mut self, id: UIHandle, ui: UIType) -> Self {
        self.gui.interfaces.insert(id, ui);
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn gamemode(mut self, mode: GameMode) -> Self {
        self.gamemode = mode;
        self
    }

    /// Adds a controller conditionally based on `cond`.
    /// # Parameters
    /// - `cond`: if `true` then calls `controller`,
    /// - `id`: the UI identifier,
    /// - `controller`: a closure returns a boxed controller
    #[must_use]
    #[inline]
    pub fn add_controller_mode<C>(
        mut self,
        target: GameMode,
        id: ControllerID,
        controller: C,
    ) -> Self
    where
        C: FnOnce() -> ControllerBox,
    {
        if target == self.gamemode {
            self.controllers.insert(id, controller());
        }
        self
    }

    /// Builds `self`.
    /// # Parameters
    /// - `font_map`,
    /// - `window_size`
    /// # Panics
    /// When `map` isn't set.
    /// # Returns
    /// [`GameState`]
    #[must_use]
    #[inline]
    pub fn build(self, font_map: Arc<FontMap>, window_size: Vec2) -> GameState {
        let map = self.map.unwrap();
        let mut camera = Camera::default();
        camera.update_projection(window_size);

        GameState {
            map,
            gui: self.gui,
            controllers: self.controllers,
            camera,
            audio_manager: AudioManager::new(AudioManagerSettings::default()).unwrap(),
            text_handler: TextHandler::new(font_map),
            for_deletion: Vec::default(),
        }
    }
}

/// Shader programs used for the game.
pub struct GameShader {
    /// Shader used to draw sprites.
    pub sprite: Shader,
    /// Shader used to draw tilemaps.
    pub tilemap: Shader,
    /// Shader used to draw text.
    pub text: Shader,
    /// Shader used to draw user interfaces.
    pub ui: Shader,
}

impl GameShader {
    /// Creates a new shader.
    /// # Errors
    /// GLSL compile error
    /// # Returns
    /// `self`
    pub fn new() -> Result<Self, String> {
        println!("compiling shaders");
        println!("\n sprite shader:");
        let sprite = compile_sprite_shader()?;

        // Tilemap
        println!("\n tilemap shader:");
        let tilemap = compile_tilemap_shader()?;

        println!("\n text shader:");
        let text = compile_text_shader()?;

        println!("\n ui shader:");
        let ui = compile_ui_shader()?;

        Ok(Self {
            sprite,
            tilemap,
            text,
            ui,
        })
    }
}
