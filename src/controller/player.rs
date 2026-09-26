//! The player's controller
use std::{
    f32::{self, consts::PI},
    sync::Arc,
};

use crate::{
    GameContext,
    controller::{Controller, ControllerID, HealthController, SpeedCont},
    game::GameState,
    graphics::{Drawable, Texture},
    hitbox::Hitbox,
    item::{DroppedItem, active::ActiveItem},
    raycast::{Ray, RayTarget, raycast_vec},
    sprite::{Directional, Sprite},
    tile::manager::TileManager,
};
use bacteria_derive::SpeedCont;
use glfw::Key;
use ultraviolet::{Mat4, Vec2, Vec3};

/// Creates a new player
/// # Parameters
/// - `texture`: the texture assigned to the player sprite
/// # Returns
/// The player controller
#[must_use]
pub fn create_player(texture: Arc<Texture>) -> Box<PlayerController> {
    let start_pos = Vec2::new(1.0, 0.5);
    let hitbox = Hitbox::from_center(start_pos, Vec2::one() * 0.125);

    let mut sprite = Sprite::new_from_texture(texture, 64);
    sprite.scale = Vec2::new(0.2, 0.2);
    sprite.z_index = 3;
    sprite.position = start_pos;

    Box::new(PlayerController {
        max_speed: 1.0,
        current_speed: 0.0,
        acceleration: 1.5,
        equipped: None,

        health: 100.0,
        max_health: 100.0,

        sprite,
        hitbox,
    })
}

/// Controls the player sprite.
#[derive(SpeedCont)]
pub struct PlayerController {
    /// The maximum walk speed
    pub max_speed: f32,
    /// The acceleration
    pub acceleration: f32,
    /// The player sprite
    pub sprite: Sprite,

    equipped: Option<Box<dyn ActiveItem>>,
    health: f32,
    max_health: f32,

    hitbox: Hitbox,
    current_speed: f32,
}

impl PlayerController {
    fn move_player(&mut self, delta: f32, dir: Vec2, tile_manager: &TileManager) {
        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;

            self.move_and_slide(tile_manager, move_dir);
        }
    }

    fn rotate_player(&mut self, mouse_pos: Vec2) {
        let angle = mouse_pos.x.atan2(-mouse_pos.y);

        self.sprite.rotation = angle;
    }

    fn item_pickup(
        &mut self,
        context: &GameContext,
        state: &mut GameState,
        id: ControllerID,
    ) -> bool {
        let Some(cont) = state.get_controller_mut(&id) else {
            return false;
        };

        let Some(item_drop) = cont.as_mut_any().downcast_mut::<DroppedItem>() else {
            return false;
        };

        if let Some(equipped) = item_drop.def.new_active() {
            self.equipped = Some(equipped);
            if let Some(x) = self.equipped.as_mut() { x.on_equip(context, state) }

            state.delete_controller(id);
            return true;
        }

        false
    }

    fn equip_dropped(&mut self, dir: Vec2, context: &GameContext, state: &mut GameState) {
        let mut ray = Ray::new(self.position(), dir * 0.5);
        ray.hit_tiles = false;
        ray.ignore = Some(self.id());

        for res in raycast_vec(ray, state) {
            let RayTarget::Controller(id) = res.target else {
                break;
            };

            if self.item_pickup(context, state, id) {
                break;
            }
        }
    }

    fn drop_item(&mut self, state: &mut GameState) {
        let Some(ref mut equipped) = self.equipped else {
            return;
        };

        let mut dropped = DroppedItem::new(equipped.get_def());
        dropped.set_position(self.position());
        dropped.apply_force(self.sprite.front().normalized());
        dropped.set_rotation(rand::random_range(-PI..PI));

        let _ = state.add_controller(Box::new(dropped));

        self.equipped = None;
    }
}

impl Controller for PlayerController {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        let mouse_dir = context
            .input
            .mouse_pos_to_screen(state.camera.projection())
            .normalized();

        let move_dir = context
            .input
            .key_direction_normalised(Key::A, Key::D, Key::S, Key::W);

        if context.input.key_pressed(Key::Q) {
            if self.equipped.is_none() {
                self.equip_dropped(mouse_dir, context, state);
            } else {
                self.drop_item(state);
            }
        }

        self.move_player(context.delta as f32, move_dir, &state.map.tile_manager);

        self.rotate_player(mouse_dir);

        let camera_pos = Vec3::new(-self.position().x, -self.position().y, 0.5);
        state
            .camera
            .set_view(Mat4::identity().translated(&camera_pos));

        let id = self.id();
        if let Some(ref mut equipped) = self.equipped {
            equipped.on_update(id, context, state);
        }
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
        ControllerID::Player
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
    fn draw(&self, (): ()) {
        self.sprite.draw(());
    }
}
