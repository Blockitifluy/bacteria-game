//! Module related to rendering graphics.
pub use camera::Camera;
pub use drawable::Drawable;
pub use gbuffer::GBuffer;
pub use shader::Shader;
pub use sprite::{Directional, Positional};
pub use texture::Texture;

pub mod camera;
pub mod drawable;
pub mod gbuffer;
pub mod particle;
pub mod shader;
pub mod sprite;
pub mod text;
pub mod texture;

/// Prelude exports for [`crate::graphics`].
pub mod prelude {
    pub use super::{
        drawable::{Drawable, Mesh},
        shader::{Shader, ShaderUniform, Shaders, get_shaders, types::*},
        sprite::*,
        texture::{Texture, get_texture},
    };
}
