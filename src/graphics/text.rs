//! Renders text using [`Text`] from a [`String`]
use std::{collections::HashMap, sync::OnceLock};

use freetype::{Face, FtResult, Library, face::LoadFlag};
use prisma::Rgb;
use ultraviolet::{IVec2, Vec2, Vec4};

use crate::graphics::{Texture, drawable::Mesh, shader::types::text_shader};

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

fn load_characters<B: std::borrow::Borrow<[u8]>>(face: &Face<B>) -> FtResult<FontMap> {
    let mut font_map = HashMap::with_capacity(128);

    unsafe {
        gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);

        for c in 0..128u8 {
            face.load_char(c as usize, LoadFlag::RENDER)?;

            let mut texture_id = 0;
            gl::GenTextures(1, &raw mut texture_id);
            gl::BindTexture(gl::TEXTURE_2D, texture_id);

            let glyph = face.glyph();
            let bitmap = glyph.bitmap();
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RED.cast_signed(),
                bitmap.width(),
                bitmap.rows(),
                0,
                gl::RED,
                gl::UNSIGNED_BYTE,
                bitmap.buffer().as_ptr().cast(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_WRAP_S,
                gl::CLAMP_TO_EDGE.cast_signed(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_WRAP_T,
                gl::CLAMP_TO_EDGE.cast_signed(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::LINEAR.cast_signed(),
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MAG_FILTER,
                gl::LINEAR.cast_signed(),
            );

            let texture = Texture::from_id(texture_id);

            gl::BindTexture(gl::TEXTURE_2D, 0);

            let char_font = CharFont {
                texture,
                size: IVec2::new(bitmap.width(), bitmap.rows()),
                bearing: IVec2::new(glyph.bitmap_left(), glyph.bitmap_top()),
                advance: glyph.advance().x as i32,
            };
            font_map.insert(c as char, char_font);
        }

        Ok(FontMap(font_map))
    }
}

fn load_font() -> FtResult<FontMap> {
    let lib = Library::init()?;

    let font_bytes = include_bytes!("../resources/Roboto-Regular.ttf").as_slice();
    let face = lib.new_memory_face2(font_bytes, 0)?;
    face.set_char_size(40 * 64, 0, 50, 0)?;
    load_characters(&face)
}

/// A hashmap with keys [`char`] and character glyphs ([`CharFont`]) as values.
#[derive(Debug)]
pub struct FontMap(HashMap<char, CharFont>);

impl FontMap {
    /// Gets (or initalizes the font map).
    /// # Panics
    /// Panics when fonts fail to load.
    /// # Returns
    /// A static borrow of [`FontMap`].
    pub fn get_font_map() -> &'static Self {
        static FONT_MAP: OnceLock<FontMap> = OnceLock::new();
        FONT_MAP.get_or_init(|| {
            load_font().unwrap_or_else(|e| {
                rfd::MessageDialog::new()
                    .set_title("Couldn't load fonts")
                    .set_description(format!("{e:?}"))
                    .set_buttons(rfd::MessageButtons::Ok)
                    .set_level(rfd::MessageLevel::Error)
                    .show();
                panic!("Couldn't fonts: {e:?}");
            })
        })
    }

    /// Gets the character glyph based on the `i`.
    #[must_use]
    pub fn get(i: char) -> Option<&'static CharFont> {
        Self::get_font_map().0.get(&i)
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
pub fn get_text_width(text: &str, prop: &TextProp) -> f32 {
    text.chars()
        .filter_map(FontMap::get)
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

/// Renders text on a screen.
/// # Parameters
/// - `shader`: the text shader,
/// - `text`: the rendered text,
/// - `pos`: the pixel position,
/// - `prop`: the propetries of text,
/// - `font_map`,
/// - `mesh`: the mesh of the text
pub fn render_text(text: &str, pos: Vec2, prop: &TextProp, mesh: &Mesh, container_width: f32) {
    let text_shader = text_shader();
    text_shader.use_prog();
    text_shader.set_uniform(c"text_color", &prop.color);

    let text_width = get_text_width(text, prop);
    let offset = prop
        .horizontal_justify
        .get_text_pos(container_width, text_width);
    let mut x = pos.x + offset;
    unsafe {
        gl::ActiveTexture(gl::TEXTURE0);
        gl::BindVertexArray(mesh.vao);

        for ch in text.chars().filter_map(FontMap::get) {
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
