//! Handles the definitions of tiles ([`TileDef`]).
use std::collections::HashMap;
use std::sync::Arc;

use crate::{
    Texture,
    tile::{
        atlas::{Atlas, TileID},
        manager::Connective,
    },
};

/// A hashmap defining all [`TileDef`].
pub type DefMap = HashMap<TileID, TileDef>;

/// The type of sound made when stepping over the tile
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum StepSound {
    /// Tile makes no sound
    #[default]
    Silent,
    /// A soft sound on carpet
    Carpet,
    /// Metal floor
    Metal,
    /// A metal floor with nothing under it
    MetalHollow,
}

/// The definition for the tile.
#[derive(Debug)]
pub struct TileDef {
    /// The texture index of the [`Atlas`].
    pub atlas_index: i32,
    /// Is the tile collidable
    pub is_collidable: bool,
    /// Can light go through the tile
    pub is_transparent: bool,
    /// The name of the tile.
    pub name: &'static str,
    /// The pathfinding cost, the greater the value the least likely to pathfind of.
    pub cost: i32,
    /// The sound made when stepping over the tile
    pub tile_sound: StepSound,
    /// Can the tile dynamically change atlas index based on surrounding tiles.
    /// Requires a spacing of 16 tiles for future tiles.
    pub connective: Option<u32>,
}

impl TileDef {
    /// Can `self` connect with `other`, according to the [`TileDef::connective`] property.
    /// # Parameters
    /// - `other`: the other tile definition
    #[must_use]
    pub fn can_connect(&self, other: &Self) -> bool {
        self.connective.is_some() && self.connective == other.connective
    }

    /// Gets the atlas index of `self` based on the connective.
    /// # Note
    /// This function doesn't check if `self` is a connective tile.
    #[must_use]
    pub const fn get_index_from_collective(&self, connective: Connective) -> u16 {
        self.atlas_index as u16 + connective.as_u16()
    }
}

impl Default for TileDef {
    fn default() -> Self {
        Self {
            atlas_index: 0,
            is_collidable: false,
            is_transparent: true,
            name: "unnamed",
            cost: 1,
            tile_sound: StepSound::default(),
            connective: None,
        }
    }
}

/// A macro defining all tiles.
/// # Example
/// ```norun
/// add_defs!(
/// // ..
/// // Name, unique ID, description, parameters;
/// NEW_TILE, 10, "this is a new tile", /* for parameters, look at `TileDef` */;
/// )
/// ```
macro_rules! add_defs {
    ($($name:ident, $key: literal, $id:literal, $doc:literal, $($prop:ident: $value:expr),*);*;) => {
        /// Creates a atlas from the parameter `atlas_texture`.
        /// # Parameters
        /// - `atlas_texture`: the atlas texture
        /// # Returns
        /// The atlas texture
        #[must_use]
        pub fn load_atlas(atlas_texture: Arc<Texture>, transparency: Arc<Texture>) -> Atlas {
            let defs = HashMap::from([
                $(($key, TileDef { atlas_index: $id, name: stringify!($name), $($prop: $value,)* ..Default::default() }),)*
            ]);

            Atlas::new(atlas_texture, transparency, defs)
        }

        /// Has every type of tile.
        pub mod types {
        $(
            #[doc = $doc]
            pub const $name: super::TileID = $key;
        )*
        }
    };
}

add_defs!(
    NONE, 0, 0, "nothing", is_collidable: false;
    METAL_WALL, 1, 1, "a metal wall", is_collidable: true, is_transparent: false, connective: Some(0);
    METAL_FLOOR, 2, 17, "a metal floor", is_collidable: false, tile_sound: StepSound::Metal;
    GLASS, 3, 18, "a glass wall", is_collidable: true, is_transparent: true;
    CARPET, 4, 19, "white carpet", is_collidable: false, tile_sound: StepSound::Carpet;
    DIAMOND_PLATE, 5, 20, "diamond plate", is_collidable: false, tile_sound: StepSound::Metal;
    FLOOR_VENT, 6, 21, "vent on the floor", is_collidable: false, tile_sound: StepSound::MetalHollow;
);
