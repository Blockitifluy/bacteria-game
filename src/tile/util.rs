//! Utility functions such as:
//! - index to coord,
//! - coordinate unit convertions

use std::{error, fmt};

use ultraviolet::{IVec2, Vec2};

use crate::tile::{
    atlas::{TILEMESH_AREA, TILEMESH_LENGTH, TILEMESH_LENGTH_F},
    mesh::{TILEMESH_SCALE, TileMesh},
};

/// The ratio of [`TILEMESH_SCALE`] and [`TILEMESH_LENGTH`].
pub const SCALE_LENGTH_RATIO: f32 = TILEMESH_SCALE / TILEMESH_LENGTH_F;

/// Index to xy coordinate.
/// # Parameters
/// - `i`: index,
/// - `size`: the size of row
/// # Return
/// xy coordinate tuple
#[inline]
#[must_use]
pub const fn i_to_xy(i: usize, size: i32) -> (i32, i32) {
    (i as i32 % size, i as i32 / size)
}

/// Index to [`IVec2`] coordinate.
/// # Parameters
/// - `i`: index,
/// - `size`: the size of row
/// # Return
/// [`IVec2`] coordinate
#[inline]
#[must_use]
pub fn i_to_vec(i: usize, size: i32) -> IVec2 {
    IVec2::from(i_to_xy(i, size))
}

/// xy coordinate to index.
/// # Parameters
/// - `x`: the x axis,
/// - `y`: the y axis,
/// - `size`: the size of row
/// # Returns
/// Index
#[inline]
#[must_use]
pub const fn xy_to_i(x: i32, y: i32, size: i32) -> usize {
    (x + (y * size)) as usize
}

/// [`IVec2`] coordinate to index.
/// # Parameters
/// - `coord`: xy coordinate,
/// - `size`: the size of row
/// # Returns
/// Index
#[inline]
#[must_use]
pub const fn vec_to_i(coord: IVec2, size: i32) -> usize {
    xy_to_i(coord.x, coord.y, size)
}

/// Converts a global position into a global tile coordinate.
/// # Parameters
/// - `global`: the global position
/// # Returns
/// A global tile coordinate
#[must_use]
pub fn global_to_global_coord(global: Vec2) -> IVec2 {
    let coord = (global + TileMesh::size_of_mesh() / 2.0) / SCALE_LENGTH_RATIO;
    IVec2::new(coord.x as i32, coord.y as i32)
}

/// Converts a global tile coordinate into a global position.
/// # Parameters
/// - `global_coord`: the global tile coordinate
/// # Returns
/// A global position
#[must_use]
pub fn global_coord_to_global(global_coord: IVec2) -> Vec2 {
    Vec2::from(global_coord) * SCALE_LENGTH_RATIO - TileMesh::size_of_mesh() / 2.0
}

/// Gets the `minor` and `major` coordinate from a global coordinate.
/// # Returns
/// - minor coordinate,
/// - major coordinate; mesh grid coordinate
#[must_use]
pub fn global_coord_minor_major(global_coord: IVec2) -> (IVec2, IVec2) {
    let major = Vec2::from(global_coord) / TILEMESH_LENGTH_F;
    let major = IVec2::new(major.x as i32, major.y as i32);
    let minor = IVec2::new(
        global_coord.x % TILEMESH_LENGTH,
        global_coord.y % TILEMESH_LENGTH,
    );

    (minor, major)
}

/// Tile coordinates, that can be freely converted into:
/// - index,
/// - tile coordinate,
/// - global position,
///
/// For a [`TileMesh`].
pub trait TileCoordinate
where
    Self: Clone + Copy + PartialEq,
{
    /// Converts `self` into an index.
    /// # Parameters
    /// - `mesh`: the tile mesh
    /// # Returns
    /// The index, [`None`] if out of range
    fn to_index(&self, mesh: &TileMesh) -> Option<usize>;
    /// Converts `self` into a coordinate.
    /// # Parameters
    /// - `mesh`: the tile mesh
    /// # Returns
    /// The coordinate, [`None`] if out of range
    fn to_coord(&self, mesh: &TileMesh) -> Option<IVec2>;
    /// Converts `self` into a global position.
    /// # Parameters
    /// - `mesh`: the tile mesh
    /// # Returns
    /// The global position, [`None`] if out of range
    fn to_global(&self, mesh: &TileMesh) -> Option<Vec2>;
}

impl TileCoordinate for usize {
    fn to_index(&self, _mesh: &TileMesh) -> Option<usize> {
        Some(*self)
    }

    fn to_coord(&self, _mesh: &TileMesh) -> Option<IVec2> {
        let coord = i_to_vec(*self, TILEMESH_LENGTH);
        if coord.y >= TILEMESH_LENGTH {
            None
        } else {
            Some(coord)
        }
    }

    fn to_global(&self, mesh: &TileMesh) -> Option<Vec2> {
        let coord = self.to_coord(mesh)?;
        coord.to_global(mesh)
    }
}

impl TileCoordinate for IVec2 {
    fn to_index(&self, _mesh: &TileMesh) -> Option<usize> {
        let i = vec_to_i(*self, TILEMESH_LENGTH);
        if i < TILEMESH_AREA as usize {
            Some(i)
        } else {
            None
        }
    }

    fn to_coord(&self, _mesh: &TileMesh) -> Option<IVec2> {
        Some(*self)
    }

    fn to_global(&self, mesh: &TileMesh) -> Option<Vec2> {
        let hitbox = mesh.hitbox();

        let global_pos = TileMesh::grid_to_global(mesh.position);
        let pos = global_coord_to_global(*self) + global_pos;

        if hitbox.point_intersects(pos) {
            Some(pos)
        } else {
            None
        }
    }
}

impl TileCoordinate for Vec2 {
    fn to_index(&self, mesh: &TileMesh) -> Option<usize> {
        let coord = self.to_coord(mesh)?;
        coord.to_index(mesh)
    }

    fn to_coord(&self, mesh: &TileMesh) -> Option<IVec2> {
        let hitbox = mesh.hitbox();

        if !hitbox.point_intersects(*self) {
            return None;
        }

        let global_pos = TileMesh::grid_to_global(mesh.position);
        Some(global_to_global_coord(*self - global_pos))
    }

    fn to_global(&self, _mesh: &TileMesh) -> Option<Vec2> {
        Some(*self)
    }
}

/// Errors relating to tiles.
#[derive(Debug)]
pub enum TileError {
    /// Returns when [`TileMesh::tile_data`]'s length is not equal to [`TILEMESH_AREA`].
    InvalidSize,
    /// Returned when trying to assign tiles out range of the area or is less than 0.
    ModifyOutOfRange {
        /// The start
        start: usize,
        /// The length
        len: usize,
    },
    /// Coordinate out of range.
    CoordOutOfRange,
    /// An invalid rectangle that's length is less the area of a [`TileMesh`]
    InvalidRect,
    /// Returned when creating a tile where one already exists.
    TileMeshOverwrite {
        /// Global grid position of the [`TileMesh`]
        at: IVec2,
    },
}

impl fmt::Display for TileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSize => write!(f, "invalid size for tiles"),
            Self::ModifyOutOfRange { start, len } => write!(
                f,
                "tried to modify tile data out of range (start: {start}, length: {len})"
            ),
            Self::CoordOutOfRange => writeln!(f, "coordinate out of range"),
            Self::InvalidRect => writeln!(f, "invalid rectangle"),
            Self::TileMeshOverwrite { at } => {
                writeln!(f, "tile mesh overwrite at {}, {}", at.x, at.y)
            }
        }
    }
}

impl error::Error for TileError {}
