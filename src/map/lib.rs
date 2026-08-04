use std::sync::Arc;

use crate::{
    light::Light,
    tile::{atlas::Atlas, manager::TileManager},
};

/// Game map
pub struct Map {
    /// Tile Manager
    pub tile_manager: TileManager,
    /// All of the lights
    pub lights: Vec<Light>,
}

impl self::Map {
    /// Updates the lighting to the map.
    /// # Parameters
    /// - `force`: force light update for all tiles, no matter if the tile data has updated.
    pub fn update_lighting(&mut self, force: bool) {
        self.tile_manager.update_lighting(&self.lights, force);
    }

    /// Creates an empty map with no lights or map.
    /// # Parameters
    /// - `atlas`: texture atlas
    /// # Return
    /// `self`
    pub fn new_empty(atlas: Arc<Atlas>) -> Self {
        Self {
            tile_manager: TileManager::new(atlas),
            lights: Vec::new(),
        }
    }
}
