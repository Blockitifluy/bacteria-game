//! Handling collision systems and raycasting.

pub use hitbox::Hitbox;

mod hitbox;
pub mod raycast;
/// Prelude exports for [`crate::physics`].
pub mod prelude {
    pub use super::{
        hitbox::Hitbox,
        raycast::{Ray, RayResult, RayTarget, raycast, raycast_vec},
    };
}
