//! The controller of Bacteria
use bacteria_derive::SpeedCont;
use serde::{Deserialize, Serialize, de::Visitor, ser::SerializeStruct};
use std::{f32, sync::Arc};
use ultraviolet::Vec2;

use crate::{
    GameContext,
    controller::{
        Controller, ControllerID, HealthController, PathData, PathfindController,
        SavableController, SpeedCont,
    },
    game::{GameMode, GameState},
    graphics::{Drawable, Texture, texture::get_texture},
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

pub fn create_empty_bacteria() -> BacteriaController {
    let hitbox = Hitbox::from_center(Vec2::zero(), Vec2::one() * 0.2);

    let mut sprite = Sprite::new_from_texture(get_texture("bacteria_enemy"), 64);
    sprite.scale = Vec2::new(0.3, 0.3);
    sprite.z_index = 3;
    sprite.position = Vec2::zero();

    BacteriaController {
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
    }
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
        if state.gamemode != GameMode::Main {
            return;
        }

        if let Some(player_con) = state.map.controllers.get(&ControllerID::Player) {
            let pos = player_con.position();

            if context.current_time - self.since_last_pathfind >= Self::PATHFIND_COOLDOWN {
                self.pathfind(pos, &state.map);
                self.since_last_pathfind = context.current_time;
            }
        }

        self.move_to_pathfind(context.delta as f32);

        if self.health <= 0.0 {
            state.map.controllers.remove(self.id());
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

    fn as_seralized(&self) -> Option<(&'static str, &dyn erased_serde::Serialize)> {
        Some(("bacteria", self))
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

impl SavableController<'_> for BacteriaController {}

impl Serialize for BacteriaController {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("bacteria", 5)?;
        let pos = format!("{} {}", self.position().x, self.position().y);
        state.serialize_field("@pos", &pos)?;
        state.serialize_field("max-speed", &self.max_speed)?;
        state.serialize_field("acceleration", &self.acceleration)?;
        state.serialize_field("health", &self.health)?;
        state.serialize_field("max-health", &self.max_speed)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for BacteriaController {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct BacteriaVisitor;
        impl<'de> Visitor<'de> for BacteriaVisitor {
            type Value = BacteriaController;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct bacteria")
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

                let pos_iter = pos_raw.unwrap_or_else(String::new);
                let mut pos_iter = pos_iter.split_whitespace();

                let p_x: f32 = pos_iter.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
                let p_y: f32 = pos_iter.next().and_then(|y| y.parse().ok()).unwrap_or(0.0);

                let max_speed = max_speed.ok_or_else(|| Error::missing_field("max_speed"))?;
                let acceleration =
                    acceleration.ok_or_else(|| Error::missing_field("acceleration"))?;
                let health = health.ok_or_else(|| Error::missing_field("health"))?;
                let max_health = max_health.ok_or_else(|| Error::missing_field("max_health"))?;

                let mut bacteria = create_empty_bacteria();
                bacteria.set_position(Vec2::new(p_x, p_y));
                bacteria.max_speed = max_speed;
                bacteria.acceleration = acceleration;
                bacteria.health = health;
                bacteria.max_health = max_health;

                Ok(bacteria)
            }
        }

        const FIELD: &[&str] = &["@pos", "max-speed", "acceleration", "health", "max-health"];
        deserializer.deserialize_struct("bacteria", FIELD, BacteriaVisitor)
    }
}
