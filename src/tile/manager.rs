use std::{
    collections::{HashMap, hash_map::Entry},
    ptr,
};

use prisma::{Alpha, Rgb, Rgba};
use smallvec::SmallVec;
use ultraviolet::{IVec2, Vec2};

use crate::{
    graphics::{Drawable, drawable::create_quad_vao},
    hitbox::Hitbox,
    light::Light,
    raycast::{Ray, raycast_does_hit_tile},
    tile::{
        atlas::{Atlas, TILEMESH_LENGTH, TileID},
        def::TileDef,
        mesh::{TILEMESH_SCALE, TileMesh},
        util::{SCALE_LENGTH_RATIO, TileError, i_to_vec},
    },
};

/// How many mini tile samples are used in lights.
/// The true amount of samples is the square of this value.
pub const TILE_LIGHT_QUALITY: i32 = 4;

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

    /// Gets the final light color at `global` from a collection of `lights`.
    /// # Parameters
    /// - `global`: global position,
    /// - `lights`: lights in the map
    #[must_use]
    pub fn get_color_from_light(&self, global: Vec2, lights: &[Light]) -> Rgba<f32> {
        let mut samples: [f32; 4] = [0.0, 0.0, 0.0, 0.0];
        let mut len = 0.0;

        for light in lights {
            let vec = global - light.position;
            let distance = vec.mag();

            if distance > light.radius {
                continue;
            }

            let ray = Ray::new(light.position, vec);
            if raycast_does_hit_tile(ray, self) {
                continue;
            }

            let distance_ratio = 1.0 - (distance / light.radius).powf(light.intensity);
            let final_color = Alpha::new(light.color, distance_ratio);
            samples = [
                samples[0] + final_color.red(),
                samples[1] + final_color.green(),
                samples[2] + final_color.blue(),
                samples[3] + final_color.alpha(),
            ];
            len += 1.0;
        }

        Rgba::new(
            Rgb::new(samples[0] / len, samples[1] / len, samples[2] / len),
            samples[3] / len,
        )
    }

    /// Updates lighting for all tiles.
    /// # Safety
    /// Safety is achieved because spliting the `for` into 2 (compute and assign) for raycasting,
    /// would achieve the same result.
    /// # Parameters
    /// - `lights`: all the scene lights
    pub fn update_lighting(&mut self, lights: &[Light], force: bool) {
        let ptr = borrow_dodge!(std::ptr::from_mut::<TileManager>(self));

        for tile in self.tiles.values_mut() {
            if !(tile.updated_since_light || force) {
                continue;
            }
            tile.updated_since_light = false;
            let mut lighting = TileMesh::black_lighting();

            if lights.is_empty() {
                // No lights
                tile.update_lighting(&lighting);
                continue;
            }

            let tile_offset = TileMesh::size_of_mesh() * Vec2::from(tile.position)
                - TileMesh::size_of_mesh() / 2.0;
            for (i, color) in lighting.iter_mut().enumerate() {
                let light_coord = i_to_vec(i, TILEMESH_LENGTH * TILE_LIGHT_QUALITY);

                let global = Vec2::from(light_coord) / TILE_LIGHT_QUALITY as f32;
                let global = global * SCALE_LENGTH_RATIO + tile_offset;
                *color = ptr.get_color_from_light(global, lights);
            }

            tile.update_lighting(&lighting);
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
