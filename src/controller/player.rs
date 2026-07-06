use crate::{
    GameContext,
    controller::{Controller, MoveDir},
    graphics::{Drawable, Texture},
    sprite::Sprite,
};
use glfw::{Action, Key, WindowEvent};
use ultraviolet::Vec2;

/// Creates a new player
/// # Parameters
/// - `texture`: the texture assigned to the player sprite
/// # Return
/// The player controller
#[must_use]
pub fn create_player(texture: &Texture) -> PlayerController<'_> {
    let mut player = Sprite::new_from_texture(texture);
    player.scale = Vec2::new(0.25, 0.25);

    PlayerController {
        speed: 1.0,
        player_sprite: player,
        move_dir: MoveDir::default(),
    }
}

/// Controllers the player sprite.
pub struct PlayerController<'a> {
    /// The walk speed
    pub speed: f32,
    /// The player sprite
    pub player_sprite: Sprite<'a>,
    move_dir: MoveDir,
}

impl PlayerController<'_> {
    fn move_player(&mut self, context: &GameContext) {
        let direction = self.move_dir.total_direction_unnormalized();

        if direction != Vec2::zero() {
            self.player_sprite.position +=
                direction.normalized() * self.speed * context.delta as f32;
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
