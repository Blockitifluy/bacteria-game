use prisma::Rgb;
use ultraviolet::Vec2;

#[derive(Debug)]
pub struct Light {
    pub position: Vec2,
    pub color: Rgb<f32>,
    pub radius: f32,
}

impl Light {
    pub fn new(position: Vec2, color: Rgb<f32>, radius: f32) -> Self {
        Self {
            position,
            color,
            radius,
        }
    }
}
