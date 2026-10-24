//! Custom serialize and deserialize methods, to load item def from XML files.
use std::sync::Arc;

use serde::{Deserialize, de::Visitor};

use crate::{
    graphics::texture::get_texture,
    item::{DefCollection, InnerDef, ItemDef},
};

impl<'de> Deserialize<'de> for ItemDef {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct DefVisitor;
        impl<'de> Visitor<'de> for DefVisitor {
            type Value = ItemDef;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct item def")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                use serde::de::Error;

                #[derive(Deserialize)]
                #[serde(field_identifier, rename_all = "kebab-case")]
                enum Field {
                    #[serde(rename = "@id")]
                    ID,
                    Texture,
                    FrameWidth,
                    DropScale,
                    #[serde(rename = "#content")]
                    InnerDef,
                }

                let mut id: Option<Arc<str>> = None;
                let mut texture: Option<Box<str>> = None;
                let mut frame_width: Option<i32> = None;
                let mut drop_scale: Option<f32> = None;
                let mut inner_def: Option<InnerDef> = None;

                while let Some(key) = map.next_key()? {
                    match key {
                        Field::ID => id = Some(map.next_value::<Box<str>>()?.into()),
                        Field::Texture => texture = Some(map.next_value()?),
                        Field::FrameWidth => frame_width = Some(map.next_value()?),
                        Field::DropScale => drop_scale = Some(map.next_value()?),
                        Field::InnerDef => inner_def = Some(map.next_value()?),
                    }
                }

                let id = id.ok_or_else(|| Error::missing_field("id"))?;
                let texture_name = texture.ok_or_else(|| Error::missing_field("texture"))?;
                let frame_width = frame_width.ok_or_else(|| Error::missing_field("frame-width"))?;
                let drop_scale = drop_scale.ok_or_else(|| Error::missing_field("drop-scale"))?;
                let inner_def = inner_def.ok_or_else(|| Error::missing_field("#content"))?;

                Ok(ItemDef {
                    id,
                    texture: get_texture(&texture_name),
                    frame_width,
                    drop_scale,
                    inner_def,
                })
            }
        }

        const FIELDS: &[&str] = &["@id", "texture", "frame-width", "drop-scale", "#content"];
        deserializer.deserialize_struct("item", FIELDS, DefVisitor)
    }
}

/// Deserializes a [`DefCollection`].
/// # Parameters
/// - `deserializer`
/// # Errors
/// Errors from missing fields or from the deserializer.
/// # Returns
/// [`DefCollection`]
pub fn deserialize_def_collection<'de, D>(deserializer: D) -> Result<DefCollection, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct DefsVisitor;
    impl<'de> Visitor<'de> for DefsVisitor {
        type Value = DefCollection;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("struct defs")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::MapAccess<'de>,
        {
            #[derive(Deserialize)]
            #[serde(field_identifier, rename_all = "kebab-case")]
            enum Field {
                Item,
            }

            let mut collection: Option<Vec<ItemDef>> = None;
            while map.next_key::<Field>()?.is_some() {
                collection = Some(map.next_value()?);
            }

            Ok(collection
                .map(|defs| defs.into_iter().map(|d| (d.id.clone(), d)).collect())
                .unwrap_or_default())
        }
    }

    const FIELDS: &[&str] = &["item"];
    deserializer.deserialize_struct("defs", FIELDS, DefsVisitor)
}
