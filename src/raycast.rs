//! Raycast between tiles and spite's hitboxes.
use ultraviolet::{IVec2, Vec2};

use crate::{
    controller::ControllerID,
    game::GameState,
    hitbox::Hitbox,
    tile::{
        atlas::TILEMESH_LENGTH_F,
        def::TileDef,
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
    /// Ignores this [`ControllerID`]
    pub ignore: Option<ControllerID>,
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
            dir: Vec2::unit_y(),
            hit_controllers: true,
            hit_tiles: true,
            ignore: None,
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

impl RayTarget {
    /// Unwraps [`RayTarget::Tile`] from `self`.
    /// # Panics
    /// Panickes when self is not a [`RayTarget::Tile`].
    #[must_use]
    #[inline]
    pub const fn unwrap_tile(self) -> IVec2 {
        let Self::Tile(tile) = self else {
            panic!("not tile");
        };
        tile
    }

    /// Unwraps [`RayTarget::Controller`] from `self`.
    /// # Panics
    /// Panickes when self is not a [`RayTarget::Controller`].
    #[must_use]
    #[inline]
    pub const fn unwrap_controller(self) -> ControllerID {
        let Self::Controller(id) = self else {
            panic!("not controller");
        };
        id
    }

    /// Is `self` a [`RayTarget::Tile`].
    #[must_use]
    #[inline]
    pub const fn is_tile(&self) -> bool {
        matches!(self, Self::Tile(_))
    }

    /// Is `self` a [`RayTarget::Controller`].
    #[must_use]
    #[inline]
    pub const fn is_controller(&self) -> bool {
        matches!(self, Self::Controller(_))
    }
}

/// Does the raycast hit a tile. Doesn't care about where it hits.
#[must_use]
pub fn raycast_does_hit_tile<HitCheck>(ray: Ray, manager: &TileManager, hit_check: HitCheck) -> bool
where
    HitCheck: Fn(&TileDef, Vec2) -> bool,
{
    let Ray { origin, dir, .. } = ray;

    let step = if dir.x.abs() >= dir.y.abs() {
        dir.x.abs()
    } else {
        dir.y.abs()
    } * TILEMESH_LENGTH_F
        * 2.0;

    let delta = Vec2::new(dir.x, dir.y) / step;

    let mut current = origin;
    let mut i = 0.0;
    #[allow(clippy::while_float)]
    while i <= step {
        let t_coord = global_to_global_coord(current);
        let tile_def = manager.get_tile_def_at_global(t_coord);

        if tile_def.is_some_and(|h| hit_check(h, current)) {
            return true;
        }

        current += delta;
        i += 1.0;
    }

    false
}

/// Raycasting, but for only tiles.
/// # Parameters
/// - `ray`,
/// - `manager`: the tile manager
/// # Example
/// ```ignore
/// use crate::{raycast::Ray, tile::{manager::TileManager, util::global_coord_minor_major};
///
/// let manager: TileManager = todo!();
/// let ray = Ray::new(Vec2::zero(), Vec2::unit_y());
///
/// match raycast_tile(ray, &manager) {
///     Some(ray) if let RayTarget::Tile(tile) = ray.target => {
///         let (minor, major) = global_coord_minor_major(tile);
///         println!("{minor} {major}");
///     },
///     None => println!("ray hit nothing"),
///     _ => unreachable!(),
/// }
/// ```
/// # Note
/// This function doesn't care if [`Ray::hit_tiles`] is `false` or `true`.
#[must_use]
pub fn raycast_tile<HitCheck>(
    ray: Ray,
    manager: &TileManager,
    hit_check: HitCheck,
) -> Option<RayResult>
where
    HitCheck: Fn(&TileDef, Vec2) -> bool,
{
    let Ray { origin, dir, .. } = ray;

    let step = if dir.x.abs() >= dir.y.abs() {
        dir.x.abs()
    } else {
        dir.y.abs()
    } * TILEMESH_LENGTH_F
        * 2.0;

    let delta = Vec2::new(dir.x, dir.y) / step;

    let mut current = origin;
    let mut i = 0.0;
    #[allow(clippy::while_float)]
    while i <= step {
        let t_coord = global_to_global_coord(current);
        let tile_def = manager.get_tile_def_at_global(t_coord);

        if tile_def.is_some_and(|h| hit_check(h, current)) {
            let hitbox =
                Hitbox::from_size(global_coord_to_global(t_coord), TileMesh::size_of_tile());
            let intersection = hitbox.intersects_ray(ray)?;
            return Some(RayResult {
                hit: intersection,
                target: RayTarget::Tile(t_coord),
            });
        }

        current += delta;
        i += 1.0;
    }

    None
}

/// Gets all hits that the `ray` (unsorted).
/// # Parameters
/// - `ray`,
/// - `state`: the game state
/// # Returns
/// All the [`RayResult`]s unsorted.
#[must_use]
pub fn raycast_vec_unsorted(ray: Ray, state: &GameState) -> Vec<RayResult> {
    let mut results: Vec<RayResult> = Vec::with_capacity(4);

    // Tile hits
    if ray.hit_tiles
        && let Some(target) = raycast_tile(ray, &state.map.tile_manager, |def, _| def.is_collidable)
    {
        results.push(target);
    }

    // Sprite hits
    if ray.hit_controllers {
        for controller in state.get_controllers() {
            if Some(controller.id()) == ray.ignore {
                continue;
            }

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

    results
}

/// Gets all hits that the `ray`.
/// # Parameters
/// - `ray`,
/// - `state`: the game state
/// # Returns
/// All the [`RayResult`]s.
#[must_use]
pub fn raycast_vec(ray: Ray, state: &GameState) -> Vec<RayResult> {
    let mut results = raycast_vec_unsorted(ray, state);

    results.sort_by(|a, b| {
        let a_mag = (a.hit - ray.origin).mag_sq();
        let b_mag = (b.hit - ray.origin).mag_sq();

        a_mag.total_cmp(&b_mag)
    });
    results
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
pub fn raycast(ray: Ray, state: &GameState) -> Option<RayResult> {
    let results = raycast_vec_unsorted(ray, state);

    let mut closest_index: Option<usize> = None;
    let mut distance = f32::MAX;
    for (i, res) in results.iter().enumerate() {
        let current_distance = (res.hit - ray.origin).mag_sq();
        if current_distance < distance {
            closest_index = Some(i);
            distance = current_distance;
        }
    }

    closest_index.map(|i| results[i].clone())
}
