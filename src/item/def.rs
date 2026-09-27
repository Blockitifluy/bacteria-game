//! Definition for items
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

use crate::{
    graphics::{Texture, texture::get_texture},
    item::{
        active::{ActiveItem, EmptyActive},
        weapon::{Weapon, WeaponDef},
    },
    sprite::SpriteTexture,
};
use with_builtin_macros::with_eager_expansions;

/// The definition for the tile.
#[derive(Debug)]
pub struct ItemDef {
    /// The item identifier
    pub id: &'static str,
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
            id: "no-name",
            frame_width: 32,
            drop_scale: 1.0,
            texture: get_texture("test"),
            inner_def: InnerDef::default(),
        }
    }
}

/// The more specific details about an item.
#[derive(Debug, Default)]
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
    ($($def:ident,$pattern:ident,$name:literal,$type:ty);+) => {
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
                    _ => panic!("def not a {}", $name),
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

    inner_def_var!(weapon, Weapon, "weapon", WeaponDef);
}

/// A macro defining all tiles.
/// # Example
/// ```rust norun
/// add_defs!(
/// // ..
/// // Name, unique ID, description, parameters;
/// "test", "test", /* for parameters, look at `TileDef` */;
/// )
/// ```
macro_rules! add_defs {
    ($($id:literal, $tex_name:literal, $($prop:ident: $value:expr),*);*;) => {
        /// Loads items definitions.
        /// # Parameters
        /// - `textures`: a texture map
        /// # Returns
        /// The def map
                #[allow(clippy::needless_update)]
        fn load_item_defs() -> DefCollection {
            DefCollection::from([
                $(($id, ItemDef { id: $id, texture: get_texture($tex_name), $($prop: $value,)* ..Default::default() }),)*
            ])
        }
    };
}

add_defs!(
    "test", "test",;
    "pistol", "pistol", frame_width: 64, drop_scale: 0.75, inner_def: InnerDef::Weapon(WeaponDef {
        damage: 15.0,
        rpm: 120.0,
        range: 2.5,
        break_glass: false
    });
    "ar", "ar", frame_width: 128, drop_scale: 1.5, inner_def: InnerDef::Weapon(WeaponDef {
        damage: 10.0,
        rpm: 500.0,
        range: 2.5,
        break_glass: true
    });
);

/// A [`HashMap`] of [`ItemDef`]s that load when the game starts.
pub type DefCollection = HashMap<&'static str, ItemDef>;

/// Gets all of the [`ItemDef`] loaded when the game starts.
#[must_use]
pub fn get_item_defs() -> &'static DefCollection {
    static DEFS: OnceLock<DefCollection> = OnceLock::new();

    DEFS.get_or_init(|| {
        println!("loading item defs");
        load_item_defs()
    })
}

/// Gets the [`ItemDef`] from `id` from [`get_item_defs`] and if there are no [`ItemDef`] with the `id` then
/// return [`None`].
#[must_use]
pub fn get_item_def(id: &str) -> Option<&'static ItemDef> {
    get_item_defs().get(id)
}
