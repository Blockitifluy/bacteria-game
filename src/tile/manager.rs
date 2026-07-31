use std::{
    collections::{HashMap, hash_map::Entry},
    ptr,
};

use smallvec::SmallVec;
use ultraviolet::{IVec2, Vec2};

use crate::{
    graphics::{Drawable, drawable::create_quad_vao},
    hitbox::Hitbox,
    light::Light,
    tile::{
        atlas::{Atlas, TILEMESH_LENGTH, TileID},
        def::TileDef,
        mesh::{TILEMESH_SCALE, TileMesh},
        util::TileError,
    },
};

/// Handles the placement and rendering of [`TileMesh`].
pub struct TileManager<'a> {
    tiles: HashMap<IVec2, TileMesh<'a>>,
    atlas: &'a Atlas,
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
    pub fn new(atlas: &'a Atlas) -> Self {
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

    /// Gets the [`TileMesh`] at `at`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// # Returns
    /// An optional of [`TileMesh`] borrow
    #[must_use]
    pub fn get_mesh_at(&self, at: &IVec2) -> Option<&TileMesh<'a>> {
        self.tiles.get(at)
    }

    /// Gets the [`TileMesh`] at `at`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// # Returns
    /// An optional of [`TileMesh`] mutable borrow
    pub fn get_mesh_at_mut(&mut self, at: &IVec2) -> Option<&mut TileMesh<'a>> {
        self.tiles.get_mut(at)
    }

    /// Gets a tile from a global cooridinate position.
    /// # Parameters
    /// - `global_coord`: the global tile coordinate
    /// # Returns
    /// A tile definition (can be [`None`])
    #[must_use]
    pub fn get_tile_def_at_global(&'a self, global_coord: IVec2) -> Option<&'a TileDef> {
        let minor_coord = IVec2::new(
            global_coord.x % TILEMESH_LENGTH,
            global_coord.y % TILEMESH_LENGTH,
        );
        let grid_coord = global_coord / TILEMESH_LENGTH;

        let mesh = self.get_mesh_at(&grid_coord)?;

        mesh.get_def(minor_coord)
    }

    /// Creates a new [`TileMesh`] at `at` with the data of `tile_data`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// - `tile_data`: the set tile data
    /// # Errors
    /// When creating [`TileMesh`] in [`TileMesh::new`] and when overwritting a tile at `at`
    /// ([`TileError::TileMeshOverwrite`]).
    /// # Returns
    /// a mutable reference of the [`TileMesh`] created
    pub fn create_mesh_mut(
        &'a mut self,
        at: IVec2,
        tile_data: Vec<TileID>,
    ) -> Result<&'a mut TileMesh<'a>, TileError> {
        if let Entry::Vacant(e) = self.tiles.entry(at) {
            let mesh = TileMesh::new(self.atlas, at, tile_data)?;
            Ok(e.insert(mesh))
        } else {
            Err(TileError::TileMeshOverwrite { at })
        }
    }

    /// Creates a new [`TileMesh`] at `at` with the data of `tile_data`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// - `tile_data`: the set tile data
    /// # Errors
    /// When creating [`TileMesh`] in [`TileMesh::new`] and when overwritting a tile at `at`
    /// ([`TileError::TileMeshOverwrite`]).
    /// # Returns
    /// `()`
    pub fn create_mesh(&'a mut self, at: IVec2, tile_data: Vec<TileID>) -> Result<(), TileError> {
        self.create_mesh_mut(at, tile_data)?;
        Ok(())
    }

    /// Gets all [`TileMesh`] intersecting with `hitbox`.
    /// # Parameters
    /// - `hitbox`: hitbox
    /// # Returns
    /// A [`SmallVec`] containing a borrow of a [`TileMesh`] (expected length: 4).
    #[must_use]
    pub fn get_intersecting_meshes(&'a self, hitbox: &Hitbox) -> SmallVec<[&'a TileMesh<'a>; 4]> {
        self.tiles
            .values()
            .filter(|t| t.hitbox().hitbox_intersects(hitbox))
            .collect()
    }

    /// Checks if a `hitbox` is intersecting with a collidable tile in the [`TileMesh`].
    /// # Parameters
    /// - `hitbox`: a [`Hitbox`]
    /// # Returns
    /// If intersecting with a colliable tile, returns `true` else returns `false`.
    #[must_use]
    pub fn is_intersecting_with_mesh(&self, hitbox: &Hitbox) -> bool {
        let intersecting_tiles = self.get_intersecting_meshes(hitbox);
        if intersecting_tiles.is_empty() {
            return false;
        }

        for tile in intersecting_tiles {
            let is_colliding = tile.is_colliding(hitbox);
            if is_colliding.is_some() {
                return true;
            }
        }
        false
    }

    /// Updates lighting for all tiles.
    /// # Parameters
    /// - `lights`: all the scene lights
    pub fn update_lighting(&mut self, lights: &[Light]) {
        let ptr = borrow_dodge!(std::ptr::from_mut::<TileManager>(self));
        for tile in self.tiles.values_mut() {
            tile.update_lighting(lights, ptr);
        }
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
                gl::ActiveTexture(gl::TEXTURE2);
                gl::BindTexture(gl::TEXTURE_2D, tile.light_texture);

                shader.set_uniform(c"grid_pos", &tile.position);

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
