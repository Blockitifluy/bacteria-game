use crate::{
    GameContext,
    controller::{Controller, MoveDir},
    graphics::{Drawable, Texture},
    hitbox::Hitbox,
    sprite::Sprite,
};
use glfw::{Action, Key, WindowEvent};
use ultraviolet::{Mat4, Vec2};

/// Creates a new player
/// # Parameters
/// - `texture`: the texture assigned to the player sprite
/// # Returns
/// The player controller
#[must_use]
pub fn create_player(texture: &Texture) -> PlayerController<'_> {
    let camera = Camera::default();
    let hitbox = Hitbox::from_center(Vec2::zero(), Vec2::one() * 0.125);

    let mut player = Sprite::new_from_texture(texture);
    player.scale = Vec2::new(0.2, 0.2);

    PlayerController {
        max_speed: 1.0,
        current_speed: 0.0,
        acceleration: 1.5,
        player_sprite: player,
        camera,
        hitbox,
        move_dir: MoveDir::default(),
    }
}

/// The camera
#[derive(Default)]
pub struct Camera {
    /// The camera's transformation matrix.
    pub view: Mat4,
}

/// Controllers the player sprite.
pub struct PlayerController<'a> {
    /// The maximum walk speed
    pub max_speed: f32,
    /// The acceleration
    pub acceleration: f32,
    /// The player sprite
    pub player_sprite: Sprite<'a>,
    /// The controlled camera
    pub camera: Camera,
    hitbox: Hitbox,
    current_speed: f32,
    move_dir: MoveDir,
}

impl PlayerController<'_> {
    /// The hitbox of the player
    #[must_use]
    pub const fn hitbox(&self) -> Hitbox {
        self.hitbox
    }

    fn change_position(&mut self, diff: Vec2) {
        self.player_sprite.position += diff;
        self.camera.view = Mat4::identity().translated(&-self.player_sprite.position.xyz());
        self.hitbox.set_center(self.player_sprite.position);
    }

    fn push_out_of_hitboxes(&mut self, context: &GameContext) {
        let mut dir = Vec2::zero();

        let player_center = self.hitbox.center();
        for hitbox in self
            .hitbox
            .is_intersecting_any_hitbox(context.tilemesh.get_hitboxes())
        {
            let center = hitbox.center();

            dir += player_center - center;
        }

        if dir != Vec2::zero() {
            let norm_dir = dir.normalized();
            self.change_position(norm_dir * 0.025);
        }
    }

    fn move_player(&mut self, context: &GameContext) {
        let direction = self.move_dir.total_direction();
        let f_delta = context.delta as f32;

        if direction == Vec2::zero() {
            self.current_speed = 0f32.max(self.acceleration.mul_add(-f_delta, self.current_speed));
        } else {
            let move_dir = direction * self.current_speed * f_delta;

            self.current_speed = self
                .max_speed
                .min(self.acceleration.mul_add(f_delta, self.current_speed));
            self.change_position(move_dir);
            self.push_out_of_hitboxes(context);
        }
    }
}

impl Controller for PlayerController<'_> {
    fn update(&mut self, context: &GameContext) {
        for key in &context.window_events {
            use WindowEvent::Key as WKey;
            match key {
                WKey(Key::R, _, Action::Press, _) => {
                    self.player_sprite.rotation += 45f32.to_radians();
                }
                WKey(Key::W, _, action, _) => {
                    self.move_dir.forward = *action == Action::Press;
                }
                WKey(Key::S, _, action, _) => {
                    self.move_dir.backward = *action == Action::Press;
                }
                WKey(Key::A, _, action, _) => {
                    self.move_dir.left = *action == Action::Press;
                }
                WKey(Key::D, _, action, _) => {
                    self.move_dir.right = *action == Action::Press;
                }
                _ => {}
            }
        }

        self.move_player(context);
    }
}

impl Drawable for PlayerController<'_> {
    fn draw(&self, shader: &crate::graphics::Shader) {
        self.player_sprite.draw(shader);
    }
}
