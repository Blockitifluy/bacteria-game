//! A special type of texture where every 32 pixels is a unqiue texture for a tile.
//!
//! This improves performance by not loading a texture for every tile, so only one texture is
//! binded to the tile mesh shader.
use std::sync::{Arc, OnceLock};

use ultraviolet::IVec2;

use crate::{
    graphics::{Texture, texture::get_texture},
    tile::def::{DefMap, TileDef, load_atlas},
};

/// The integer type used for storing tile's IDs.
pub type TileID = u16;

/// The dimensions of the [`TileMesh`]. In terms of tiles as measurement.
pub const TILEMESH_LENGTH: i32 = 16;

/// [`TILEMESH_LENGTH`] as a float.
pub const TILEMESH_LENGTH_F: f32 = TILEMESH_LENGTH as f32;
/// The area of the [`TileMesh`]. In terms of tiles as measurement.
///
/// This value should be equal to `TILEMESH_LENGTH * TILEMESH_LENGTH`.
pub const TILEMESH_AREA: i32 = TILEMESH_LENGTH * TILEMESH_LENGTH;

/// A texture representing a tile atlas.
#[derive(Debug)]
pub struct Atlas {
    /// The texture
    pub texture: Arc<Texture>,
    /// The transparency texture
    pub transparency_texture: Arc<Texture>,
    /// The definitions to all tiles.
    pub defs: DefMap,
}

impl Atlas {
    #[must_use]
    fn get_lock() -> &'static OnceLock<Self> {
        static ATLAS: OnceLock<Atlas> = OnceLock::new();

        &ATLAS
    }

    /// Gets the current atlas.
    /// # Panics
    /// Panics when atlas isn't initalizated
    #[must_use]
    pub fn get() -> &'static Self {
        Self::get_none().expect("atlas not initalisated")
    }

    /// Gets the current atlas.
    #[must_use]
    pub fn get_none() -> Option<&'static Self> {
        Self::get_lock().get()
    }

    /// Initalizates the atlas.
    pub fn init() {
        let atlas = load_atlas(
            get_texture("ship_atlas"),
            get_texture("ship_atlas_transparency"),
        );

        let _ = Self::get_lock().set(atlas);
    }
}

impl Atlas {
    /// Creates `Self` from a texture.
    /// # Parameters
    /// - `texture`,
    /// - `width_tiles`: the width in tiles,
    /// - `height_tiles`: the height in tiles
    /// # Returns
    /// `Self`
    #[must_use]
    pub const fn new(
        texture: Arc<Texture>,
        transparency_texture: Arc<Texture>,
        defs: DefMap,
    ) -> Self {
        Self {
            texture,
            transparency_texture,
            defs,
        }
    }

    /// Gets the pixel dimensions of a tile.
    /// # Returns
    /// The width and height
    #[must_use]
    pub fn get_pixel_dim(&self) -> IVec2 {
        let dim = self.texture.get_texture_size();
        dim / TILEMESH_LENGTH
    }

    /// Gets the [`TileDef`] from `id`.
    /// # Parameters
    /// - `id`: the tile's ID
    /// # Returns
    /// [`TileDef`], returning [`None`] means the `id` isn't valid.
    #[must_use]
    pub fn get_def_from_id(&self, id: TileID) -> Option<&TileDef> {
        self.defs.get(&id)
    }
}
