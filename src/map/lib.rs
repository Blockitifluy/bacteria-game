use std::sync::Arc;

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2};

use crate::{
    light::Light,
    tile::{
        atlas::{Atlas, TILEMESH_AREA},
        def::METAL_FLOOR,
        manager::TileManager,
        util::TileError,
    },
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

    /// Creates one floor only tile, an single light.
    ///
    /// Used for editing mode.
    /// # Parameters
    /// - `atlas`: tile atlas
    /// # Errors
    /// - [`TileError`]
    /// # Returns
    /// `self`
    pub fn one_tile(atlas: Arc<Atlas>) -> Result<Self, TileError> {
        let mut tile_manager = TileManager::new(atlas);
        tile_manager.create_mesh(IVec2::zero(), vec![METAL_FLOOR; TILEMESH_AREA as usize])?;

        let lights = vec![Light::new(Vec2::zero(), Rgb::new(1.0, 1.0, 1.0), 2.0, 2.0)];

        Ok(Self {
            tile_manager,
            lights,
        })
    }

    /// Creates an empty map with no lights or map.
    /// # Parameters
    /// - `atlas`: tile atlas
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new_empty(atlas: Arc<Atlas>) -> Self {
        Self {
            tile_manager: TileManager::new(atlas),
            lights: Vec::new(),
        }
    }
}
