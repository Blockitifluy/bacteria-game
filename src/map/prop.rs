//! A decorative object on the [`super::Map`].
use std::{
    collections::HashMap,
    ops::{Deref, DerefMut},
    sync::OnceLock,
};

use ultraviolet::Vec2;

use crate::graphics::{prelude::*, texture::get_texture_none};

/// A decorative object on the [`super::Map`].
///
/// This is a wrapper to [`Sprite`] as the `texture_name` is needed when saving.
#[derive(Debug)]
pub struct Prop {
    /// The exposed sprite
    pub inner: Sprite,
    texture_name: Box<str>,
}

impl Prop {
    /// Creates a new [`Prop`] from a `texture_name`.
    /// # Parameters
    /// - `texture_name`: name of texture,
    /// - `frame_width`: width of frame
    /// # Returns
    /// [`self`], or [`None`] if [`texture_name`] doesn't exist
    #[must_use]
    pub fn from_texture<S>(texture_name: S, frame_width: i32) -> Option<Self>
    where
        S: Into<Box<str>> + AsRef<str>,
    {
        let texture = get_texture_none(texture_name.as_ref())?;

        Some(Self {
            inner: Sprite::new_from_texture(texture, frame_width),
            texture_name: texture_name.into(),
        })
    }

    /// Creates a new [`Prop`] from a `def`.
    /// # Parameters
    /// - `def`: the definition of a prop
    /// # Returns
    /// [`self`], or [`None`] if def doesn't exist
    #[must_use]
    pub fn from_def(def: &PropDef) -> Option<Self> {
        Self::from_texture(def.texture_name, def.frame_width)
    }
    /// Creates a new [`Prop`] from `name`.
    /// # Parameters
    /// - `name`: the name of the [`PropDef`]
    /// # Returns
    /// [`self`], or [`None`] if name doesn't exist
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let def = PropDef::get_prop_defs().get(name)?;

        Self::from_def(def)
    }

    /// Gets the name of the texture.
    #[must_use]
    pub fn get_texture_name(&self) -> &str {
        &self.texture_name
    }

    /// Sets the texture of [`self`] based on the `new` texture.
    /// # Parameters
    /// - `new`: the new texture name,
    /// # Returns
    /// `true` if successful, otherwise `false`.
    pub fn set_texture_name(&mut self, new: &str) -> bool {
        let Some(def) = PropDef::get_prop_defs().get(new) else {
            return false;
        };

        let Some(texture) = get_texture_none(def.texture_name) else {
            return false;
        };

        self.inner.texture = SpriteTexture {
            texture,
            frame_width: def.frame_width,
        };
        self.texture_name = def.texture_name.into();

        true
    }
}

impl Directional for Prop {
    fn rotation(&self) -> f32 {
        self.inner.rotation()
    }

    fn set_rotation(&mut self, rot: f32) {
        self.inner.set_rotation(rot);
    }
}

impl Positional for Prop {
    fn position(&self) -> Vec2 {
        self.inner.position()
    }

    fn set_position(&mut self, pos: Vec2) {
        self.inner.set_position(pos);
    }
}

impl Drawable for Prop {
    fn draw(&self, (): ()) {
        self.inner.draw(());
    }
}

/// The props collection
#[derive(Debug, Default)]
pub struct Props(Vec<Prop>);
impl Deref for Props {
    type Target = Vec<Prop>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Props {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<Vec<Prop>> for Props {
    fn from(value: Vec<Prop>) -> Self {
        Self(value)
    }
}

/// A definition for a [`Prop`].
pub struct PropDef {
    /// The texture's name
    pub texture_name: &'static str,
    /// The width of each frame.
    pub frame_width: i32,
}

macro_rules! add_defs {
    ($($name:literal, $texture:literal, $frame_width:literal);*)  => {
        impl PropDef {
            /// Gets the loaded prop definitions.
            /// # Returns
            /// A hashmap of defs
            pub fn get_prop_defs() -> &'static HashMap<&'static str, PropDef> {
                static DEFS: OnceLock<HashMap<&str, PropDef>> = OnceLock::new();

                DEFS.get_or_init(|| {
                    HashMap::from([$(($name, PropDef { texture_name: $texture, frame_width: $frame_width } )),*])
                })
            }
        }
    };
}

add_defs!(
    "filing_cabinet", "filing_cabinet", 32;
    "test", "test", 64;
    "metal_crate", "metal_crate", 32;
    "paper_litter", "paper_litter", 32;
    "wall_light", "wall_light", 32
);
