use bacteria_derive::SpeedCont;
use std::{f32, rc::Rc};
use ultraviolet::Vec2;

use crate::{
    GameContext,
    controller::{BACTERIA_ID, Controller, PLAYER_ID, SpeedCont},
    game::GameState,
    graphics::{Drawable, Texture},
    hitbox::Hitbox,
    raycast::{Ray, raycast_vec},
    sprite::Sprite,
    tile::pathfind::find_path,
};

/// Creates a new _Bacteria_ enemy.
/// # Parameters
/// - `texture`: the texture assigned to the _Bacteria_.
/// # Returns
/// The bacteria controller
#[must_use]
pub fn create_bacteria(texture: Rc<Texture>) -> BacteriaController {
    let start_pos = Vec2::new(-0.5, 0.0);

    let hitbox = Hitbox::from_center(start_pos, Vec2::one() * 0.2);

    let mut sprite = Sprite::new_from_texture(texture);
    sprite.position = start_pos;
    sprite.z_index = 1;
    sprite.scale = Vec2::new(0.3, 0.3);

    BacteriaController {
        max_speed: 0.8,
        current_speed: 0.0,
        acceleration: 1.5,
        since_last_pathfind: 0.0,
        sprite,
        hitbox,
        path: None,
        move_to: None,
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

#[derive(Default)]
struct PathData {
    /// The final goal
    pub to: Vec2,
    /// All the points to the destination
    pub points: Vec<Vec2>,
    /// The current point index
    pub index: usize,
}

/// Controls the player sprite.
#[derive(SpeedCont)]
pub struct BacteriaController {
    /// The maximum walk speed
    pub max_speed: f32,
    /// The acceleration
    pub acceleration: f32,
    /// The sprite
    pub sprite: Sprite,
    /// When [`Some`], it moving to a destination, else it is not moving
    pub move_to: Option<Vec2>,

    since_last_pathfind: f64,
    path: Option<PathData>,
    current_speed: f32,
    hitbox: Hitbox,
}

impl BacteriaController {
    const PATHFIND_COOLDOWN: f64 = 0.25;

    /// Sets a pathfinding goal to `to`.
    /// # Parameters
    /// - `to`: the goal / final destination,
    /// - `context`: the game context
    /// # Returns
    /// Returns `true`, if a path had been found, else if `false` then no path had been found.
    pub fn pathfind(&mut self, to: Vec2, state: &GameState) -> bool {
        if let Some(last_path) = &self.path
            && last_path.to == to
        {
            return true;
        }

        let dir = to - self.position();
        let mut ray = Ray::new(self.position(), dir);
        ray.hit_controllers = false;

        if raycast_vec(ray, state).is_empty() {
            self.path = Some(PathData {
                to,
                points: vec![to],
                index: 0,
            });
            return true;
        }

        let Some(points) = find_path(self.sprite.position, to, &state.tile_manager) else {
            return false;
        };

        self.path = Some(PathData {
            to,
            points,
            index: 0,
        });
        true
    }

    fn move_to_goal(&mut self, delta: f32) -> GoalState {
        const AT_GOAL_MARGIN: f32 = 0.05;

        let Some(move_goal) = self.move_to else {
            return GoalState::NotMoving;
        };

        let current_position = self.position();

        // Movement
        let dir = (move_goal - current_position).normalized();
        self.accelerate(dir, delta);

        let move_change = dir * self.current_speed * delta;
        self.set_position(current_position + move_change);

        // Stop moving if at goal
        let goal_mag = (move_goal - self.sprite.position).mag_sq();

        if goal_mag <= AT_GOAL_MARGIN * AT_GOAL_MARGIN {
            self.move_to = None;
            GoalState::ReachedGoal
        } else {
            GoalState::Moving
        }
    }

    fn move_to_pathfind(&mut self, delta: f32) {
        if let Some(path) = &mut self.path {
            match path.points.get(path.index) {
                Some(&point) => {
                    self.move_to = Some(point);
                }
                None => self.path = None, // Out of range
            }
        }

        if self.move_to_goal(delta) == GoalState::ReachedGoal
            && let Some(path) = self.path.as_mut()
        {
            path.index += 1;
        }
    }
}

impl Controller for BacteriaController {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        if let Some(player_con) = state.controllers.get_mut(&PLAYER_ID) {
            let pos = player_con.position();

            if context.current_time - self.since_last_pathfind >= Self::PATHFIND_COOLDOWN {
                self.pathfind(pos, &state);
                self.since_last_pathfind = context.current_time;
            }
        };

        self.move_to_pathfind(context.delta as f32);
    }

    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
        self.hitbox.set_center(self.sprite.position);
    }

    fn position(&self) -> Vec2 {
        self.sprite.position
    }

    fn id(&self) -> super::ControllerID {
        BACTERIA_ID
    }

    fn hitbox(&self) -> Option<&Hitbox> {
        Some(&self.hitbox)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_mut_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl Drawable for BacteriaController {
    fn draw(&self, shader: &crate::graphics::Shader) {
        self.sprite.draw(shader);
    }
}
