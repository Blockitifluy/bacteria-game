//! An [`ActiveItem`] of any type of weapon, melee or short/long ranged.
use glfw::MouseButton;
use kira::Tween;
use serde::Deserialize;
use ultraviolet::Vec2;

use crate::{
    controller::ControllerID,
    game::{GameContext, GameState},
    graphics::{
        particle::{Emitter, EmitterProperties},
        texture::get_texture,
    },
    item::{InnerDef, ItemDef, active::ActiveItem},
    map::{self, Map},
    raycast::{Ray, RayResult, RayTarget, raycast},
    tile::def::{GLASS, METAL_FLOOR},
};

/// The definition for [`Weapon`].
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct WeaponDef {
    /// The damage applied to the target of the weapon.
    pub damage: f32,
    /// How many bullets that can be fired every minute.
    pub rpm: f32,
    /// The range of the weapon.
    pub range: f32,
    /// Can break glass when fired.
    pub break_glass: bool,
}

/// An [`ActiveItem`] of any type of weapon, melee or short/long ranged.
pub struct Weapon {
    /// The definition of the [`Weapon`]
    pub def: &'static ItemDef,
    pub(super) last_fire: f64,
    pub(super) inner_def: WeaponDef,
}

// Main
impl Weapon {
    fn on_shoot(&mut self, id: ControllerID, context: &GameContext, state: &mut GameState) {
        if context.current_time - self.last_fire < 60.0 / f64::from(self.inner_def.rpm) {
            return;
        }
        self.last_fire = context.current_time;

        state.play_audio(context, "gunshot", |sound| {
            sound.set_volume(-1.0, Tween::default());
        });

        self.on_fire(id, context, state);
    }

    fn on_fire(&self, id: ControllerID, context: &GameContext, state: &mut GameState) {
        let Some(handler_controller) = state.map.controllers.get(&id) else {
            return;
        };

        let mouse_dir = context
            .input
            .mouse_pos_to_screen(state.camera.projection())
            .normalized();

        let mut ray = Ray::new(
            handler_controller.position(),
            mouse_dir * self.inner_def.range,
        );
        ray.ignore = Some(id);

        if let Some(res) = raycast(ray, &state.map) {
            self.on_hit(res, &mut state.map);
        }
    }

    fn on_hit(&self, res: RayResult, map: &mut map::Map) {
        match res.target {
            RayTarget::Controller(hit_id) => {
                let Some(hit) = map.controllers.get_mut(&hit_id) else {
                    return;
                };

                hit.damage(self.inner_def.damage);
            }
            RayTarget::Tile(coord) if self.inner_def.break_glass => {
                Self::spawn_impact_effect(res, map);

                let tile_manager = &mut map.tile_manager;
                if tile_manager.get_tile_id_at_global(coord) == Some(GLASS) {
                    let _ = tile_manager.modify_tile(coord, METAL_FLOOR, true);
                }
            }
            RayTarget::Tile(_) => (),
        }
    }
}

// Effects
impl Weapon {
    fn spawn_impact_effect(res: RayResult, map: &mut Map) {
        let prop = EmitterProperties {
            speed: 2.0,
            rotational_speed: 720f32.to_radians(),
            particle_lifetime: 0.25,
            rotation: crate::graphics::particle::ParticleRotation::Random,
            rate: 0.0,
            expire: Some(0.25),
            scale: Vec2::one() * 0.05,
            spawn_direction: crate::graphics::particle::SpawnDirection::vector_sector(
                res.normal,
                90.0f32.to_radians(),
            ),
        };
        let mut emitter = Emitter::new(get_texture("spark"), prop, res.hit);

        emitter.emit(5);
        let _ = map.controllers.insert(Box::new(emitter));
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

    fn new(def: &'static ItemDef) -> Option<Box<Self>> {
        let InnerDef::Weapon(ref inner_def) = def.inner_def else {
            return None;
        };

        Some(Box::new(Self {
            def,
            last_fire: 0.0,
            inner_def: inner_def.clone(),
        }))
    }
}
