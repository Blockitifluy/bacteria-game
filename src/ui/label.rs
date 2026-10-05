//! A UI label
use std::sync::Arc;

use prisma::Rgb;
use ultraviolet::Vec2;

use crate::{
    game::GameContext,
    graphics::{
        Drawable, Texture,
        drawable::Mesh,
        text::{TextJustify, TextProp, render_text},
    },
    ui::{
        Text, Texture as UITexture, Transform, UDim2, Visibility, button::TextButtonBuilder,
        image::Image,
    },
};

/// A UI label
#[derive(Debug)]
pub struct Label {
    frame: Image,
    #[doc(hidden)]
    pub text: String,
    /// Propetries of the rendered text
    pub text_prop: TextProp,

    text_mesh: Mesh,
}

impl Label {
    /// The builder for `self`.
    #[must_use]
    #[inline]
    pub fn builder() -> LabelBuilder {
        LabelBuilder::new()
    }
}

impl Visibility for Label {
    fn visable(&self) -> bool {
        self.frame.visable()
    }

    fn set_visibility(&mut self, visible: bool) {
        self.frame.set_visibility(visible);
    }
}

impl Drawable<&GameContext> for Label {
    fn draw(&self, game_context: &GameContext) {
        if !self.visable() {
            return;
        }

        self.frame.draw(game_context.input.window_size);

        let pos: Vec2 = self.absolute_position(game_context.input.window_size);

        render_text(
            &self.text,
            pos,
            &self.text_prop,
            &game_context.font_map,
            &self.text_mesh,
            self.absolute_size(game_context.input.window_size).x,
        );
    }
}

impl Transform for Label {
    fn anchor_point(&self) -> Vec2 {
        self.frame.anchor_point
    }
    fn position(&self) -> UDim2 {
        self.frame.position
    }
    fn size(&self) -> UDim2 {
        self.frame.size
    }
    fn z_index(&self) -> f32 {
        self.frame.z_index
    }

    fn set_anchor_point(&mut self, a: Vec2) {
        self.frame.anchor_point = a;
    }
    fn set_position(&mut self, p: UDim2) {
        self.frame.position = p;
    }
    fn set_size(&mut self, size: UDim2) {
        self.frame.size = size;
    }
    fn set_z_index(&mut self, z: f32) {
        self.frame.z_index = z;
    }
}

impl UITexture for Label {
    fn texture(&self) -> &Arc<Texture> {
        &self.frame.texture
    }

    fn set_texture(&mut self, texture: Arc<Texture>) {
        self.frame.texture = texture;
    }
}

impl Text for Label {
    fn text(&self) -> &str {
        &self.text
    }
    fn text_mut(&mut self) -> &mut String {
        &mut self.text
    }
    fn set_text(&mut self, new: String) {
        self.text = new;
    }
}

/// Builder for [`Label`].
#[derive(Clone)]
pub struct LabelBuilder {
    position: UDim2,
    size: UDim2,
    z_index: f32,
    texture: Option<Arc<Texture>>,
    anchor_point: Vec2,

    text: String,
    text_color: Rgb<f32>,
    text_scale: f32,
    h_justify: TextJustify,
}

impl LabelBuilder {
    /// Creates a new builder.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn pos(mut self, p: UDim2) -> Self {
        self.position = p;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn size(mut self, s: UDim2) -> Self {
        self.size = s;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn z_index(mut self, z: f32) -> Self {
        self.z_index = z;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn anchor_point(mut self, a: Vec2) -> Self {
        self.anchor_point = a;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn texture(mut self, t: Arc<Texture>) -> Self {
        self.texture = Some(t);
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn remove_texture(mut self) -> Self {
        self.texture = None;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn text(mut self, t: impl Into<String>) -> Self {
        self.text = t.into();
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn text_color(mut self, c: Rgb<f32>) -> Self {
        self.text_color = c;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn text_scale(mut self, s: f32) -> Self {
        self.text_scale = s;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn text_h_justify(mut self, j: TextJustify) -> Self {
        self.h_justify = j;
        self
    }

    /// Instead of building into [`Label`], build as [`super::TextButton`].
    #[must_use]
    #[inline]
    pub const fn to_button(self) -> TextButtonBuilder {
        TextButtonBuilder { inner: self }
    }

    /// Builds `self` to an [`Label`].
    /// # Returns
    /// The [`Label`], returns [`None`] when `texture` isn't set.
    #[must_use]
    #[inline]
    pub fn build(&self) -> Option<Label> {
        self.texture.as_ref().map(|texture| {
            let frame = Image {
                position: self.position,
                z_index: self.z_index,
                texture: texture.clone(),
                size: self.size,
                anchor_point: self.anchor_point,
                visible: true,

                mesh: Mesh::create_ui(),
            };

            Label {
                frame,
                text: self.text.clone(),
                text_prop: TextProp {
                    scale: self.text_scale,
                    color: self.text_color,
                    horizontal_justify: self.h_justify,
                },
                text_mesh: Mesh::create_text(),
            }
        })
    }

    /// Shorthand to `self.build().unwrap()`
    /// See more at [`Self::build`].
    /// # Panics
    /// Panics when the texture isn't set.
    /// # Returns
    /// [`Label`]
    #[must_use]
    pub fn build_u(&self) -> Label {
        self.build().unwrap()
    }
}

impl Default for LabelBuilder {
    fn default() -> Self {
        Self {
            position: UDim2::default(),
            size: UDim2::default(),
            z_index: 0.0,
            texture: None,
            anchor_point: Vec2::zero(),

            text: String::new(),
            text_color: Rgb::new(1.0, 1.0, 1.0),
            text_scale: 1.0,
            h_justify: TextJustify::Left,
        }
    }
}
