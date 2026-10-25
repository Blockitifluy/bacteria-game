//! A controller created when an item is dropped on the floor.
use std::sync::atomic::{AtomicU32, Ordering};

use serde::{de::Visitor, ser::SerializeStruct};
use ultraviolet::Vec2;

use crate::{
    controller::{Controller, ControllerID, HealthController, SavableController},
    game::GameMode,
    graphics::Drawable,
    hitbox::Hitbox,
    item::{ItemDef, get_item_def},
    sprite::{Directional, Positional, Sprite},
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
        if state.gamemode != GameMode::Main {
            return;
        }

        let f_delta = context.delta as f32;

        self.update_physics(f_delta);
        self.move_and_slide(&state.map.tile_manager, self.velocity * f_delta);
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

    fn as_serialized(&self) -> Option<(&'static str, &dyn erased_serde::Serialize)> {
        Some(("dropped-item", self))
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

impl Positional for DroppedItem {
    fn set_position(&mut self, pos: Vec2) {
        self.sprite.set_position(pos);
        self.hitbox.set_center(pos);
    }

    fn position(&self) -> Vec2 {
        self.sprite.position()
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

impl SavableController<'_> for DroppedItem {}

impl serde::Serialize for DroppedItem {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("dropped-item", 3)?;
        let pos = format!("{} {}", self.position().x, self.position().y);
        state.serialize_field("@pos", &pos)?;
        state.serialize_field("type", self.def.id.as_ref())?;
        state.serialize_field("mass", &self.mass)?;
        state.end()
    }
}

impl<'de> serde::Deserialize<'de> for DroppedItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct ItemVisitor;
        impl<'de> Visitor<'de> for ItemVisitor {
            type Value = DroppedItem;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct dropped-item")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                use serde::de::Error;

                #[derive(serde::Deserialize)]
                #[serde(field_identifier, rename_all = "kebab-case")]
                enum Field {
                    #[serde(rename = "@pos")]
                    Pos,
                    Type,
                    Mass,
                }

                let mut pos: Option<String> = None;
                let mut type_: Option<String> = None;
                let mut mass: Option<f32> = None;

                while let Some(field) = map.next_key()? {
                    match field {
                        Field::Pos => pos = Some(map.next_value()?),
                        Field::Type => type_ = Some(map.next_value()?),
                        Field::Mass => mass = Some(map.next_value()?),
                    }
                }

                let pos_iter = pos.unwrap_or_default();
                let mut pos_iter = pos_iter.split_whitespace();
                let p_x: f32 = pos_iter.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
                let p_y: f32 = pos_iter.next().and_then(|y| y.parse().ok()).unwrap_or(0.0);

                let type_ = type_.ok_or_else(|| Error::missing_field("type"))?;

                let def = get_item_def(&type_).ok_or_else(|| {
                    Error::custom(format!("type {type_} was not found in item defs"))
                })?;
                let mass = mass.ok_or_else(|| Error::missing_field("mass"))?;

                let mut item = DroppedItem::new(def);
                item.set_position(Vec2::new(p_x, p_y));
                item.mass = mass;
                Ok(item)
            }
        }

        const FIELDS: &[&str] = &["@pos", "type", "mass"];
        deserializer.deserialize_struct("dropped-item", FIELDS, ItemVisitor)
    }
}
