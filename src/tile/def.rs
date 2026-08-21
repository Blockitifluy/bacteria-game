//! Handles the definitions of tiles ([`TileDef`]).
use std::collections::HashMap;
use std::sync::Arc;

use crate::{
    Texture,
    tile::atlas::{Atlas, TileID},
};

/// A hashmap defining all [`TileDef`].
pub type DefMap = HashMap<TileID, TileDef>;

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
}

impl Default for TileDef {
    fn default() -> Self {
        Self {
            atlas_index: 0,
            is_collidable: false,
            is_transparent: true,
            name: "unnamed",
            cost: 1,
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
    ($($name:ident, $id:literal, $doc:literal, $($prop:ident: $value:expr),*);*;) => {
        /// Creates a atlas from the parameter `atlas_texture`.
        /// # Parameters
        /// - `atlas_texture`: the atlas texture
        /// # Returns
        /// The atlas texture
        #[must_use]
        pub fn load_atlas(atlas_texture: Arc<Texture>) -> Atlas {
            let defs = HashMap::from([
                $(($id, TileDef { atlas_index: $id, name: stringify!($name), $($prop: $value,)* ..Default::default() }),)*
            ]);

            Atlas::new(atlas_texture, defs)
        }

        $(
            #[doc = $doc]
            pub const $name: TileID = $id;
        )*
    };
}

add_defs!(
    NONE, 0, "nothing", is_collidable: false;
    WALL, 1, "a metal wall", is_collidable: true, is_transparent: false;
    FLOOR, 2, "a metal floor", is_collidable: false;
    GLASS, 3, "a glass wall", is_collidable: true, is_transparent: true;
    CARPET, 4, "white carpet", is_collidable: false;
    DIAMOND_PLATE, 5, "diamond plate", is_collidable: false;
    FLOOR_VENT, 6, "vent on the floor", is_collidable: false;
);
