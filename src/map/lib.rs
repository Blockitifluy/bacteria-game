use crate::{light::Light, tile::manager::TileManager};

pub struct Map<'a> {
    pub tile_manager: TileManager<'a>,
    pub lights: Vec<Light>,
}

impl self::Map<'_> {
    pub fn update_lighting(&mut self, force: bool) {
        self.tile_manager.update_lighting(&self.lights, force);
    }
}
