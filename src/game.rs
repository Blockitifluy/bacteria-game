//! [`GameContext`] and [`GameState`] holds the current state of the game.
//! # Game Context
//! Is immutable and it's changes are non-reflective, such as: frame rate and window size.
//! # Game State
//! The mutable state of the game such as: [`Controller`]s and playing audio.
use std::{
    collections::{
        HashMap,
        hash_map::{self, Entry},
    },
    io::{Write, stdout},
};

use kira::{
    AudioManager, AudioManagerSettings,
    sound::static_sound::{StaticSoundData, StaticSoundHandle},
};
use ultraviolet::Vec2;

use crate::{
    Args, Camera,
    controller::{Controller, ControllerID},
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
    /// Has all UIs drawn
    pub gui: GUI,
    /// `true` so render lighting
    pub flatlight: bool,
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

    /// Adds a `controller`.
    /// # Parameters
    /// - `controller`: the controller added
    /// # Errors
    /// Returns the controller, if the id is already inserted.
    /// # Returns
    /// `()`
    pub fn add_controller(&mut self, controller: ControllerBox) -> Result<(), ControllerBox> {
        if let Entry::Vacant(ent) = self.controllers.entry(controller.id()) {
            ent.insert(controller);
            Ok(())
        } else {
            Err(controller)
        }
    }

    /// Adds a `controller`.
    /// # Parameters
    /// - `controller`: the controller added
    /// # Errors
    /// Returns the controller, if the id is already inserted.
    /// # Returns
    /// The same controller as the parameter as a mutable reference.
    pub fn add_controller_mut(
        &mut self,
        controller: ControllerBox,
    ) -> Result<&mut (dyn Controller + 'static), ControllerBox> {
        if let Entry::Vacant(ent) = self.controllers.entry(controller.id()) {
            let insert: &mut (dyn Controller + 'static) = ent.insert(controller).as_mut();
            Ok(insert)
        } else {
            Err(controller)
        }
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

    pub fn get_controller_as<T: Controller + 'static>(&self, id: &ControllerID) -> Option<&T> {
        self.get_controller(id)?.as_any().downcast_ref()
    }

    pub fn get_controller_mut_as<T: Controller + 'static>(
        &mut self,
        id: &ControllerID,
    ) -> Option<&mut T> {
        self.get_controller_mut(id)?.as_mut_any().downcast_mut()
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
    /// # Safety
    /// As opposed to [`GameState::delete_controller`], this deletes every controller immeditately.
    pub unsafe fn clear_deletions(&mut self) {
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
    pub fn build(self, window_size: Vec2) -> GameState {
        let map = self.map.unwrap();
        let mut camera = Camera::new();
        camera.update_projection(window_size);

        let flatlight = self.gamemode.flat_bright();

        GameState {
            map,
            gui: self.gui,
            controllers: self.controllers,
            camera,
            flatlight,
            audio_manager: AudioManager::new(AudioManagerSettings::default()).unwrap(),
            for_deletion: Vec::default(),
        }
    }
}
