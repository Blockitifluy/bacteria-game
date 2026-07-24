use std::collections::HashMap;

use glfw::WindowEvent;
use ultraviolet::UVec2;

use crate::{
    controller::{Controller, ControllerID, player::Camera},
    tile::manager::TileManager,
};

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

impl GameContext {
    /// Resets the game context for a new frame.
    pub fn reset(&mut self) {
        self.window_events.clear();
    }
}

/// The current state of the game.
///
/// Can be changed by a [`Controller`].
pub struct GameState<'a> {
    /// Tile Mesh Manager
    pub tile_manager: TileManager<'a>,
    /// A hash map to [`Sprite`]s.
    pub controllers: HashMap<u32, Box<dyn Controller + 'a>>,
    /// The main game camera
    pub camera: Camera,
}

impl<'a> GameState<'a> {
    /// Gets the [`Controller`] from the [`ControllerID`].
    /// # Parameters
    /// - `id`: the [`ControllerID`]
    /// # Returns
    /// A [`Controller`], returns [`None`] if the `id` isn't valid.
    #[must_use]
    pub fn get_dyn_controller<'b>(&'b self, id: ControllerID) -> Option<&'b (dyn Controller + 'b)> {
        self.controllers.get(&id).map(std::convert::AsRef::as_ref)
    }

    /// Gets the [`Controller`] as a mutable borrow from the [`ControllerID`].
    /// # Parameters
    /// - `id`: the [`ControllerID`]
    /// # Returns
    /// A [`Controller`], returns [`None`] if the `id` isn't valid.
    pub fn get_dyn_controller_mut(
        &'a mut self,
        id: ControllerID,
    ) -> Option<&'a mut (dyn Controller + 'a)> {
        self.controllers.get_mut(&id).map(std::convert::AsMut::as_mut)
    }
}
