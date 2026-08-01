use crate::{light::Light, tile::manager::TileManager};

/// Game map
pub struct Map<'a> {
    /// Tile Manager
    pub tile_manager: TileManager<'a>,
    /// All of the lights
    pub lights: Vec<Light>,
}

impl self::Map<'_> {
    /// Updates the lighting to the map.
    pub fn update_lighting(&mut self, force: bool) {
        self.tile_manager.update_lighting(&self.lights, force);
    }
}
