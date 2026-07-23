use ultraviolet::Vec2;

use crate::{GameContext, GameState, graphics::Drawable};

fn bool_to_f32(x: bool) -> f32 {
    i32::from(x) as f32
}

/// A helper struct for computing movement from 2 axes.
#[derive(Default)]
pub struct MoveDir {
    /// Is moving forwards
    pub forward: bool,
    /// Is moving backwards
    pub backward: bool,
    /// Is moving rightwards
    pub right: bool,
    /// Is moving leftwards
    pub left: bool,
}

impl MoveDir {
    /// The x direction.
    ///
    /// If both directions ([`MoveDir::left`] and [`MoveDir::right`]) are pressed, then it returns
    /// `0.0`.
    /// # Returns
    /// x direction
    #[must_use]
    pub fn total_forward(&self) -> f32 {
        bool_to_f32(self.forward) - bool_to_f32(self.backward)
    }

    /// The y direction.
    ///
    /// If both directions ([`MoveDir::backward`] and [`MoveDir::forward`]) are pressed, then it returns
    /// `0.0`.
    /// # Returns
    /// x direction
    #[must_use]
    pub fn total_right(&self) -> f32 {
        bool_to_f32(self.right) - bool_to_f32(self.left)
    }

    /// The movement direction.
    /// # Returns
    /// movement direction normalized
    #[must_use]
    pub fn total_direction(&self) -> Vec2 {
        let dir = self.total_direction_unnormalized();
        if dir == Vec2::zero() {
            Vec2::zero()
        } else {
            dir.normalized()
        }
    }

    /// The unnormalised movement direction.
    /// # Returns
    /// movement direction unnormalized
    #[must_use]
    pub fn total_direction_unnormalized(&self) -> Vec2 {
        Vec2::new(self.total_right(), self.total_forward())
    }
}

/// The controller key for the Player Controller.
pub const PLAYER_ID: u32 = 0;
/// The controller key for the Bacteria Controller.
pub const BACTERIA_ID: u32 = 1;

/// A controller that updates every frame.
pub trait Controller
where
    Self: Drawable,
{
    /// Updates the controller.
    /// # Parameters
    /// - `context`: the unmutable game context
    fn update(&mut self, context: &GameContext, state: &mut GameState);

    /// Sets the position of the [`Controller`].
    /// # Parameters
    /// - `new`: the new position that the [`Controller`] is set to
    fn set_position(&mut self, new: Vec2);

    /// The position of the [`Controller`].
    fn position(&self) -> Vec2;
}

/// Handles the speed of a [`Controller`].
/// # Generics
/// Requires `Self` to implement [`Controller`].
pub trait SpeedCont
where
    Self: Controller,
{
    /// Accelerates the controller.
    /// # Parameters
    /// - `dir`: the direction of movement,
    /// - `f_delta`: the delta
    fn accelerate(&mut self, dir: Vec2, f_delta: f32);
    /// Gets the current speed.
    /// # Returns
    /// The current speed
    fn current_speed(&self) -> f32;
}
