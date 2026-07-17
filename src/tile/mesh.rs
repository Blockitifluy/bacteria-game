use std::{error, fmt, ptr};

use ultraviolet::{IVec2, Vec2};

use crate::{
    graphics::{
        Shader,
        drawable::{Drawable, create_quad_vao},
    },
    hitbox::Hitbox,
    tile::{
        atlas::{Atlas, TILEMESH_AREA, TILEMESH_LENGTH, TileID},
        def::TileDef,
        util::{vec_to_i, xy_to_i},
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
pub struct TileMesh<'a> {
    /// The atlas for the tiles
    pub atlas: &'a Atlas<'a>,
    vao: u32,
    vbo: u32,
    ebo: u32,
    tile_texture: u32,
    tile_buffer: u32,
    tile_data: Vec<TileID>,
    collision_map: Vec<bool>,
}

impl<'a> TileMesh<'a> {
    /// Creates a new [`TileMesh`] from an atlas and `tile_data`.
    /// # Parameters
    /// - `atlas`: a texture containing tile textures,
    /// - `tile_data`: The tile data for the Mesh. The length has to be equal to [`TILEMESH_AREA`].
    /// # Returns
    /// `Self`
    /// # Errors
    /// - [`TileMeshError::InvalidSize`]: when `tile_data`'s length is not equal to
    ///   [`TILEMESH_AREA`].
    pub fn new(atlas: &'a Atlas<'a>, tile_data: Vec<TileID>) -> Result<Self, TileMeshError> {
        if tile_data.len() != TILEMESH_AREA as usize {
            return Err(TileMeshError::InvalidSize);
        }

        let mut mesh = Self {
            atlas,
            tile_texture: 0,
            tile_buffer: 0,
            vao: 0,
            vbo: 0,
            ebo: 0,
            tile_data,
            collision_map: Vec::new(),
        };
        mesh.gen_collisions();
        mesh.assign_buffers();

        Ok(mesh)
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
        start: usize,
        tile_data: &[TileID],
        regen: bool,
    ) -> Result<(), TileMeshError> {
        if (0..TILEMESH_AREA as usize).contains(&(start + tile_data.len())) {
            return Err(TileMeshError::ModifyOutOfRange {
                start,
                len: tile_data.len(),
            });
        }

        // Updating struct data
        self.tile_data
            .splice(start..tile_data.len(), tile_data.iter().copied());

        // Updating GPU data
        unsafe {
            gl::BindBuffer(gl::TEXTURE_BUFFER, self.tile_buffer);
            gl::BufferSubData(
                gl::TEXTURE_BUFFER,
                start.cast_signed(),
                std::mem::size_of_val(tile_data).cast_signed(),
                tile_data.as_ptr().cast(),
            );
            gl::BindBuffer(gl::TEXTURE_BUFFER, 0);
        }

        // Regenerating hitboxes
        if regen {
            self.gen_collisions();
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
        top_left: IVec2,
        row_size: i32,
        regen: bool,
    ) -> Result<(), TileMeshError> {
        let (width, height) = (row_size, tile_data.len() as i32 / row_size);

        // Invalid rect check
        if (width * height) as usize > tile_data.len() {
            return Err(TileMeshError::InvalidRect);
        }

        let real_start = vec_to_i(top_left, row_size);

        // Out of range check
        let bottom_left_index = xy_to_i(top_left.x + width, top_left.y + height, row_size);
        if bottom_left_index < TILEMESH_AREA as usize {
            return Err(TileMeshError::ModifyOutOfRange {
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
            // tile buffer
            gl::CreateBuffers(1, &raw mut self.tile_buffer);
            assert_ne!(self.tile_buffer, 0);
            gl::BindBuffer(gl::TEXTURE_BUFFER, self.tile_buffer);

            gl::BufferData(
                gl::TEXTURE_BUFFER,
                (self.tile_data.len() * size_of::<i16>()).cast_signed(),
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
        }
    }

    fn assign_buffers(&mut self) {
        self.create_tilemap_texture();

        // vao, vbo and ebo
        let quad = create_quad_vao(Vec2::one() * TILEMESH_SCALE);
        self.vao = quad.vao;
        self.vbo = quad.vbo;
        self.ebo = quad.ebo;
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
        if !Self::hitbox().hitbox_intersects(hitbox) {
            return None;
        }

        let tile_size = Self::size_of_tile();

        for i in self
            .get_collisions()
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.then_some(i))
        {
            let Some(tile_pos) = self.index_to_pos(i) else {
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
    pub fn get_collisions(&'a self) -> &'a [bool] {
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
    pub fn get_tile_data(&'a self) -> &'a [TileID] {
        &self.tile_data
    }

    /// Gets the tile definition at `coord`.
    /// # Parameters
    /// - `coord`: the tile coordinate
    /// # Returns
    /// The [`TileDef`] at `coord`, returns [`None`] when the tile or coordinate is invalid.
    pub fn get_def_at_coord(&self, coord: IVec2) -> Option<&TileDef> {
        let i = self.atlas.coord_to_index(coord)?;
        self.get_def_at_index(i)
    }

    /// Gets the tile definition at `index`.
    /// # Parameters
    /// - `index`: the tile index
    /// # Returns
    /// The [`TileDef`] at `index`, returns [`None`] when the tile or coordinate is invalid.
    pub fn get_def_at_index(&self, i: usize) -> Option<&TileDef> {
        let id = self.get_tile_data()[i];
        self.atlas.get_def_from_id(id)
    }

    /// Gets the size of a single tile.
    #[must_use]
    pub fn size_of_tile() -> Vec2 {
        Vec2::one() * TILEMESH_SCALE / TILEMESH_LENGTH as f32
    }

    /// Gets the hitbox of the tilemesh
    /// # Returns
    /// Hitbox
    #[must_use]
    pub fn hitbox() -> Hitbox {
        let min = Vec2::one() * -TILEMESH_SCALE / 2.0;
        let max = Vec2::one() * TILEMESH_SCALE / 2.0;
        Hitbox::new(min, max)
    }

    /// Gets the global position from an index.
    /// # Parameters
    /// - `i`: the index of the tile
    /// # Returns
    /// The global position, returning [`None`] when `pos` is not in bounds.
    #[must_use]
    pub fn index_to_pos(&self, i: usize) -> Option<Vec2> {
        let coord = self.atlas.index_to_coord(i)?;
        self.coord_to_pos(coord)
    }

    /// Gets the tile coordinate from a global position.
    /// # Parameters
    /// - `pos`: the global position
    /// # Returns
    /// The tile coord, returning [`None`] when `pos` is not in bounds.
    #[must_use]
    pub fn pos_to_coord(&self, pos: Vec2) -> Option<(IVec2, usize)> {
        let hitbox = Self::hitbox();

        if !hitbox.point_intersects(pos) {
            return None;
        }

        let coord = (pos + hitbox.max) * (TILEMESH_LENGTH as f32 / TILEMESH_SCALE);
        let coord_i = IVec2::new(coord.x as i32, coord.y as i32);

        let index = self.atlas.coord_to_index(coord_i)?;
        Some((coord_i, index))
    }

    /// Gets the global position from the coordinate.
    /// # Parameters
    /// - `coord`: the coordinate
    /// # Note
    /// Gets the bottom-left corner of the tile.
    /// # Returns
    /// The global position, returning [`None`] when `coord` is not in bounds.
    #[must_use]
    pub fn coord_to_pos(&self, coord: IVec2) -> Option<Vec2> {
        let hitbox = Self::hitbox();

        let coord_f = Vec2::new(coord.x as f32, coord.y as f32);
        let pos = ((TILEMESH_SCALE * coord_f) / TILEMESH_LENGTH as f32) - hitbox.max; // coord_f / (TILEMESH_LENGTH as f32 / 2.0) - hitbox.max;

        if hitbox.point_intersects(pos) {
            Some(pos)
        } else {
            None
        }
    }

    /// Gets a tile from a global position.
    /// # Parameters
    /// - `pos`: the global position
    /// # Returns
    /// A tile with:
    /// - [`TileDef`],
    /// - `coord`,
    /// - `index`
    ///
    /// Returns [`None`], `pos` is out of range.
    #[must_use]
    pub fn pos_to_tile(&'a self, pos: Vec2) -> Option<Tile<'a>> {
        let (coord, index) = self.pos_to_coord(pos)?;

        let id = self.get_tile_data()[index];

        let def = self.atlas.get_def_from_id(id)?;

        Some(Tile { def, index, coord })
    }
}

impl Drawable for TileMesh<'_> {
    fn draw(&self, shader: &Shader) {
        shader.use_prog();

        unsafe {
            // Atlas texture
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.atlas.texture.0);

            // Tilemap
            gl::ActiveTexture(gl::TEXTURE1);
            gl::BindTexture(gl::TEXTURE_BUFFER, self.tile_texture);

            gl::BindVertexArray(self.vao);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
            gl::BindVertexArray(0);
        }
    }
}

/// Errors relating to [`TileMesh`].
#[derive(Debug)]
pub enum TileMeshError {
    /// Returns when [`TileMesh::tile_data`]'s length is not equal to [`TILEMESH_AREA`].
    InvalidSize,
    /// Returns when trying to assign tiles out range of the area or is less than 0.
    ModifyOutOfRange {
        /// The start
        start: usize,
        /// The length
        len: usize,
    },
    /// An invalid rectangle that's length is less the area
    InvalidRect,
}

impl fmt::Display for TileMeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use TileMeshError::{InvalidRect, InvalidSize, ModifyOutOfRange};
        match self {
            InvalidSize => write!(f, "invalid size for tiles"),
            ModifyOutOfRange { start, len } => write!(
                f,
                "tried to modify tile data out of range (start: {start}, length: {len})"
            ),
            InvalidRect => writeln!(f, "invalid rectangle"),
        }
    }
}

impl error::Error for TileMeshError {}
