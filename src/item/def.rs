use std::{collections::HashMap, rc::Rc};

use crate::graphics::Texture;

/// The integer type used for storing item's IDs.
pub type ItemID = u32;

/// A hashmap defining all [`ItemDef`].
pub type DefMap = HashMap<ItemID, ItemDef>;

/// The definition for the tile.
#[derive(Debug)]
pub struct ItemDef {
    /// The name of the tile.
    pub name: &'static str,
    /// The item identifier
    pub id: ItemID,
    /// The texture
    pub texture: Rc<Texture>,
}

/// A macro defining all tiles.
/// # Example
/// ```norun
/// add_defs!(
/// // ..
/// // Name, unique ID, description, parameters;
/// "test", 0, "test", /* for parameters, look at `TileDef` */;
/// )
/// ```
macro_rules! add_defs {
    ($($name:literal, $id:literal, $tex_name:literal, $($prop:ident, $value:expr),*);*;) => {
        /// Loads items definitions.
        /// # Parameters
        /// - `textures`: a texture map
        /// # Returns
        /// The def map
        pub fn load_item_defs(textures: &HashMap<&'static str, Rc<Texture>>) -> DefMap {
            DefMap::from([(
                $($id, ItemDef { name: $name, id: $id, texture: textures[$tex_name].clone(), $($prop: $value,)*})*
            )])
        }
    };
}

add_defs!("test", 0, "test",;);
