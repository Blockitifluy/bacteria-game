//! Manages lighting, tile placement and retrival of tiles.
use std::{
    collections::{HashMap, hash_map::Entry},
    ptr,
    slice::from_raw_parts_mut,
    sync::Arc,
};

use smallvec::SmallVec;
use ultraviolet::{IVec2, Vec2};

use crate::{graphics::prelude::*, physics::prelude::*, tile::prelude::*};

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

impl Connective {
    /// Does `self` faces upwards.
    #[must_use]
    #[inline]
    pub const fn top(self) -> bool {
        self.as_u16() & 1 == 1
    }

    /// Does `self` faces rightwards.
    #[must_use]
    #[inline]
    pub const fn right(self) -> bool {
        self.as_u16() & 2 == 2
    }

    /// Does `self` faces downwards.
    #[must_use]
    #[inline]
    pub const fn bottom(self) -> bool {
        self.as_u16() & 4 == 4
    }

    /// Does `self` faces leftwards.
    #[must_use]
    #[inline]
    pub const fn left(self) -> bool {
        self.as_u16() & 8 == 8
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
        let i = minor.to_index_checked()?;

        Some(mesh.get_tile_data()[i])
    }

    /// Creates a new [`TileMesh`] at `at` with the data of `tile_data`.
    /// # Parameters
    /// - `at`: grid coordinate
    /// - `tile_data`: the set tile data
    /// # Safety
    /// Optimisations with inserting the mesh.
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
        let Entry::Vacant(e) = self.tiles.entry(at) else {
            return Err(TileError::TileMeshOverwrite { at });
        };

        let mesh = TileMesh::new(self.atlas.clone(), at, tile_data)?;

        let insert = ptr::from_mut(e.insert(mesh));

        self.update_render_meshs_around(at, true);

        Ok(unsafe { insert.as_mut_unchecked() })
    }

    /// Updates all the tiles `tile_buffer`.
    ///
    /// This is used for correct connective tiles.
    /// # Performance
    /// This function is less performant than [`Self::update_render_meshs_around`] because it
    /// updates every tile, instead the once needing to be updated.
    pub fn update_all_tile_render(&self) {
        for mesh in self.tiles.values() {
            self.update_tile_buffer(mesh);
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
        self.create_mesh_mut(at, tile_data).map(|_| ())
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
            connect[i] = self
                .get_tile_def_at_global(n)
                .is_some_and(|other| TileDef::can_connect(def, other));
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
        self.get_tile_def_at_global(global_coord).map_or(0, |def| {
            let connective = self.get_connective(def, global_coord);
            def.get_index_from_connective(connective)
        })
    }
}

// Tile modification
impl TileManager {
    fn update_tile_buffer(&self, mesh: &TileMesh) {
        unsafe {
            gl::BindBuffer(gl::TEXTURE_BUFFER, mesh.tile_buffer);
            let tile_data = gl::MapBuffer(gl::TEXTURE_BUFFER, gl::WRITE_ONLY);
            assert!(!tile_data.is_null(), "couldn't map tile buffer");
            let tile_slice: &mut [TileID] =
                from_raw_parts_mut(tile_data.cast(), TILEMESH_AREA as usize);

            for (i, data) in tile_slice.iter_mut().enumerate() {
                let global_coord = i.to_global_coord(mesh);
                *data = self.get_atlas_index_for_tile(global_coord);
            }

            let success = gl::UnmapBuffer(gl::TEXTURE_BUFFER);
            if success == gl::FALSE {
                eprintln!("failed to map");
            }

            gl::BindBuffer(gl::TEXTURE_BUFFER, 0);
        }
    }

    /// Updates the [`TileMesh`]s around `at` for their tile connectivity.
    /// # Parameters
    /// - `at`: the mesh location,
    /// - `force`: should be set to `true`
    /// # Performance
    /// This function is prefered to used instead of [`Self::update_all_tile_render`], As it only
    /// update the tiles needed.
    pub fn update_render_meshs_around(&self, at: IVec2, force: bool) {
        let update_neighbours = self.get_mesh_at(&at).is_some_and(|mesh| {
            self.update_tile_buffer(mesh);
            mesh.updated_renders
        });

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
        let mesh = self
            .get_mesh_at_mut(&major)
            .ok_or(TileError::CoordOutOfRange)?;

        mesh.modify_tile(minor, id, regen)?;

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
