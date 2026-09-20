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
    ((i as i32).rem_euclid(size), (i as i32).div_euclid(size))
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
    IVec2::new(coord.x.floor() as i32, coord.y.floor() as i32)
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
/// # Examples
///
/// ```
/// use ultraviolet::IVec2;
///
/// assert_eq!(
///     global_coord_minor_major(IVec2::new(-1, -1)),
///     (IVec2::new(TILEMESH_LENGTH - 1, TILEMESH_LENGTH - 1), IVec2::new(-1, -1))
/// );
///
/// assert_eq!(
///    global_coord_minor_major(IVec2::new(-TILEMESH_LENGTH, -TILEMESH_LENGTH)),
///    (IVec2::new(0, 0), IVec2::new(-1, -1))
/// );
/// ```
///
/// # Returns
/// - minor coordinate,
/// - major coordinate; mesh grid coordinate
#[must_use]
pub const fn global_coord_minor_major(global_coord: IVec2) -> (IVec2, IVec2) {
    let minor = IVec2::new(
        global_coord.x.rem_euclid(TILEMESH_LENGTH),
        global_coord.y.rem_euclid(TILEMESH_LENGTH),
    );
    let major = IVec2::new(
        global_coord.x.div_euclid(TILEMESH_LENGTH),
        global_coord.y.div_euclid(TILEMESH_LENGTH),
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
    /// # Returns
    /// The index
    fn to_index(self) -> usize;
    /// Converts `self` into a coordinate.
    /// # Returns
    /// The coordinate
    fn to_coord(self) -> IVec2;
    /// Converts `self` into a local position.
    /// # Returns
    /// The local position
    fn to_local(self) -> Vec2;

    /// Converts `self` into a global position.
    /// # Returns
    /// The global position
    fn to_global(self, mesh: &TileMesh) -> Vec2 {
        self.to_local() + mesh.world_position()
    }

    /// Converts `self` into a global coordinate position.
    /// # Returns
    /// The global coordinate position
    fn to_global_coord(self, mesh: &TileMesh) -> IVec2 {
        self.to_coord() + mesh.position * TILEMESH_LENGTH
    }

    /// Converts `self` into an index.
    /// # Returns
    /// The index, [`None`] if out of range
    fn to_index_checked(self) -> Option<usize> {
        let i = self.to_index();

        (i < TILEMESH_AREA as usize).then_some(i)
    }

    /// Converts `self` into a coordinate.
    /// # Returns
    /// The coordinate, [`None`] if out of range
    fn to_coord_checked(self) -> Option<IVec2> {
        let coord = self.to_coord();

        (coord.y >= TILEMESH_LENGTH).then_some(coord)
    }

    /// Converts `self` into a local position.
    /// # Parameters
    /// - `mesh`: the tile mesh
    /// # Returns
    /// The local position, [`None`] if out of range
    fn to_local_checked(self, mesh: &TileMesh) -> Option<Vec2> {
        self.to_global_checked(mesh)
    }

    /// Converts `self` into a global position.
    /// # Parameters
    /// - `mesh`: the tile mesh
    /// # Returns
    /// The global position, [`None`] if out of range
    fn to_global_checked(self, mesh: &TileMesh) -> Option<Vec2> {
        let global = self.to_local() + mesh.world_position();

        if mesh.hitbox().point_intersects(global) {
            Some(global)
        } else {
            None
        }
    }
}

impl TileCoordinate for usize {
    fn to_index(self) -> usize {
        self
    }

    fn to_coord(self) -> IVec2 {
        i_to_vec(self, TILEMESH_LENGTH)
    }

    fn to_local(self) -> Vec2 {
        self.to_coord().to_local()
    }
}

impl TileCoordinate for IVec2 {
    fn to_index(self) -> usize {
        vec_to_i(self, TILEMESH_LENGTH)
    }

    fn to_coord(self) -> IVec2 {
        self
    }

    fn to_local(self) -> Vec2 {
        global_coord_to_global(self)
    }
}

impl TileCoordinate for Vec2 {
    fn to_index(self) -> usize {
        let coord = self.to_coord();
        coord.to_index()
    }

    fn to_coord(self) -> IVec2 {
        global_to_global_coord(self)
    }

    fn to_local(self) -> Vec2 {
        self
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
            Self::CoordOutOfRange => write!(f, "coordinate out of range"),
            Self::InvalidRect => write!(f, "invalid rectangle"),
            Self::TileMeshOverwrite { at } => {
                write!(f, "tile mesh overwrite at {}, {}", at.x, at.y)
            }
        }
    }
}

impl error::Error for TileError {}
