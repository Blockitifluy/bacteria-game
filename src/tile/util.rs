use ultraviolet::{IVec2, Vec2};

use crate::tile::{
    atlas::{TILEMESH_AREA, TILEMESH_LENGTH},
    mesh::{TILEMESH_SCALE, TileMesh},
};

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
        if coord.x >= TILEMESH_LENGTH {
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

    fn to_global(&self, _mesh: &TileMesh) -> Option<Vec2> {
        let hitbox = TileMesh::hitbox();

        let coord_f = Vec2::new(self.x as f32, self.y as f32);
        let pos = ((TILEMESH_SCALE * coord_f) / TILEMESH_LENGTH as f32) - hitbox.max;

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

    fn to_coord(&self, _mesh: &TileMesh) -> Option<IVec2> {
        let hitbox = TileMesh::hitbox();

        if !hitbox.point_intersects(*self) {
            return None;
        }

        let coord = (*self + hitbox.max) * (TILEMESH_LENGTH as f32 / TILEMESH_SCALE);
        let coord_i = IVec2::new(coord.x as i32, coord.y as i32);

        Some(coord_i)
    }

    fn to_global(&self, _mesh: &TileMesh) -> Option<Vec2> {
        Some(*self)
    }
}
