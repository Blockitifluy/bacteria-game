//! A weapon equipped by an `controller`.
use glfw::MouseButton;
use kira::Tween;

use crate::{
    controller::ControllerID,
    game::{GameContext, GameState},
    item::ItemDef,
    raycast::{Ray, RayTarget, raycast},
};

/// A weapon equipped by an `controller`.
pub trait ActiveItem
where
    Self: 'static,
{
    /// Updated every frame
    fn on_update(&mut self, id: ControllerID, context: &GameContext, state: &mut GameState);

    /// Fired when the weapon is equipped
    fn on_equip(&mut self, context: &GameContext, state: &mut GameState);

    /// Gets the [`ItemDef`] of `Self`.
    fn get_def(&self) -> &'static ItemDef;
}

/// An active item of any type of weapon, melee or short/long ranged.
pub struct Weapon {
    /// The definition of the [`Weapon`]
    pub def: &'static ItemDef,
    pub(super) last_fire: f64,
}

// TODO: Replace all magic numbers with fields from def
impl Weapon {
    fn on_shoot(&mut self, id: ControllerID, context: &GameContext, state: &mut GameState) {
        if context.current_time - self.last_fire < 0.3 {
            return;
        }
        self.last_fire = context.current_time;

        state.play_audio(context, "gunshot", |sound| {
            sound.set_volume(-10.0, Tween::default());
        });

        self.on_fire(id, context, state);
    }

    fn on_fire(&mut self, id: ControllerID, context: &GameContext, state: &mut GameState) {
        let Some(handler_controller) = state.get_controller(&id) else {
            return;
        };

        let mouse_dir = context
            .input
            .mouse_pos_to_screen(state.camera.projection())
            .normalized();

        let mut ray = Ray::new(handler_controller.position(), mouse_dir * 5.0);
        ray.ignore = Some(id);

        if let Some(res) = raycast(ray, state)
            && let RayTarget::Controller(hit_id) = res.target
        {
            let Some(hit) = state.get_controller_mut(&hit_id) else {
                return;
            };

            hit.damage(5.0);
        }
    }
}

impl ActiveItem for Weapon {
    fn on_update(&mut self, id: ControllerID, context: &GameContext, state: &mut GameState) {
        if context.input.key_held(MouseButton::Left) {
            self.on_shoot(id, context, state);
        }
    }

    fn on_equip(&mut self, _: &GameContext, _: &mut GameState) {}
    fn get_def(&self) -> &'static ItemDef {
        self.def
    }
}
