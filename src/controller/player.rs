//! The player's controller
use std::{
    f32::{self, consts::PI},
    sync::Arc,
};

use crate::{
    GameContext,
    controller::{Controller, ControllerID, HealthController, SavableController, SpeedCont},
    game::{GameMode, GameState},
    graphics::{Drawable, Texture, texture::get_texture},
    hitbox::Hitbox,
    item::{DroppedItem, active::ActiveItem},
    raycast::{Ray, RayTarget, raycast_vec},
    sprite::{Directional, Sprite},
    tile::manager::TileManager,
};
use bacteria_derive::SpeedCont;
use glfw::Key;
use serde::{Deserialize, Serialize, de::Visitor, ser::SerializeStruct};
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

pub fn create_empty_player() -> PlayerController {
    let hitbox = Hitbox::from_center(Vec2::zero(), Vec2::one() * 0.125);

    let mut sprite = Sprite::new_from_texture(get_texture("test"), 64);
    sprite.scale = Vec2::new(0.2, 0.2);
    sprite.z_index = 3;
    sprite.position = Vec2::zero();

    PlayerController {
        max_speed: 1.0,
        current_speed: 0.0,
        acceleration: 1.5,
        equipped: None,

        health: 100.0,
        max_health: 100.0,

        sprite,
        hitbox,
    }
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
        let Some(item_drop) = state.map.controllers.get_as_mut::<DroppedItem>(&id) else {
            return false;
        };

        if let Some(equipped) = item_drop.def.new_active() {
            self.equipped = Some(equipped);
            if let Some(x) = self.equipped.as_mut() {
                x.on_equip(context, state);
            }

            state.map.controllers.remove(id);
            return true;
        }

        false
    }

    fn equip_dropped(&mut self, dir: Vec2, context: &GameContext, state: &mut GameState) {
        let mut ray = Ray::new(self.position(), dir * 0.5);
        ray.ignore = Some(self.id());

        for res in raycast_vec(ray, &state.map) {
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

        let _ = state.map.controllers.insert(Box::new(dropped));

        self.equipped = None;
    }
}

impl Controller for PlayerController {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        if state.gamemode != GameMode::Main {
            return;
        }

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

    fn as_seralized(&self) -> Option<(&'static str, &dyn erased_serde::Serialize)> {
        Some(("player", self))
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

impl SavableController<'_> for PlayerController {}

impl Serialize for PlayerController {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("player", 5)?;

        let pos = format!("{} {}", self.position().x, self.position().y);
        state.serialize_field("@pos", &pos)?;
        state.serialize_field("max-speed", &self.max_speed)?;
        state.serialize_field("acceleration", &self.acceleration)?;
        state.serialize_field("health", &self.health)?;
        state.serialize_field("max-health", &self.max_health)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for PlayerController {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct PlayerVisitor;
        impl<'de> Visitor<'de> for PlayerVisitor {
            type Value = PlayerController;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct player")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                use serde::de::Error;

                #[derive(Deserialize)]
                #[serde(field_identifier, rename_all = "kebab-case")]
                enum Field {
                    #[serde(rename = "@pos")]
                    Pos,
                    MaxSpeed,
                    Acceleration,
                    Health,
                    MaxHealth,
                }

                let mut pos_raw: Option<String> = None;
                let mut max_speed: Option<f32> = None;
                let mut acceleration: Option<f32> = None;
                let mut health: Option<f32> = None;
                let mut max_health: Option<f32> = None;

                while let Some(field) = map.next_key()? {
                    match field {
                        Field::Pos => pos_raw = Some(map.next_value()?),
                        Field::MaxSpeed => max_speed = Some(map.next_value()?),
                        Field::Acceleration => acceleration = Some(map.next_value()?),
                        Field::Health => health = Some(map.next_value()?),
                        Field::MaxHealth => max_health = Some(map.next_value()?),
                    }
                }

                let pos_iter = pos_raw.unwrap_or_default();
                let mut pos_iter = pos_iter.split_whitespace();

                let p_x: f32 = pos_iter.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
                let p_y: f32 = pos_iter.next().and_then(|y| y.parse().ok()).unwrap_or(0.0);

                let max_speed = max_speed.ok_or_else(|| Error::missing_field("max_speed"))?;
                let acceleration =
                    acceleration.ok_or_else(|| Error::missing_field("acceleration"))?;
                let health = health.ok_or_else(|| Error::missing_field("health"))?;
                let max_health = max_health.ok_or_else(|| Error::missing_field("max_health"))?;

                let mut player = create_empty_player();
                player.set_position(Vec2::new(p_x, p_y));
                player.max_speed = max_speed;
                player.acceleration = acceleration;
                player.health = health;
                player.max_health = max_health;

                Ok(player)
            }
        }

        const FIELD: &[&str] = &["@pos", "max-speed", "acceleration", "health", "max-health"];
        deserializer.deserialize_struct("player", FIELD, PlayerVisitor)
    }
}
