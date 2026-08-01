use crate::{light::Light, tile::manager::TileManager};

/// Game map
pub struct Map {
    /// Tile Manager
    pub tile_manager: TileManager,
    /// All of the lights
    pub lights: Vec<Light>,
}

impl self::Map {
    /// Updates the lighting to the map.
    pub fn update_lighting(&mut self, force: bool) {
        self.tile_manager.update_lighting(&self.lights, force);
    }
}
