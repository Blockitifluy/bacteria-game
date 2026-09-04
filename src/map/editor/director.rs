//! An editing player.
use std::{
    collections::HashSet,
    f32,
    fmt::{self, Debug},
    sync::Arc,
};

use bacteria_derive::SpeedCont;
use glfw::{Key, Modifiers, MouseButton};
use ultraviolet::{IVec2, Mat4, Vec2, Vec3};

use crate::{
    Camera,
    controller::{Controller, ControllerID, HealthController, SpeedCont},
    game::{GameContext, GameState},
    graphics::{Drawable, Texture, text::TextHandle},
    light::Light,
    sprite::{Sprite, SpriteTexture},
    tile::{
        self,
        atlas::{TILEMESH_AREA, TileID},
        def::METAL_FLOOR,
        manager::TileManager,
        util::{global_coord_minor_major, global_to_global_coord},
    },
    ui::{
        Interact, Textbox, Visibility,
        gui::{GUI, UIHandle},
    },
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
    /// Tile Brush Bucket
    Bucket,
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
            Self::Bucket => write!(f, "Bucket"),
            Self::MeshAdd => write!(f, "Mesh Add"),
            Self::MeshRemove => write!(f, "Mesh Remove"),
            Self::LightAdd => write!(f, "Light Add"),
            Self::LightRemove => write!(f, "Light Remove"),
            Self::LightModify => write!(f, "Light Modify"),
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum LightField {
    Red,
    Green,
    Blue,
    Range,
    Intensity,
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
    current_speed: f32,
}

impl Director {
    fn create_light_sprite(light: &Light, texture: Arc<Texture>) -> Sprite {
        let sprite_texture = SpriteTexture {
            frame_width: 40,
            texture,
        };

        Sprite::new(light.position, 0.0, Vec2::one() * 0.15, 1, sprite_texture)
    }

    fn light_field_end(&self, state: &mut GameState) {
        let Some(light_index) = self.editing_light else {
            return;
        };

        let Some(light) = state.map.lights.get_mut(light_index) else {
            return;
        };

        let Some(editing) = &state.gui.last_focus_textbox else {
            return;
        };

        let field = match editing {
            UIHandle::LightRed => Some(LightField::Red),
            UIHandle::LightGreen => Some(LightField::Green),
            UIHandle::LightBlue => Some(LightField::Blue),
            UIHandle::LightRange => Some(LightField::Range),
            UIHandle::LightIntensity => Some(LightField::Intensity),
            _ => None,
        };

        let Some(field) = field else {
            return;
        };

        let textbox: &Textbox = state.gui.get_as(editing).unwrap();
        let Ok(field_num) = textbox.input_text.parse::<f32>() else {
            eprintln!("couldn't parse {}", textbox.input_text);
            return;
        };

        match field {
            LightField::Red => light.color.set_red(field_num),
            LightField::Green => light.color.set_green(field_num),
            LightField::Blue => light.color.set_blue(field_num),
            LightField::Range => light.radius = field_num,
            LightField::Intensity => light.intensity = field_num,
        }

        state.map.update_lighting(true);
    }

    fn nearest_light(context: &GameContext, state: &GameState) -> Option<usize> {
        const DELETE_DISTANCE_MARGIN: f32 = 0.075;
        let pos = context
            .input
            .mouse_pos_to_world(state.camera.projection(), state.camera.view());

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
        let pos = context
            .input
            .mouse_pos_to_world(state.camera.projection(), state.camera.view());

        let light = Light {
            position: pos,
            ..Default::default()
        };

        let light_texture = context.textures["light"].clone();

        let sprite = Self::create_light_sprite(&light, light_texture);
        self.lights_debugs.push(sprite);
        state.map.lights.push(light);
        state.map.update_lighting(true);
    }

    fn rm_light(&mut self, context: &GameContext, state: &mut GameState) {
        let Some(light_index) = Self::nearest_light(context, state) else {
            return;
        };

        state.map.lights.swap_remove(light_index);
        self.light_added = true;
        state.map.update_lighting(true);
    }

    fn hide_light_editing(gui: &mut GUI) {
        let red = gui.get_as_mut::<Textbox>(&UIHandle::LightRed).unwrap();
        red.enable(false);
        red.set_visibility(false);
        let green = gui.get_as_mut::<Textbox>(&UIHandle::LightGreen).unwrap();
        green.enable(false);
        green.set_visibility(false);
        let blue = gui.get_as_mut::<Textbox>(&UIHandle::LightBlue).unwrap();
        blue.enable(false);
        blue.set_visibility(false);
        let range = gui.get_as_mut::<Textbox>(&UIHandle::LightRange).unwrap();
        range.enable(false);
        range.set_visibility(false);
        let intensity = gui
            .get_as_mut::<Textbox>(&UIHandle::LightIntensity)
            .unwrap();
        intensity.enable(false);
        intensity.set_visibility(false);
    }

    fn show_light_editing(gui: &mut GUI, light: &Light) {
        let red = gui.get_as_mut::<Textbox>(&UIHandle::LightRed).unwrap();
        red.input_text = light.color.red().to_string();
        red.enable(true);
        red.set_visibility(true);
        let green = gui.get_as_mut::<Textbox>(&UIHandle::LightGreen).unwrap();
        green.input_text = light.color.green().to_string();
        green.enable(true);
        green.set_visibility(true);
        let blue = gui.get_as_mut::<Textbox>(&UIHandle::LightBlue).unwrap();
        blue.input_text = light.color.blue().to_string();
        blue.enable(true);
        blue.set_visibility(true);
        let range = gui.get_as_mut::<Textbox>(&UIHandle::LightRange).unwrap();
        range.input_text = light.radius.to_string();
        range.enable(true);
        range.set_visibility(true);
        let intensity = gui
            .get_as_mut::<Textbox>(&UIHandle::LightIntensity)
            .unwrap();
        intensity.input_text = light.intensity.to_string();
        intensity.enable(true);
        intensity.set_visibility(true);
    }

    fn modify_light(&mut self, context: &GameContext, state: &mut GameState) {
        let Some(light_index) = Self::nearest_light(context, state) else {
            self.editing_light = None;
            Self::hide_light_editing(&mut state.gui);
            return;
        };

        let light = &state.map.lights[light_index];

        Self::show_light_editing(&mut state.gui, light);
        self.editing_light = Some(light_index);
    }
}

impl Director {
    fn move_director(&mut self, dir: Vec2, delta: f32) {
        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;

            self.position += move_dir;
        }
    }

    fn bucket_tile(&self, context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = context
            .input
            .mouse_pos_to_world(camera.projection(), camera.view());

        let global_coord = global_to_global_coord(pos);

        let Some(target_id) = tile_manager.get_tile_id_at_global(global_coord) else {
            return;
        };

        let mut explore = Vec::with_capacity(32);
        explore.push(global_coord);
        let mut fill = HashSet::with_capacity(32);

        while let Some(tile) = explore.pop() {
            let Some(id) = tile_manager.get_tile_id_at_global(tile) else {
                continue;
            };

            if id != target_id || fill.contains(&tile) {
                continue;
            }

            let neighbours = [
                tile + IVec2::unit_x(),
                tile + IVec2::unit_y(),
                tile - IVec2::unit_x(),
                tile - IVec2::unit_y(),
            ];

            fill.insert(tile);
            let _ = tile_manager.modify_tile(tile, self.brush_id, false);
            explore.extend(neighbours);
        }

        tile_manager.update_all_tile_render();
    }

    fn modify_tile(&self, context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = context
            .input
            .mouse_pos_to_world(camera.projection(), camera.view());

        let global_coord = global_to_global_coord(pos);

        let _ = tile_manager
            .modify_tile(global_coord, self.brush_id, true)
            .inspect_err(|e| eprintln!("tile set error: {e}"));
    }

    fn add_tile(context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = context
            .input
            .mouse_pos_to_world(camera.projection(), camera.view());

        let global_coord = global_to_global_coord(pos);
        let (_, major) = global_coord_minor_major(global_coord);

        if let Err(e) = tile_manager.create_mesh(major, vec![METAL_FLOOR; TILEMESH_AREA as usize]) {
            eprintln!("error when placing tile: {e}");
        }
    }

    fn rm_tile(context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
        let pos = context
            .input
            .mouse_pos_to_world(camera.projection(), camera.view());

        let global_coord = global_to_global_coord(pos);
        let (_, major) = global_coord_minor_major(global_coord);

        tile_manager.remove_mesh(major);
    }

    fn handle_click(&mut self, context: &GameContext, state: &mut GameState) {
        match self.mode {
            DirectorMode::Brush => {
                self.modify_tile(context, &mut state.map.tile_manager, &state.camera);
            }
            DirectorMode::Bucket => {
                self.bucket_tile(context, &mut state.map.tile_manager, &state.camera);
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
        let move_dir = context
            .input
            .key_direction_normalised(Key::A, Key::D, Key::S, Key::W);

        if context.input.key_pressed(Key::Minus) {
            self.brush_id = self.brush_id.saturating_sub(1);
            state.text_handler.set_text(
                &TextHandle::TileBrush,
                &format!("Brush ID: {}", self.brush_id),
            );
        }

        if context.input.key_pressed(Key::Equal) {
            self.brush_id = self.brush_id.saturating_add(1);
            state.text_handler.set_text(
                &TextHandle::TileBrush,
                &format!("Brush ID: {}", self.brush_id),
            );
        }

        match context.input.key_pressed_modifier(Key::B) {
            Some(modifiers) if modifiers.contains(Modifiers::Shift) => {
                self.mode = DirectorMode::Bucket;
            }
            Some(modifiers) if modifiers.is_empty() => {
                self.mode = DirectorMode::Brush;
            }
            _ => (),
        }

        if context.input.key_pressed(MouseButton::Button1) {
            self.handle_click(context, state);
        }

        if context.input.key_pressed(Key::P) {
            state.flatlight = !state.flatlight;
        }

        match context.input.key_pressed_modifier(Key::T) {
            Some(modifiers) if modifiers.contains(Modifiers::Shift) => {
                self.mode = DirectorMode::MeshRemove;
            }
            Some(modifiers) if modifiers.is_empty() => {
                self.mode = DirectorMode::MeshAdd;
            }
            _ => (),
        }

        match context.input.key_pressed_modifier(Key::L) {
            Some(modifiers) if modifiers.contains(Modifiers::Shift) => {
                self.mode = DirectorMode::LightRemove;
            }
            Some(modifiers) if modifiers.contains(Modifiers::Alt) => {
                self.mode = DirectorMode::LightModify;
            }
            Some(modifiers) if modifiers.is_empty() => {
                self.mode = DirectorMode::LightAdd;
            }
            _ => (),
        }

        state
            .text_handler
            .set_text(&TextHandle::DirectorMode, &format!("Mode: {}", self.mode));

        if self.light_added {
            self.update_lights(context, state);
            self.light_added = false;
        }

        if self.mode == DirectorMode::LightModify {
            self.light_field_end(state);
        } else {
            Self::hide_light_editing(&mut state.gui);
        }

        self.move_director(move_dir, context.delta as f32);
        let camera_pos = Vec3::new(-self.position().x, -self.position.y, 0.5);
        state
            .camera
            .set_view(Mat4::identity().translated(&camera_pos));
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
