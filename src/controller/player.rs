use crate::{
    GameContext,
    controller::{Controller, MoveDir, SpeedCont},
    graphics::{Drawable, Texture},
    hitbox::Hitbox,
    sprite::Sprite,
};
use bacteria_derive::SpeedCont;
use glfw::{Action, Key, WindowEvent};
use ultraviolet::{Mat4, Vec2};

/// Creates a new player
/// # Parameters
/// - `texture`: the texture assigned to the player sprite
/// # Returns
/// The player controller
#[must_use]
pub fn create_player(texture: &Texture) -> PlayerController<'_> {
    let start_pos = Vec2::new(1.0, 0.5);

    let camera = Camera {
        view: Mat4::identity().translated(&-start_pos.xyz()),
    };
    let hitbox = Hitbox::from_center(start_pos, Vec2::one() * 0.125);

    let mut sprite = Sprite::new_from_texture(texture);
    sprite.scale = Vec2::new(0.2, 0.2);
    sprite.position = start_pos;

    PlayerController {
        max_speed: 1.0,
        current_speed: 0.0,
        acceleration: 1.5,
        sprite,
        camera,
        hitbox,
        move_dir: MoveDir::default(),
    }
}

/// The camera
#[derive(Debug, Default)]
pub struct Camera {
    /// The camera's transformation matrix.
    pub view: Mat4,
}

/// Controls the player sprite.
#[derive(SpeedCont)]
pub struct PlayerController<'a> {
    /// The maximum walk speed
    pub max_speed: f32,
    /// The acceleration
    pub acceleration: f32,
    /// The player sprite
    pub sprite: Sprite<'a>,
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

    fn move_and_slide(&mut self, context: &GameContext, move_dir: Vec2) {
        let mut moved_hit = self
            .hitbox
            .centered(self.sprite.position + Vec2::new(move_dir.x, 0.0));
        // TODO: multi tile mesh
        if !context
            .tile_manager
            .is_hitbox_intersecting_with_collidable_tile(&moved_hit)
        {
            self.set_position(self.sprite.position + Vec2::new(move_dir.x, 0.0));
        }

        moved_hit.set_center(self.sprite.position + Vec2::new(0.0, move_dir.y));
        if !context
            .tile_manager
            .is_hitbox_intersecting_with_collidable_tile(&moved_hit)
        {
            self.set_position(self.sprite.position + Vec2::new(0.0, move_dir.y));
        }
    }

    fn move_player(&mut self, context: &GameContext) {
        let dir = self.move_dir.total_direction();
        let f_delta = context.delta as f32;

        self.accelerate(dir, f_delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * f_delta;

            self.move_and_slide(context, move_dir);
        }
    }
}

impl Controller for PlayerController<'_> {
    fn update(&mut self, context: &GameContext) {
        for key in &context.window_events {
            use WindowEvent::Key as WKey;
            match key {
                WKey(Key::R, _, Action::Press, _) => {
                    self.sprite.rotation += 45f32.to_radians();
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

    fn set_position(&mut self, new: Vec2) {
        self.sprite.position = new;
        self.camera.view = Mat4::identity().translated(&-self.sprite.position.xyz());
        self.hitbox.set_center(self.sprite.position);
    }
}

impl Drawable for PlayerController<'_> {
    fn draw(&self, shader: &crate::graphics::Shader) {
        self.sprite.draw(shader);
    }
}
