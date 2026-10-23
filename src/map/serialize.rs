//! Custom serialize and deserialize methods, to save and load maps to XML files.
use super::Map;
use prisma::Rgb;
use serde::{Deserialize, Serialize, de::Visitor, ser::SerializeStruct};
use std::fmt::Write;
use ultraviolet::{IVec2, Vec2};

use crate::{
    graphics::texture::get_texture,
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

struct Lights<'a>(&'a [Light]);
impl Serialize for Lights<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("lights", self.0.len())?;
        for l in self.0 {
            state.serialize_field("light", l)?;
        }
        state.end()
    }
}

struct Props<'a>(&'a [Prop]);
impl Serialize for Props<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("props", self.0.len())?;
        for l in self.0 {
            state.serialize_field("prop", l)?;
        }
        state.end()
    }
}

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
        state.end()
    }
}

struct LightsVec(Vec<Light>);
impl<'de> Deserialize<'de> for LightsVec {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct LightsVisitor;

        impl<'de> Visitor<'de> for LightsVisitor {
            type Value = Vec<Light>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct lights")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                #[derive(Deserialize)]
                #[serde(field_identifier, rename_all = "snake_case")]
                enum Field {
                    Light,
                }

                let mut lights: Option<Vec<Light>> = None;

                while  map.next_key::<Field>()?.is_some() {
                    lights = Some(map.next_value()?);
                }

                let lights = lights.unwrap_or_default();

                Ok(lights)
            }
        }

        const FIELDS: &[&str] = &["light"];
        deserializer
            .deserialize_struct("lights", FIELDS, LightsVisitor)
            .map(Self)
    }
}
struct PropsVec(Vec<Prop>);
impl<'de> Deserialize<'de> for PropsVec {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct PropsVisitor;

        impl<'de> Visitor<'de> for PropsVisitor {
            type Value = Vec<Prop>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct props")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                #[derive(Deserialize)]
                #[serde(field_identifier, rename_all = "snake_case")]
                enum Field {
                    Prop,
                }

                let mut props: Option<Vec<Prop>> = None;

                while map.next_key::<Field>()?.is_some() {
                    props = Some(map.next_value()?);
                }

                let props = props.unwrap_or_default();

                Ok(props)
            }
        }

        const FIELDS: &[&str] = &["light"];
        deserializer
            .deserialize_struct("props", FIELDS, PropsVisitor)
            .map(Self)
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
                    }
                }

                let tile_manager = tile_manager.ok_or_else(|| Error::missing_field("tiles"))?;
                let lights = lights.ok_or_else(|| Error::missing_field("lights"))?;
                let props = props.ok_or_else(|| Error::missing_field("props"))?;

                Ok(self::Map::new(
                    tile_manager,
                    lights.0,
                    props.0,
                    std::collections::HashMap::new(),
                ))
            }
        }

        const FIELDS: &[&str] = &["name", "version", "tiles", "lights", "props"];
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
            .ok_or_else(|| Error::custom("position x"))?
            .parse()
            .map_err(Error::custom)?;
        let y: f32 = pos_iter
            .next()
            .ok_or_else(|| Error::custom("position y"))?
            .parse()
            .map_err(Error::custom)?;

        let mut color_iter = helper.color.split_whitespace();
        let red: f32 = color_iter
            .next()
            .ok_or_else(|| Error::custom("color red"))?
            .parse()
            .map_err(Error::custom)?;
        let green: f32 = color_iter
            .next()
            .ok_or_else(|| Error::custom("color green"))?
            .parse()
            .map_err(Error::custom)?;
        let blue: f32 = color_iter
            .next()
            .ok_or_else(|| Error::custom("color blue"))?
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
