use ultraviolet::IVec2;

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
