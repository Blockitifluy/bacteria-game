//! Definition for items
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

use crate::{
    graphics::{Texture, texture::get_texture},
    item::{
        active::{ActiveItem, EmptyActive},
        serialize::deserialize_def_collection,
        weapon::{Weapon, WeaponDef},
    },
    sprite::SpriteTexture,
};
use serde::Deserialize;
use with_builtin_macros::with_eager_expansions;

/// The definition for the tile.
#[derive(Debug)]
pub struct ItemDef {
    /// The item identifier
    pub id: Arc<str>,
    /// The texture
    pub texture: Arc<Texture>,
    /// The width of frame
    pub frame_width: i32,
    /// The scale of the dropped item
    pub drop_scale: f32,
    /// The more specific definition of the def, e.g. can describe weapons and other tools.
    pub inner_def: InnerDef,
}

impl ItemDef {
    /// Gets [`Self::texture`] as a [`SpriteTexture`].
    #[must_use]
    pub fn sprite_texture(&self) -> SpriteTexture {
        SpriteTexture {
            texture: self.texture.clone(),
            frame_width: self.frame_width,
        }
    }

    /// Creates a new [`ActiveItem`] from `self`.
    #[must_use]
    pub fn new_active(&'static self) -> Option<Box<dyn ActiveItem>> {
        match &self.inner_def {
            InnerDef::Weapon(_) => Weapon::new(self).map(|x| x as _),
            InnerDef::None => EmptyActive::new(self).map(|x| x as _),
        }
    }
}

impl Default for ItemDef {
    fn default() -> Self {
        Self {
            id: "no-name".into(),
            frame_width: 32,
            drop_scale: 1.0,
            texture: get_texture("test"),
            inner_def: InnerDef::default(),
        }
    }
}

/// The more specific details about an item.
#[derive(Debug, Default, Deserialize)]
#[serde(rename = "#content", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum InnerDef {
    /// Nothing special about the item
    #[default]
    None,
    /// A weapon of any type.
    ///
    /// See [`WeaponDef`] for more.
    Weapon(WeaponDef),
}

macro_rules! inner_def_var {
    ($($def:ident,$pattern:ident,$type:ty);+) => {
    $(
        with_eager_expansions! {
            #[allow(missing_docs)]
            pub const fn #{ concat_idents!(is_, $def) }(&self) -> bool {
                matches!(self, Self::$pattern(_))
            }

            #[allow(missing_docs)]
            pub fn #{ concat_idents!(unwrap_, $def) }(&self) -> $type {
                match self {
                    Self::$pattern(def) => def.clone(),
                    _ => panic!("def not a {}", stringify!($def)),
                }
            }
        }
    )+
    };
}

impl InnerDef {
    /// Is `self` [`Self::None`]>
    #[must_use]
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    inner_def_var!(weapon, Weapon, WeaponDef);
}

// META

/// A [`HashMap`] of [`ItemDef`]s that load when the game starts.
pub type DefCollection = HashMap<Arc<str>, ItemDef>;

/// Gets all of the [`ItemDef`] loaded when the game starts.
/// # Panics
/// Panics if the `items.xml` doesn't is malformed.
#[must_use]
pub fn get_item_defs() -> &'static DefCollection {
    static DEFS: OnceLock<DefCollection> = OnceLock::new();

    DEFS.get_or_init(|| {
        let mut deserializer = serde_xml_rs::Deserializer::from_config(
            serde_xml_rs::SerdeXml::default(),
            include_bytes!("../resources/items.xml").as_slice(),
        );
        deserialize_def_collection(&mut deserializer).unwrap_or_else(|e| {
            rfd::MessageDialog::new()
                .set_title("Item Definition Loading Error")
                .set_level(rfd::MessageLevel::Error)
                .set_description(format!(
                    "Encountered an error when loading item definitions {e:?}"
                ))
                .set_buttons(rfd::MessageButtons::Ok)
                .show();
            panic!("item def loading error: {e:?}")
        })
    })
}

/// Gets the [`ItemDef`] from `id` from [`get_item_defs`] and if there are no [`ItemDef`] with the `id` then
/// return [`None`].
#[must_use]
pub fn get_item_def(id: &str) -> Option<&'static ItemDef> {
    get_item_defs().get(id)
}
