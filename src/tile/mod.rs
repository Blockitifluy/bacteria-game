//! Tile mesh related module
pub mod atlas;
pub mod def;
pub mod manager;
pub mod mesh;
pub mod pathfind;
pub mod util;

/// Prelude exports for [`crate::tile`].
pub mod prelude {
    pub use super::{
        atlas::*,
        def::TileDef,
        manager::TileManager,
        mesh::{TILEMESH_SCALE, TileMesh},
        util::{
            TileCoordinate, TileError, global_coord_minor_major, global_coord_to_global,
            global_to_global_coord, i_to_vec, i_to_xy, vec_to_i, xy_to_i,
        },
    };
}
