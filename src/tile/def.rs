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
    pub const fn get_index_from_connective(&self, connective: Connective) -> u16 {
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

bacteria_derive::add_defs! {
    NONE {
        doc: "nothing",
        is_collidable: false
    },
    METAL_WALL {
        doc: "a metal wall",
        is_collidable: true,
        is_transparent: false,
        connective: Some(0)
    },
    METAL_FLOOR {
        doc: "a metal floor",
        is_collidable: false,
        tile_sound: Silent,
    },
    GLASS {
        doc: "a glass wall",
        is_collidable: true,
        is_transparent: true,
        connective: Some(0)
    },
    CARPET {
        doc: "white carpet",
        is_collidable: false,
        tile_sound: Carpet
    },
    DIAMOND_PLATE {
        doc: "diamond plate",
        is_collidable: false,
        tile_sound: Metal
    },
    FLOOR_VENT {
        doc: "vent on the floor",
        is_collidable: false,
        tile_sound: MetalHollow
    },
    METAL_PATH {
        doc: "connective metal floor",
        is_collidable: false,
        tile_sound: Metal,
        connective: Some(1),
    }
}
