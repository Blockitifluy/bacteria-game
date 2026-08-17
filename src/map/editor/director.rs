//! An editing player.
use std::{
    f32,
    fmt::{self, Debug},
    sync::Arc,
};

use bacteria_derive::SpeedCont;
use glfw::{Action, Key, Modifiers, MouseButton, WindowEvent};
use ultraviolet::{Mat4, Vec2, Vec3};

use crate::{
    controller::{Controller, ControllerID, HealthController, MoveDir, SpeedCont, player::Camera},
    game::{GameContext, GameState},
    graphics::{Drawable, Texture, text::TextHandle},
    light::Light,
    sprite::Sprite,
    tile::{
        self,
        atlas::{TILEMESH_AREA, TileID},
        def::FLOOR,
        manager::TileManager,
        util::{TileCoordinate, global_coord_minor_major, global_to_global_coord},
    },
    ui::{Text, Textbox, gui::UIHandle},
};

/// Creates the [`Director`].
/// # Returns
/// Director editor
#[must_use]
pub fn create_director() -> Box<Director> {
    let start_pos = Vec2::zero();

    Box::new(Director {
        max_speed: 2.0,
        acceleration: 1.0,
        move_dir: MoveDir::default(),
        mode: DirectorMode::Brush,
        position: start_pos,
        brush_id: tile::def::NONE,
        current_speed: 0.0,
        lights_debugs: Vec::with_capacity(4),
        light_added: true,
        editing_light: None,
    })
}

/// Director ID
pub const DIRECTOR_ID: ControllerID = 3;

/// The mode that the director is in.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum DirectorMode {
    /// Tile Brush
    #[default]
    Brush,
    /// Add Tile Mesh
    MeshAdd,
    /// Remove Tile Mesh
    MeshRemove,
    /// Add Light
    LightAdd,
    /// Remove Light
    LightRemove,
    /// Modify Light
    LightModify,
}

impl fmt::Display for DirectorMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Brush => write!(f, "Brush"),
            Self::MeshAdd => write!(f, "Mesh Add"),
            Self::MeshRemove => write!(f, "Mesh Remove"),
            Self::LightAdd => write!(f, "Light Add"),
            Self::LightRemove => write!(f, "Light Remove"),
            Self::LightModify => write!(f, "Light Modify"),
        }
    }
}

enum ColorField {
    Red,
    Green,
    Blue,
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

    lights_debugs: Vec<Sprite>,
    light_added: bool,
    editing_light: Option<usize>,

    brush_id: TileID,
    move_dir: MoveDir,
    current_speed: f32,
}

impl Director {
    fn create_light_sprite(light: &Light, texture: Arc<Texture>) -> Sprite {
        Sprite::new(light.position, 0.0, Vec2::one() * 0.15, 1, texture)
    }

    fn light_field_end(&self, state: &mut GameState) {
        let Some(light_index) = self.editing_light else {
            return;
        };

        let Some(editing) = &state.gui.last_editing_textbox else {
            return;
        };

        let field = match editing {
            UIHandle::LightRed => Some(ColorField::Red),
            UIHandle::LightGreen => Some(ColorField::Green),
            UIHandle::LightBlue => Some(ColorField::Blue),
            _ => None,
        };

        let Some(field) = field else {
            return;
        };

        let textbox: &Textbox = state.gui.get_as(&editing).unwrap();
        let Ok(light_color) = textbox.label.text.parse::<f32>() else {
            return;
        };

        let Some(light) = state.map.lights.get_mut(light_index) else {
            return;
        };

        match field {
            ColorField::Red => light.color.set_red(light_color),
            ColorField::Green => light.color.set_green(light_color),
            ColorField::Blue => light.color.set_blue(light_color),
        }
    }

    fn nearest_light(context: &GameContext, state: &GameState) -> Option<usize> {
        const DELETE_DISTANCE_MARGIN: f32 = 0.5;
        let pos = -context.mouse_pos_to_world(state.camera.projection(), state.camera.view);

        let mut nearest_light = None;
        let mut nearest_distance = f32::MAX;
        for (i, light) in state.map.lights.iter().enumerate() {
            let distance = (light.position - pos).mag_sq();

            if distance < nearest_distance {
                nearest_light = Some(i);
                nearest_distance = distance;
            }
        }

        let light_index = nearest_light?;
        if nearest_distance < DELETE_DISTANCE_MARGIN.powi(2) {
            Some(light_index)
        } else {
            None
        }
    }

    fn update_lights(&mut self, context: &GameContext, state: &GameState) {
        let light_texture = context.textures["light"].clone();
        self.lights_debugs = state
            .map
            .lights
            .iter()
            .map(|light| Self::create_light_sprite(light, light_texture.clone()))
            .collect();
    }

    fn add_light(&mut self, context: &GameContext, state: &mut GameState) {
        let pos = -context.mouse_pos_to_world(state.camera.projection(), state.camera.view);

        let light = Light {
            position: pos,
            ..Default::default()
        };

        let light_texture = context.textures["light"].clone();

        let sprite = Self::create_light_sprite(&light, light_texture);
        self.lights_debugs.push(sprite);
        state.map.lights.push(light);
    }

    fn rm_light(&mut self, context: &GameContext, state: &mut GameState) {
        let Some(light_index) = Self::nearest_light(context, state) else {
            return;
        };

        state.map.lights.swap_remove(light_index);
        self.light_added = true;
    }

    fn modify_light(&mut self, context: &GameContext, state: &mut GameState) {
        let Some(light_index) = Self::nearest_light(context, state) else {
            // self.editing_light = None;
            return;
        };

        let light = &state.map.lights[light_index];

        let red = state
            .gui
            .get_as_mut::<Textbox>(&UIHandle::LightRed)
            .unwrap();
        red.label.set_text(light.color.red().to_string());
        let green = state
            .gui
            .get_as_mut::<Textbox>(&UIHandle::LightGreen)
            .unwrap();
        green.label.set_text(light.color.green().to_string());
        let blue = state
            .gui
            .get_as_mut::<Textbox>(&UIHandle::LightBlue)
            .unwrap();
        blue.label.set_text(light.color.blue().to_string());

        self.editing_light = Some(light_index);
    }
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
            let i = minor.to_index();

            let _ = mesh
                .modify_tile(i, self.brush_id, true)
                .inspect_err(|e| eprintln!("tile set error: {e}"));
        }
    }

    fn add_tile(context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = -context.mouse_pos_to_world(camera.projection(), camera.view);

        let global_coord = global_to_global_coord(pos);
        let (_, major) = global_coord_minor_major(global_coord);

        if let Err(e) = tile_manager.create_mesh(major, vec![FLOOR; TILEMESH_AREA as usize]) {
            eprintln!("error when placing tile: {e}");
        }
    }

    fn rm_tile(context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = -context.mouse_pos_to_world(camera.projection(), camera.view);

        let global_coord = global_to_global_coord(pos);
        let (_, major) = global_coord_minor_major(global_coord);

        tile_manager.remove_mesh(major);
    }

    fn handle_click(&mut self, context: &GameContext, state: &mut GameState) {
        match self.mode {
            DirectorMode::Brush => {
                self.modify_tile(context, &mut state.map.tile_manager, &state.camera);
            }
            DirectorMode::MeshRemove => {
                Self::rm_tile(context, &mut state.map.tile_manager, &state.camera);
            }
            DirectorMode::MeshAdd => {
                Self::add_tile(context, &mut state.map.tile_manager, &state.camera);
            }
            DirectorMode::LightAdd => {
                self.add_light(context, state);
            }
            DirectorMode::LightRemove => {
                self.rm_light(context, state);
            }
            DirectorMode::LightModify => {
                self.modify_light(context, state);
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
                WKey(Key::Minus, _, Action::Press, _) => {
                    self.brush_id = self.brush_id.saturating_sub(1);
                    state.text_handler.set_text(
                        &TextHandle::TileBrush,
                        &format!("Brush ID: {}", self.brush_id),
                    );
                }
                WKey(Key::Equal, _, Action::Press, Modifiers::Shift) => {
                    self.brush_id = self.brush_id.saturating_add(1);
                    state.text_handler.set_text(
                        &TextHandle::TileBrush,
                        &format!("Brush ID: {}", self.brush_id),
                    );
                }
                WKey(Key::T, _, Action::Press, modifiers) => {
                    if *modifiers == Modifiers::Shift {
                        self.mode = DirectorMode::MeshRemove;
                    } else if modifiers.is_empty() {
                        self.mode = DirectorMode::MeshAdd;
                    }
                }
                WKey(Key::B, _, Action::Press, _) => {
                    self.mode = DirectorMode::Brush;
                }
                WKey(Key::L, _, Action::Press, modifiers) => {
                    self.mode = if modifiers.contains(Modifiers::Shift) {
                        DirectorMode::LightRemove
                    } else if modifiers.contains(Modifiers::Alt) {
                        DirectorMode::LightModify
                    } else {
                        DirectorMode::LightAdd
                    };
                }
                WindowEvent::MouseButton(MouseButton::Button2, Action::Press, _) => {
                    self.handle_click(context, state);
                }
                _ => {}
            }
        }

        state
            .text_handler
            .set_text(&TextHandle::DirectorMode, &format!("Mode: {}", self.mode));

        self.move_director(context.delta as f32);
        let camera_pos = Vec3::new(-self.position().x, -self.position.y, 0.5);
        state.camera.view = Mat4::identity().translated(&camera_pos);

        if self.light_added {
            self.update_lights(context, state);
            self.light_added = false;
        }

        if self.mode == DirectorMode::LightModify {
            self.light_field_end(state);
        }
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
    fn draw(&self, shader: &crate::graphics::Shader, (): ()) {
        for light in &self.lights_debugs {
            light.draw(shader, ());
        }
    }
}
