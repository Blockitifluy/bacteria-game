use std::{collections::HashMap, ptr};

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

pub struct Text<'a> {
    pub text: String,
    pub pos: Vec2,
    pub scale: f32,
    pub color: Rgb<f32>,

    font_map: &'a FontMap,
    vao: u32,
    vbo: u32,
}

impl<'a> Text<'a> {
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
            scale,
            color,
            font_map,
            vao: 0,
            vbo: 0,
        };
        text.gen_buffers();
        text
    }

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
    fn draw(&self, shader: &Shader) {
        shader.use_prog();
        shader.set_uniform(c"text_color", &self.color);

        let mut x = self.pos.x;
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindVertexArray(self.vao);

            for c in self.text.chars() {
                let Some(ch) = self.font_map.get(&c) else {
                    continue;
                };

                let x_pos = x + ch.bearing.x as f32 * self.scale;
                let y_pos = self.pos.y - (ch.size.y - ch.bearing.y) as f32 * self.scale;

                let w = ch.size.x as f32 * self.scale;
                let h = ch.size.y as f32 * self.scale;

                let vertices = [
                    Vec4::new(x_pos, y_pos + h, 0.0, 0.0),
                    Vec4::new(x_pos, y_pos, 0.0, 1.0),
                    Vec4::new(x_pos + w, y_pos, 1.0, 1.0),
                    Vec4::new(x_pos, y_pos + h, 0.0, 0.0),
                    Vec4::new(x_pos + w, y_pos, 1.0, 1.0),
                    Vec4::new(x_pos + w, y_pos + h, 1.0, 0.0),
                ];
                gl::BindTexture(gl::TEXTURE_2D, ch.texture.0);
                gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
                gl::BufferSubData(
                    gl::ARRAY_BUFFER,
                    0,
                    size_of_val(&vertices).cast_signed(),
                    vertices.as_ptr().cast(),
                );
                gl::BindBuffer(gl::ARRAY_BUFFER, 0);

                gl::DrawArrays(gl::TRIANGLES, 0, 6);

                x += (ch.advance >> 6) as f32 * self.scale;
            }

            gl::BindVertexArray(0);
            gl::BindTexture(gl::TEXTURE_2D, 0);
        }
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
