//! Unit of measurement for graphical user interfaces.
//!
//! [`UDim::scale`] depends on the scale of the viewport, whereas [`UDim::offset`] is the pixel
//! offset after the [`UDim::scale`] has been applied.
use std::ops::{Add, Neg, Sub};

use ultraviolet::{IVec2, UVec2, Vec2};

/// Unit of measurement for graphical user interfaces.
///
/// This struct represents an axis.
#[derive(Clone, Copy, Debug, Default)]
pub struct UDim {
    /// UI scaled on the viewport. A value usually between [0,1].
    pub scale: f32,
    /// The pixels offset.
    pub offset: i32,
}

impl UDim {
    /// Creates a new [`UDim`] with a `scale` and `offset`.
    /// # Parameters
    /// - `scale`: scale on viewport,
    /// - `offset`: pixel offset
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn new(scale: f32, offset: i32) -> Self {
        Self { scale, offset }
    }

    /// Creates a new [`UDim`] with a `scale`.
    /// # Parameters
    /// - `scale`: scale on viewport
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn from_scale(scale: f32) -> Self {
        Self { scale, offset: 0 }
    }

    /// Creates a new [`UDim`] with an `offset`.
    /// # Parameters
    /// - `offset`: pixel offset
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn from_offset(offset: i32) -> Self {
        Self { scale: 0.0, offset }
    }

    /// `self` scaled on the screen.
    #[must_use]
    pub const fn absolute_axis(&self, screen_axis: i32) -> i32 {
        (screen_axis as f32 * self.scale) as i32 + self.offset
    }

    /// `self` scaled on the viewport.
    #[must_use]
    pub const fn absolute_axis_viewport(&self, screen_axis: f32) -> f32 {
        self.scale + self.offset as f32 / screen_axis
    }
}

impl Add<Self> for UDim {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            offset: self.offset + rhs.offset,
            scale: self.scale + rhs.scale,
        }
    }
}

impl Sub<Self> for UDim {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            offset: self.offset - rhs.offset,
            scale: self.scale - rhs.scale,
        }
    }
}

impl Neg for UDim {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            offset: -self.offset,
            scale: -self.scale,
        }
    }
}

/// Unit of measurement for graphical user interfaces.
///
/// [`UDim::scale`] depends on the scale of the viewport, whereas [`UDim::offset`] is the pixel
/// offset after the [`UDim::scale`] has been applied.
#[derive(Clone, Copy, Debug, Default)]
pub struct UDim2 {
    /// x axis
    pub x: UDim,
    /// y axis
    pub y: UDim,
}

impl UDim2 {
    /// Creates a new [`UDim2`] with a scale and an offset for both axes.
    /// # Parameters
    /// - `x_scale`: scale on the x axis
    /// - `x_offset`: offset on the x axis
    /// - `y_scale`: scale on the y axis
    /// - `y_offset`: offset on the y axis
    /// # Notes
    /// It is suggested to use other constructors like: [`Self::from_scale`], [`Self::from_offset`]
    /// and [`Self::from_udim`].
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn new(x_scale: f32, x_offset: i32, y_scale: f32, y_offset: i32) -> Self {
        Self {
            x: UDim::new(x_scale, x_offset),
            y: UDim::new(y_scale, y_offset),
        }
    }

    /// Creates a new [`UDim2`] with a scale set on the two axes.
    /// # Parameters
    /// - `x`: scale on the x axis,
    /// - `y`: scale on the y axis
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn from_scale(x: f32, y: f32) -> Self {
        Self {
            x: UDim::from_scale(x),
            y: UDim::from_scale(y),
        }
    }

    /// Creates a new [`UDim2`] with an offset set on the two axes.
    /// # Parameters
    /// - `x`: offset on the x axis,
    /// - `y`: offset on the y axis
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn from_offset(x: i32, y: i32) -> Self {
        Self {
            x: UDim::from_offset(x),
            y: UDim::from_offset(y),
        }
    }

    /// Creates a new [`UDim2`] with two [`UDim`]s.
    /// # Parameters
    /// - `x`: [`UDim`] set on the x axis,
    /// - `y`: [`UDim`] set on the y axis
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn from_udim(x: UDim, y: UDim) -> Self {
        Self { x, y }
    }

    /// `self` scaled on the screen.
    #[must_use]
    pub const fn absolute_size(&self, screen_size: UVec2) -> IVec2 {
        IVec2 {
            x: self.x.absolute_axis(screen_size.x as i32),
            y: self.y.absolute_axis(screen_size.y as i32),
        }
    }

    /// `self` scaled on the viewport.
    #[must_use]
    pub const fn absolute_size_viewport(&self, screen_size: UVec2) -> Vec2 {
        Vec2 {
            x: self.x.absolute_axis_viewport(screen_size.x as f32),
            y: self.y.absolute_axis_viewport(screen_size.y as f32),
        }
    }
}

impl Add<Self> for UDim2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub<Self> for UDim2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Neg for UDim2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}
