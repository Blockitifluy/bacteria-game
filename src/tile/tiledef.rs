use crate::graphics::Texture;

#[derive(Debug)]
pub struct Atlas<'a> {
    pub texture: &'a Texture,
    pub width_tiles: i32,
    pub height_tiles: i32,
}

impl<'a> Atlas<'a> {
    pub fn from_texture(texture: &'a Texture, width_tiles: i32, height_tiles: i32) -> Self {
        Self {
            texture,
            width_tiles,
            height_tiles,
        }
    }

    pub fn get_num_row_and_column(&self) -> (i32, i32) {
        let (width, height) = self.texture.get_texture_size();
        (width / self.width_tiles, height / self.height_tiles)
    }

    pub fn get_tile_from_index(&self, i: i32) -> Option<(i32, i32)> {
        let (rtile, ctile) = self.get_num_row_and_column();

        let row = i % rtile;
        let column = i / rtile;

        if column > ctile {
            None
        } else {
            Some((row * self.width_tiles, column * self.height_tiles))
        }
    }
}

#[derive(Debug)]
pub struct TileDef {
    pub atlas_index: i32,
}
