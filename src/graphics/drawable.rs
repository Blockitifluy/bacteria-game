use crate::graphics::Shader;
use ultraviolet::Vec2;

#[must_use]
pub fn square_vertices() -> [Vertex; 4] {
    [
        Vertex::new(Vec2::new(0.5, 0.5), Vec2::one()),
        Vertex::new(Vec2::new(0.5, -0.5), Vec2::unit_x()),
        Vertex::new(Vec2::new(-0.5, -0.5), Vec2::zero()),
        Vertex::new(Vec2::new(-0.5, 0.5), Vec2::unit_y()),
    ]
}

/// Indices of a square mesh
#[must_use]
pub const fn square_indices() -> [u32; 6] {
    [0, 1, 3, 1, 2, 3]
}

pub struct Vertex {
    pub position: Vec2,
    pub coord: Vec2,
}
impl Vertex {
    #[must_use]
    pub const fn new(position: Vec2, coord: Vec2) -> Self {
        Self { position, coord }
    }
}

impl Default for Vertex {
    fn default() -> Self {
        Self {
            position: Vec2::zero(),
            coord: Vec2::zero(),
        }
    }
}

pub trait Drawable {
    /// Draws `self` using the provided [`Shader`].
    /// # Parameters
    /// - `shader`: the shader program
    fn draw(&self, shader: &Shader);
}
