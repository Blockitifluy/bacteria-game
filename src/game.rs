use std::collections::HashMap;

use glfw::WindowEvent;
use ultraviolet::{UVec2, Vec2};

use crate::{
    controller::{Controller, ControllerID, player::Camera},
    tile::manager::TileManager,
};

/// The current context of the game.
///
/// Shouldn't be changed by a [`Controller`].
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
}

impl GameContext {
    /// The time of the last frame.
    #[must_use]
    pub fn last_frame(&self) -> f64 {
        self.current_time - self.delta
    }

    /// The mouse position normalised to the bottom left corner of the screen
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
    pub fn mouse_pos_to_screen(&self) -> Vec2 {
        let norm = self.mouse_dir();

        let dir = Camera::projection(self.window_size.into()) * norm.xyzw();
        dir.xy()
    }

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
    pub controllers: HashMap<ControllerID, Box<dyn Controller + 'a>>,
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
    pub fn get_dyn_controller(&'a self, id: ControllerID) -> Option<&'a dyn Controller> {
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
        self.controllers
            .get_mut(&id)
            .map(std::convert::AsMut::as_mut)
    }
}
