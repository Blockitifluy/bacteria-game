//! The tilemesh. Used to render tiles.
use std::sync::Arc;

use prisma::{Rgb, Rgba};
use ultraviolet::{IVec2, Vec2};

use crate::{
    hitbox::Hitbox,
    tile::{
        atlas::{Atlas, TILEMESH_AREA, TILEMESH_LENGTH, TILEMESH_LENGTH_F, TileID},
        def::TileDef,
        manager::TileManager,
        util::{TileCoordinate, TileError, vec_to_i, xy_to_i},
    },
};

/// The transform scale of the tile mesh.
pub const TILEMESH_SCALE: f32 = 2.0;

/// A tile inside of a [`TileMesh`].
pub struct Tile<'a> {
    /// The definition of `self`.
    pub def: &'a TileDef,
    /// The index of `self`.
    pub index: usize,
    /// The tile coordinates in of `self`.
    pub coord: IVec2,
}

/// A mesh rendering tiles from an [`TileMesh::atlas`] texture.
pub struct TileMesh {
    /// The atlas for the tiles
    pub atlas: Arc<Atlas>,
    /// The grid position of the [`TileMesh`].
    pub position: IVec2,
    pub(super) tile_texture: u32,

    tile_buffer: u32,
    tile_data: Vec<TileID>,

    pub(super) light_texture: u32,

    pub(super) updated_since_light: bool,
    collision_map: Vec<bool>,
}

impl TileMesh {
    /// Creates a new [`TileMesh`] from an atlas and `tile_data`.
    /// # Parameters
    /// - `atlas`: a texture containing tile textures,
    /// - `tile_data`: The tile data for the Mesh. The length has to be equal to [`TILEMESH_AREA`].
    /// # Returns
    /// `Self`
    /// # Errors
    /// - [`TileMeshError::InvalidSize`]: when `tile_data`'s length is not equal to
    ///   [`TILEMESH_AREA`].
    pub fn new(
        atlas: Arc<Atlas>,
        position: IVec2,
        tile_data: Vec<TileID>,
    ) -> Result<Self, TileError> {
        if tile_data.len() != TILEMESH_AREA as usize {
            return Err(TileError::InvalidSize);
        }

        let mut mesh = Self {
            atlas,
            position,
            tile_texture: 0,
            tile_buffer: 0,
            light_texture: 0,
            updated_since_light: true,
            tile_data,
            collision_map: Vec::new(),
        };
        mesh.gen_collisions();
        mesh.create_tilemap_texture();

        Ok(mesh)
    }

    /// Replace the tile at `at` with `id`.
    /// # Parameters
    /// - `at`: the location of the tile,
    /// - `id`: the tile id being set,
    /// - `regen`: regenerate hitboxes
    /// # Returns
    /// `()`
    /// # Errors
    /// - [`TileMeshError::ModifyOutOfRange`]: returned when start + `tile_data` are is
    ///   greater than [`TILEMESH_AREA`].
    pub fn modify_tile(
        &mut self,
        at: impl TileCoordinate,
        id: TileID,
        regen: bool,
    ) -> Result<(), TileError> {
        self.modify_tiles(at, &[id], regen)
    }

    /// Overwrites tiles starting from `start` with `tile_data`.
    /// # Parameters
    /// - `start`: the start of overwritting,
    /// - `tile_data`: the tile data,
    /// - `regen`: regenerate hitboxes
    /// # Returns
    /// `()`
    /// # Errors
    /// - [`TileMeshError::ModifyOutOfRange`]: returned when start + `tile_data` are is
    ///   greater than [`TILEMESH_AREA`].
    /// # Note
    /// This doesn't set with a row basis. Use [`modify_tiles_rect`] instead.
    pub fn modify_tiles(
        &mut self,
        start: impl TileCoordinate,
        tile_data: &[TileID],
        regen: bool,
    ) -> Result<(), TileError> {
        let Some(start) = start.to_index(self) else {
            return Err(TileError::CoordOutOfRange);
        };

        let end = start + tile_data.len();

        if !(0..=TILEMESH_AREA as usize).contains(&end) {
            return Err(TileError::ModifyOutOfRange {
                start,
                len: tile_data.len(),
            });
        }

        // Updating struct data
        self.tile_data.splice(start..end, tile_data.iter().copied());

        // Updating GPU data
        unsafe {
            gl::BindBuffer(gl::TEXTURE_BUFFER, self.tile_buffer);
            gl::BufferSubData(
                gl::TEXTURE_BUFFER,
                (start * size_of::<TileID>()).cast_signed(),
                std::mem::size_of_val(tile_data).cast_signed(),
                tile_data.as_ptr().cast(),
            );
            gl::BindBuffer(gl::TEXTURE_BUFFER, 0);
        }

        // Regenerating hitboxes
        if regen {
            self.gen_collisions();
            self.updated_since_light = true;
        }

        Ok(())
    }

    /// Overwrites all tiles with `tile_data`.
    /// # Parameters
    /// - `tile_data`: the tile data,
    /// - `regen`: regenerate hitboxes
    /// # Panics
    /// If this panics there is a major error inside the function.
    pub fn modify_all_tiles(&mut self, tile_data: &[TileID], regen: bool) {
        self.modify_tiles(0, tile_data, regen)
            .expect("modify out of range for modify_all_tiles");
        if regen {
            self.updated_since_light = true;
        }
    }

    /// Overwrites tiles on a row by row basis with `tile_data` starting at `top_left`.
    /// # Parameters
    /// - `tile_data`: the tile data,
    /// - `top_left`: the top left of the rect,
    /// - `row_size`: the size of the row,
    /// - `regen`: regenerate hitboxes
    /// # Returns
    /// `()`
    /// # Errors
    /// - [`TileMeshError::InvalidRect`]: `tile_data` is less than the area of the rectangle,
    /// - [`TileMeshError::ModifyOutOfRange`]: returned when start + `tile_data` are is
    ///   greater than [`TILEMESH_AREA`].
    /// # Panics
    /// If this panics there is a major error inside the function.
    /// # Note
    /// This doesn't set with a row basis. Use [`modify_tiles_rect`] instead.
    pub fn modify_tiles_rect(
        &mut self,
        tile_data: &[TileID],
        top_left: impl TileCoordinate,
        row_size: i32,
        regen: bool,
    ) -> Result<(), TileError> {
        let Some(top_left) = top_left.to_coord(self) else {
            return Err(TileError::CoordOutOfRange);
        };
        let (width, height) = (row_size, tile_data.len() as i32 / row_size);

        // Invalid rect check
        if (width * height) as usize > tile_data.len() {
            return Err(TileError::InvalidRect);
        }

        let real_start = vec_to_i(top_left, row_size);

        // Out of range check
        let bottom_left_index = xy_to_i(top_left.x + width, top_left.y + height, row_size);
        if bottom_left_index < TILEMESH_AREA as usize {
            return Err(TileError::ModifyOutOfRange {
                start: real_start,
                len: tile_data.len(),
            });
        }

        for r in 0..height {
            let real_row = r + top_left.y;
            let start = xy_to_i(top_left.x, real_row, TILEMESH_LENGTH);
            self.modify_tiles(start, &tile_data[start..start + row_size as usize], false)
                .expect("errors return when prechecks happen");
        }

        if regen {
            self.gen_collisions();
            self.updated_since_light = true;
        }

        Ok(())
    }

    fn gen_collisions(&mut self) {
        self.collision_map = self
            .tile_data
            .iter()
            .copied()
            .map(|t| {
                self.atlas
                    .get_def_from_id(t)
                    .is_some_and(|x| x.is_collidable)
            })
            .collect();
    }

    fn create_tilemap_texture(&mut self) {
        unsafe {
            use gl::TEXTURE_2D;

            // tile buffer
            gl::CreateBuffers(1, &raw mut self.tile_buffer);
            assert_ne!(self.tile_buffer, 0);
            gl::BindBuffer(gl::TEXTURE_BUFFER, self.tile_buffer);

            gl::BufferData(
                gl::TEXTURE_BUFFER,
                size_of_val(self.tile_data.as_slice()).cast_signed(),
                self.tile_data.as_ptr().cast(),
                gl::STATIC_DRAW,
            );

            // tile texture
            gl::GenTextures(1, &raw mut self.tile_texture);
            assert_ne!(self.tile_texture, 0);
            gl::BindTexture(gl::TEXTURE_BUFFER, self.tile_texture);
            gl::TexBuffer(gl::TEXTURE_BUFFER, gl::R16I, self.tile_buffer);

            gl::BindBuffer(gl::TEXTURE_BUFFER, 0);
            gl::BindTexture(gl::TEXTURE_BUFFER, 0);

            // light texture
            gl::GenTextures(1, &raw mut self.light_texture);
            assert_ne!(self.light_texture, 0);
            gl::BindTexture(TEXTURE_2D, self.light_texture);

            gl::TexParameteri(
                TEXTURE_2D,
                gl::TEXTURE_WRAP_S,
                gl::CLAMP_TO_EDGE.cast_signed(),
            );
            gl::TexParameteri(
                TEXTURE_2D,
                gl::TEXTURE_WRAP_T,
                gl::CLAMP_TO_EDGE.cast_signed(),
            );

            gl::TexParameteri(
                TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::NEAREST.cast_signed(),
            );
            gl::TexParameteri(
                TEXTURE_2D,
                gl::TEXTURE_MAG_FILTER,
                gl::NEAREST.cast_signed(),
            );

            gl::TexImage2D(
                TEXTURE_2D,
                0,
                gl::RGBA.cast_signed(),
                TILEMESH_LENGTH * TileManager::LIGHT_QUALITY,
                TILEMESH_LENGTH * TileManager::LIGHT_QUALITY,
                0,
                gl::RGBA,
                gl::FLOAT,
                Self::black_lighting().as_ptr().cast(),
            );
        }
    }

    /// Checks if a hitbox is colliding with `hitbox`.
    /// # Parameters
    /// - `hitbox`: the hitbox
    /// # Returns
    /// Returns [`Some`], when colliding with a tile and returns the index of the tile;
    /// else returns [`None`], when its not colliding with a tile.
    #[must_use]
    pub fn is_colliding(&self, hitbox: &Hitbox) -> Option<usize> {
        // credits: Jonathan Whiting https://jonathanwhiting.com/tutorial/collision/
        if !self.hitbox().hitbox_intersects(hitbox) {
            return None;
        }

        let tile_size = Self::size_of_tile();

        for i in self
            .get_collisions()
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.then_some(i))
        {
            let Some(tile_pos) = i.to_global(self) else {
                continue;
            };

            let tile_box = Hitbox::from_size(tile_pos, tile_size);

            if tile_box.hitbox_intersects(hitbox) {
                return Some(i);
            }
        }

        None
    }

    /// Gets tiles collisions in `self`.
    /// # Lifetime
    /// This function uses a lifetime slice for optimisation.
    ///
    /// To get a [`vec`] of the return, use `.to_owned()`.
    /// # Returns
    /// A slice of booleans.
    #[must_use]
    pub fn get_collisions(&self) -> &[bool] {
        &self.collision_map
    }

    /// Gets `Self`'s tile data, as a slice.
    /// # Lifetime
    /// For performance, the tile data is returned as a slice.
    ///
    /// To own the tile slice: use `to_owned()`.
    /// # Returns
    /// A slice of [`TileID`].
    #[must_use]
    pub fn get_tile_data(&self) -> &[TileID] {
        &self.tile_data
    }

    /// Gets the tile definition at `coord`.
    /// # Parameters
    /// - `coord`: the coordinate
    /// # Returns
    /// The [`TileDef`] at `coord`, returns [`None`] when the tile or coordinate is invalid.
    pub fn get_def<C: TileCoordinate>(&self, coord: C) -> Option<&TileDef> {
        let id = self.get_tile_data()[coord.to_index(self)?];
        self.atlas.get_def_from_id(id)
    }

    /// Converts a grid space vector to global space.
    /// # Parameters
    /// - `grid`: grid space vector
    /// # Returns
    /// Global space vector
    #[must_use]
    pub fn grid_to_global(grid: IVec2) -> Vec2 {
        Vec2::from(grid) * TILEMESH_SCALE
    }

    /// Converts a global space vector to grid space.
    /// # Parameters
    /// - `global`: global space vector
    /// # Returns
    /// Grid space vector
    #[must_use]
    pub fn global_to_grid(global: Vec2) -> IVec2 {
        let grid_f = global / TILEMESH_SCALE;
        IVec2::new(grid_f.x as i32, grid_f.y as i32)
    }

    /// The size of a single tile in a [`TileMesh`].
    #[must_use]
    pub fn size_of_tile() -> Vec2 {
        Self::size_of_mesh() / TILEMESH_LENGTH_F
    }

    /// The size of a [`TileMesh`]
    #[must_use]
    pub fn size_of_mesh() -> Vec2 {
        Vec2::one() * TILEMESH_SCALE
    }

    /// Gets the hitbox of the tilemesh
    /// # Returns
    /// Hitbox
    #[must_use]
    pub fn hitbox(&self) -> Hitbox {
        let pos = Self::grid_to_global(self.position);
        Hitbox::from_center(pos, Self::size_of_mesh())
    }

    pub(super) fn black_lighting() -> Vec<Rgba<f32>> {
        vec![
            Rgba::new(Rgb::new(0.0, 0.0, 0.0), 1.0f32);
            (TILEMESH_LENGTH * TileManager::LIGHT_QUALITY).pow(2) as usize
        ]
    }

    /// Updates the lighting for the tile.
    /// # Parameters
    /// - `lights`: the lights in the scene,
    /// - `manager`: the tile manager,
    pub fn update_lighting(&mut self, lighting: &[Rgba<f32>]) {
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, self.light_texture);
            gl::TexSubImage2D(
                gl::TEXTURE_2D,
                0,
                0,
                0,
                TILEMESH_LENGTH * TileManager::LIGHT_QUALITY,
                TILEMESH_LENGTH * TileManager::LIGHT_QUALITY,
                gl::RGBA,
                gl::FLOAT,
                lighting.as_ptr().cast(),
            );
            gl::BindTexture(gl::TEXTURE_2D, 0);
        }
    }
}

impl Drop for TileMesh {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteBuffers(1, &raw const self.tile_buffer);
            gl::DeleteTextures(1, &raw const self.tile_texture);
            gl::DeleteTextures(1, &raw const self.light_texture);
        }
    }
}
