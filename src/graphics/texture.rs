use imagine::{Bitmap, ImagineError};

#[derive(Debug)]
pub struct Texture(pub u32);

impl Texture {
    pub fn from_bytes(b: &[u8]) -> Result<Self, ImagineError> {
        use gl::TEXTURE_2D;

        let mut texture = 0;
        let bitmap: Bitmap = imagine::png::png_try_bitmap_rgba(b, false)?;

        unsafe {
            gl::GenTextures(1, &mut texture);
            assert_ne!(texture, 0);
            gl::BindTexture(TEXTURE_2D, texture);

            gl::TexParameteri(TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT.cast_signed());
            gl::TexParameteri(TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::REPEAT.cast_signed());

            // let border_color = [1.0, 1.0, 0.0, 1.0];
            // gl::TexParameterfv(TEXTURE_2D, gl::TEXTURE_BORDER_COLOR, border_color.as_ptr());

            gl::TexParameteri(
                TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::NEAREST_MIPMAP_NEAREST.cast_signed(),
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
            gl::GenerateMipmap(TEXTURE_2D);
            Ok(Self(texture))
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(1, &self.0);
        }
    }
}
