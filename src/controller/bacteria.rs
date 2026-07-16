use ultraviolet::Vec2;

use crate::{
    GameContext,
    controller::{Controller, SpeedCont},
    graphics::{Drawable, Texture},
    hitbox::Hitbox,
    sprite::Sprite,
};

/// Creates a new _Bacteria_ enemy.
/// # Parameters
/// - `texture`: the texture assigned to the _Bacteria_.
/// # Returns
/// The bacteria controller
#[must_use]
pub fn create_bacteria(texture: &Texture) -> BacteriaController<'_> {
    let start_pos = Vec2::new(-1.5, 0.0);

    let hitbox = Hitbox::from_center(start_pos, Vec2::one() * 0.125);

    let mut sprite = Sprite::new_from_texture(texture);
    sprite.position = start_pos;
    sprite.scale = Vec2::new(0.2, 0.2);

    BacteriaController {
        max_speed: 1.1,
        current_speed: 0.0,
        acceleration: 1.5,
        hitbox,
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
    hitbox: Hitbox,
    current_speed: f32,
}

impl BacteriaController<'_> {
    fn move_to_goal(&mut self, context: &GameContext) -> GoalState {
        const AT_GOAL_MARGIN: f32 = 0.1;

        let Some(move_goal) = self.move_goal else {
            return GoalState::NotMoving;
        };

        let f_delta = context.delta as f32;

        // Movement
        let dir = (move_goal - self.sprite.position).normalized();
        self.accelerate(dir, f_delta);

        let move_change = dir * self.current_speed * f_delta;
        self.move_and_slide(context, move_change);

        // Stop moving if at goal
        let goal_mag = (move_goal - self.sprite.position).mag_sq();

        if goal_mag < AT_GOAL_MARGIN * AT_GOAL_MARGIN {
            self.move_goal = None;
            GoalState::ReachedGoal
        } else {
            GoalState::Moving
        }
    }

    fn move_and_slide(&mut self, context: &GameContext, move_dir: Vec2) {
        let mut moved_hit = self
            .hitbox
            .centered(self.sprite.position + Vec2::new(move_dir.x, 0.0));
        if context.tilemesh.is_colliding(&moved_hit).is_none() {
            self.set_position(self.sprite.position + Vec2::new(move_dir.x, 0.0));
        }

        moved_hit.set_center(self.sprite.position + Vec2::new(0.0, move_dir.y));
        if context.tilemesh.is_colliding(&moved_hit).is_none() {
            self.set_position(self.sprite.position + Vec2::new(0.0, move_dir.y));
        }
    }
}

impl Controller for BacteriaController<'_> {
    fn update(&mut self, context: &GameContext) {
        if GoalState::ReachedGoal == self.move_to_goal(context) {
            println!("bacteria has reached goal");
        }
    }

    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
        self.hitbox.set_center(self.sprite.position);
    }
}

impl Drawable for BacteriaController<'_> {
    fn draw(&self, shader: &crate::graphics::Shader) {
        self.sprite.draw(shader);
    }
}

speed_cont_impl!(BacteriaController<'_>);
