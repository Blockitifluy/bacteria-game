//! Defines hitboxes / Axis Aligned Bounding Boxes (AABB) used for collisions.
use ultraviolet::Vec2;

use crate::physics::raycast::Ray;

/// An AABB (axis aligned bounding box) used for collision
///
/// This has a limitation of lack of rotation.
#[derive(Debug, Default, Clone, Copy)]
pub struct Hitbox {
    /// The min point or top-left position
    pub min: Vec2,
    /// The max point
    pub max: Vec2,
}

impl Hitbox {
    /// Creates a new [`Hitbox`].
    /// # Parameters
    /// - `min`: the min point or top-left position,
    /// - `max`: the max point
    /// # Note
    /// If `min > max`, then min and max are swapped.
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new(min: Vec2, max: Vec2) -> Self {
        if min.min_by_component(max) == min {
            Self { min, max }
        } else {
            Self { min: max, max: min }
        }
    }

    /// Creates a new [`Hitbox`] from a position and size.
    /// # Parameters
    /// - `pos`: the position,
    /// - `size`: the size
    /// # Returns
    /// `self`
    #[must_use]
    pub fn from_size(pos: Vec2, size: Vec2) -> Self {
        Self::new(pos, pos + size)
    }

    /// Creates a new [`Hitbox`] from a `pos` and `size`.
    /// # Parameters
    /// - `pos`: the position,
    /// - `size`: the centered size
    /// # Returns
    /// `self`
    #[must_use]
    pub fn from_center(pos: Vec2, size: Vec2) -> Self {
        Self {
            min: pos - size / 2.0,
            max: pos + size / 2.0,
        }
    }

    /// Expands `self` by other.
    /// # Parameters
    /// - `other`: the [`Hitbox`] that `self` expands by.
    pub fn expand(&mut self, other: &Self) {
        self.min = self.min.min_by_component(other.min);
        self.max = self.max.max_by_component(other.max);
    }

    /// Creates a [`Hitbox`] that is `self` expanded by other.
    /// # Parameters
    /// - `other`: the [`Hitbox`] that `self` expands by.
    /// # Returns
    /// Copy expanded
    #[must_use]
    pub fn expanded(self, other: &Self) -> Self {
        let mut expanded = self;
        expanded.expand(other);
        expanded
    }

    /// The center of `self`.
    #[must_use]
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) / 2.0
    }

    /// Sets the center of `self`.
    /// # Parameters
    /// - `center`: the new center
    pub fn set_center(&mut self, center: Vec2) {
        let size = self.size();
        self.min = center - size / 2.0;
        self.max = center + size / 2.0;
    }

    /// Creates a [`Hitbox`] that is `self` centered at `center`
    /// # Parameters
    /// - `center`: the new center
    /// # Returns
    /// The centered [`Hitbox`]
    #[must_use]
    pub fn centered(self, center: Vec2) -> Self {
        let mut hit = self;
        hit.set_center(center);
        hit
    }

    /// The size of `self`
    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    /// Creates a [`Hitbox`] that is sized to `size`.
    /// # Parameters
    /// - `size`: the new size
    /// # Returns
    /// The sized [`Hitbox`]
    #[must_use]
    pub fn sized(self, size: Vec2) -> Self {
        let mut hit = self;
        hit.set_size(size);
        hit
    }

    /// The area of `self`'s size.
    /// # Returns
    /// The area
    #[must_use]
    pub fn area(&self) -> f32 {
        let size = self.size();
        size.x * size.y
    }

    /// Creates a [`Hitbox`] that is positioned at `pos`.
    /// # Parameters
    /// - `pos`: the new position
    /// # Returns
    /// The positioned [`Hitbox`]
    #[must_use]
    pub fn positioned(self, pos: Vec2) -> Self {
        let mut hit = self;
        hit.set_position(pos);
        hit
    }

    /// Sets the position of `self`.
    /// # Parameters
    /// - `pos`: the new position
    pub fn set_position(&mut self, pos: Vec2) {
        let size = self.size();
        self.min = pos;
        self.max = pos + size;
    }

    /// Sets the size of `self`.
    ///
    /// To keep the center of `self`, then use [`Self::set_centered_size`].
    /// # Parameters
    /// - `size`: the new size
    pub fn set_size(&mut self, size: Vec2) {
        self.max = self.min + size;
    }

    /// Sets the size of `self`, and centers `self`.
    /// # Parameters
    /// - `size`: the new size
    pub fn set_centered_size(&mut self, size: Vec2) {
        let center = self.center();
        self.min = center - size / 2.0;
        self.max = center + size / 2.0;
    }

    /// Creates a [`Hitbox`] that is centered and sized to `size`.
    /// # Parameters
    /// - `size`: the new position
    /// # Returns
    /// The centered size [`Hitbox`]
    #[must_use]
    pub fn centered_size(self, size: Vec2) -> Self {
        let mut hit = self;
        hit.set_centered_size(size);
        hit
    }

    /// Is `point` intersecting `self`.
    /// # Parameters
    /// - `point`: a point
    /// # Returns
    /// Is intersecting
    #[must_use]
    pub fn point_intersects(&self, point: Vec2) -> bool {
        self.min.x <= point.x
            && point.x <= self.max.x
            && self.min.y <= point.y
            && point.y <= self.max.y
    }

    /// Gets the corners of `self`, in the order:
    /// - top-left,
    /// - top-right,
    /// - bottom-left,
    /// - bottom-right
    /// # Returns
    /// An array of corners
    #[must_use]
    pub fn corners(&self) -> [Vec2; 4] {
        let size = self.size();
        [
            self.min,
            self.min + Vec2::new(size.x, 0.0),
            self.min + Vec2::new(0.0, size.y),
            self.max,
        ]
    }

    /// Is `other` intersecting `self`.
    /// # Parameters
    /// - `other`: the other hitbox
    /// # Note
    /// This still works if `self` and `other` is swapped.
    /// # Returns
    /// Is intersecting
    #[must_use]
    pub fn hitbox_intersects(&self, other: &Self) -> bool {
        self.priv_intersects(other) || other.priv_intersects(self)
    }

    fn priv_intersects(&self, other: &Self) -> bool {
        let corners = other.corners();

        for crn in corners {
            let intersecting = self.point_intersects(crn);
            if intersecting {
                return true;
            }
        }
        false
    }

    /// Checks if any `hitboxes` intersects with `self`.
    /// # Parameters
    /// - `hitboxes`: the hitboxes to be checked for intersection
    /// # Returns
    /// The intersecting [`Hitbox`]s.
    #[must_use]
    pub fn is_intersecting_any_hitbox(&self, hitboxes: &[Self]) -> Vec<Self> {
        hitboxes
            .iter()
            .copied()
            .filter(|hit| hit.hitbox_intersects(self))
            .collect()
    }

    /// Gets the point where the [`Ray`] intersects with `self`.
    /// # Parameters
    /// - `ray`
    /// # Returns
    /// [`None`], if it doesn't intersects with `self`, else
    #[must_use]
    pub fn intersects_ray(self, ray: Ray) -> Option<Vec2> {
        // credits: https://gamedev.stackexchange.com/questions/207789/ray-square-intersection-where-the-ray-always-lies-on-the-interior-of-the-square
        let Ray { origin, dir, .. } = ray;
        let Self { max, min } = self;

        let limit = Vec2::new(
            if dir.x >= 0.0 { max.x } else { min.x },
            if dir.y >= 0.0 { max.y } else { min.y },
        );

        let from_limit = limit - origin;
        let time_to_limit = from_limit / dir;

        let t = time_to_limit.component_min();

        if t >= 0.0 {
            Some(origin + dir * t)
        } else {
            None
        }
    }
}
