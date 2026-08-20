//! A UI label
use std::{ptr, sync::Arc};

use prisma::Rgb;
use ultraviolet::{Vec2, Vec4};

use crate::{
    game::GameContext,
    graphics::{
        Drawable, Shader, Texture,
        text::{TextProp, render_text},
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

    text_vao: u32,
    text_vbo: u32,
}

impl Label {
    /// The builder for `self`.
    #[must_use]
    #[inline]
    pub fn builder() -> LabelBuilder {
        LabelBuilder::new()
    }

    fn gen_text(&mut self) {
        unsafe {
            gl::GenVertexArrays(1, &raw mut self.text_vao);
            gl::GenBuffers(1, &raw mut self.text_vbo);

            gl::BindVertexArray(self.text_vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.text_vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (size_of::<Vec4>() * 6).cast_signed(),
                ptr::null(),
                gl::DYNAMIC_DRAW,
            );
            gl::VertexAttribPointer(
                0,
                4,
                gl::FLOAT,
                gl::FALSE,
                size_of::<Vec4>() as i32,
                ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindVertexArray(0);
        }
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

impl Drawable<(&GameContext, &Shader)> for Label {
    fn draw(&self, shader: &Shader, (game_context, text_shader): (&GameContext, &Shader)) {
        if !self.visable() {
            return;
        }
        self.frame.draw(shader, game_context.input.window_size);

        let pos: Vec2 = self.absolute_position(game_context.input.window_size);

        render_text(
            text_shader,
            &self.text,
            pos,
            &self.text_prop,
            &game_context.font_map,
            self.text_vao,
            self.text_vbo,
        );
    }
}

impl Drop for Label {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &raw const self.text_vao);
            gl::DeleteBuffers(1, &raw const self.text_vbo);
        }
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
    pub fn text(mut self, t: &str) -> Self {
        t.clone_into(&mut self.text);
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
            let mut frame = Image {
                position: self.position,
                z_index: self.z_index,
                texture: texture.clone(),
                size: self.size,
                anchor_point: self.anchor_point,
                visible: true,

                vao: 0,
                vbo: 0,
                ebo: 0,
            };
            frame.gen_buffers();

            let mut label = Label {
                frame,
                text: self.text.clone(),
                text_prop: TextProp {
                    scale: self.text_scale,
                    color: self.text_color,
                },
                text_vao: 0,
                text_vbo: 0,
            };
            label.gen_text();
            label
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
        }
    }
}
