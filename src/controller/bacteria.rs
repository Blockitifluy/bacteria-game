use ultraviolet::Vec2;

use crate::{
    GameContext,
    controller::{Controller, SpeedCont},
    graphics::{Drawable, Texture},
    sprite::Sprite,
};

/// Creates a new _Bacteria_ enemy.
/// # Parameters
/// - `texture`: the texture assigned to the _Bacteria_.
/// # Returns
/// The bacteria controller
#[must_use]
pub fn create_bacteria(texture: &Texture) -> BacteriaController<'_> {
    let mut sprite = Sprite::new_from_texture(texture);
    sprite.scale = Vec2::new(0.2, 0.2);

    BacteriaController {
        max_speed: 1.1,
        current_speed: 0.0,
        acceleration: 1.5,
        sprite,
        move_goal: None,
    }
}

/// Status on reaching a [`BacteriaController::move_goal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalState {
    /// AI is on it's way to the [`BacteriaController::move_goal`].
    Moving,
    /// AI is not moving to a goal.
    NotMoving,
    /// AI has reached its goal.
    ReachedGoal,
}

/// Controls the player sprite.
pub struct BacteriaController<'a> {
    /// The maximum walk speed
    pub max_speed: f32,
    /// The acceleration
    pub acceleration: f32,
    /// The sprite
    pub sprite: Sprite<'a>,
    /// When [`Some`], it moving to a destination.
    /// Else, it is not moving
    pub move_goal: Option<Vec2>,
    current_speed: f32,
}

impl BacteriaController<'_> {
    fn move_to_goal(&mut self, context: &GameContext) -> GoalState {
        let Some(move_goal) = self.move_goal else {
            return GoalState::NotMoving;
        };

        let f_delta = context.delta as f32;

        // Movement
        let dir = (move_goal - self.sprite.position).normalized();
        self.accelerate(dir, f_delta);

        let move_change = dir * self.current_speed * f_delta;
        self.sprite.position += move_change;

        // Stop moving if at goal
        let goal_mag = (move_goal - self.sprite.position).mag_sq();

        const AT_GOAL_MARGIN: f32 = 0.1;
        if goal_mag < AT_GOAL_MARGIN.powi(2) {
            self.move_goal = None;
            GoalState::ReachedGoal
        } else {
            GoalState::Moving
        }
    }
}

impl Controller for BacteriaController<'_> {
    fn update(&mut self, context: &GameContext) {
        if GoalState::ReachedGoal == self.move_to_goal(context) {
            println!("bacteria has reached goal");
        }
    }
}

impl Drawable for BacteriaController<'_> {
    fn draw(&self, shader: &crate::graphics::Shader) {
        self.sprite.draw(shader);
    }
}

speed_cont_impl!(BacteriaController<'_>);
