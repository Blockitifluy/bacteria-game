//! An editing player.
use bacteria_derive::SpeedCont;
use glfw::{Action, Key, WindowEvent};
use ultraviolet::{Mat4, Vec2, Vec3};

use crate::{
    controller::{Controller, ControllerID, HealthController, MoveDir, SpeedCont},
    graphics::Drawable,
};

/// Creates the [`Director`].
/// # Returns
/// Director editor
#[must_use]
pub fn create_director() -> Director {
    let start_pos = Vec2::zero();

    Director {
        max_speed: 2.0,
        acceleration: 1.0,
        move_dir: MoveDir::default(),
        position: start_pos,
        current_speed: 0.0,
    }
}

/// Director ID
pub const DIRECTOR_ID: ControllerID = 3;

/// An editing player
#[derive(SpeedCont, Debug)]
pub struct Director {
    /// Max speed
    pub max_speed: f32,
    /// acceleration
    pub acceleration: f32,
    /// position
    pub position: Vec2,

    move_dir: MoveDir,
    current_speed: f32,
}

impl Director {
    fn move_director(&mut self, delta: f32) {
        let dir = self.move_dir.total_direction();

        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;
            println!("moving");

            self.position += move_dir;
        }
    }
}

impl Controller for Director {
    fn update(&mut self, context: &crate::game::GameContext, state: &mut crate::game::GameState) {
        for key in &context.window_events {
            use WindowEvent::Key as WKey;
            match key {
                WKey(Key::W, _, action, _) => {
                    self.move_dir.forward = *action == Action::Press;
                }
                WKey(Key::S, _, action, _) => {
                    self.move_dir.backward = *action == Action::Press;
                }
                WKey(Key::A, _, action, _) => {
                    self.move_dir.left = *action == Action::Press;
                }
                WKey(Key::D, _, action, _) => {
                    self.move_dir.right = *action == Action::Press;
                }
                _ => {}
            }
        }

        self.move_director(context.delta as f32);
        let camera_pos = Vec3::new(-self.position().x, -self.position.y, 0.5);
        state.camera.view = Mat4::identity().translated(&camera_pos);
    }

    fn set_position(&mut self, new: Vec2) {
        self.position = new;
    }

    fn position(&self) -> Vec2 {
        self.position
    }

    fn id(&self) -> ControllerID {
        DIRECTOR_ID
    }

    fn hitbox(&self) -> Option<&crate::hitbox::Hitbox> {
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_mut_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl HealthController for Director {
    fn health(&self) -> Option<f32> {
        None
    }

    fn max_health(&self) -> Option<f32> {
        None
    }

    fn set_health(&mut self, _: f32) {}

    fn set_max_health(&mut self, _: f32) {}
}

impl Drawable for Director {
    fn draw(&self, _: &crate::graphics::Shader) {}
}
