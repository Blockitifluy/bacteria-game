//! [`GameContext`] and [`GameState`] holds the current state of the game.
//! # Game Context
//! Is immutable and it's changes are non-reflective, such as: frame rate and window size.
//! # Game State
//! The mutable state of the game such as: [`Controller`]s and playing audio.
use std::collections::HashMap;

use kira::{
    AudioManager, AudioManagerSettings,
    sound::static_sound::{StaticSoundData, StaticSoundHandle},
};
use ultraviolet::Vec2;

use crate::{
    Args,
    graphics::Camera,
    input::InputManager,
    map,
    ui::{
        UIType,
        gui::{GUI, UIHandle},
    },
};

/// The current mode the game is in this includes:
/// - [`Main`]: the standard gameplay,
/// - [`Editor`]: the map editor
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
    pub const fn flat_bright(self) -> bool {
        match self {
            Self::Main => false,
            Self::Editor => true,
        }
    }
}

/// The current context of the game. Shouldn't be changed by a [`Controller`].
#[derive(Debug, Default)]
pub struct GameContext {
    /// The current time since the window has been opened.
    pub current_time: f64,
    /// The time between frames
    pub delta: f64,
    /// Input Manager
    pub input: InputManager,
    /// All the audio that can be played.
    pub sound_data: HashMap<&'static str, StaticSoundData>,
}

impl GameContext {
    /// The time of the last frame.
    #[must_use]
    pub fn last_frame(&self) -> f64 {
        self.current_time - self.delta
    }
}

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
    /// Has all UIs drawn
    pub gui: GUI,
    /// Current gamemode
    pub gamemode: GameMode,
    /// If `true`, lighting is enabled.
    pub flatlight: bool,
}

impl GameState {
    /// Returns the builder for [`GameState`].
    #[must_use]
    pub fn build() -> GameStateBuilder {
        GameStateBuilder::new()
    }
}

impl GameState {
    /// Plays audio `name`.
    /// # Parameters
    /// - `context`: game context,
    /// - `name`: the audio name
    /// # Returns
    /// A [`StaticSoundHandle`], can be [`None`].
    pub fn play_audio<Edit>(
        &mut self,
        context: &GameContext,
        name: &str,
        edit: Edit,
    ) -> Option<StaticSoundHandle>
    where
        Edit: FnOnce(&mut StaticSoundHandle),
    {
        let Some(sound) = context.sound_data.get(name).cloned() else {
            eprintln!("sound '{name}' couldn't found");
            return None;
        };

        let mut audio = self
            .audio_manager
            .play(sound)
            .inspect_err(|e| eprintln!("sound play error {e}"))
            .ok();
        audio.as_mut().map(edit);

        audio
    }
}

/// Builder for [`GameState`].
#[derive(Default)]
pub struct GameStateBuilder {
    map: Option<map::Map>,
    gui: GUI,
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
    pub fn build(self, window_size: Vec2) -> GameState {
        let map = self.map.unwrap();
        let mut camera = Camera::new();
        camera.update_projection(window_size);

        let flatlight = self.gamemode.flat_bright();

        GameState {
            map,
            gui: self.gui,
            camera,
            flatlight,
            gamemode: self.gamemode,
            audio_manager: AudioManager::new(AudioManagerSettings::default()).unwrap(),
        }
    }
}
