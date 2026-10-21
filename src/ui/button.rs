//! Contains the types [`TextButton`] and [`ImageButton`].
//!
//! The common trait: [`Button`] is used for both.
use ultraviolet::Vec2;

use crate::{
    game::GameContext,
    graphics::Drawable,
    ui::{
        Image, Interact, Label, Text, Texture, Transform, Visibility, image::ImageBuilder,
        label::LabelBuilder,
    },
};

/// A button of any type.
pub trait Button: Interact {}

// Text Button

/// A UI label button
pub struct TextButton {
    /// Inner label
    pub label: Label,
    enabled: bool,
}

impl Visibility for TextButton {
    fn visable(&self) -> bool {
        self.label.visable()
    }

    fn set_visibility(&mut self, visible: bool) {
        self.label.set_visibility(visible);
    }
}

impl Transform for TextButton {
    fn anchor_point(&self) -> ultraviolet::Vec2 {
        self.label.anchor_point()
    }
    fn position(&self) -> super::UDim2 {
        self.label.position()
    }
    fn size(&self) -> super::UDim2 {
        self.label.size()
    }
    fn z_index(&self) -> f32 {
        self.label.z_index()
    }

    fn set_anchor_point(&mut self, a: ultraviolet::Vec2) {
        self.label.set_anchor_point(a);
    }
    fn set_position(&mut self, p: super::UDim2) {
        self.label.set_position(p);
    }
    fn set_size(&mut self, size: super::UDim2) {
        self.label.set_size(size);
    }
    fn set_z_index(&mut self, z: f32) {
        self.label.set_z_index(z);
    }
}

impl Texture for TextButton {
    fn texture(&self) -> &std::sync::Arc<crate::graphics::texture::Texture> {
        self.label.texture()
    }

    fn set_texture(&mut self, texture: std::sync::Arc<crate::graphics::texture::Texture>) {
        self.label.set_texture(texture);
    }
}

impl Drawable<&GameContext> for TextButton {
    fn draw(&self, context: &GameContext) {
        if !self.visable() {
            return;
        }
        self.label.draw(context);
    }
}

impl Text for TextButton {
    fn text(&self) -> &str {
        self.label.text()
    }
    fn text_mut(&mut self) -> &mut String {
        self.label.text_mut()
    }
    fn set_text(&mut self, new: String) {
        self.label.set_text(new);
    }
}

impl Interact for TextButton {
    fn enabled(&self) -> bool {
        self.enabled
    }

    fn enable(&mut self, enable: bool) {
        self.enabled = enable;
    }
}
impl Button for TextButton {}

/// Builder for [`TextButton`].
pub struct TextButtonBuilder {
    pub(super) inner: LabelBuilder,
}

impl TextButtonBuilder {
    /// Maps `self` into `edit`.
    #[must_use]
    pub fn map<E: FnOnce(LabelBuilder) -> LabelBuilder>(self, edit: E) -> Self {
        edit(self.inner).to_button()
    }

    /// Builds `self` to an [`TextButton`].
    /// # Returns
    /// The [`TextButton`], returns [`None`] when `texture` isn't set.
    #[must_use]
    #[inline]
    pub fn build(&self) -> Option<TextButton> {
        let label = self.inner.build()?;
        Some(TextButton {
            label,
            enabled: true,
        })
    }

    /// Shorthand to `self.build().unwrap()`
    /// See more at [`Self::build`].
    /// # Panics
    /// Panics when the texture isn't set.
    /// # Returns
    /// [`TextButton`]
    #[must_use]
    #[inline]
    pub fn build_u(&self) -> TextButton {
        self.build().unwrap()
    }
}

// Image Button

/// A UI image button
pub struct ImageButton {
    /// Inner label
    pub image: Image,
    enabled: bool,
}

impl Visibility for ImageButton {
    fn visable(&self) -> bool {
        self.image.visable()
    }

    fn set_visibility(&mut self, visible: bool) {
        self.image.set_visibility(visible);
    }
}

impl Transform for ImageButton {
    fn anchor_point(&self) -> ultraviolet::Vec2 {
        self.image.anchor_point()
    }
    fn position(&self) -> super::UDim2 {
        self.image.position()
    }
    fn size(&self) -> super::UDim2 {
        self.image.size()
    }
    fn z_index(&self) -> f32 {
        self.image.z_index()
    }

    fn set_anchor_point(&mut self, a: ultraviolet::Vec2) {
        self.image.set_anchor_point(a);
    }
    fn set_position(&mut self, p: super::UDim2) {
        self.image.set_position(p);
    }
    fn set_size(&mut self, size: super::UDim2) {
        self.image.set_size(size);
    }
    fn set_z_index(&mut self, z: f32) {
        self.image.set_z_index(z);
    }
}

impl Texture for ImageButton {
    fn texture(&self) -> &std::sync::Arc<crate::graphics::texture::Texture> {
        &self.image.texture
    }

    fn set_texture(&mut self, texture: std::sync::Arc<crate::graphics::texture::Texture>) {
        self.image.texture = texture;
    }
}

impl Drawable<Vec2> for ImageButton {
    fn draw(&self, window_size: Vec2) {
        if !self.visable() {
            return;
        }
        self.image.draw(window_size);
    }
}

impl Interact for ImageButton {
    fn enabled(&self) -> bool {
        self.enabled
    }

    fn enable(&mut self, enable: bool) {
        self.enabled = enable;
    }
}
impl Button for ImageButton {}

/// Builder for [`ImageButton`].
pub struct ImageButtonBuilder {
    pub(super) inner: ImageBuilder,
}

impl ImageButtonBuilder {
    /// Maps `self` into `edit`.
    #[must_use]
    pub fn map<E: FnOnce(ImageBuilder) -> ImageBuilder>(self, edit: E) -> Self {
        edit(self.inner).to_button()
    }

    /// Builds `self` to an [`TextButton`].
    /// # Returns
    /// The [`TextButton`], returns [`None`] when `texture` isn't set.
    #[must_use]
    #[inline]
    pub fn build(&self) -> Option<ImageButton> {
        let image = self.inner.build()?;
        Some(ImageButton {
            image,
            enabled: true,
        })
    }

    /// Shorthand to `self.build().unwrap()`
    /// See more at [`Self::build`].
    /// # Panics
    /// Panics when the texture isn't set.
    /// # Returns
    /// [`TextButton`]
    #[must_use]
    #[inline]
    pub fn build_u(&self) -> ImageButton {
        self.build().unwrap()
    }
}
