//! User interface
pub mod button;
pub mod gui;
pub mod image;
pub mod label;
pub mod textbox;
pub mod udim;
/// Prelude exports for [`crate::ui`].
pub mod prelude {
    pub use super::{
        Interact, Text, Texture as UITexture, Transform, UIType, Visibility,
        button::{Button, ImageButton, TextButton},
        gui::{GUI, UIHandle},
        image::Image,
        label::Label,
        textbox::Textbox,
        udim::*,
    };
}

use prelude::*;
use std::sync::Arc;

use ultraviolet::Vec2;

use crate::{
    game::GameContext,
    graphics::{Drawable, texture},
    physics::Hitbox,
};

/// The margin in a UI element.
#[derive(Default, Debug, PartialEq)]
pub struct Padding {
    #[doc(hidden)]
    pub left: f32,
    #[doc(hidden)]
    pub right: f32,
    #[doc(hidden)]
    pub top: f32,
    #[doc(hidden)]
    pub bottom: f32,
}

impl Padding {
    /// Creates a new [`Padding`].
    /// # Returns
    /// `self`
    #[must_use]
    #[inline]
    pub const fn new(left: f32, right: f32, top: f32, bottom: f32) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }
}

/// Graphical user interface has visablity.
pub trait Visibility {
    #[doc(hidden)]
    fn visable(&self) -> bool;
    #[doc(hidden)]
    fn set_visibility(&mut self, visible: bool);
}

/// Graphical user interface to has a position, size and a z index.
pub trait Transform {
    #[doc(hidden)]
    fn anchor_point(&self) -> Vec2;
    #[doc(hidden)]
    fn position(&self) -> UDim2;
    #[doc(hidden)]
    fn size(&self) -> UDim2;
    #[doc(hidden)]
    fn z_index(&self) -> f32;

    /// Gets the absolute size of `self`.
    /// # Parameters
    /// - `screen_size`: the size of the screen
    /// # Returns
    /// The absolute UI size
    fn absolute_size(&self, screen_size: Vec2) -> Vec2 {
        self.size().absolute_size(screen_size)
    }

    /// Gets the absolute position of `self`, accounting for the [`Self::anchor_point`].
    /// # Parameters
    /// - `screen_size`: the size of the screen
    /// # Returns
    /// The absolute UI position
    fn absolute_position(&self, screen_size: Vec2) -> Vec2 {
        self.position().absolute_size(screen_size)
            - self.anchor_point() * self.absolute_size(screen_size)
    }

    #[doc(hidden)]
    fn set_anchor_point(&mut self, a: Vec2);
    #[doc(hidden)]
    fn set_position(&mut self, p: UDim2);
    #[doc(hidden)]
    fn set_size(&mut self, size: UDim2);
    #[doc(hidden)]
    fn set_z_index(&mut self, z: f32);
}

/// Graphical user interface has a texture.
pub trait Texture {
    /// The texture
    fn texture(&self) -> &Arc<texture::Texture>;
    /// Sets the texture to `texture`.
    fn set_texture(&mut self, texture: Arc<texture::Texture>);
}

/// Graphical user interface that is interactable
pub trait Interact: Transform {
    /// The hitbox of the texture.
    /// # Parameters
    /// - `screen_size`
    /// # Returns
    /// [`Hitbox`]
    fn hitbox(&self, screen_size: Vec2) -> Hitbox {
        let pos = self.absolute_position(screen_size);
        let size = self.absolute_size(screen_size);

        Hitbox::from_size(pos, size)
    }

    /// Does the [`Interact::hitbox`] intersects with `point`.
    /// # Parameters
    /// - `screen_size`,
    /// - `point`: a point in screen space
    /// # Returns
    /// `true`, if `point` intersects with `self`.
    fn is_point_over(&self, screen_size: Vec2, point: Vec2) -> bool {
        let hitbox = self.hitbox(screen_size);
        hitbox.point_intersects(point)
    }

    #[doc(hidden)]
    fn enabled(&self) -> bool;
    #[doc(hidden)]
    fn enable(&mut self, enable: bool);
}

/// Graphical user interface containing text
pub trait Text {
    /// Gets the inner text as a [`str`].
    fn text(&self) -> &str;
    /// Gets the inner text as a mutable borrow of [`String`].
    fn text_mut(&mut self) -> &mut String;
    /// Sets the text to `new`.
    fn set_text(&mut self, new: String);
}

/// Has every UI element inside a [`Box`] smart pointer.
pub enum UIType {
    /// [`Label`]
    Label(Box<Label>),
    /// [`Image`]
    Image(Box<Image>),
    /// [`TextButton`]
    TextButton(Box<TextButton>),
    /// [`ImageButton`]
    ImageButton(Box<ImageButton>),
    /// [`Textbox`]
    Textbox(Box<Textbox>),
}

macro_rules! ui_unwrap {
    ($($pat:path: $t:ty),*) => {

        /// Converts `self` as `T`.
        /// # Generic Parameters
        /// - `T`: the target UI
        /// # Returns
        /// A borrow of `T`
        #[must_use]
        pub fn into<T: 'static>(&self) -> Option<&T> {
            use std::{any::TypeId, ptr::from_ref};
            let id = TypeId::of::<T>();

            match self {
                $($pat(inner) if id == TypeId::of::<$t>() => unsafe {
                    Some(&*(from_ref::<$t>(inner.as_ref()).cast::<T>()))
                },)*
                _ => None,
            }
        }


        /// Converts `self` as a mutable reference of `T`.
        /// # Generic Parameters
        /// - `T`: the target UI
        /// # Returns
        /// A mutable borrow of `T`
        #[must_use]
        pub fn into_mut<T: 'static>(&mut self) -> Option<&mut T> {
            use std::{any::TypeId, ptr::from_mut};
            let id = TypeId::of::<T>();

            match self {
                $($pat(inner) if id == TypeId::of::<$t>() => unsafe {
                    Some(&mut *(from_mut(inner.as_mut()).cast::<T>()))
                },)*
                _ => None,
        }
    }
}}

impl UIType {
    ui_unwrap!(
        Self::Image: Image,
        Self::Label: Label,
        Self::TextButton: TextButton,
        Self::ImageButton: ImageButton,
        Self::Textbox: Textbox
    );

    /// Unwraps `self` as a reference of `T`.
    /// # Generic Parameters
    /// - `T`: the target UI
    /// # Panics
    /// Panics when `T` is not in [`UIType`].
    /// # Returns
    /// A borrow of `T`
    #[must_use]
    pub fn unwrap_as<T: 'static>(&self) -> &T {
        self.into::<T>().unwrap_or_else(|| {
            panic!(
                "UIType does not contain type {}",
                std::any::type_name::<T>()
            )
        })
    }

    /// Unwraps `self` as a mutable reference of `T`.
    /// # Generic Parameters
    /// - `T`: the target UI
    /// # Panics
    /// Panics when `T` is not in [`UIType`].
    /// # Returns
    /// A mutable borrow of `T`
    #[must_use]
    pub fn unwrap_as_mut<T: 'static>(&mut self) -> &mut T {
        self.into_mut::<T>().unwrap_or_else(|| {
            panic!(
                "UIType does not contain type {}",
                std::any::type_name::<T>()
            )
        })
    }

    /// Does `self` implement [`Interact`].
    #[must_use]
    pub const fn is_interactable(&self) -> bool {
        matches!(
            self,
            Self::Textbox(_) | Self::TextButton(_) | Self::ImageButton(_)
        )
    }

    /// Converts self as [`Interact`], if possible.
    /// # Returns
    /// A [`Interact`] dynamic trait, can be [`None`]
    #[must_use]
    pub fn as_interactable(&self) -> Option<&dyn Interact> {
        match self {
            Self::TextButton(button) => Some(button.as_ref()),
            Self::ImageButton(button) => Some(button.as_ref()),
            Self::Textbox(textbox) => Some(textbox.as_ref()),
            _ => None,
        }
    }

    /// Converts self as [`Interact`], if possible.
    /// # Returns
    /// A [`Interact`] mutable dynamic trait, can be [`None`]
    #[must_use]
    pub fn as_interactable_mut(&mut self) -> Option<&mut dyn Interact> {
        match self {
            Self::TextButton(button) => Some(button.as_mut()),
            Self::ImageButton(button) => Some(button.as_mut()),
            Self::Textbox(textbox) => Some(textbox.as_mut()),
            _ => None,
        }
    }

    /// Converts self as [`Button`], if possible.
    /// # Returns
    /// A [`Button`] dynamic trait, can be [`None`].
    #[must_use]
    pub fn as_button(&self) -> Option<&dyn Button> {
        match self {
            Self::TextButton(button) => Some(button.as_ref()),
            Self::ImageButton(button) => Some(button.as_ref()),
            _ => None,
        }
    }

    /// Converts self as [`Button`], if possible.
    /// # Returns
    /// A [`Button`] mutable dynamic trait, can be [`None`].
    #[must_use]
    pub fn as_button_mut(&mut self) -> Option<&mut dyn Button> {
        match self {
            Self::TextButton(button) => Some(button.as_mut()),
            Self::ImageButton(button) => Some(button.as_mut()),
            _ => None,
        }
    }
}

impl Drawable<&GameContext> for UIType {
    fn draw(&self, game_context: &GameContext) {
        match self {
            Self::Label(l) => {
                l.draw(game_context);
            }
            Self::Image(i) => {
                i.draw(game_context.input.window_size);
            }
            Self::TextButton(t) => {
                t.draw(game_context);
            }
            Self::ImageButton(i) => {
                i.draw(game_context.input.window_size);
            }
            Self::Textbox(t) => {
                t.draw(game_context);
            }
        }
    }
}
