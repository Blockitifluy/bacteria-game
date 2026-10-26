//! Module relating controlling [`Sprite`]s
use crate::{
    GameContext, GameState,
    graphics::prelude::*,
    map,
    physics::prelude::*,
    tile::{manager::TileManager, pathfind::find_path},
};
use serde::{Deserialize, Serialize};
use std::{
    any::Any,
    collections::{
        HashMap,
        hash_map::{self, Entry},
    },
    fmt,
    ops::Deref,
};
use ultraviolet::Vec2;

pub mod bacteria;
pub mod player;
/// Prelude exports for [`crate::controller`].
pub mod prelude {
    pub use super::{
        Controller, ControllerBox, ControllerID, HealthController, SavableController, SpeedCont,
    };
}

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

/// A controller that can be saved and loaded from a map XML file.
/// # Note
/// For the to save controller correctly, implement the [`Controller::as_serialized`]
pub trait SavableController<'de>
where
    Self: Serialize + Deserialize<'de>,
{
}

/// A controller that updates every frame.
pub trait Controller: Drawable + HealthController + Positional {
    /// Updates the controller.
    /// # Parameters
    /// - `context`: the unmutable game context
    fn update(&mut self, context: &GameContext, state: &mut GameState);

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

    /// Returns the save name of `self` and self as a trait object [`erased_serde::Serialize`], if
    /// [`None`] (default implementation) then `self` doesn't save.
    /// # Note
    /// This function needs to be implemented correctly for [`SavableController`] to work.
    fn as_serialized(&self) -> Option<(&'static str, &dyn erased_serde::Serialize)> {
        None
    }

    /// As any mut dynamic cast
    fn as_mut_any(&mut self) -> &mut dyn Any;
}

impl Positional for Box<dyn Controller> {
    fn position(&self) -> Vec2 {
        self.as_ref().position()
    }

    fn set_position(&mut self, pos: Vec2) {
        self.as_mut().set_position(pos);
    }
}

/// A [`Controller`] in a `dyn Box`.
pub type ControllerBox = Box<dyn Controller + 'static>;

// TODO: documentation
/// A hash map to [`Sprite`]s.
/// # Examples
/// To get a reference or mutable reference, use the following:
/// ## Reference
/// To get a reference for example ([`PLAYER_ID`]):
/// ```ignore
/// let state: GameState = todo!() /* access from Controller::update */;
/// if let Some(cont) = state.controllers.get(&PLAYER_ID) {
///     let player: &PlayerController = cont.as_any().downcast_ref().unwrap();
///     println!("{}", player.max_speed);
/// }
/// ```
/// ## Mutable Reference
/// ```ignore
/// let mut state: GameState = todo!() /* access from Controller::update */;
/// if let Some(cont) = state.controllers.get_mut(&PLAYER_ID) {
///     let player: &mut PlayerController = cont.as_mut_any().downcast_mut().unwrap();
///     player.max_speed = -1.0;
/// }
/// ```
#[derive(Default)]
pub struct Controllers {
    map: HashMap<ControllerID, ControllerBox>,
    for_deletion: Vec<ControllerID>,
}

impl Controllers {
    /// Gets every controller as a mutable reference.
    pub fn get_controllers_mut(&mut self) -> hash_map::ValuesMut<'_, ControllerID, ControllerBox> {
        self.map.values_mut()
    }

    /// Gets every controller as a reference.
    #[must_use]
    pub fn get_controllers(&self) -> hash_map::Values<'_, ControllerID, ControllerBox> {
        self.map.values()
    }

    /// Adds a `controller`.
    /// # Parameters
    /// - `controller`: the controller added
    /// # Errors
    /// Returns the controller, if the id is already inserted.
    /// # Returns
    /// `()`
    pub fn insert(&mut self, controller: ControllerBox) -> Result<(), ControllerBox> {
        if let Entry::Vacant(ent) = self.map.entry(controller.id()) {
            ent.insert(controller);
            Ok(())
        } else {
            Err(controller)
        }
    }

    /// Adds a `controller`.
    /// # Parameters
    /// - `controller`: the controller added
    /// # Errors
    /// Returns the controller, if the id is already inserted.
    /// # Returns
    /// The same controller as the parameter as a mutable reference.
    pub fn insert_mut(
        &mut self,
        controller: ControllerBox,
    ) -> Result<&mut (dyn Controller + 'static), ControllerBox> {
        if let Entry::Vacant(ent) = self.map.entry(controller.id()) {
            let insert: &mut (dyn Controller + 'static) = ent.insert(controller).as_mut();
            Ok(insert)
        } else {
            Err(controller)
        }
    }

    /// Deletes the controller with the id.
    /// # Parameters
    /// - `id`: id of the controller to be deleted
    /// # Note
    /// This doesn't delete the controller immeditately, only before the next frame.
    /// # Returns
    /// If there is a controller with the id to be deleted.
    pub fn remove(&mut self, id: ControllerID) -> bool {
        if self.map.contains_key(&id) {
            self.for_deletion.push(id);
            true
        } else {
            false
        }
    }

    /// Deletes a controller by force.
    /// # Parameters
    /// - `id`: id of the controller to be deleted.
    /// # Safety
    /// As opposed to [`GameState::delete_controller`], this deletes the controller immeditately;
    /// without the need of [`GameState::clear_deletions`].
    pub unsafe fn remove_force(&mut self, id: &ControllerID) {
        self.map.remove(id);
    }

    /// Gets the controller with `id` as a reference of `T`.
    /// # Generic Parameters
    /// - `T`: the concrete [`Controller`] type to return as
    /// # Parameters
    /// - `id`: the identity of the [`Controller`]
    /// # Returns
    /// Controller as `&T`, can return [`None`] if identity is not found or can't be downcasted to
    /// `T`.
    #[must_use]
    pub fn get_as<T: Controller + 'static>(&self, id: &ControllerID) -> Option<&T> {
        self.get(id)?.as_any().downcast_ref()
    }

    /// Gets the controller with `id` as a mutable reference of `T`.
    /// # Generic Parameters
    /// - `T`: the concrete [`Controller`] type to return as
    /// # Parameters
    /// - `id`: the identity of the [`Controller`]
    /// # Returns
    /// Controller as `&mut T`, can return [`None`] if identity is not found or can't be downcasted to
    /// `T`.
    pub fn get_as_mut<T: Controller + 'static>(&mut self, id: &ControllerID) -> Option<&mut T> {
        self.get_mut(id)?.as_mut_any().downcast_mut()
    }

    /// Gets the controller with `id`.
    /// # Parameters
    /// - `id`: id of the controller
    /// # Returns
    /// A reference to a controller; can be [`None`].
    #[must_use]
    pub fn get(&self, id: &ControllerID) -> Option<&(dyn Controller + 'static)> {
        self.map.get(id).map(std::convert::AsRef::as_ref)
    }

    /// Gets the controller with `id`.
    /// # Parameters
    /// - `id`: id of the controller
    /// # Returns
    /// A mutable reference to a controller; can be [`None`].
    pub fn get_mut(&mut self, id: &ControllerID) -> Option<&mut (dyn Controller + 'static)> {
        self.map.get_mut(id).map(std::convert::AsMut::as_mut)
    }

    /// Clears every controller from [`GameState::for_deletion`].
    /// # Note
    /// This shouldn't be called for a [`Controller`].
    /// # Safety
    /// As opposed to [`GameState::delete_controller`], this deletes every controller immeditately.
    pub unsafe fn clear_deletions(&mut self) {
        use std::io::Write;

        let mut lock = std::io::stdout().lock();
        for id in self.for_deletion.drain(..) {
            writeln!(lock, "deleted controller: {id}").unwrap();
            self.map.remove(&id);
        }
    }
}

impl Deref for Controllers {
    type Target = HashMap<ControllerID, ControllerBox>;

    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl From<Vec<ControllerBox>> for Controllers {
    fn from(value: Vec<ControllerBox>) -> Self {
        let map: HashMap<_, _> = value.into_iter().map(|c| (c.id(), c)).collect();

        Self {
            map,
            for_deletion: Vec::new(),
        }
    }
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
    fn pathfind(&mut self, to: Vec2, map: &map::Map) -> bool {
        if let Some(last_path) = &self.pathfind_data()
            && last_path.to == to
        {
            return true;
        }

        let dir = to - self.position();
        let mut ray = Ray::new(self.position(), dir);
        ray.hit_controllers = false;

        if raycast_vec(ray, map).is_empty() {
            self.set_pathfind_data(Some(PathData {
                to,
                points: vec![to],
                index: 0,
            }));
            return true;
        }

        let Some(points) = find_path(self.position(), to, &map.tile_manager) else {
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
