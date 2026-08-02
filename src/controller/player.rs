use std::{f32, sync::Arc};

use crate::{
    GameContext,
    controller::{Controller, HealthController, MoveDir, PLAYER_ID, SpeedCont},
    game::GameState,
    graphics::{Drawable, Texture},
    hitbox::Hitbox,
    raycast::{Ray, RayTarget, raycast_tile},
    sprite::Sprite,
    tile::{manager::TileManager, util::global_coord_minor_major},
};
use bacteria_derive::SpeedCont;
use glfw::{Action, Key, MouseButton, WindowEvent};
use ultraviolet::{Mat4, Vec2, Vec3, projection::orthographic_gl};

/// Creates a new player
/// # Parameters
/// - `texture`: the texture assigned to the player sprite
/// # Returns
/// The player controller
#[must_use]
pub fn create_player(texture: Arc<Texture>) -> PlayerController {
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

        health: 100.0,
        max_health: 100.0,

        sprite,
        hitbox,
        move_dir: MoveDir::default(),
    }
}

/// The camera
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Camera {
    /// The camera's transformation matrix.
    pub view: Mat4,
    screen_projection: Mat4,
    scaled_projection: Mat4,
}

impl Camera {
    /// Updates the projection for the camera.
    /// # Parameters
    /// - `dim`: window dimensions
    pub fn update_projection(&mut self, dim: Vec2) {
        const DIM_SCALE_DOWN: f32 = 400.0;
        self.screen_projection = orthographic_gl(0.0, dim.x, 0.0, dim.y, -1.0, 1.0);
        let dim = dim / DIM_SCALE_DOWN;
        self.scaled_projection = orthographic_gl(
            -dim.x / 2.0,
            dim.x / 2.0,
            -dim.y / 2.0,
            dim.y / 2.0,
            -10.0,
            10.0,
        );
    }

    /// The scaled projection matrix
    #[must_use]
    pub const fn projection(&self) -> Mat4 {
        self.scaled_projection
    }

    /// The screen projection matrix
    #[must_use]
    pub const fn screen_projection(&self) -> Mat4 {
        self.screen_projection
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

    health: f32,
    max_health: f32,

    hitbox: Hitbox,
    current_speed: f32,
    move_dir: MoveDir,
}

impl PlayerController {
    fn move_player(&mut self, delta: f32, tile_manager: &TileManager) {
        let dir = self.move_dir.total_direction();

        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;

            self.move_and_slide(tile_manager, move_dir);
        }
    }

    fn rotate_player(&mut self, mouse_pos: Vec2) {
        let angle = (-mouse_pos.x).atan2(mouse_pos.y);

        self.sprite.rotation = angle;
    }

    fn click_cast(&self, dir: Vec2, context: &GameContext, state: &mut GameState) {
        let mut ray = Ray::new(self.position(), dir * 2.5);
        ray.hit_controllers = false;
        ray.ignore = Some(self.id());

        match raycast_tile(ray, &state.map.tile_manager, |def| def.is_collidable) {
            Some(ray) if let RayTarget::Tile(tile) = ray.target => {
                let (minor, major) = global_coord_minor_major(tile);

                state
                    .audio_manager
                    .play(context.sound_data["laugh"].clone())
                    .expect("audio error");
                if let Some(mesh) = state.map.tile_manager.get_mesh_at_mut(&major) {
                    mesh.modify_tiles(minor, &[2u16], true).unwrap();
                }
            }
            None => println!("ray hit nothing"),
            _ => unreachable!(),
        }
    }
}

impl Controller for PlayerController {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        self.sprite.update_brightness(&state.map);

        let mouse_dir = context.mouse_pos_to_screen(&state.camera).normalized();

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
                WindowEvent::MouseButton(MouseButton::Left, Action::Press, _) => {
                    self.click_cast(-mouse_dir, context, state);
                }
                _ => {}
            }
        }

        self.move_player(context.delta as f32, &state.map.tile_manager);

        self.rotate_player(mouse_dir);

        let camera_pos = Vec3::new(-self.position().x, -self.position().y, 0.5);
        state.camera.view = Mat4::identity().translated(&camera_pos);
    }

    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
        self.hitbox.set_center(new);
    }

    #[inline]
    fn position(&self) -> Vec2 {
        self.sprite.position
    }

    #[inline]
    fn id(&self) -> super::ControllerID {
        PLAYER_ID
    }

    #[inline]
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

impl HealthController for PlayerController {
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

impl Drawable for PlayerController {
    fn draw(&self, shader: &crate::graphics::Shader) {
        self.sprite.draw(shader);
    }
}
