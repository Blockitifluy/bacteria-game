//! The controller of Bacteria
use bacteria_derive::SpeedCont;
use std::{f32, sync::Arc};
use ultraviolet::Vec2;

use crate::{
    GameContext,
    controller::{
        Controller, ControllerID, HealthController, PathData, PathfindController, SpeedCont,
    },
    game::GameState,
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
pub fn create_bacteria(texture: Arc<Texture>) -> Box<BacteriaController> {
    let start_pos = Vec2::new(-0.5, 0.0);

    let hitbox = Hitbox::from_center(start_pos, Vec2::one() * 0.2);

    let mut sprite = Sprite::new_from_texture(texture, 64);
    sprite.position = start_pos;
    sprite.z_index = 3;
    sprite.scale = Vec2::new(0.3, 0.3);

    Box::new(BacteriaController {
        max_speed: 0.8,
        current_speed: 0.0,
        acceleration: 1.5,
        since_last_pathfind: 0.0,

        health: 100.0,
        max_health: 100.0,

        sprite,
        hitbox,
        path: None,
        move_to: None,
    })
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

    health: f32,
    max_health: f32,

    since_last_pathfind: f64,
    path: Option<PathData>,
    current_speed: f32,
    hitbox: Hitbox,
}

impl PathfindController for BacteriaController {
    fn pathfind_data(&self) -> Option<&PathData> {
        self.path.as_ref()
    }

    fn pathfind_mut(&mut self) -> Option<&mut PathData> {
        self.path.as_mut()
    }

    fn set_pathfind_data(&mut self, path_data: Option<PathData>) {
        self.path = path_data;
    }

    fn move_to(&self) -> Option<Vec2> {
        self.move_to
    }

    fn set_move_to(&mut self, move_to: Option<Vec2>) {
        self.move_to = move_to;
    }
}

impl Controller for BacteriaController {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        if let Some(player_con) = state.get_controller(&ControllerID::Player) {
            let pos = player_con.position();

            if context.current_time - self.since_last_pathfind >= Self::PATHFIND_COOLDOWN {
                self.pathfind(pos, state);
                self.since_last_pathfind = context.current_time;
            }
        }

        self.move_to_pathfind(context.delta as f32);

        if self.health <= 0.0 {
            state.delete_controller(self.id());
        }
    }

    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
        self.hitbox.set_center(self.sprite.position);
    }

    fn position(&self) -> Vec2 {
        self.sprite.position
    }

    fn id(&self) -> super::ControllerID {
        ControllerID::Bacteria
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

impl HealthController for BacteriaController {
    fn health(&self) -> Option<f32> {
        Some(self.health)
    }

    fn set_health(&mut self, new_h: f32) {
        self.health = new_h;
    }

    fn max_health(&self) -> Option<f32> {
        Some(self.max_health)
    }

    fn set_max_health(&mut self, new_max: f32) {
        self.max_health = new_max;
    }

    fn is_invinible(&self) -> bool {
        false
    }
}

impl Drawable for BacteriaController {
    fn draw(&self, (): ()) {
        self.sprite.draw(());
    }
}
