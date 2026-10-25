//! Custom serialize and deserialize methods, to save and load maps to XML files.
use super::Map;
use prisma::Rgb;
use serde::{
    Deserialize, Serialize,
    de::Visitor,
    ser::{SerializeMap, SerializeStruct},
};
use std::{collections::HashMap, fmt::Write};
use ultraviolet::{IVec2, Vec2};
use with_builtin_macros::with_eager_expansions;

use crate::{
    controller::{Controller, Controllers, bacteria::BacteriaController, player::PlayerController},
    graphics::texture::get_texture,
    item::DroppedItem,
    light::Light,
    map::Prop,
    sprite::Directional,
    tile::{
        atlas::{TILEMESH_AREA, TileID},
        def::load_atlas,
        manager::TileManager,
    },
};

// Map

macro_rules! obj_collection {
    ($n:ident, $i:ty, $collection_name:literal, $field_name:literal, $field:ident) => {
        struct $n<'a>(&'a [$i]);
        impl Serialize for $n<'_> {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let mut state = serializer.serialize_struct($collection_name, self.0.len())?;
                for o in self.0 {
                    state.serialize_field($field_name, o)?;
                }
                state.end()
            }
        }

        with_eager_expansions! {
            struct #{ concat_idents!($n, Vec) }(Vec<$i>);
            impl<'de> Deserialize<'de> for # { concat_idents!($n, Vec) } {
                fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    struct V;

                    impl<'de> Visitor<'de> for V {
                        type Value = Vec<$i>;

                        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                            f.write_str(concat!("struct ", $collection_name))
                        }

                        fn visit_map<A: serde::de::MapAccess<'de>>(
                            self,
                            mut map: A,
                        ) -> Result<Self::Value, A::Error> {
                            #[derive(Deserialize)]
                            #[serde(field_identifier, rename_all = "kebab-case")]
                            enum Field {
                                $field,
                            }

                            let mut objs: Option<Vec<$i>> = None;

                            while map.next_key::<Field>()?.is_some() {
                                objs = Some(map.next_value()?);
                            }

                            Ok(objs.unwrap_or_default())
                        }
                    }

                    const FIELDS: &[&str] = &[$field_name];
                    deserializer
                        .deserialize_struct($collection_name, FIELDS, V)
                        .map(Self)
                }
            }
        }
    };
}

obj_collection!(Lights, Light, "lights", "light", Light);
obj_collection!(Props, Prop, "props", "prop", Prop);

impl Serialize for self::Map {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("map", 5)?;
        state.serialize_field("name", "export")?;
        state.serialize_field("version", env!("CARGO_PKG_VERSION"))?;
        state.serialize_field("tiles", &self.tile_manager)?;
        state.serialize_field("lights", &Lights(&self.lights))?;
        state.serialize_field("props", &Props(&self.props))?;
        state.serialize_field("controllers", &self.controllers)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for self::Map {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "snake_case")]
        enum Field {
            Name,
            Version,
            Tiles,
            Lights,
            Props,
            Controllers,
        }

        struct MapVisitor;

        impl<'de> Visitor<'de> for MapVisitor {
            type Value = self::Map;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct map")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                use serde::de::Error;

                // Name is unused and version is not used in the map struct
                // let mut name: Option<String> = None;
                // let mut version: Option<String> = None;
                let mut tile_manager: Option<TileManager> = None;
                let mut lights: Option<LightsVec> = None;
                let mut props: Option<PropsVec> = None;
                let mut controllers: Option<Controllers> = None;

                while let Some(key) = map.next_key()? {
                    match key {
                        Field::Name => {
                            map.next_value::<String>()?;
                        }
                        Field::Version => {
                            // UNUSED
                            // version = Some(map.next_value()?)
                            map.next_value::<String>()?;
                        }
                        Field::Tiles => tile_manager = Some(map.next_value()?),
                        Field::Lights => lights = Some(map.next_value()?),
                        Field::Props => props = Some(map.next_value()?),
                        Field::Controllers => controllers = Some(map.next_value()?),
                    }
                }

                let tile_manager = tile_manager.ok_or_else(|| Error::missing_field("tiles"))?;
                let lights = lights.ok_or_else(|| Error::missing_field("lights"))?;
                let props = props.ok_or_else(|| Error::missing_field("props"))?;
                let controllers = controllers.ok_or_else(|| Error::missing_field("controllers"))?;

                Ok(self::Map::new(tile_manager, lights.0, props.0, controllers))
            }
        }

        const FIELDS: &[&str] = &["name", "version", "tiles", "lights", "props", "controllers"];
        deserializer.deserialize_struct("map", FIELDS, MapVisitor)
    }
}

// Tile Manager

#[derive(Deserialize, Serialize)]
struct TileEntry {
    #[serde(rename = "@pos")]
    pos: String,
    #[serde(rename = "#text")]
    tdata: String,
}

impl Serialize for TileManager {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let tiles = self.get_inner_meshs();
        let mut state = serializer.serialize_struct("tiles", tiles.len())?;

        let mut entries = Vec::with_capacity(tiles.len());
        let mut form = String::with_capacity(4);
        for (pos, tile) in tiles {
            form.clear();
            let _ = write!(&mut form, "{} {}", pos.x, pos.y);

            let tdata: Vec<u8> = tile
                .get_tile_data()
                .iter()
                .flat_map(|x| x.to_be_bytes())
                .collect();
            let hex = hex::encode(&tdata);

            entries.push(TileEntry {
                pos: form.clone(),
                tdata: hex,
            });
        }
        state.serialize_field("li", &entries)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for TileManager {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct TileVisitor;

        impl<'de> Visitor<'de> for TileVisitor {
            type Value = TileManager;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct tile manager")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                use serde::de::Error;

                #[derive(Deserialize)]
                #[serde(field_identifier, rename_all = "snake_case")]
                enum Field {
                    Li,
                }

                let mut entries: Option<Vec<TileEntry>> = None;

                while map.next_key::<Field>()?.is_some() {
                    entries = Some(map.next_value()?);
                }

                let entries = entries.unwrap_or_default();

                let atlas = std::sync::Arc::new(load_atlas(
                    get_texture("ship_atlas"),
                    get_texture("ship_atlas_transparency"),
                ));

                let mut tile_manager = TileManager::new(atlas);

                for entry in entries {
                    let mut pos_iter = entry.pos.split_whitespace();
                    let px: i32 = pos_iter
                        .next()
                        .ok_or_else(|| Error::custom("position x"))?
                        .parse()
                        .map_err(Error::custom)?;
                    let py: i32 = pos_iter
                        .next()
                        .ok_or_else(|| Error::custom("position y"))?
                        .parse()
                        .map_err(Error::custom)?;

                    let tile_data: Vec<u16> = hex::decode(&entry.tdata)
                        .map_err(Error::custom)?
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|x| TileID::from_be_bytes([x[0], x[1]]))
                        .collect();
                    if tile_data.len() != TILEMESH_AREA as usize {
                        return Err(Error::invalid_length(tile_data.len(), &self));
                    }

                    let _ = tile_manager.create_mesh(IVec2::new(px, py), tile_data);
                }

                Ok(tile_manager)
            }
        }

        const FIELDS: &[&str] = &["li"];
        deserializer.deserialize_struct("tiles", FIELDS, TileVisitor)
    }
}

// Controllers

impl Serialize for Controllers {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let savable: Vec<_> = self
            .get_controllers()
            .filter_map(|x| x.as_seralized())
            .collect();

        let mut state = serializer.serialize_map(Some(savable.len()))?;
        for (name, c) in savable {
            state.serialize_key(name)?;
            state.serialize_value(c)?;
        }

        state.end()
    }
}

impl<'de> Deserialize<'de> for Controllers {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct ControllersVisitor;
        impl<'de> Visitor<'de> for ControllersVisitor {
            type Value = Controllers;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("map controllers")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                #[derive(Deserialize)]
                #[serde(field_identifier, rename_all = "kebab-case")]
                #[non_exhaustive]
                enum Field {
                    Player,
                    Bacteria,
                    DroppedItem,
                }

                let mut controllers: Vec<Box<dyn Controller>> = Vec::with_capacity(16);

                while let Some(field) = map.next_key()? {
                    match field {
                        Field::Player => {
                            let player: PlayerController = map.next_value()?;
                            controllers.push(Box::new(player));
                        }
                        Field::Bacteria => {
                            let bacteria: BacteriaController = map.next_value()?;
                            controllers.push(Box::new(bacteria));
                        }
                        Field::DroppedItem => {
                            let item: DroppedItem = map.next_value()?;
                            controllers.push(Box::new(item));
                        }
                    }
                }

                let controllers: Controllers = controllers.into();

                Ok(controllers)
            }
        }

        deserializer.deserialize_map(ControllersVisitor)
    }
}

// Prop

impl Serialize for Prop {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("prop", 5)?;

        let mut form = format!(
            "{} {} {}",
            self.inner.position.x, self.inner.position.y, self.inner.z_index
        );

        state.serialize_field("@texture", self.get_texture_name())?;
        state.serialize_field("pos", &form)?;
        state.serialize_field("rot", &self.inner.rotation().to_degrees())?;

        form.clear();
        let _ = write!(&mut form, "{} {}", self.inner.scale.x, self.inner.scale.y);

        state.serialize_field("scale", &form)?;
        state.serialize_field("frame", &self.inner.frame)?;
        state.end()
    }
}

#[derive(Deserialize)]
struct PropHelper {
    #[serde(rename = "@texture")]
    texture_name: String,
    pos: String,
    rot: f32,
    scale: String,
    frame: u32,
}

impl<'de> Deserialize<'de> for Prop {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;
        let h = PropHelper::deserialize(deserializer)?;

        let mut pos_iter = h.pos.split_whitespace();
        let px: f32 = pos_iter
            .next()
            .ok_or_else(|| Error::custom("position x"))?
            .parse()
            .map_err(Error::custom)?;
        let py: f32 = pos_iter
            .next()
            .ok_or_else(|| Error::custom("position y"))?
            .parse()
            .map_err(Error::custom)?;
        let z: i32 = pos_iter
            .next()
            .ok_or_else(|| Error::custom("z-index"))?
            .parse()
            .map_err(Error::custom)?;

        let mut scale_iter = h.scale.split_whitespace();
        let sx: f32 = scale_iter
            .next()
            .ok_or_else(|| Error::custom("scale x"))?
            .parse()
            .map_err(Error::custom)?;
        let sy: f32 = scale_iter
            .next()
            .ok_or_else(|| Error::custom("scale y"))?
            .parse()
            .map_err(Error::custom)?;

        let mut prop = Self::from_name(&h.texture_name)
            .ok_or_else(|| Error::custom("invalid texture name"))?;
        prop.inner.rotation = h.rot.to_radians();
        prop.inner.frame = h.frame;
        prop.inner.z_index = z;
        prop.inner.position = Vec2::new(px, py);
        prop.inner.scale = Vec2::new(sx, sy);
        Ok(prop)
    }
}

// Light

impl Serialize for Light {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("light", 4)?;

        let mut form = format!("{} {}", self.position.x, self.position.y);
        state.serialize_field("pos", &form)?;

        form.clear();
        let _ = write!(
            &mut form,
            "{} {} {}",
            self.color.red(),
            self.color.green(),
            self.color.blue()
        );

        state.serialize_field("color", &form)?;
        state.serialize_field("radius", &self.radius)?;
        state.serialize_field("intensity", &self.intensity)?;

        state.end()
    }
}

#[derive(Deserialize)]
struct LightHelper {
    pos: String,
    color: String,
    radius: f32,
    intensity: f32,
}

impl<'de> Deserialize<'de> for Light {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;
        let helper = LightHelper::deserialize(deserializer)?;

        let mut pos_iter = helper.pos.split_whitespace();
        let x: f32 = pos_iter
            .next()
            .ok_or_else(|| Error::missing_field("position x"))?
            .parse()
            .map_err(Error::custom)?;
        let y: f32 = pos_iter
            .next()
            .ok_or_else(|| Error::missing_field("position y"))?
            .parse()
            .map_err(Error::custom)?;

        let mut color_iter = helper.color.split_whitespace();
        let red: f32 = color_iter
            .next()
            .ok_or_else(|| Error::missing_field("color red"))?
            .parse()
            .map_err(Error::custom)?;
        let green: f32 = color_iter
            .next()
            .ok_or_else(|| Error::missing_field("color green"))?
            .parse()
            .map_err(Error::custom)?;
        let blue: f32 = color_iter
            .next()
            .ok_or_else(|| Error::missing_field("color blue"))?
            .parse()
            .map_err(Error::custom)?;

        Ok(Self {
            position: Vec2::new(x, y),
            color: Rgb::new(red, green, blue),
            radius: helper.radius,
            intensity: helper.intensity,
        })
    }
}
