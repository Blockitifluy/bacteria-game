//! A controller created when an item is dropped on the floor.
use std::sync::atomic::{AtomicU32, Ordering};

use ultraviolet::Vec2;

use crate::{
    controller::{Controller, ControllerID, HealthController},
    graphics::Drawable,
    hitbox::Hitbox,
    item::ItemDef,
    sprite::{Directional, Sprite},
};

/// A controller for dropped items.
pub struct DroppedItem {
    /// The item definition of [`DroppedItem`].
    pub def: &'static ItemDef,
    /// The attached [`Sprite`].
    pub sprite: Sprite,

    /// m/s^2
    pub acceleration: Vec2,
    /// m/s
    pub velocity: Vec2,
    /// kg
    pub mass: f32,
    hitbox: Hitbox,
    id: ControllerID,
}

impl DroppedItem {
    const PHY_FRICTION: f32 = 0.9;

    /// Apply a force to the item.
    /// # Parameters
    /// - `force`: the force applied
    pub fn apply_force(&mut self, force: Vec2) {
        self.acceleration = force / self.mass;
    }

    fn update_physics(&mut self, delta: f32) {
        self.acceleration *= Self::PHY_FRICTION;
        self.velocity *= Self::PHY_FRICTION;
        self.velocity += self.acceleration;
        self.sprite.rotation = (self.velocity.mag() * 10.0).mul_add(delta, self.sprite.rotation);
    }

    /// Creates a new [`self`] from [`ItemDef`].
    /// # Parameters
    /// - `def`: the definition of item
    /// # Parameters
    /// [`self`]
    pub fn new(def: &'static ItemDef) -> Self {
        static INNER_ID: AtomicU32 = AtomicU32::new(0);
        let sprite = Sprite::new(
            Vec2::zero(),
            0.0,
            Vec2::one() * 0.2 * def.drop_scale,
            2,
            def.sprite_texture(),
        );

        let id = INNER_ID.fetch_add(1, Ordering::Relaxed);
        let hitbox = Hitbox::from_center(Vec2::zero(), Vec2::one() * 0.05);

        Self {
            def,
            sprite,
            id: ControllerID::DroppedItem(id),
            hitbox,
            acceleration: Vec2::zero(),
            velocity: Vec2::zero(),
            mass: 2.0,
        }
    }
}

impl Controller for DroppedItem {
    fn update(&mut self, context: &crate::game::GameContext, state: &mut crate::game::GameState) {
        let f_delta = context.delta as f32;

        self.update_physics(f_delta);
        self.move_and_slide(&state.map.tile_manager, self.velocity * f_delta);
    }

    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
        self.hitbox.set_center(new);
    }

    fn position(&self) -> Vec2 {
        self.sprite.position
    }

    fn id(&self) -> ControllerID {
        self.id
    }

    fn hitbox(&self) -> Option<&crate::hitbox::Hitbox> {
        Some(&self.hitbox)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_mut_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl Directional for DroppedItem {
    fn rotation(&self) -> f32 {
        self.sprite.rotation()
    }

    fn set_rotation(&mut self, rot: f32) {
        self.sprite.set_rotation(rot);
    }
}

impl HealthController for DroppedItem {
    fn health(&self) -> Option<f32> {
        None
    }

    fn max_health(&self) -> Option<f32> {
        None
    }

    fn set_health(&mut self, _: f32) {}

    fn set_max_health(&mut self, _: f32) {}
}

impl Drawable for DroppedItem {
    fn draw(&self, (): ()) {
        self.sprite.draw(());
    }
}
