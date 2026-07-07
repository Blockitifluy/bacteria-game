use ultraviolet::Vec2;

/// An axis aligned box used for collision
pub struct Hitbox {
    /// The min point or top-left position
    pub min: Vec2,
    /// The max point
    pub max: Vec2,
}

impl Hitbox {
    /// Creates a new Hitbox.
    /// # Parameters
    /// - `min`: the min point or top-left position,
    /// - `max`: the max point
    /// # Returns
    /// Returns [`Some`], if `min <= max`.
    #[must_use]
    pub fn new(min: Vec2, max: Vec2) -> Option<Self> {
        if min.min_by_component(max) != min {
            return None;
        }

        Some(Self { min, max })
    }

    /// The center of `self`.
    #[must_use]
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) / 2.0
    }

    /// The size of `self`
    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.max - self.min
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

    /// Is `other` intersecting `self`.
    /// # Parameters
    /// - `other`: the other hitbox
    /// # Note
    /// This should still work if `self` and `other` is swapped.
    /// # Returns
    /// Is intersecting
    #[must_use]
    pub fn hitbox_intersects(&self, other: &Self) -> bool {
        let size = other.size();

        let corner0 = other.min;
        let corner1 = other.min + Vec2::new(size.x, 0.0);
        let corner2 = other.min + Vec2::new(0.0, size.y);
        let corner3 = other.max;

        self.point_intersects(corner0)
            || self.point_intersects(corner1)
            || self.point_intersects(corner2)
            || self.point_intersects(corner3)
    }
}
