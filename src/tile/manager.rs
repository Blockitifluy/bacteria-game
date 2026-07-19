use std::{collections::HashMap, ptr};

use smallvec::SmallVec;
use ultraviolet::{IVec2, Vec2};

use crate::{
    graphics::{Drawable, drawable::create_quad_vao},
    hitbox::Hitbox,
    tile::{
        atlas::{Atlas, TileID},
        mesh::{TILEMESH_SCALE, TileMesh},
        util::TileError,
    },
};

/// Handles the placement and rendering of [`TileMesh`].
pub struct TileManager<'a> {
    tiles: HashMap<IVec2, TileMesh<'a>>,
    atlas: &'a Atlas<'a>,
    vao: u32,
    vbo: u32,
    ebo: u32,
}

impl<'a> TileManager<'a> {
    /// Creates a new [`TileManager`].
    /// # Parameters
    /// - `atlas`: atlas texture
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new(atlas: &'a Atlas<'a>) -> Self {
        let mut manager = Self {
            tiles: HashMap::new(),
            atlas,
            vao: 0,
            vbo: 0,
            ebo: 0,
        };
        manager.assign_buffers();

        manager
    }

    fn assign_buffers(&mut self) {
        let quad = create_quad_vao(Vec2::one() * TILEMESH_SCALE);
        self.vao = quad.vao;
        self.vbo = quad.vbo;
        self.ebo = quad.ebo;
    }

    /// Gets the hashmap containing the handled [`TileMesh`].
    /// # Returns
    /// A [`HashMap`] with keys [`IVec2`] and values [`TileMesh`]
    #[must_use]
    pub const fn get_map(&self) -> &HashMap<IVec2, TileMesh<'a>> {
        &self.tiles
    }

    /// Gets the tile at `at`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// # Returns
    /// An optional of [`TileMesh`] borrow
    #[must_use]
    pub fn get_tile_at(&self, at: &IVec2) -> Option<&TileMesh<'a>> {
        self.tiles.get(at)
    }

    /// Gets the tile at `at`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// # Returns
    /// An optional of [`TileMesh`] mutable borrow
    pub fn get_tile_at_mut(&mut self, at: &IVec2) -> Option<&mut TileMesh<'a>> {
        self.tiles.get_mut(at)
    }

    /// Creates a new tile at `at` with the data of `tile_data`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// - `tile_data`: the set tile data
    /// # Panics
    /// Function shouldn't panic if written correctly.
    /// # Errors
    /// When creating [`TileMesh`] in [`TileMesh::new`] and when overwritting a tile at `at`
    /// ([`TileError::TileMeshOverwrite`]).
    /// # Returns
    /// a mutable borrow of the [`TileMesh`] created
    pub fn create_tile(
        &'a mut self,
        at: IVec2,
        tile_data: Vec<TileID>,
    ) -> Result<&'a mut TileMesh<'a>, TileError> {
        let mesh = TileMesh::new(self.atlas, at, tile_data)?;

        if let std::collections::hash_map::Entry::Vacant(e) = self.tiles.entry(at) {
            Ok(e.insert(mesh))
        } else {
            Err(TileError::TileMeshOverwrite { at })
        }
    }

    /// Gets all [`TileMesh`] intersecting with `hitbox`.
    /// # Parameters
    /// - `hitbox`: hitbox
    /// # Returns
    /// A [`SmallVec`] containing a borrow of a [`TileMesh`] (expected length: 4).
    #[must_use]
    pub fn get_intersecting_tiles(&'a self, hitbox: &Hitbox) -> SmallVec<[&'a TileMesh<'a>; 4]> {
        let mut r = SmallVec::new();
        for (_, tile) in self
            .tiles
            .iter()
            .filter(|(_, t)| t.hitbox().hitbox_intersects(hitbox))
        {
            r.push(tile);
        }
        r
    }

    #[must_use]
    pub fn is_hitbox_intersecting_with_collidable_tile(&self, hitbox: &Hitbox) -> bool {
        let intersecting_tiles = self.get_intersecting_tiles(hitbox);
        if intersecting_tiles.is_empty() {
            return false;
        }

        println!("hitbox len: {}", intersecting_tiles.len());
        for tile in intersecting_tiles {
            let is_colliding = tile.is_colliding(hitbox);
            if is_colliding.is_some() {
                return true;
            }
        }
        false
    }
}

impl Drawable for TileManager<'_> {
    fn draw(&self, shader: &crate::graphics::Shader) {
        shader.use_prog();

        unsafe {
            // Atlas Texture
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.atlas.texture.0);

            gl::BindVertexArray(self.vao);
            for tile in self.tiles.values() {
                gl::ActiveTexture(gl::TEXTURE1);
                gl::BindTexture(gl::TEXTURE_BUFFER, tile.tile_texture);

                shader.set_uniform(c"grid_pos", tile.position);

                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
            }
            gl::BindVertexArray(0);
        }
    }
}

impl Drop for TileManager<'_> {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteBuffers(1, &raw const self.ebo);
            gl::DeleteBuffers(1, &raw const self.vbo);
            gl::DeleteVertexArrays(1, &raw const self.vao);
        }
    }
}
