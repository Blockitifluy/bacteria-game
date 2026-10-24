//! Module relating controlling [`Sprite`]s
use crate::{
    GameContext, GameState,
    graphics::Drawable,
    hitbox::Hitbox,
    raycast::{Ray, raycast_vec},
    tile::{manager::TileManager, pathfind::find_path},
};
use serde::{Deserialize, Serialize};
use std::{any::Any, fmt};
use ultraviolet::Vec2;

pub mod bacteria;
pub mod player;

/// The ID of a [`Controller`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControllerID {
    /// The controller key for the [`super::player::PlayerController`].
    Player,
    /// The controller key for the [`super::bacteria::BacteriaController`].
    Bacteria,
    /// The controller key for the [`crate::map::editor::director::Director`].
    Director,
    /// The controller key for a [`crate::item::DroppedItem`] with an inner id.
    DroppedItem(u32),
    /// The controller key for a [`crate::graphics::particle::Emitter`] with an inner id.
    ParticleEmitter(u32),
}

impl ControllerID {
    /// Is `self` a [`Self::Player`].
    #[must_use]
    pub const fn is_player(self) -> bool {
        matches!(self, Self::Player)
    }

    /// Is `self` a [`Self::Bacteria`].
    #[must_use]
    pub const fn is_bacteria(self) -> bool {
        matches!(self, Self::Bacteria)
    }

    /// Is `self` a [`Self::Director`].
    #[must_use]
    pub const fn is_director(self) -> bool {
        matches!(self, Self::Director)
    }

    /// Is `self` a [`Self::DroppedItem`].
    #[must_use]
    pub const fn is_dropped_item(self) -> bool {
        matches!(self, Self::DroppedItem(_))
    }
}

impl fmt::Display for ControllerID {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Player => write!(f, "player"),
            Self::Bacteria => write!(f, "bacteria"),
            Self::Director => write!(f, "director"),
            Self::DroppedItem(inner) => write!(f, "dropped item {inner}"),
            Self::ParticleEmitter(inner) => write!(f, "particle emitter {inner}"),
        }
    }
}

pub trait SavableController<'de>
where
    Self: Serialize + Deserialize<'de>,
{
}

/// A controller that updates every frame.
pub trait Controller
where
    Self: Drawable + HealthController,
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

    /// The [`ControllerID`].
    fn id(&self) -> ControllerID;

    /// The hitbox, if it has one.
    fn hitbox(&self) -> Option<&Hitbox>;

    /// Moves and slides `self`.
    /// # Parameters
    /// - `tile_manager`,
    /// - `move_dir`: the movement displacement
    fn move_and_slide(&mut self, tile_manager: &TileManager, move_dir: Vec2) {
        let Some(hitbox) = self.hitbox() else {
            self.set_position(self.position() + move_dir);
            return;
        };

        let mut moved_hit = hitbox.centered(self.position() + Vec2::new(move_dir.x, 0.0));
        if !tile_manager.is_intersecting_with_mesh(&moved_hit) {
            self.set_position(self.position() + Vec2::new(move_dir.x, 0.0));
        }

        moved_hit.set_center(self.position() + Vec2::new(0.0, move_dir.y));
        if !tile_manager.is_intersecting_with_mesh(&moved_hit) {
            self.set_position(self.position() + Vec2::new(0.0, move_dir.y));
        }
    }

    /// As any dynamic cast
    fn as_any(&self) -> &dyn Any;

    /// As any mut dynamic cast
    fn as_mut_any(&mut self) -> &mut dyn Any;
}

/// Adds health to a controller.
pub trait HealthController {
    /// Current health. Returns [`None`] when [`Controller`] is invinible.
    fn health(&self) -> Option<f32>;

    /// Current max health. Returns [`None`] when [`Controller`] is invinible.
    fn max_health(&self) -> Option<f32>;

    /// Can the [`Controller`] be damaged.
    fn is_invinible(&self) -> bool {
        self.health().is_none()
    }

    /// Damages `self` by `damage`.
    fn damage(&mut self, damage: f32) {
        let Some(health) = self.health() else {
            return;
        };

        self.set_health(health - damage);
    }

    /// Sets health with `new_h`.
    fn set_health(&mut self, new_h: f32);

    /// Sets max health with `new_max`.
    fn set_max_health(&mut self, new_max: f32);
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

/// Pathfinding data
#[derive(Default)]
pub struct PathData {
    /// The final goal
    pub to: Vec2,
    /// All the points to the destination
    pub points: Vec<Vec2>,
    /// The current point index
    pub index: usize,
}

/// A controller that can pathfind.
/// By default, it pathfinds over tiles.
pub trait PathfindController
where
    Self: Controller + SpeedCont,
{
    /// The global cooldown of pathfinding.
    /// Note: this isn't implemented in [`PathfindController::pathfind`].
    /// So it has to be implement manually before calling the method.
    const PATHFIND_COOLDOWN: f64 = 0.25;

    /// Gets a optional reference of [`PathData`].
    fn pathfind_data(&self) -> Option<&PathData>;
    /// Gets a optional mutable of [`PathData`].
    fn pathfind_mut(&mut self) -> Option<&mut PathData>;
    /// Sets the [`PathData`] to `path_data`.
    fn set_pathfind_data(&mut self, path_data: Option<PathData>);

    /// Sets a pathfinding goal to `to`.
    /// # Parameters
    /// - `to`: the goal / final destination,
    /// - `context`: the game context
    /// # Returns
    /// Returns `true`, if a path had been found, else if `false` then no path had been found.
    fn pathfind(&mut self, to: Vec2, state: &GameState) -> bool {
        if let Some(last_path) = &self.pathfind_data()
            && last_path.to == to
        {
            return true;
        }

        let dir = to - self.position();
        let mut ray = Ray::new(self.position(), dir);
        ray.hit_controllers = false;

        if raycast_vec(ray, state).is_empty() {
            self.set_pathfind_data(Some(PathData {
                to,
                points: vec![to],
                index: 0,
            }));
            return true;
        }

        let Some(points) = find_path(self.position(), to, &state.map.tile_manager) else {
            return false;
        };

        self.set_pathfind_data(Some(PathData {
            to,
            points,
            index: 0,
        }));
        true
    }

    /// Gets the controller's destination, doesn't pathfind goes straight forward.
    fn move_to(&self) -> Option<Vec2>;
    /// Sets the controller's destination, doesn't pathfind goes straight forward.
    fn set_move_to(&mut self, move_to: Option<Vec2>);

    /// Moves in a straight line to [`PathfindController::move_to`].
    /// # Parameters
    /// - `delta`: the time between the last frame and second to last frame
    /// # Returns
    /// The state of moving to the goal. See [`GoalState`] for more.
    fn move_to_goal(&mut self, delta: f32) -> GoalState {
        const AT_GOAL_MARGIN: f32 = 0.05;

        let Some(move_goal) = self.move_to() else {
            return GoalState::NotMoving;
        };

        let current_position = self.position();

        // Movement
        let dir = (move_goal - current_position).normalized();
        self.accelerate(dir, delta);

        let move_change = dir * self.current_speed() * delta;
        self.set_position(current_position + move_change);

        // Stop moving if at goal
        let goal_mag = (move_goal - self.position()).mag_sq();

        if goal_mag <= AT_GOAL_MARGIN * AT_GOAL_MARGIN {
            self.set_move_to(None);
            GoalState::ReachedGoal
        } else {
            GoalState::Moving
        }
    }

    /// Pathfinds to [`PathfindController::pathfind_data`].
    /// # Parameters
    /// - `delta`: the time between the last frame and second to last frame
    fn move_to_pathfind(&mut self, delta: f32) {
        if let Some(path) = &mut self.pathfind_data() {
            match path.points.get(path.index) {
                Some(&point) => {
                    self.set_move_to(Some(point));
                }
                None => self.set_pathfind_data(None), // Out of range
            }
        }

        if self.move_to_goal(delta) == GoalState::ReachedGoal
            && let Some(path) = self.pathfind_mut()
        {
            path.index += 1;
        }
    }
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
