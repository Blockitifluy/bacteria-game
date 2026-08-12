//! Renders text using [`Text`] from a [`String`]
use std::{
    collections::{HashMap, hash_map::Entry},
    ptr,
};

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2, Vec4};

use crate::graphics::{Drawable, Shader, Texture};

/// A character glyph
#[derive(Debug)]
pub struct CharFont {
    /// opengl texture of the glyph
    pub texture: Texture,
    /// The size of glyph
    pub size: IVec2,
    /// Offset from baseliine to left/top of glyph
    pub bearing: IVec2,
    /// Offset to advance to next glyph
    pub advance: i32,
}

/// A hashmap with keys [`char`] and character glyphs ([`CharFont`]) as values.
pub type FontMap = HashMap<char, CharFont>;

/// Builder for [`Text`].
#[derive(Clone)]
pub struct TextBuilder {
    text: String,
    pos: Vec2,
    scale: f32,
    color: Rgb<f32>,
}

impl TextBuilder {
    /// Creates a new builder with [`Default`] field values.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the text to `t`.
    #[must_use]
    #[inline]
    pub fn text(mut self, t: String) -> Self {
        self.text = t;
        self
    }

    /// Sets the position to `p`.
    #[must_use]
    #[inline]
    pub const fn pos(mut self, p: Vec2) -> Self {
        self.pos = p;
        self
    }

    /// Sets the position to `x` and `y`.
    #[must_use]
    #[inline]
    pub const fn xy(self, x: f32, y: f32) -> Self {
        self.pos(Vec2::new(x, y))
    }

    /// Sets the scale to `s`.
    #[must_use]
    #[inline]
    pub const fn scale(mut self, s: f32) -> Self {
        self.scale = s;
        self
    }

    /// Sets the color to `c`.
    #[must_use]
    #[inline]
    pub const fn color(mut self, c: Rgb<f32>) -> Self {
        self.color = c;
        self
    }

    /// Sets the rgb to `r`, `g` and `b`.
    #[must_use]
    #[inline]
    pub fn rgb(self, r: f32, g: f32, b: f32) -> Self {
        self.color(Rgb::new(r, g, b))
    }

    /// Creates [`Text`] from `self`.
    #[must_use]
    #[inline]
    pub fn to_text<'a>(&self, font_map: &'a FontMap) -> Text<'a> {
        Text::new(
            self.text.clone(),
            self.pos,
            self.scale,
            self.color,
            font_map,
        )
    }

    /// Adds `self` to `hander` with a `handle`.
    #[inline]
    pub fn add<'a>(&self, handler: &'a mut TextHandler<'a>, handle: TextHandle) {
        handler.new_text(handle, self.text.clone(), self.scale, self.pos, self.color);
    }
}

impl Default for TextBuilder {
    fn default() -> Self {
        Self {
            text: String::new(),
            scale: 1.0,
            pos: Vec2::zero(),
            color: Rgb::new(1.0, 1.0, 1.0),
        }
    }
}

/// This declares the scale and color of the text.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TextProp {
    /// Text scale
    pub scale: f32,
    /// Color
    pub color: Rgb<f32>,
}

impl Default for TextProp {
    fn default() -> Self {
        Self {
            scale: 1.0,
            color: Rgb::new(1.0, 1.0, 1.0),
        }
    }
}

/// Text shown on a window
#[derive(Clone)]
pub struct Text<'a> {
    /// The text shown
    pub text: String,
    /// Position of the text
    pub pos: Vec2,
    /// The propetry of the text. See [`TextProp`] for more.
    pub text_prop: TextProp,

    font_map: &'a FontMap,
    vao: u32,
    vbo: u32,
}

impl<'a> Text<'a> {
    /// Creates a new `self`.
    /// # Parameters
    /// - `text`: the text shown,
    /// - `pos`: Position of the text
    /// - `scale`: scale of text,
    /// - `color`: color,
    /// - `font_map`: character to glyph hashmap
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new(
        text: String,
        pos: Vec2,
        scale: f32,
        color: Rgb<f32>,
        font_map: &'a FontMap,
    ) -> Self {
        let mut text = Self {
            text,
            pos,
            text_prop: TextProp { scale, color },
            font_map,
            vao: 0,
            vbo: 0,
        };
        text.gen_buffers();
        text
    }

    /// Creates a new `self` from `text`.
    /// # Parameters
    /// - `text`: the text shown,
    /// # Returns
    /// `self`
    #[must_use]
    pub fn from_text(text: String, font_map: &'a FontMap) -> Self {
        Self::new(text, Vec2::zero(), 1.0, Rgb::new(1.0, 1.0, 1.0), font_map)
    }

    fn gen_buffers(&mut self) {
        unsafe {
            gl::GenVertexArrays(1, &raw mut self.vao);
            gl::GenBuffers(1, &raw mut self.vbo);

            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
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

impl Drawable for Text<'_> {
    fn draw(&self, shader: &Shader, (): ()) {
        render_text(
            shader,
            &self.text,
            self.pos,
            &self.text_prop,
            self.font_map,
            self.vao,
            self.vbo,
        );
    }
}

impl Drop for Text<'_> {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &raw const self.vao);
            gl::DeleteBuffers(1, &raw const self.vbo);
        }
    }
}

/// Renders text on a screen.
/// # Parameters
/// - `shader`: the text shader,
/// - `text`: the rendered text,
/// - `pos`: the pixel position,
/// - `prop`: the propetries of text,
/// - `font_map`,
/// - `vao`: Vertex Array Object,
/// - `vbo`: Vertex Buffer Object
pub fn render_text(
    shader: &Shader,
    text: &str,
    pos: Vec2,
    prop: &TextProp,
    font_map: &FontMap,
    vao: u32,
    vbo: u32,
) {
    shader.use_prog();
    shader.set_uniform(c"text_color", &prop.color);

    let mut x = pos.x;
    unsafe {
        gl::ActiveTexture(gl::TEXTURE0);
        gl::BindVertexArray(vao);

        for c in text.chars() {
            let Some(ch) = font_map.get(&c) else {
                continue;
            };

            let x_pos = (ch.bearing.x as f32).mul_add(prop.scale, x);
            let y_pos = ((ch.size.y - ch.bearing.y) as f32).mul_add(-prop.scale, pos.y);

            let w = ch.size.x as f32 * prop.scale;
            let h = ch.size.y as f32 * prop.scale;

            let vertices = [
                Vec4::new(x_pos, y_pos + h, 0.0, 0.0),
                Vec4::new(x_pos, y_pos, 0.0, 1.0),
                Vec4::new(x_pos + w, y_pos, 1.0, 1.0),
                Vec4::new(x_pos, y_pos + h, 0.0, 0.0),
                Vec4::new(x_pos + w, y_pos, 1.0, 1.0),
                Vec4::new(x_pos + w, y_pos + h, 1.0, 0.0),
            ];
            gl::BindTexture(gl::TEXTURE_2D, ch.texture.0);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
            gl::BufferSubData(
                gl::ARRAY_BUFFER,
                0,
                size_of_val(&vertices).cast_signed(),
                vertices.as_ptr().cast(),
            );
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);

            gl::DrawArrays(gl::TRIANGLES, 0, 6);

            x = ((ch.advance >> 6) as f32).mul_add(prop.scale, x);
        }

        gl::BindVertexArray(0);
        gl::BindTexture(gl::TEXTURE_2D, 0);
    }
}

/// The handle keys to [`TextHandler`]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TextHandle {
    /// FPS Counter
    FPS,
    /// FPS min counter
    FPSMin,
    /// Tile brush
    TileBrush,
    /// Director's Mode
    DirectorMode,

    /// Other type of key
    Other(Box<str>),
}

/// Handles all [`Text`] and draws it to the screen.
pub struct TextHandler<'a> {
    font_map: &'a FontMap,
    texts: HashMap<TextHandle, Text<'a>>,
}

impl<'a> TextHandler<'a> {
    /// Creates a new [`TextHandler`].
    /// # Parameters
    /// - `font_map`: font map,
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new(font_map: &'a FontMap) -> Self {
        Self {
            font_map,
            texts: HashMap::with_capacity(4),
        }
    }

    /// Gets the inner text handlers.
    #[must_use]
    pub const fn get_inner(&self) -> &HashMap<TextHandle, Text<'a>> {
        &self.texts
    }

    /// Gets the inner text handlers as a mutable reference.
    pub const fn get_inner_mut(&mut self) -> &mut HashMap<TextHandle, Text<'a>> {
        &mut self.texts
    }

    /// Gets the text object from `handle`.
    /// # Parameters
    /// - `handle`: text object key
    /// # Return
    /// A reference to the text object, can be [`None`].
    #[must_use]
    pub fn get_text(&self, handle: &TextHandle) -> Option<&Text<'a>> {
        self.texts.get(handle)
    }

    /// Gets the text object from `handle` as a mutable reference.
    /// # Parameters
    /// - `handle`: text object key
    /// # Return
    /// A mutable reference to the text object, can be [`None`].
    pub fn get_text_mut(&mut self, handle: &TextHandle) -> Option<&mut Text<'a>> {
        self.texts.get_mut(handle)
    }

    /// Sets the text from the `handle` to `new`.
    /// # Parameters
    /// - `handle`: text object key
    pub fn set_text(&mut self, handle: &TextHandle, new: &str) {
        let Some(text_obj) = self.get_text_mut(handle) else {
            return;
        };
        new.clone_into(&mut text_obj.text);
    }

    /// Creates a new text object.
    /// # Parameters
    /// - `handle`: key,
    /// - `text`: the inital text,
    /// - `pos`: pixel position,
    /// - `color`: text color
    /// # Returns
    /// [`Text`] as a mutable reference, can be [`None`].
    pub fn new_text_mut(
        &'a mut self,
        handle: TextHandle,
        text: String,
        scale: f32,
        pos: Vec2,
        color: Rgb<f32>,
    ) -> Option<&'a mut Text<'a>> {
        if let Entry::Vacant(e) = self.texts.entry(handle) {
            let text = Text::new(text, pos, scale, color, self.font_map);
            Some(e.insert(text))
        } else {
            None
        }
    }

    /// Creates a new text object.
    /// # Parameters
    /// - `handle`: key,
    /// - `text`: the inital text,
    /// - `pos`: pixel position,
    /// - `color`: text color
    pub fn new_text(
        &'a mut self,
        handle: TextHandle,
        text: String,
        scale: f32,
        pos: Vec2,
        color: Rgb<f32>,
    ) {
        self.new_text_mut(handle, text, scale, pos, color);
    }
}

impl Drawable for TextHandler<'_> {
    fn draw(&self, shader: &Shader, (): ()) {
        shader.use_prog();
        for text in self.texts.values() {
            text.draw(shader, ());
        }
    }
}
