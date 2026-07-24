use std::rc::Rc;

use crate::{
    GameContext,
    controller::{BACTERIA_ID, Controller, MoveDir, SpeedCont},
    game::GameState,
    graphics::{Drawable, Texture},
    hitbox::Hitbox,
    sprite::Sprite,
    tile::manager::TileManager,
};
use bacteria_derive::SpeedCont;
use glfw::{Action, Key, WindowEvent};
use ultraviolet::{Mat4, Vec2, Vec3, projection::orthographic_gl};

/// Creates a new player
/// # Parameters
/// - `texture`: the texture assigned to the player sprite
/// # Returns
/// The player controller
#[must_use]
pub fn create_player(texture: Rc<Texture>) -> PlayerController {
    let start_pos = Vec2::new(1.0, 0.5);

    let hitbox = Hitbox::from_center(start_pos, Vec2::one() * 0.125);

    let mut sprite = Sprite::new_from_texture(texture);
    sprite.scale = Vec2::new(0.2, 0.2);
    sprite.z_index = 1;
    sprite.position = start_pos;

    PlayerController {
        max_speed: 1.0,
        current_speed: 0.0,
        acceleration: 1.5,
        sprite,
        hitbox,
        move_dir: MoveDir::default(),
    }
}

/// The camera
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Camera {
    /// The camera's transformation matrix.
    pub view: Mat4,
}

impl Camera {
    /// The projection matrix
    #[must_use]
    pub fn projection(dim: Vec2) -> Mat4 {
        orthographic_gl(0.0, dim.x, 0.0, dim.y, -1.0, 1.0)
    }
}

/// Controls the player sprite.
#[derive(SpeedCont, Debug)]
pub struct PlayerController {
    /// The maximum walk speed
    pub max_speed: f32,
    /// The acceleration
    pub acceleration: f32,
    /// The player sprite
    pub sprite: Sprite,
    hitbox: Hitbox,
    current_speed: f32,
    move_dir: MoveDir,
}

impl PlayerController {
    fn move_and_slide(&mut self, tile_manager: &TileManager, move_dir: Vec2) {
        let mut moved_hit = self
            .hitbox
            .centered(self.position() + Vec2::new(move_dir.x, 0.0));
        if !tile_manager.is_intersecting_with_mesh(&moved_hit) {
            self.set_position(self.position() + Vec2::new(move_dir.x, 0.0));
        }

        moved_hit.set_center(self.position() + Vec2::new(0.0, move_dir.y));
        if !tile_manager.is_intersecting_with_mesh(&moved_hit) {
            self.set_position(self.position() + Vec2::new(0.0, move_dir.y));
        }
    }

    fn move_player(&mut self, delta: f32, tile_manager: &TileManager) {
        let dir = self.move_dir.total_direction();

        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;

            self.move_and_slide(tile_manager, move_dir);
        }
    }
}

impl Controller for PlayerController {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        for key in &context.window_events {
            use WindowEvent::Key as WKey;
            match key {
                WKey(Key::R, _, Action::Press, _) => {
                    self.sprite.rotation += 45f32.to_radians();
                }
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

        self.move_player(context.delta as f32, &state.tile_manager);

        let camera_pos = Vec3::new(-self.position().x, -self.position().y, 0.5);
        state.camera.view = Mat4::identity().translated(&camera_pos);
    }

    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
        self.hitbox.set_center(new);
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
}

impl Drawable for PlayerController {
    fn draw(&self, shader: &crate::graphics::Shader) {
        self.sprite.draw(shader);
    }
}
