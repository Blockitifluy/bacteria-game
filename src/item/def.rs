//! Definition for items
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

use crate::{
    graphics::{Texture, texture::get_texture},
    item::active::{ActiveItem, Weapon},
    sprite::SpriteTexture,
};

/// The definition for the tile.
#[derive(Debug)]
pub struct ItemDef {
    /// The item identifier
    pub id: &'static str,
    /// The texture
    pub texture: Arc<Texture>,
    /// The width of frame
    pub frame_width: i32,
}

impl ItemDef {
    /// Gets [`Self::texture`] as a [`SpriteTexture`].
    pub fn sprite_texture(&self) -> SpriteTexture {
        SpriteTexture {
            texture: self.texture.clone(),
            frame_width: self.frame_width,
        }
    }

    /// Creates a new [`ActiveItem`] from `self`.
    pub fn new_active(&'static self) -> Option<Box<dyn ActiveItem>> {
        match self.id {
            "pistol" => Some(Box::new(Weapon {
                def: self,
                last_fire: 0.0,
            })),
            _ => None,
        }
    }
}

impl Default for ItemDef {
    fn default() -> Self {
        Self {
            id: "no-name",
            frame_width: 32,
            texture: get_texture("test"),
        }
    }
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
        fn load_item_defs() -> DefCollection {
            DefCollection::from([
                $(($id, ItemDef { id: $id, texture: get_texture($tex_name), $($prop: $value,)* ..Default::default() }),)*
            ])
        }
    };
}

add_defs!(
    "test", "test",;
    "pistol", "pistol", frame_width: 64;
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
pub fn get_item_def(id: &str) -> Option<&'static ItemDef> {
    get_item_defs().get(id)
}
