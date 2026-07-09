use std::{error, fmt, ptr};

use ultraviolet::{IVec2, Vec2};

use crate::{
    graphics::{
        Shader,
        drawable::{Drawable, create_quad_vao},
    },
    hitbox::Hitbox,
    tile::tiledef::{Atlas, TileDef},
};

/// The integer type used for storing tile's IDs.
pub type TileID = i16;

/// The dimensions of the [`TileMesh`]. In terms of tiles as measurement.
pub const TILEMESH_LENGTH: i32 = 10;
/// The area of the [`TileMesh`]. In terms of tiles as measurement.
///
/// This value should be equal to `TILEMESH_LENGTH * TILEMESH_LENGTH`.
pub const TILEMESH_AREA: i32 = TILEMESH_LENGTH * TILEMESH_LENGTH;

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
    tile_hitboxes: Vec<Hitbox>,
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
            tile_hitboxes: Vec::new(),
        };
        mesh.gen_hitboxes(false); // TODO: enable optimisations later
        mesh.assign_buffers();

        Ok(mesh)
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

    fn gen_hitboxes(&mut self, optimise: bool) {
        // PERF: merge hitboxes if next to eachother
        let size = Self::size_of_tile();
        let mut hitboxes = Vec::with_capacity(64);

        for (i, tileid) in self.get_tile_data().iter().enumerate() {
            let Some(tile) = self.atlas.defs.get(tileid) else {
                continue;
            };

            if !tile.is_collidable {
                continue;
            }

            let Some(pos) = self.index_to_pos(i) else {
                continue;
            };

            let hitbox = Hitbox::new(pos, pos + size);
            hitboxes.push(hitbox);
        }

        self.tile_hitboxes = hitboxes;
        if optimise {
            self.optimise_hitboxes();
        }
    }

    fn optimise_hitboxes(&mut self) {
        let mut i = 0;
        let mut changed = true;

        println!("old len: {}", self.tile_hitboxes.len());
        while changed {
            changed = false;
            loop {
                let Some(other_hitbox) = self.tile_hitboxes.get(i + 1).copied() else {
                    break;
                };

                let Some(hitbox) = self.tile_hitboxes.get_mut(i) else {
                    break;
                };
                // FIX: doesn't merge properly
                let expanded = hitbox.expanded(&other_hitbox);
                let ex_area = expanded.area();
                let comb_area = hitbox.area() + other_hitbox.area();

                if (ex_area - comb_area).abs() < 0.1 {
                    println!(
                        "hitbox_area: {}\nhitother: {}\nex {}",
                        hitbox.area(),
                        other_hitbox.area(),
                        expanded.area()
                    );
                    *hitbox = expanded;
                    self.tile_hitboxes.remove(i + 1);
                    changed = true;
                } else {
                    i += 1;
                    println!("i: {i}");
                }
            }
            i = 0;
        }
        println!("new len: {}", self.tile_hitboxes.len());
        println!("hitboxes: {:?}", self.tile_hitboxes);
    }

    /// Gets tiles hitboxes in `self`.
    /// # Lifetime
    /// This function uses a lifetime slice for optimisation.
    ///
    /// To get a [`vec`] of the return, use `.to_owned()`.
    /// # Returns
    /// A slice of [`Hitbox`]es.
    #[must_use]
    pub fn get_hitboxes(&'a self) -> &'a [Hitbox] {
        &self.tile_hitboxes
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
    /// Returns when [`TileMesh::tile_data`]'s length is not equal to [`TILEMESH_AREA`]
    InvalidSize,
}

impl fmt::Display for TileMeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSize => write!(f, "invalid size for tiles"),
        }
    }
}

impl error::Error for TileMeshError {}
