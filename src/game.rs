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
    pub fn mouse_pos_to_screen(&self, camera: &Camera) -> Vec2 {
        let norm = self.mouse_dir();

        let dir = camera.projection().inversed() * norm.xyzw();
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
    pub controllers: HashMap<ControllerID, Box<dyn Controller + 'static>>,
    /// The main game camera.
    pub camera: Camera,
}
