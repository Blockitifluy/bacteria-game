//! A label that's text that can be typed by the user
use std::{ptr, sync::Arc};

use prisma::Rgb;
use ultraviolet::{Vec2, Vec4};

use crate::{
    game::GameContext,
    graphics::{
        self, Drawable, Shader,
        text::{TextProp, render_text},
    },
    ui::{Image, Interact, Text, Texture, Transform, UDim2, Visibility},
};

/// A label that's text that can be typed by the user
pub struct Textbox {
    /// Inner label
    pub frame: Image,
    /// The text shown when there is no [`Self::input_text`].
    pub placeholder_text: String,
    /// The input from the user.
    pub input_text: String,

    /// Propetries of the rendered text
    pub text_prop: TextProp,

    enabled: bool,

    text_vao: u32,
    text_vbo: u32,
}

impl Textbox {
    /// The builder for `self`.
    #[must_use]
    #[inline]
    pub fn builder() -> TextboxBuilder {
        TextboxBuilder::default()
    }

    fn get_displayed_text(&self) -> &str {
        if self.input_text.is_empty() {
            &self.placeholder_text
        } else {
            &self.input_text
        }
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

impl Visibility for Textbox {
    fn visable(&self) -> bool {
        self.frame.visable()
    }
    fn set_visibility(&mut self, visible: bool) {
        self.frame.set_visibility(visible);
    }
}

impl Transform for Textbox {
    fn anchor_point(&self) -> ultraviolet::Vec2 {
        self.frame.anchor_point()
    }
    fn position(&self) -> super::UDim2 {
        self.frame.position()
    }
    fn size(&self) -> super::UDim2 {
        self.frame.size()
    }
    fn z_index(&self) -> f32 {
        self.frame.z_index()
    }

    fn set_anchor_point(&mut self, a: ultraviolet::Vec2) {
        self.frame.set_anchor_point(a);
    }
    fn set_position(&mut self, p: super::UDim2) {
        self.frame.set_position(p);
    }
    fn set_size(&mut self, size: super::UDim2) {
        self.frame.set_size(size);
    }
    fn set_z_index(&mut self, z: f32) {
        self.frame.set_z_index(z);
    }
}

impl Texture for Textbox {
    fn texture(&self) -> &std::sync::Arc<crate::graphics::texture::Texture> {
        self.frame.texture()
    }

    fn set_texture(&mut self, texture: std::sync::Arc<crate::graphics::texture::Texture>) {
        self.frame.set_texture(texture);
    }
}

impl Drawable<(&GameContext, &Shader)> for Textbox {
    fn draw(&self, shader: &Shader, (game_context, text_shader): (&GameContext, &Shader)) {
        if !self.visable() {
            return;
        }
        self.frame.draw(shader, game_context.input.window_size);

        let pos: Vec2 = self.absolute_position(game_context.input.window_size);
        let display_text = self.get_displayed_text();

        render_text(
            text_shader,
            display_text,
            pos,
            &self.text_prop,
            &game_context.font_map,
            self.text_vao,
            self.text_vbo,
        );
    }
}

impl Text for Textbox {
    fn text(&self) -> &str {
        &self.input_text
    }
    fn text_mut(&mut self) -> &mut String {
        &mut self.input_text
    }
    fn set_text(&mut self, new: String) {
        self.input_text = new;
    }
}

impl Interact for Textbox {
    fn enabled(&self) -> bool {
        self.enabled
    }

    fn enable(&mut self, enable: bool) {
        self.enabled = enable;
    }
}

/// Builder for [`Textbox`]
#[derive(Clone)]
pub struct TextboxBuilder {
    position: UDim2,
    size: UDim2,
    z_index: f32,
    texture: Option<Arc<graphics::Texture>>,
    anchor_point: Vec2,

    placeholder_text: String,

    text_color: Rgb<f32>,
    text_scale: f32,
}

impl TextboxBuilder {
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
    pub fn texture(mut self, t: Arc<graphics::Texture>) -> Self {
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
    pub fn placeholder_text(mut self, t: &str) -> Self {
        t.clone_into(&mut self.placeholder_text);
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

    /// Builds `self` to an [`Textbox`].
    /// # Returns
    /// The [`Textbox`], returns [`None`] when `texture` isn't set.
    #[must_use]
    #[inline]
    pub fn build(&self) -> Option<Textbox> {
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

            let mut textbox = Textbox {
                frame,
                placeholder_text: self.placeholder_text.clone(),
                input_text: String::new(),
                text_prop: TextProp {
                    scale: self.text_scale,
                    color: self.text_color,
                },
                enabled: true,
                text_vao: 0,
                text_vbo: 0,
            };
            textbox.gen_text();
            textbox
        })
    }

    /// Shorthand to `self.build().unwrap()`
    /// See more at [`Self::build`].
    /// # Panics
    /// Panics when the texture isn't set.
    /// # Returns
    /// [`Label`]
    #[must_use]
    pub fn build_u(&self) -> Textbox {
        self.build().unwrap()
    }
}

impl Default for TextboxBuilder {
    fn default() -> Self {
        Self {
            position: UDim2::default(),
            size: UDim2::default(),
            z_index: 0.0,
            texture: None,
            anchor_point: Vec2::zero(),

            placeholder_text: String::new(),
            text_color: Rgb::new(1.0, 1.0, 1.0),
            text_scale: 1.0,
        }
    }
}
