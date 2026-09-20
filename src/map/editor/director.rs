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
    graphics::{
        Drawable, Texture, shader::lighting_shader, text::TextHandle, texture::get_texture,
    },
    light::Light,
    map::Prop,
    sprite::{Positional, Sprite, SpriteTexture},
    tile::{
        self,
        atlas::{TILEMESH_AREA, TileID},
        def::METAL_FLOOR,
        manager::TileManager,
        util::{SCALE_LENGTH_RATIO, global_coord_minor_major, global_to_global_coord},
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
        editing_object: None,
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
    /// Add Prop
    PropAdd,
    /// Remove Prop
    PropRemove,
    /// Modify Prop
    PropModify,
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
            Self::PropAdd => write!(f, "Prop Add"),
            Self::PropRemove => write!(f, "Prop Remove"),
            Self::PropModify => write!(f, "Prop Modify"),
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

#[derive(PartialEq, Eq, Clone, Copy)]
enum PropField {
    Texture,
    ScaleX,
    ScaleY,
    Rotation,
    Frame,
    ZIndex,
}

fn nearest_object(
    context: &GameContext,
    camera: &Camera,
    objects: &[impl Positional],
) -> Option<usize> {
    const MARGIN: f32 = 0.075 * 0.075;
    let pos = context
        .input
        .mouse_pos_to_world(camera.projection(), camera.view());

    let mut nearest_object = None;
    let mut nearest_distance = f32::MAX;
    for (i, light) in objects.iter().enumerate() {
        let distance = (light.position() - pos).mag_sq();

        if distance < nearest_distance {
            nearest_object = Some(i);
            nearest_distance = distance;
        }
    }

    let i = nearest_object?;
    if nearest_distance < MARGIN {
        Some(i)
    } else {
        None
    }
}

fn snap_to_grid(p: Vec2, grid: f32) -> Vec2 {
    Vec2::new(
        (p.x / grid).round_ties_even(),
        (p.y / grid).round_ties_even(),
    ) * grid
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
    editing_object: Option<usize>,

    brush_id: TileID,
    current_speed: f32,
}

macro_rules! enable_ui {
    ($gui:expr, $handle:expr, $text:expr) => {
        let ui = $gui.get_as_mut::<Textbox>(&$handle).unwrap();
        ui.input_text = $text;
        ui.enable(true);
        ui.set_visibility(true);
    };
}

// Lights
impl Director {
    fn create_light_sprite(light: &Light, texture: Arc<Texture>) -> Sprite {
        let sprite_texture = SpriteTexture {
            frame_width: 40,
            texture,
        };

        Sprite::new(light.position, 0.0, Vec2::one() * 0.15, 1, sprite_texture)
    }

    fn light_field_end(&self, state: &mut GameState) {
        let Some(light_index) = self.editing_object else {
            return;
        };

        let Some(editing) = &state.gui.last_focus_textbox else {
            return;
        };

        state.map.edit_light(light_index, |light| {
            let field = match editing {
                UIHandle::LightRed => LightField::Red,
                UIHandle::LightGreen => LightField::Green,
                UIHandle::LightBlue => LightField::Blue,
                UIHandle::LightRange => LightField::Range,
                UIHandle::LightIntensity => LightField::Intensity,
                _ => return,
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
        });
    }

    fn update_lights(&mut self, state: &GameState) {
        let light_texture = get_texture("light");

        self.lights_debugs = state
            .map
            .get_lights()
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

        let light_texture = get_texture("light");

        let sprite = Self::create_light_sprite(&light, light_texture);
        self.lights_debugs.push(sprite);
        state.map.add_light(light);
    }

    fn show_light_editing(gui: &mut GUI, light: &Light) {
        enable_ui!(gui, UIHandle::LightRed, light.color.red().to_string());
        enable_ui!(gui, UIHandle::LightGreen, light.color.green().to_string());
        enable_ui!(gui, UIHandle::LightBlue, light.color.blue().to_string());
        enable_ui!(gui, UIHandle::LightRange, light.radius.to_string());
        enable_ui!(gui, UIHandle::LightIntensity, light.intensity.to_string());
    }

    fn modify_light(&mut self, context: &GameContext, state: &mut GameState) {
        let Some(light_index) = nearest_object(context, &state.camera, state.map.get_lights())
        else {
            self.editing_object = None;
            Self::hide_editing(&mut state.gui);
            return;
        };

        let light = state.map.get_light(light_index).unwrap();

        Self::show_light_editing(&mut state.gui, light);
        self.editing_object = Some(light_index);
    }
}

// Props
impl Director {
    fn prop_field_end(&self, state: &mut GameState) {
        let Some(prop_index) = self.editing_object else {
            return;
        };

        let Some(prop) = state.map.props.get_mut(prop_index) else {
            return;
        };

        let Some(editing) = &state.gui.last_focus_textbox else {
            return;
        };

        let field = match editing {
            UIHandle::PropTexture => PropField::Texture,
            UIHandle::PropScaleX => PropField::ScaleX,
            UIHandle::PropScaleY => PropField::ScaleY,
            UIHandle::PropRotation => PropField::Rotation,
            UIHandle::PropZIndex => PropField::ZIndex,
            UIHandle::PropFrame => PropField::Frame,
            _ => return,
        };

        let textbox: &Textbox = state.gui.get_as(editing).unwrap();

        macro_rules! get_num {
            ($ty:ty) => {{
                let Ok(field_num) = textbox.input_text.parse::<$ty>() else {
                    eprintln!("couldn't parse {}", textbox.input_text);
                    return;
                };
                field_num
            }};
        }
        match field {
            PropField::Texture => {
                prop.set_texture_name(&textbox.input_text);
            }
            PropField::ScaleX => {
                let field_num = get_num!(f32);
                prop.inner.scale.x = field_num;
            }
            PropField::ScaleY => {
                let field_num = get_num!(f32);
                prop.inner.scale.y = field_num;
            }
            PropField::Rotation => {
                let field_num = get_num!(f32);
                prop.inner.rotation = field_num.to_radians();
            }
            PropField::ZIndex => {
                let field_num = get_num!(i32);
                prop.inner.z_index = field_num;
            }
            PropField::Frame => {
                let field_num = get_num!(u32);
                prop.inner.frame = field_num;
            }
        }
    }

    fn show_prop_editing(gui: &mut GUI, prop: &Prop) {
        enable_ui!(
            gui,
            UIHandle::PropTexture,
            prop.get_texture_name().to_owned()
        );
        enable_ui!(gui, UIHandle::PropScaleX, prop.inner.scale.x.to_string());
        enable_ui!(gui, UIHandle::PropScaleY, prop.inner.scale.y.to_string());
        enable_ui!(gui, UIHandle::PropZIndex, prop.inner.z_index.to_string());
        enable_ui!(
            gui,
            UIHandle::PropRotation,
            prop.inner.rotation.to_degrees().to_string()
        );
        enable_ui!(gui, UIHandle::PropFrame, prop.inner.frame.to_string());
    }

    fn add_prop(context: &GameContext, state: &mut GameState) {
        const DEFAULT_PROP_NAME: &str = "filing_cabinet";
        let position = context
            .input
            .mouse_pos_to_world(state.camera.projection(), state.camera.view());

        let mut prop = Prop::from_name(DEFAULT_PROP_NAME).unwrap();
        prop.inner.position = snap_to_grid(position, SCALE_LENGTH_RATIO / 2.0);
        prop.inner.z_index = 1;
        prop.inner.scale = Vec2::one() * SCALE_LENGTH_RATIO;

        state.map.props.push(prop);
    }

    fn modify_prop(&mut self, context: &GameContext, state: &mut GameState) {
        let Some(prop_index) = nearest_object(context, &state.camera, &state.map.props) else {
            self.editing_object = None;
            Self::hide_editing(&mut state.gui);
            return;
        };

        let prop = &state.map.props[prop_index];

        Self::show_prop_editing(&mut state.gui, prop);
        self.editing_object = Some(prop_index);
    }
}

// Tiles
impl Director {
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

    fn brush_tile(&self, context: &GameContext, tile_manager: &mut TileManager, camera: &Camera) {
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
}

// General
impl Director {
    fn rm_obj_near_mouse(
        context: &GameContext,
        camera: &Camera,
        objects: &mut Vec<impl Positional>,
    ) {
        let Some(index) = nearest_object(context, camera, objects) else {
            return;
        };

        objects.swap_remove(index);
    }

    fn handle_input(&mut self, context: &GameContext, state: &mut GameState) {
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

        if context.input.key_pressed(Key::F) {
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
                self.editing_object = None;
                Self::hide_editing(&mut state.gui);
            }
            Some(modifiers) if modifiers.is_empty() => {
                self.mode = DirectorMode::LightAdd;
            }
            _ => (),
        }

        match context.input.key_pressed_modifier(Key::P) {
            Some(modifiers) if modifiers.contains(Modifiers::Shift) => {
                self.mode = DirectorMode::PropRemove;
            }
            Some(modifiers) if modifiers.contains(Modifiers::Alt) => {
                self.mode = DirectorMode::PropModify;
                self.editing_object = None;
                Self::hide_editing(&mut state.gui);
            }
            Some(modifiers) if modifiers.is_empty() => self.mode = DirectorMode::PropAdd,
            _ => (),
        }
    }

    fn move_director(&mut self, dir: Vec2, delta: f32) {
        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;

            self.position += move_dir;
        }
    }

    fn handle_click(&mut self, context: &GameContext, state: &mut GameState) {
        match self.mode {
            DirectorMode::Brush => {
                self.brush_tile(context, &mut state.map.tile_manager, &state.camera);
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
                unsafe {
                    Self::rm_obj_near_mouse(context, &state.camera, state.map.light_access());
                    state.map.load_lights_to_uniform(lighting_shader());
                }
                self.light_added = true;
            }
            DirectorMode::LightModify => {
                self.modify_light(context, state);
            }
            DirectorMode::PropAdd => {
                Self::add_prop(context, state);
            }
            DirectorMode::PropRemove => {
                Self::rm_obj_near_mouse(context, &state.camera, &mut state.map.props);
            }
            DirectorMode::PropModify => {
                self.modify_prop(context, state);
            }
        }
    }

    fn hide_editing(gui: &mut GUI) {
        macro_rules! disable_ui {
            ($handle:expr) => {
                let ui = gui.get_as_mut::<Textbox>(&$handle).unwrap();
                ui.enable(false);
                ui.set_visibility(false);
            };
        }

        disable_ui!(UIHandle::LightRed);
        disable_ui!(UIHandle::LightGreen);
        disable_ui!(UIHandle::LightBlue);
        disable_ui!(UIHandle::LightRange);
        disable_ui!(UIHandle::LightIntensity);

        disable_ui!(UIHandle::PropTexture);
        disable_ui!(UIHandle::PropScaleX);
        disable_ui!(UIHandle::PropScaleY);
        disable_ui!(UIHandle::PropRotation);
        disable_ui!(UIHandle::PropZIndex);
        disable_ui!(UIHandle::PropFrame);
    }
}

impl Controller for Director {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        let move_dir = context
            .input
            .key_direction_normalised(Key::A, Key::D, Key::S, Key::W);

        self.handle_input(context, state);
        state
            .text_handler
            .set_text(&TextHandle::DirectorMode, &format!("Mode: {}", self.mode));

        if self.light_added {
            self.update_lights(state);
            self.light_added = false;
        }

        match self.mode {
            DirectorMode::LightModify => {
                self.light_field_end(state);
            }
            DirectorMode::PropModify => {
                self.prop_field_end(state);
            }
            _ => (),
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
    fn draw(&self, (): ()) {
        for light in &self.lights_debugs {
            light.draw(());
        }
    }
}
