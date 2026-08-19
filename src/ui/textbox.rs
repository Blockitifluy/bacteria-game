//! A label that's text that can be typed by the user
use crate::{
    game::GameContext,
    graphics::{Drawable, Shader},
    ui::{Interact, Label, Text, Texture, Transform, label::LabelBuilder},
};

/// A label that's text that can be typed by the user
pub struct Textbox {
    /// Inner label
    pub label: Label,
}

impl Transform for Textbox {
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

impl Texture for Textbox {
    fn texture(&self) -> &std::sync::Arc<crate::graphics::texture::Texture> {
        self.label.texture()
    }

    fn set_texture(&mut self, texture: std::sync::Arc<crate::graphics::texture::Texture>) {
        self.label.set_texture(texture);
    }
}

impl Drawable<(&GameContext, &Shader)> for Textbox {
    fn draw(&self, shader: &Shader, p: (&GameContext, &Shader)) {
        self.label.draw(shader, p);
    }
}

impl Text for Textbox {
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

impl Interact for Textbox {}

/// Builder for [`Textbox`]
#[derive(Clone)]
pub struct TextboxBuilder {
    pub(super) inner: LabelBuilder,
}

impl TextboxBuilder {
    /// Builds `self` to an [`Label`].
    /// # Returns
    /// The [`Label`], returns [`None`] when `texture` isn't set.
    #[must_use]
    #[inline]
    pub fn build(&self) -> Option<Textbox> {
        let label = self.inner.build()?;
        Some(Textbox { label })
    }

    /// Shorthand to `self.build().unwrap()`
    /// See more at [`Self::build`].
    /// # Panics
    /// Panics when the texture isn't set.
    /// # Returns
    /// [`Textbox`]
    #[must_use]
    #[inline]
    pub fn build_u(&self) -> Textbox {
        self.build().unwrap()
    }
}
