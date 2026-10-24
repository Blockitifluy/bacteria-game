//! A safe `TEXTURE_2D` for OpenGL.
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

use bacteria_derive::load_textures_macro;
use imagine::{Bitmap, ImagineError};
use ultraviolet::IVec2;

/// A 2D texture.
#[derive(Debug)]
pub struct Texture(pub u32);

impl Texture {
    /// Creates `self` from bytes.
    /// # Parameters
    /// - `b`: the buffer for the image
    /// # Panics
    /// Panics when the texture isn't set correctly.
    /// # Returns
    /// `self`
    /// # Errors
    /// - [`ImagineError`]: returned when b is an invalid non-PNG image.
    pub fn from_bytes(b: &[u8], flip: bool) -> Result<Self, ImagineError> {
        use gl::TEXTURE_2D;

        let mut texture = 0;
        let bitmap: Bitmap = imagine::png::png_try_bitmap_rgba(b, flip)?;

        unsafe {
            gl::GenTextures(1, &raw mut texture);
            assert_ne!(texture, 0);
            gl::BindTexture(TEXTURE_2D, texture);

            gl::TexParameteri(TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT.cast_signed());
            gl::TexParameteri(TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::REPEAT.cast_signed());

            gl::TexParameteri(
                TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::NEAREST.cast_signed(),
            );
            gl::TexParameteri(
                TEXTURE_2D,
                gl::TEXTURE_MAG_FILTER,
                gl::NEAREST.cast_signed(),
            );

            gl::TexImage2D(
                TEXTURE_2D,
                0,
                gl::RGBA.cast_signed(),
                bitmap.width.try_into().unwrap(),
                bitmap.height.try_into().unwrap(),
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                bitmap.pixels.as_ptr().cast(),
            );
            Ok(Self(texture))
        }
    }

    /// Creates `self` from an opengl texture ID.
    /// # Parameters
    /// - `id`: the texture ID
    /// # Returns
    /// `self`
    #[must_use]
    pub const fn from_id(id: u32) -> Self {
        Self(id)
    }

    /// Gets the image size of `self`.
    /// # Returns
    /// The height and width in pixels
    #[must_use]
    pub fn get_texture_size(&self) -> IVec2 {
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, self.0);

            let (mut width, mut height) = (0, 0);
            gl::GetTexLevelParameteriv(gl::TEXTURE_2D, 0, gl::TEXTURE_WIDTH, &raw mut width);
            gl::GetTexLevelParameteriv(gl::TEXTURE_2D, 0, gl::TEXTURE_HEIGHT, &raw mut height);

            gl::BindTexture(gl::TEXTURE_2D, 0);

            IVec2::new(width, height)
        }
    }
}

impl Clone for Texture {
    fn clone(&self) -> Self {
        let org_size = self.get_texture_size();

        let mut new = 0;
        unsafe {
            gl::GenTextures(1, &raw mut new);
            assert_ne!(new, 0);
            gl::BindTexture(gl::TEXTURE_2D, new);
            gl::TexStorage2D(gl::TEXTURE_2D, 1, gl::RGBA, org_size.x, org_size.y);

            gl::CopyImageSubData(
                self.0,
                gl::TEXTURE_2D,
                0,
                0,
                0,
                0,
                new,
                gl::TEXTURE_2D,
                0,
                0,
                0,
                0,
                org_size.x,
                org_size.y,
                1,
            );

            // Parameters
            let (mut min_filter, mut mag_filter, mut wrap_s, mut wrap_t) = (0, 0, 0, 0);

            gl::BindTexture(gl::TEXTURE_2D, self.0);

            gl::GetTexParameteriv(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, &raw mut min_filter);
            gl::GetTexParameteriv(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, &raw mut mag_filter);
            gl::GetTexParameteriv(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, &raw mut wrap_s);
            gl::GetTexParameteriv(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, &raw mut wrap_t);

            gl::BindTexture(gl::TEXTURE_2D, new);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, min_filter);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, mag_filter);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, wrap_s);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, wrap_t);

            Self(new)
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(1, &raw const self.0);
        }
    }
}

/// A [`HashMap`] of [`Texture`]s that load when the game starts.
pub type TextureCollection = HashMap<&'static str, Arc<Texture>>;

load_textures_macro!("../resources/textures");

/// Gets all of the textures loaded when the game starts.
pub fn get_textures() -> &'static TextureCollection {
    static TEXTURES: OnceLock<TextureCollection> = OnceLock::new();

    TEXTURES.get_or_init(|| {
        println!("loading textures");
        load_textures()
    })
}

/// Gets the texture `name` from [`get_textures`].
#[must_use]
pub fn get_texture(name: &str) -> Arc<Texture> {
    let textures = get_textures();

    textures[name].clone()
}

/// Gets the texture `name` from [`get_textures`] and if there are no textures named `name` then
/// return [`None`].
#[must_use]
pub fn get_texture_none(name: &str) -> Option<Arc<Texture>> {
    let textures = get_textures();

    textures.get(name).cloned()
}
