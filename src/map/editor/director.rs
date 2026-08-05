//! An editing player.
use std::fmt;

use bacteria_derive::SpeedCont;
use glfw::{Action, Key, Modifiers, MouseButton, WindowEvent};
use ultraviolet::{Mat4, Vec2, Vec3};

use crate::{
    controller::{Controller, ControllerID, HealthController, MoveDir, SpeedCont, player::Camera},
    game::{GameContext, GameState},
    graphics::{Drawable, text::TextHandle},
    tile::{
        self,
        atlas::{TILEMESH_AREA, TileID},
        def::FLOOR,
        manager::TileManager,
        util::{TileCoordinate, global_coord_minor_major, global_to_global_coord},
    },
};

/// Creates the [`Director`].
/// # Returns
/// Director editor
#[must_use]
pub fn create_director() -> Director {
    let start_pos = Vec2::zero();

    Director {
        max_speed: 2.0,
        acceleration: 1.0,
        move_dir: MoveDir::default(),
        mode: DirectorMode::Brush,
        position: start_pos,
        brush_id: tile::def::NONE,
        current_speed: 0.0,
    }
}

/// Director ID
pub const DIRECTOR_ID: ControllerID = 3;

/// The mode that the director is in.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum DirectorMode {
    /// Tile Brush
    #[default]
    Brush,
    /// Add Tile Mesh
    MeshAdd,
    /// Remove Tile Mesh
    MeshRemove,
}

impl fmt::Display for DirectorMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Brush => write!(f, "Brush"),
            Self::MeshAdd => write!(f, "Mesh Add"),
            Self::MeshRemove => write!(f, "Mesh Remove"),
        }
    }
}

/// An editing player
#[derive(SpeedCont, Debug)]
pub struct Director {
    /// Max speed
    pub max_speed: f32,
    /// acceleration
    pub acceleration: f32,
    /// position
    pub position: Vec2,
    /// The mode that the director is in
    pub mode: DirectorMode,

    brush_id: TileID,
    move_dir: MoveDir,
    current_speed: f32,
}

impl Director {
    fn move_director(&mut self, delta: f32) {
        let dir = self.move_dir.total_direction();

        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;

            self.position += move_dir;
        }
    }

    fn modify_tile(&self, context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = -context.mouse_pos_to_world(camera.projection(), camera.view);

        let global_coord = global_to_global_coord(pos);
        let (minor, major) = global_coord_minor_major(global_coord);

        if let Some(mesh) = tile_manager.get_mesh_at_mut(&major) {
            let Some(i) = minor.to_index(mesh) else {
                return;
            };

            let _ = mesh
                .modify_tile(i, self.brush_id, true)
                .inspect_err(|e| eprintln!("tile set error: {e}"));
        }

        println!("pos: {pos:?}, major: {major:?}");
    }

    fn add_tile(&self, context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = -context.mouse_pos_to_world(camera.projection(), camera.view);

        let global_coord = global_to_global_coord(pos);
        let (_, major) = global_coord_minor_major(global_coord);

        if let Err(e) = tile_manager.create_mesh(major, vec![FLOOR; TILEMESH_AREA as usize]) {
            eprintln!("error when placing tile: {e}");
        }
    }

    fn rm_tile(&self, context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = -context.mouse_pos_to_world(camera.projection(), camera.view);

        let global_coord = global_to_global_coord(pos);
        let (_, major) = global_coord_minor_major(global_coord);

        tile_manager.remove_mesh(major);
    }

    fn handle_click(&mut self, context: &GameContext, state: &mut GameState) {
        match self.mode {
            DirectorMode::Brush => {
                self.modify_tile(context, &mut state.map.tile_manager, &state.camera)
            }
            DirectorMode::MeshRemove => {
                self.rm_tile(context, &mut state.map.tile_manager, &state.camera)
            }
            DirectorMode::MeshAdd => {
                self.add_tile(context, &mut state.map.tile_manager, &state.camera)
            }
        }
    }
}

impl Controller for Director {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        for key in &context.window_events {
            use WindowEvent::Key as WKey;
            match key {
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
                WKey(Key::Minus, _, action, _) if *action == Action::Press => {
                    self.brush_id = self.brush_id.saturating_sub(1);
                    state.text_handler.set_text(
                        &TextHandle::TileBrush,
                        &format!("Brush ID: {}", self.brush_id),
                    );
                }
                WKey(Key::Equal, _, action, Modifiers::Shift) if *action == Action::Press => {
                    self.brush_id = self.brush_id.saturating_add(1);
                    state.text_handler.set_text(
                        &TextHandle::TileBrush,
                        &format!("Brush ID: {}", self.brush_id),
                    );
                }
                WKey(Key::T, _, Action::Press, modifiers) => {
                    if *modifiers == Modifiers::Shift {
                        self.mode = DirectorMode::MeshRemove
                    } else if modifiers.is_empty() {
                        self.mode = DirectorMode::MeshAdd
                    }
                    state
                        .text_handler
                        .set_text(&TextHandle::DirectorMode, &format!("Mode: {}", self.mode));
                }
                WKey(Key::B, _, Action::Press, _) => {
                    self.mode = DirectorMode::Brush;
                    state
                        .text_handler
                        .set_text(&TextHandle::DirectorMode, &format!("Mode: {}", self.mode));
                }
                WindowEvent::MouseButton(MouseButton::Button1, action, _)
                    if *action == Action::Press =>
                {
                    self.handle_click(context, state);
                }
                _ => {}
            }
        }

        self.move_director(context.delta as f32);
        let camera_pos = Vec3::new(-self.position().x, -self.position.y, 0.5);
        state.camera.view = Mat4::identity().translated(&camera_pos);
    }

    fn set_position(&mut self, new: Vec2) {
        self.position = new;
    }

    fn position(&self) -> Vec2 {
        self.position
    }

    fn id(&self) -> ControllerID {
        DIRECTOR_ID
    }

    fn hitbox(&self) -> Option<&crate::hitbox::Hitbox> {
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_mut_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl HealthController for Director {
    fn health(&self) -> Option<f32> {
        None
    }

    fn max_health(&self) -> Option<f32> {
        None
    }

    fn set_health(&mut self, _: f32) {}

    fn set_max_health(&mut self, _: f32) {}
}

impl Drawable for Director {
    fn draw(&self, _: &crate::graphics::Shader) {}
}
