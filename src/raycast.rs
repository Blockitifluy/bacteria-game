use ultraviolet::{IVec2, Vec2};

use crate::{
    controller::ControllerID,
    game::GameState,
    hitbox::Hitbox,
    tile::{
        manager::TileManager,
        mesh::TileMesh,
        util::{global_coord_to_global, global_to_global_coord},
    },
};

/// A ray with an origin and direction.
/// # Note
/// [`Ray::dir`] isn't normalised; this is because the magititude is how long the raycast will
/// search for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    /// The start point of the ray.
    pub origin: Vec2,
    /// The direction of the ray. The magititude is how long the raycast will search for.
    pub dir: Vec2,
    /// Can the ray hit controllers.
    pub hit_controllers: bool,
    /// Can the ray hit tiles.
    pub hit_tiles: bool,
}

impl Ray {
    /// Creates a new [`Ray`].
    /// # Parameter
    /// - `origin`: the start point if the ray.
    /// - `dir`: the direction of the ray.
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new(origin: Vec2, dir: Vec2) -> Self {
        Self {
            origin,
            dir,
            ..Default::default()
        }
    }
}

impl Default for Ray {
    fn default() -> Self {
        Self {
            origin: Vec2::zero(),
            dir: Vec2::zero(),
            hit_controllers: true,
            hit_tiles: true,
        }
    }
}

/// The result of a [`raycast`].
#[derive(Clone, Debug)]
pub struct RayResult {
    /// The hit target
    pub target: RayTarget,
    /// Where the ray hit.
    pub hit: Vec2,
}

/// The target that [`Ray`] hits.
#[derive(Clone, Copy, Debug)]
pub enum RayTarget {
    /// A tile with its global coordinate
    Tile(IVec2),
    /// The ID of a controller
    Controller(ControllerID),
}

#[must_use]
fn raycast_tile(ray: Ray, manager: &TileManager) -> Option<RayResult> {
    let Ray { origin, dir, .. } = ray;

    let step = if dir.x.abs() >= dir.y.abs() {
        dir.x.abs()
    } else {
        dir.y.abs()
    };

    let delta = dir / step;

    let mut current = origin;
    let mut i = 0f32;
    #[allow(clippy::while_float)]
    while i <= step {
        let t_coord = global_to_global_coord(current);
        let tile_def = manager.get_tile_def_at_global(t_coord);

        if tile_def.is_some_and(|def| def.is_collidable) {
            let hitbox =
                Hitbox::from_size(global_coord_to_global(t_coord), TileMesh::size_of_tile());
            return Some(RayResult {
                hit: hitbox.intersects_ray(ray).unwrap(),
                target: RayTarget::Tile(t_coord),
            });
        }

        current += delta;
        i += 1f32;
    }

    None
}

/// Raycasting.
///
/// Can hit either `tile`s or [`Sprite`]s.
/// # Parameters
/// - `ray`: a ray,
/// - `state`: the current state of the game
/// # Returns
/// [`None`], or when the ray hits something [`RayResult`], which is either [`HitTarget::Tile`] or
/// [`HitTarget::Sprite`].
#[must_use]
pub fn raycast<'a>(ray: Ray, state: &'a GameState<'a>) -> Option<RayResult> {
    let mut results: Vec<RayResult> = Vec::new();

    // Tile hits
    if ray.hit_tiles
        && let Some(target) = raycast_tile(ray, &state.tile_manager)
    {
        results.push(target);
    }

    // Sprite hits
    if ray.hit_controllers {
        for controller in state.controllers.values() {
            let Some(hitbox) = controller.hitbox() else {
                continue;
            };

            let Some(hit) = hitbox.intersects_ray(ray) else {
                continue;
            };

            results.push(RayResult {
                target: RayTarget::Controller(controller.id()),
                hit,
            });
        }
    }

    let mut closest_index: Option<usize> = None;
    let mut distance = f32::MAX;
    for (i, res) in results.iter().enumerate() {
        let current_distance = res.hit.mag_sq();
        if current_distance < distance {
            closest_index = Some(i);
            distance = current_distance;
        }
    }

    closest_index.map(|i| results[i].clone())
}
