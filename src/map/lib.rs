use std::{collections::HashMap, ptr, sync::Arc};

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2};

use crate::{
    controller::ControllerID,
    graphics::{Drawable, Shader},
    light::Light,
    sprite::Sprite,
    tile::{
        atlas::{Atlas, TILEMESH_AREA},
        def::METAL_FLOOR,
        manager::TileManager,
        util::TileError,
    },
};

/// Controls where [`crate::controller::Controller`]s spawn at when the game starts.
pub type Spawnpoints = HashMap<ControllerID, Vec2>;

// TODO: implement spawnpoints and props

/// Game map
pub struct Map {
    /// Tile Manager
    pub tile_manager: TileManager,
    /// All of the lights
    pub lights: Vec<Light>,
    /// Controls where [`crate::controller::Controller`]s spawn at when the game starts.
    pub spawnpoints: Spawnpoints,
    /// Miscellaneous images used used to decorate the map.
    pub props: Vec<Sprite>,
}

impl self::Map {
    /// Updates the lighting to the map.
    /// # Parameters
    /// - `force`: force light update for all tiles, no matter if the tile data has updated.
    pub fn update_lighting(&mut self, force: bool) {
        self.tile_manager.update_lighting(&self.lights, force);

        let ptr = borrow_dodge!(ptr::from_mut::<Self>(self));
        for prop in &mut self.props {
            prop.update_brightness(ptr);
        }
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
            spawnpoints: HashMap::default(),
            props: Vec::default(),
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
            props: Vec::default(),
            spawnpoints: HashMap::default(),
        }
    }
}

impl Drawable<&Shader> for self::Map {
    fn draw(&self, shader: &Shader, sprite_shader: &Shader) {
        self.tile_manager.draw(shader, ());
        for prop in &self.props {
            prop.draw(sprite_shader, ());
        }
    }
}
