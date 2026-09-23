//! A controller created when an item is dropped on the floor.
use std::sync::atomic::{AtomicU32, Ordering};

use ultraviolet::Vec2;

use crate::{
    controller::{Controller, ControllerID, HealthController},
    graphics::Drawable,
    hitbox::Hitbox,
    item::ItemDef,
    sprite::Sprite,
};

/// A controller for dropped items.
pub struct DroppedItem {
    /// The item definition of [`DroppedItem`].
    pub def: &'static ItemDef,
    /// The attached [`Sprite`].
    pub sprite: Sprite,
    hitbox: Hitbox,
    id: ControllerID,
}

impl DroppedItem {
    /// Creates a new [`self`] from [`ItemDef`].
    /// # Parameters
    /// - `def`: the definition of item
    /// # Parameters
    /// [`self`]
    pub fn new(def: &'static ItemDef) -> Self {
        static INNER_ID: AtomicU32 = AtomicU32::new(1000);
        let sprite = Sprite::new(
            Vec2::zero(),
            0.0,
            Vec2::one() * 0.2,
            2,
            def.sprite_texture(),
        );

        let id = INNER_ID.fetch_add(1, Ordering::Relaxed);
        let hitbox = Hitbox::from_center(Vec2::zero(), Vec2::one() * 0.3);

        Self {
            def,
            sprite,
            id,
            hitbox,
        }
    }
}

impl Controller for DroppedItem {
    fn update(&mut self, _context: &crate::game::GameContext, _state: &mut crate::game::GameState) {
    }
    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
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
