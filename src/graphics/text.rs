//! Renders text using [`Text`] from a [`String`]
use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
};

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2, Vec4};

use crate::graphics::{Drawable, Texture, drawable::Mesh, shader::text_shader};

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
    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn text(mut self, t: String) -> Self {
        self.text = t;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn pos(mut self, p: Vec2) -> Self {
        self.pos = p;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn xy(self, x: f32, y: f32) -> Self {
        self.pos(Vec2::new(x, y))
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn scale(mut self, s: f32) -> Self {
        self.scale = s;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub const fn color(mut self, c: Rgb<f32>) -> Self {
        self.color = c;
        self
    }

    #[doc(hidden)]
    #[must_use]
    #[inline]
    pub fn rgb(self, r: f32, g: f32, b: f32) -> Self {
        self.color(Rgb::new(r, g, b))
    }

    /// Creates [`Text`] from `self`.
    #[must_use]
    #[inline]
    pub fn to_text(&self) -> Text {
        Text::new(self.text.clone(), self.pos, self.scale, self.color)
    }

    /// Adds `self` to `hander` with a `handle`.
    #[inline]
    pub fn add(&self, handler: &mut TextHandler, handle: TextHandle) {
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

/// The way that UI text is justified.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextJustify {
    /// Aligned to the left
    #[default]
    Left,
    /// Aligned to the center
    Center,
    /// Aligned to the right
    Right,
}

impl TextJustify {
    /// Gets the x offset of `text` justified on `container_width` and `text_width`.
    /// # Parameters
    /// - `container_width`: the width of the container
    /// - `text_width`: the width of the text
    /// # Returns
    /// The offset for text
    #[must_use]
    pub fn get_text_pos(self, container_width: f32, text_width: f32) -> f32 {
        match self {
            Self::Left => 0.0,
            Self::Center => (container_width - text_width) / 2.0,
            Self::Right => container_width - text_width,
        }
    }
}

/// Gets the width of `text` based on text `prop`.
/// # Parameters
/// - `text`: the provided text
/// - `prop`: the text propetries
/// - `font_map`: the font map
/// # Returns
/// The width of the text
#[must_use]
pub fn get_text_width(text: &str, prop: &TextProp, font_map: &FontMap) -> f32 {
    text.chars()
        .filter_map(|c| font_map.get(&c))
        .map(|ch| (ch.advance >> 6) as f32 * prop.scale)
        .sum()
}

/// This declares the scale and color of the text.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TextProp {
    /// Text scale
    pub scale: f32,
    /// Color
    pub color: Rgb<f32>,
    /// How text is aligened to a container.
    pub horizontal_justify: TextJustify,
}

impl Default for TextProp {
    fn default() -> Self {
        Self {
            scale: 1.0,
            color: Rgb::new(1.0, 1.0, 1.0),
            horizontal_justify: TextJustify::default(),
        }
    }
}

/// Text shown on a window
pub struct Text {
    /// The text shown
    pub text: String,
    /// Position of the text
    pub pos: Vec2,
    /// The propetry of the text. See [`TextProp`] for more.
    pub text_prop: TextProp,

    mesh: Mesh,
}

impl Text {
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
    pub fn new(text: String, pos: Vec2, scale: f32, color: Rgb<f32>) -> Self {
        let mesh = Mesh::create_text();

        Self {
            text,
            pos,
            text_prop: TextProp {
                scale,
                color,
                horizontal_justify: TextJustify::Left,
            },
            mesh,
        }
    }

    /// Creates a new `self` from `text`.
    /// # Parameters
    /// - `text`: the text shown,
    /// # Returns
    /// `self`
    #[must_use]
    pub fn from_text(text: String) -> Self {
        Self::new(text, Vec2::zero(), 1.0, Rgb::new(1.0, 1.0, 1.0))
    }
}

/// Renders text on a screen.
/// # Parameters
/// - `shader`: the text shader,
/// - `text`: the rendered text,
/// - `pos`: the pixel position,
/// - `prop`: the propetries of text,
/// - `font_map`,
/// - `mesh`: the mesh of the text
pub fn render_text(
    text: &str,
    pos: Vec2,
    prop: &TextProp,
    font_map: &FontMap,
    mesh: &Mesh,
    container_width: f32,
) {
    let text_shader = text_shader();
    text_shader.use_prog();
    text_shader.set_uniform(c"text_color", &prop.color);

    let text_width = get_text_width(text, prop, font_map);
    let offset = prop
        .horizontal_justify
        .get_text_pos(container_width, text_width);
    let mut x = pos.x + offset;
    unsafe {
        gl::ActiveTexture(gl::TEXTURE0);
        gl::BindVertexArray(mesh.vao);

        for ch in text.chars().filter_map(|c| font_map.get(&c)) {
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
            gl::BindBuffer(gl::ARRAY_BUFFER, mesh.vbo);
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
pub struct TextHandler {
    font_map: Arc<FontMap>,
    texts: HashMap<TextHandle, Text>,
}

impl TextHandler {
    /// Creates a new [`TextHandler`].
    /// # Parameters
    /// - `font_map`: font map,
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new(font_map: Arc<FontMap>) -> Self {
        Self {
            font_map,
            texts: HashMap::with_capacity(4),
        }
    }

    /// Gets the inner text handlers.
    #[must_use]
    pub const fn get_inner(&self) -> &HashMap<TextHandle, Text> {
        &self.texts
    }

    /// Gets the inner text handlers as a mutable reference.
    pub const fn get_inner_mut(&mut self) -> &mut HashMap<TextHandle, Text> {
        &mut self.texts
    }

    /// Gets the text object from `handle`.
    /// # Parameters
    /// - `handle`: text object key
    /// # Return
    /// A reference to the text object, can be [`None`].
    #[must_use]
    pub fn get_text(&self, handle: &TextHandle) -> Option<&Text> {
        self.texts.get(handle)
    }

    /// Gets the text object from `handle` as a mutable reference.
    /// # Parameters
    /// - `handle`: text object key
    /// # Return
    /// A mutable reference to the text object, can be [`None`].
    pub fn get_text_mut(&mut self, handle: &TextHandle) -> Option<&mut Text> {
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
        &mut self,
        handle: TextHandle,
        text: String,
        scale: f32,
        pos: Vec2,
        color: Rgb<f32>,
    ) -> Option<&mut Text> {
        if let Entry::Vacant(e) = self.texts.entry(handle) {
            let text = Text::new(text, pos, scale, color);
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
        &mut self,
        handle: TextHandle,
        text: String,
        scale: f32,
        pos: Vec2,
        color: Rgb<f32>,
    ) {
        self.new_text_mut(handle, text, scale, pos, color);
    }
}

impl Drawable for TextHandler {
    fn draw(&self, (): ()) {
        for text in self.texts.values() {
            render_text(
                &text.text,
                text.pos,
                &text.text_prop,
                &self.font_map,
                &text.mesh,
                0.0,
            );
        }
    }
}
