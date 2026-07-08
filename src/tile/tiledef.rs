use std::collections::HashMap;

use ultraviolet::IVec2;

use crate::{
    graphics::Texture,
    tile::tilemesh::{TILEMESH_LENGTH, TileID},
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
        tiledef!(0, is_collidable: false, name: "none".to_owned()),
        tiledef!(1, is_collidable: true, name: "wall".to_owned()),
        tiledef!(2, is_collidable: false, name: "metal-floor".to_owned()),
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
    pub const fn get_coord_from_index(&self, i: i32) -> Option<IVec2> {
        let row = i % TILEMESH_LENGTH;
        let column = i / TILEMESH_LENGTH;

        if column >= TILEMESH_LENGTH {
            None
        } else {
            Some(IVec2::new(row, column))
        }
    }

    /// Gets the index from the tile coordinate.
    /// # Parameters
    /// - `coord`: the tile's coordinate
    /// # Returns
    /// The index, returns [`None`] if coord in out of range.
    #[must_use]
    pub fn get_index_from_coord(&self, coord: IVec2) -> Option<usize> {
        let i = coord.x + coord.y * TILEMESH_LENGTH;

        let area = (TILEMESH_LENGTH - 1).pow(2);

        if i <= area { Some(i as usize) } else { None }
    }

    /// Gets the [`TileDef`] from `id`.
    /// # Parameters
    /// - `id`: the tile's ID
    /// # Returns
    /// [`TileDef`], returning [`None`] means the `id` isn't valid.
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
    pub name: String,
}
