use std::sync::Arc;

use ultraviolet::{UVec2, Vec2};

use crate::{
    graphics::{Drawable, Shader, text::FontMap, texture},
    hitbox::Hitbox,
    ui::{UDim2, image::Image, label::Label},
};

/// ID for label FPS.
pub const FPS_LABEL: u32 = 0;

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
    fn absolute_size(&self, screen_size: UVec2) -> Vec2 {
        self.size().absolute_size(screen_size.into())
    }

    /// Gets the absolute position of `self`, accounting for the [`Self::anchor_point`].
    /// # Parameters
    /// - `screen_size`: the size of the screen
    /// # Returns
    /// The absolute UI position
    fn absolute_position(&self, screen_size: UVec2) -> Vec2 {
        self.position().absolute_size(screen_size.into())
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
    fn hitbox(&self, screen_size: UVec2) -> Hitbox {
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
    fn is_point_over(&self, screen_size: UVec2, point: Vec2) -> bool {
        let hitbox = self.hitbox(screen_size);
        hitbox.point_intersects(point)
    }
}

/// Has every UI element inside a [`Box`] smart pointer.
pub enum UIType {
    /// [`Label`]
    Label(Box<Label>),
    /// [`Image`]
    Image(Box<Image>),
}

macro_rules! ui_unwrap {
    ($($pat:path, $t:ty),*) => {

        /// Unwraps `self` as `T`.
        /// # Generic Parameters
        /// - `T`: the target UI
        /// # Returns
        /// A borrow of `T`
        pub fn unwrap_as<T: 'static>(&self) -> &T {
            use std::{any::TypeId, ptr::from_ref};
            let id = TypeId::of::<T>();

            match self {
                $($pat(inner) if id == TypeId::of::<$t>() => unsafe {
                    &*(from_ref::<$t>(inner.as_ref()).cast::<T>())
                },)*
                _ => panic!(
                    "UIType does not contain type {}",
                    std::any::type_name::<T>()
                ),
            }
        }


        /// Unwraps `self` as a mutable reference of `T`.
        /// # Generic Parameters
        /// - `T`: the target UI
        /// # Returns
        /// A mutable borrow of `T`
        pub fn unwrap_as_mut<T: 'static>(&mut self) -> &mut T {
            use std::{any::TypeId, ptr::from_mut};
            let id = TypeId::of::<T>();

            match self {
                $($pat(inner) if id == TypeId::of::<$t>() => unsafe {
                    &mut *(from_mut(inner.as_mut()).cast::<T>())
                },)*
                _ => panic!(
                    "UIType does not contain type {}",
                    std::any::type_name::<T>()
                ),
        }
    }
}}

impl UIType {
    ui_unwrap!(Self::Image, Image, Self::Label, Label);
}

impl Drawable<(UVec2, &Shader, &FontMap)> for UIType {
    fn draw(
        &self,
        shader: &Shader,
        (screen_size, text_shader, font_map): (UVec2, &Shader, &FontMap),
    ) {
        match self {
            Self::Label(l) => {
                l.draw(shader, (screen_size, text_shader, font_map));
            }
            Self::Image(i) => {
                i.draw(shader, screen_size);
            }
        }
    }
}
