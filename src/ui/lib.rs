use std::sync::Arc;

use crate::{graphics::Texture, ui::UDim2};

/// Graphical user interface to has a position, size and a z index.
pub trait UITransform {
    /// [`UDim2`] position
    fn position(&self) -> UDim2;
    /// [`UDim2`] size
    fn size(&self) -> UDim2;
    /// The z index
    fn z_index(&self) -> f32;

    /// Sets the position to `p`.
    fn set_position(&mut self, p: UDim2);
    /// Sets the size to `size`.
    fn set_size(&mut self, size: UDim2);
    /// Sets the z index to `z`.
    fn set_z_index(&mut self, z: f32);
}

/// Graphical user interface has a texture.
pub trait UITexture {
    /// The texture
    fn texture(&self) -> &Arc<Texture>;
    /// Sets the texture to `texture`.
    fn set_texture(&mut self, texture: Arc<Texture>);
}
