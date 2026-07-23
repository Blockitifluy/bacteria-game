use ultraviolet::{IVec2, Vec2};

use crate::{
    game::GameState,
    sprite::Sprite,
    tile::{manager::TileManager, util::global_to_global_coord},
};

/// A ray with an origin and direction.
/// # Note
/// [`Ray::dir`] isn't normalised; this is because the magititude is how long the raycast will
/// search for.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Ray {
    /// The start point of the ray.
    pub origin: Vec2,
    /// The direction of the ray. The magititude is how long the raycast will search for.
    pub dir: Vec2,
}

impl Ray {
    /// Creates a new [`Ray`].
    /// # Parameter
    /// - `origin`: the start point if the ray.
    /// - `dir`: the direction of the ray.
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn new(origin: Vec2, dir: Vec2) -> Self {
        Self { origin, dir }
    }
}

/// The result of a [`raycast`].
#[derive(Debug, Clone)]
pub struct RayResult<'a> {
    /// The hit target
    pub target: HitTarget<'a>,
    /// Where the ray hit.
    pub hit: Vec2,
    /// The normal of the hit
    pub normal: Vec2,
}

/// The target that [`RayResult`] hits.
#[derive(Debug, Clone)]
pub enum HitTarget<'a> {
    /// A tile with its global coordinate
    Tile(IVec2),
    /// A borrow of a sprite
    Sprite(&'a Sprite<'a>),
}

fn raycast_tile<'a>(ray: Ray, manager: &'a TileManager, results: &mut Vec<RayResult<'a>>) {
    let Ray { origin, dir } = ray;

    let step = if dir.x.abs() >= dir.y.abs() {
        dir.x.abs()
    } else {
        dir.y.abs()
    };

    let mut current = origin;
    let mut i = 0f32;
    #[allow(clippy::while_float)]
    while i <= step {
        let t_coord = global_to_global_coord(current);
        let tile_def = manager.get_tile_def_at_global(t_coord);
        if tile_def.is_some_and(|def| def.is_collidable) {
            results.push(RayResult {
                hit: Vec2::zero(),
                target: HitTarget::Tile(t_coord),
                normal: Vec2::zero(),
            });
            return;
        }
        current += dir / step;
        i += 1f32;
    }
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
pub fn raycast<'a>(ray: Ray, state: &'a GameState) -> Option<RayResult<'a>> {
    let mut results: Vec<RayResult<'a>> = Vec::new();

    // Tile hits
    raycast_tile(ray, &state.tile_manager, &mut results);

    // Sprite hits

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
