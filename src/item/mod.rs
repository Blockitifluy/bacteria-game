//! Items that can be equipped and used by the player.

pub mod active;
pub mod def;
pub mod dropped;

pub mod serialize;
pub mod weapon;

/// Prelude exports for [`crate::item`].
pub mod prelude {
    pub use super::{
        active::*,
        def::*,
        dropped::*,
        weapon::{Weapon, WeaponDef},
    };
}
