use std::collections::HashMap;

use ultraviolet::IVec2;

use crate::{
    graphics::Texture,
    tile::tilemesh::{TILEMESH_AREA, TILEMESH_LENGTH, TileID},
};

/// Creates a atlas from the parameter `atlas_texture`.
/// # Parameters
/// - `atlas_texture`: the atlas texture
/// # Returns
/// The atlas texture
#[must_use]
pub fn load_atlas(atlas_texture: &Texture) -> Atlas<'_> {
    macro_rules! tiledef {
        ($index:literal, $($prop:ident: $val:expr),*) => {
            ($index, TileDef { atlas_index: $index, $($prop: $val,)*})
        };
    }

    let defs = HashMap::from([
        tiledef!(0, is_collidable: false, name: "none"),
        tiledef!(1, is_collidable: true, name: "wall"),
        tiledef!(2, is_collidable: false, name: "metal-floor"),
    ]);

    Atlas::new(atlas_texture, defs)
}

/// A hashmap defining all [`TileDef`].
pub type DefMap = HashMap<TileID, TileDef>;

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
    pub const fn index_to_coord(&self, i: usize) -> Option<IVec2> {
        #[allow(clippy::cast_sign_loss)]
        const USIZE_LENGTH: usize = TILEMESH_LENGTH as usize;

        let row = i % USIZE_LENGTH;
        let column = i / USIZE_LENGTH;

        if column >= USIZE_LENGTH {
            None
        } else {
            Some(IVec2::new(row as i32, column as i32))
        }
    }

    /// Gets the index from the tile coordinate.
    /// # Parameters
    /// - `coord`: the tile's coordinate
    /// # Returns
    /// The index, returns [`None`] if coord in out of range.
    #[must_use]
    pub const fn coord_to_index(&self, coord: IVec2) -> Option<usize> {
        let i = coord.x + coord.y * TILEMESH_LENGTH;

        #[allow(clippy::cast_sign_loss)]
        if i <= TILEMESH_AREA {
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

/// The definition for the tile.
#[derive(Debug)]
pub struct TileDef {
    /// The texture index of the [`Atlas`].
    pub atlas_index: i32,
    /// Is the tile collidable
    pub is_collidable: bool,
    /// The name of the tile, formated in `kebab-case`.
    pub name: &'static str,
}
