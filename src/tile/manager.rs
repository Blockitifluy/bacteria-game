//! Manages lighting, tile placement and retrival of tiles.
use std::{
    collections::{HashMap, hash_map::Entry},
    ptr,
    sync::Arc,
};

use prisma::{Rgb, Rgba};
use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator, ParallelIterator};
use smallvec::SmallVec;
use ultraviolet::{IVec2, Vec2};

use crate::{
    graphics::{Drawable, drawable::Mesh, shader::tilemap_shader},
    hitbox::Hitbox,
    light::Light,
    raycast::{Ray, raycast_does_hit_tile},
    tile::{
        atlas::{Atlas, TILEMESH_LENGTH, TileID},
        def::TileDef,
        mesh::{TILEMESH_SCALE, TileMesh},
        util::{
            SCALE_LENGTH_RATIO, TileCoordinate, TileError, global_coord_minor_major, i_to_vec,
            xy_to_i,
        },
    },
};

/// Describes how when rendering tiles connect to each other, to each corner.
/// # Note
/// This only applys to tiles that have the propetry `connective` enabled, and all varients are
/// described clockwise.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u16)]
pub enum Connective {
    /// No connections
    Single = 0b0000,
    /// Top connection only
    Top = 0b0001,
    /// Right connection only
    Right = 0b0010,
    /// Top-right corner
    TopRight = 0b0011,
    /// Bottom connection only
    Bottom = 0b0100,
    /// Top-bottom corner
    TopBottom = 0b0101,
    /// Right-bottom corner
    RightBottom = 0b0110,
    /// Top right bottom intersection
    TopRightBottom = 0b0111,
    /// Left connection only
    Left = 0b1000,
    /// Top-left corner
    TopLeft = 0b1001,
    /// Right-left corner
    RightLeft = 0b1010,
    /// Top right left intersection
    TopRightLeft = 0b1011,
    /// Bottom-left corner
    BottomLeft = 0b1100,
    /// Top bottom left intersection
    TopBottomLeft = 0b1101,
    /// Right Bottom Left intersection
    RightBottomLeft = 0b1110,
    /// All side intersection
    Cross = 0b1111,
}

impl Connective {
    #[inline]
    fn bools_to_mask(con: [bool; 4]) -> u8 {
        let mut mask = 0;
        for (i, &val) in con.iter().enumerate() {
            if val {
                mask |= 1 << i;
            }
        }
        mask
    }

    /// Gets the [`Connective`] from the connections.
    /// # Parameters
    /// - `con`: the tiles that it connects to; in order of top, right, bottom and left.
    /// # Safety
    /// This function is safe as it only has 16 variants of connections (the same as [`self`]).
    #[must_use]
    pub fn get_connective(con: [bool; 4]) -> Self {
        let mask = Self::bools_to_mask(con);
        unsafe { std::mem::transmute(u16::from(mask)) }
    }

    /// Gets [`self`] as a `u16`.
    #[inline]
    #[must_use]
    pub const fn as_u16(self) -> u16 {
        self as u16
    }
}

/// Handles the placement and rendering of [`TileMesh`].
pub struct TileManager {
    tiles: HashMap<IVec2, TileMesh>,
    atlas: Arc<Atlas>,

    tile_mesh: Mesh,
}

// Constructor
impl TileManager {
    /// Creates a new [`TileManager`].
    /// # Parameters
    /// - `atlas`: atlas texture
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new(atlas: Arc<Atlas>) -> Self {
        Self {
            tiles: HashMap::new(),
            atlas,
            tile_mesh: Mesh::create_quad(Vec2::one() * TILEMESH_SCALE),
        }
    }
}

// Meshes
impl TileManager {
    /// Gets the hashmap containing the handled [`TileMesh`].
    /// # Returns
    /// A [`HashMap`] with keys [`IVec2`] and values [`TileMesh`]
    #[must_use]
    pub const fn get_map(&self) -> &HashMap<IVec2, TileMesh> {
        &self.tiles
    }

    /// Gets the [`TileMesh`] at `at`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// # Returns
    /// An optional of [`TileMesh`] borrow
    #[must_use]
    pub fn get_mesh_at(&self, at: &IVec2) -> Option<&TileMesh> {
        self.tiles.get(at)
    }

    /// Gets the [`TileMesh`] at `at`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// # Returns
    /// An optional of [`TileMesh`] mutable borrow
    pub fn get_mesh_at_mut(&mut self, at: &IVec2) -> Option<&mut TileMesh> {
        self.tiles.get_mut(at)
    }

    /// Gets a tile from a global cooridinate position.
    /// # Parameters
    /// - `global_coord`: the global tile coordinate
    /// # Returns
    /// A tile definition (can be [`None`])
    #[must_use]
    pub fn get_tile_def_at_global(&self, global_coord: IVec2) -> Option<&TileDef> {
        let (minor, major) = global_coord_minor_major(global_coord);

        let mesh = self.get_mesh_at(&major)?;

        mesh.get_def(minor)
    }

    /// Gets the [`TileID`] from a global cooridinate position.
    /// # Parameters
    /// - `global_coord`: the global tile coordinate
    /// # Returns
    /// A tile ID
    #[must_use]
    pub fn get_tile_id_at_global(&self, global_coord: IVec2) -> Option<TileID> {
        let (minor, major) = global_coord_minor_major(global_coord);

        let mesh = self.get_mesh_at(&major)?;

        Some(mesh.get_tile_data()[minor.to_index()])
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
        &mut self,
        at: IVec2,
        tile_data: Vec<TileID>,
    ) -> Result<&mut TileMesh, TileError> {
        let ptr = borrow_dodge!(std::ptr::from_mut::<Self>(self));

        let Entry::Vacant(e) = self.tiles.entry(at) else {
            return Err(TileError::TileMeshOverwrite { at });
        };

        let mesh = TileMesh::new(self.atlas.clone(), at, tile_data)?;

        let insert = e.insert(mesh);

        ptr.update_render_meshs_around(at, true);

        Ok(insert)
    }

    /// Updates all the tiles `tile_buffer`.
    ///
    /// This is used for correct connective tiles.
    /// # Performance
    /// This function is less performant than [`Self::update_render_meshs_around`] because it
    /// updates every tile, instead the once needing to be updated.
    pub fn update_all_tile_render(&self) {
        for mesh in self.tiles.values() {
            let render = self.get_tile_buffer_data(mesh);
            unsafe {
                gl::BindBuffer(gl::TEXTURE_BUFFER, mesh.tile_buffer);
                gl::BufferSubData(
                    gl::TEXTURE_BUFFER,
                    0,
                    size_of_val(render.as_slice()).cast_signed(),
                    render.as_ptr().cast(),
                );
                gl::BindBuffer(gl::TEXTURE_BUFFER, 0);
            }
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
    pub fn create_mesh(&mut self, at: IVec2, tile_data: Vec<TileID>) -> Result<(), TileError> {
        self.create_mesh_mut(at, tile_data)?;
        Ok(())
    }

    /// Removes a [`TileMesh`] at `at`.
    /// # Parameters
    /// - `at`: the location of the [`TileMesh`]
    pub fn remove_mesh(&mut self, at: IVec2) {
        self.tiles.remove(&at);
        self.update_render_meshs_around(at, true);
    }

    /// Gets the [`TileMesh`] hashmap.
    #[must_use]
    pub const fn get_inner_meshs(&self) -> &HashMap<IVec2, TileMesh> {
        &self.tiles
    }

    /// Gets the [`Connective`] variant at `global_coord`.
    /// # Parameters
    /// - `def`: the tile's definition,
    /// - `global_coord`
    /// # Returns
    /// The [`Connective`] variant, if the `def` is not connective then it returns [`Connective::Single`].
    #[must_use]
    pub fn get_connective(&self, def: &TileDef, global_coord: IVec2) -> Connective {
        if def.connective.is_none() {
            return Connective::Single;
        }

        let neighbours = [
            global_coord + IVec2::new(0, 1),  // Top
            global_coord + IVec2::new(1, 0),  // Right
            global_coord + IVec2::new(0, -1), // Bottom
            global_coord + IVec2::new(-1, 0), // Left
        ];

        let mut connect = [false; 4];
        for (i, n) in neighbours.into_iter().enumerate() {
            connect[i] = self.get_tile_def_at_global(n).is_some_and(|n_def| {
                n_def.connective.is_some() && n_def.connective == def.connective
            });
        }

        Connective::get_connective(connect)
    }

    /// Gets the atlas index for the tile, accounting for connectives.
    /// # Parameters
    /// - `global_coord`
    /// # Returns
    /// `u16`
    #[must_use]
    pub fn get_atlas_index_for_tile(&self, global_coord: IVec2) -> u16 {
        let Some(def) = self.get_tile_def_at_global(global_coord) else {
            return 0;
        };
        def.atlas_index as u16 + self.get_connective(def, global_coord).as_u16()
    }
}

// Tile modification
impl TileManager {
    #[must_use]
    fn get_tile_buffer_data(&self, mesh: &TileMesh) -> Vec<u16> {
        mesh.get_tile_data()
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let global_coord = i.to_coord() + mesh.position * TILEMESH_LENGTH;
                self.get_atlas_index_for_tile(global_coord)
            })
            .collect()
    }

    /// Updates the [`TileMesh`]s around `at` for their tile connectivity.
    /// # Parameters
    /// - `at`: the mesh location,
    /// - `force`: should be set to `true`
    /// # Performance
    /// This function is prefered to used instead of [`Self::update_all_tile_render`], As it only
    /// update the tiles needed.
    pub fn update_render_meshs_around(&self, at: IVec2, force: bool) {
        let mut update_neighbours = false;

        if let Some(mesh) = self.get_mesh_at(&at) {
            update_neighbours = mesh.updated_renders;

            let render = self.get_tile_buffer_data(mesh);

            unsafe {
                gl::BindBuffer(gl::TEXTURE_BUFFER, mesh.tile_buffer);
                gl::BufferSubData(
                    gl::TEXTURE_BUFFER,
                    0,
                    size_of_val(render.as_slice()).cast_signed(),
                    render.as_ptr().cast(),
                );
                gl::BindBuffer(gl::TEXTURE_BUFFER, 0);
            }
        }

        if !(update_neighbours && force) {
            return;
        }

        let neighbours = [
            at + IVec2::unit_y(),
            at + IVec2::unit_x(),
            at - IVec2::unit_y(),
            at - IVec2::unit_x(),
        ];

        for n in neighbours {
            self.update_render_meshs_around(n, false);
        }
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
    pub fn modify_tile(&mut self, at: IVec2, id: TileID, regen: bool) -> Result<(), TileError> {
        let (minor, major) = global_coord_minor_major(at);
        let Some(mesh) = self.get_mesh_at_mut(&major) else {
            return Err(TileError::CoordOutOfRange);
        };

        borrow_dodge!(std::ptr::from_mut::<TileMesh>(mesh)).modify_tile(minor, id, regen)?;

        if regen {
            self.update_render_meshs_around(major, true);
        }

        Ok(())
    }

    /// Overwrites all tiles with `tile_data`.
    /// # Parameters
    /// - `tile_data`: the tile data,
    /// - `regen`: regenerate hitboxes
    pub fn modify_all_tiles_of_mesh(&mut self, mesh: &mut TileMesh, id: TileID, regen: bool) {
        mesh.modify_all_tiles(id, regen);

        if regen {
            self.update_render_meshs_around(mesh.position, true);
        }
    }

    /// Overwrites tiles on a row by row basis with `tile_data` starting at `top_left`.
    /// # Parameters
    /// - `tile_data`: the tile data,
    /// - `bottom_left`: the bottom left of the rect,
    /// - `width`: the size of the row,
    /// - `regen`: regenerate hitboxes
    /// # Returns
    /// `()`
    /// # Errors
    /// - [`TileMeshError::InvalidRect`]: `tile_data` is less than the area of the rectangle,
    /// - [`TileMeshError::ModifyOutOfRange`]: returned when start + `tile_data` are is
    ///   greater than [`TILEMESH_AREA`].
    /// # Panics
    /// If this panics there is a major error inside the function.
    pub fn modify_tiles_rect(
        &mut self,
        tile_data: &[TileID],
        bottom_left: IVec2,
        width: usize,
        regen: bool,
    ) -> Result<(), TileError> {
        // TODO: effect other tiles too
        let height = tile_data.len() / width;

        if (height * width) > tile_data.len() {
            return Err(TileError::InvalidRect);
        }

        let (bl_minor, bl_major) = global_coord_minor_major(bottom_left);

        let Some(mesh) = self.get_mesh_at_mut(&bl_major) else {
            return Err(TileError::InvalidSize);
        };

        if (width as i32 + bl_minor.x) > TILEMESH_LENGTH {
            return Err(TileError::CoordOutOfRange);
        }

        if (height as i32 + bl_minor.y) > TILEMESH_LENGTH {
            return Err(TileError::CoordOutOfRange);
        }

        for r in 0i32..height as i32 {
            let real_row = r + bl_minor.y;
            let start = xy_to_i(bl_minor.x, real_row, TILEMESH_LENGTH);
            mesh.modify_tiles(start, &tile_data[start..start + width], false)
                .unwrap();
        }

        if regen {
            mesh.gen_collisions();
            mesh.updated_lighting = true;
            mesh.updated_renders = true;
            self.update_render_meshs_around(bl_major, true);
        }

        Ok(())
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
        mesh: &mut TileMesh,
        start: impl TileCoordinate,
        tile_data: &[TileID],
        regen: bool,
    ) -> Result<(), TileError> {
        mesh.modify_tiles(start, tile_data, regen)?;

        self.update_render_meshs_around(mesh.position, true);

        Ok(())
    }
}

// Collision
impl TileManager {
    /// Gets all [`TileMesh`] intersecting with `hitbox`.
    /// # Parameters
    /// - `hitbox`: hitbox
    /// # Returns
    /// A [`SmallVec`] containing a borrow of a [`TileMesh`] (expected length: 4).
    #[must_use]
    pub fn get_intersecting_meshes(&self, hitbox: &Hitbox) -> SmallVec<[&TileMesh; 4]> {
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
}

// Lighting
impl TileManager {
    /// How many mini tile samples are used in lights.
    /// The true amount of samples is the square of this value.
    pub const LIGHT_QUALITY: i32 = 4;

    /// Gets the final light color at `global` from a collection of `lights`.
    /// # Parameters
    /// - `global`: global position,
    /// - `lights`: lights in the map
    #[must_use]
    pub fn get_color_from_light(&self, global: Vec2, lights: &[Light]) -> Rgba<f32> {
        let mut samples: [f32; 4] = [0.0, 0.0, 0.0, 0.0];

        for light in lights {
            let vec = global - light.position;
            let distance_sq = vec.mag_sq();

            if distance_sq > light.radius.powi(2) {
                continue;
            }

            let ray = Ray::new(light.position, vec);
            if raycast_does_hit_tile(ray, self, |def, pos| {
                !def.is_transparent && (pos - global).mag_sq() >= 0.1f32.powi(2)
            }) {
                continue;
            }

            let distance_ratio = 1.0 - (distance_sq.sqrt() / light.radius).powf(light.intensity);
            samples = [
                samples[0] + light.color.red(),
                samples[1] + light.color.green(),
                samples[2] + light.color.blue(),
                samples[3] + distance_ratio,
            ];
        }

        Rgba::new(Rgb::new(samples[0], samples[1], samples[2]), samples[3])
    }

    /// Updates lighting for all tiles.
    /// # Safety
    /// Safety is achieved because spliting the `for` into 2 (compute and assign) for raycasting,
    /// would achieve the same result.
    /// # Parameters
    /// - `lights`: all the scene lights
    pub fn update_lighting(&mut self, lights: &[Light], force: bool) {
        let ptr = borrow_dodge!(std::ptr::from_mut::<Self>(self));

        for tile in self.tiles.values_mut() {
            if !(tile.updated_lighting || force) {
                continue;
            }
            tile.updated_lighting = false;
            let mut lighting = TileMesh::black_lighting();

            if lights.is_empty() {
                // No lights
                tile.update_lighting(&lighting);
                continue;
            }

            let tile_offset = TileMesh::size_of_mesh() * Vec2::from(tile.position)
                - TileMesh::size_of_mesh() / 2.0;
            lighting.par_iter_mut().enumerate().for_each(|(i, color)| {
                let light_coord = i_to_vec(i, TILEMESH_LENGTH * Self::LIGHT_QUALITY);

                let global = Vec2::from(light_coord) / Self::LIGHT_QUALITY as f32
                    * SCALE_LENGTH_RATIO
                    + tile_offset;
                *color = ptr.get_color_from_light(global, lights);
            });

            tile.update_lighting(&lighting);
        }
    }
}

impl Drawable for TileManager {
    fn draw(&self, (): ()) {
        let tilemap_shader = tilemap_shader();
        tilemap_shader.use_prog();

        unsafe {
            // Atlas Texture
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.atlas.texture.0);
            // Transparency Texture
            gl::ActiveTexture(gl::TEXTURE1);
            gl::BindTexture(gl::TEXTURE_2D, self.atlas.transparency_texture.0);

            gl::BindVertexArray(self.tile_mesh.vao);
            for tile in self.tiles.values() {
                gl::ActiveTexture(gl::TEXTURE2);
                gl::BindTexture(gl::TEXTURE_BUFFER, tile.tile_texture);

                tilemap_shader.set_uniform(c"grid_pos", &tile.position);

                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
            }
            gl::BindVertexArray(0);
        }
    }
}
