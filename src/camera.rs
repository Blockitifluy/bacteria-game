use ultraviolet::Mat4;

/// The camera
#[derive(Default)]
pub struct Camera {
    /// The camera's transformation matrix.
    pub view: Mat4,
}
