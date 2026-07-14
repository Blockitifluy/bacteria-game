use ultraviolet::IVec2;

use crate::{
    graphics::Texture,
    tile::{
        def::{DefMap, TileDef},
        util::{i_to_vec, vec_to_i},
    },
};

/// The integer type used for storing tile's IDs.
pub type TileID = i16;

/// The dimensions of the [`TileMesh`]. In terms of tiles as measurement.
pub const TILEMESH_LENGTH: i32 = 10;
/// The area of the [`TileMesh`]. In terms of tiles as measurement.
///
/// This value should be equal to `TILEMESH_LENGTH * TILEMESH_LENGTH`.
pub const TILEMESH_AREA: i32 = TILEMESH_LENGTH * TILEMESH_LENGTH;

/// A texture representing a tile atlas.
#[derive(Debug)]
pub struct Atlas<'a> {
    /// The texture
    pub texture: &'a Texture,
    /// The definitions to all tiles.
    pub defs: DefMap,
}

impl<'a> Atlas<'a> {
    /// Creates `Self` from a texture.
    /// # Parameters
    /// - `texture`,
    /// - `width_tiles`: the width in tiles,
    /// - `height_tiles`: the height in tiles
    /// # Returns
    /// `Self`
    #[must_use]
    pub const fn new(texture: &'a Texture, defs: DefMap) -> Self {
        Self { texture, defs }
    }

    /// Gets the pixel dimensions of a tile.
    /// # Returns
    /// The width and height
    #[must_use]
    pub fn get_pixel_dim(&self) -> IVec2 {
        let (width, height) = self.texture.get_texture_size();
        IVec2::new(width / TILEMESH_LENGTH, height / TILEMESH_LENGTH)
    }

    /// Gets the tile coordinate from the index.
    /// # Parameters
    /// - `i`: the index
    /// # Returns
    /// The tile coordinate, returns [`None`] if the index is out of range.
    #[must_use]
    pub fn index_to_coord(&self, i: usize) -> Option<IVec2> {
        #[allow(clippy::cast_sign_loss)]
        const USIZE_LENGTH: usize = TILEMESH_LENGTH as usize;

        let coord = i_to_vec(i, USIZE_LENGTH as i32);

        if coord.x as usize >= USIZE_LENGTH {
            None
        } else {
            Some(coord)
        }
    }

    /// Gets the index from the tile coordinate.
    /// # Parameters
    /// - `coord`: the tile's coordinate
    /// # Returns
    /// The index, returns [`None`] if coord in out of range.
    #[must_use]
    pub const fn coord_to_index(&self, coord: IVec2) -> Option<usize> {
        let i = vec_to_i(coord, TILEMESH_AREA);

        #[allow(clippy::cast_sign_loss)]
        if i <= TILEMESH_AREA as usize {
            Some(i as usize)
        } else {
            None
        }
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
