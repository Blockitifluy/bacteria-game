use std::{error, fmt, ptr};

use ultraviolet::Vec2;

use crate::{
    graphics::{
        Shader,
        drawable::{Drawable, create_quad_vao},
    },
    tile::tiledef::Atlas,
};

/// The integer type used for storing tile's IDs.
pub type TileID = i16;

/// The dimensions of the [`TileMesh`]. In terms of tiles as measurement.
pub const TILEMESH_LENGTH: i32 = 10;
/// The area of the [`TileMesh`]. In terms of tiles as measurement.
///
/// This value should be equal to `TILEMESH_LENGTH * TILEMESH_LENGTH`.
pub const TILEMESH_AREA: i32 = TILEMESH_LENGTH * TILEMESH_LENGTH;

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
        };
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
        let quad = create_quad_vao(Vec2::one() * 2.0);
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

    /// Gets `Self`'s tile data, as a mutable slice.
    /// # Lifetime
    /// For performance, the tile data is returned as a mutable slice.
    ///
    /// To own the tile slice: use `to_owned()`.
    /// # Returns
    /// A mutable slice of [`TileID`].
    pub fn get_tile_data_mut(&'a mut self) -> &'a mut [TileID] {
        &mut self.tile_data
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

            shader.uniformi_name(c"atlas", 0);
            shader.uniformi_name(c"tilemap", 1);
            shader.uniformi_name(c"tile_length", TILEMESH_LENGTH);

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
