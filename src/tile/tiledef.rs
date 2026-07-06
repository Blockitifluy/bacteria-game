use crate::graphics::Texture;

/// A texture representing a tile atlas.
#[derive(Debug)]
pub struct Atlas<'a> {
    /// The texture
    pub texture: &'a Texture,
    /// The width of `Self` in tiles.
    pub width_tiles: i32,
    /// The height of `Self` in tiles.
    pub height_tiles: i32,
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
    pub const fn from_texture(texture: &'a Texture, width_tiles: i32, height_tiles: i32) -> Self {
        Self {
            texture,
            width_tiles,
            height_tiles,
        }
    }

    /// Gets the pixel dimensions of a tile.
    /// # Returns
    /// The width and height
    #[must_use]
    pub fn get_pixel_dim(&self) -> (i32, i32) {
        let (width, height) = self.texture.get_texture_size();
        (width / self.width_tiles, height / self.height_tiles)
    }

    /// Gets the tile coordinate from the index.
    /// # Parameters
    /// - `i`: the index
    /// # Returns
    /// The tile x and y, returns [`None`] if the index is out of range.
    #[must_use]
    pub const fn get_coord_from_index(&self, i: i32) -> Option<(i32, i32)> {
        let row = i % self.width_tiles;
        let column = i / self.width_tiles;

        if column > self.height_tiles {
            None
        } else {
            Some((row, column))
        }
    }
}

/// The definition for the tile.
#[derive(Debug)]
pub struct TileDef {
    /// The texture index of the [`Atlas`].
    pub atlas_index: i32,
    /// Is the tile collidable
    pub is_collidable: bool,
}
