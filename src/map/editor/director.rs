//! An editing player.
use std::{collections::HashSet, sync::Arc};

use bacteria_derive::SpeedCont;
use glfw::{Key, MouseButton};
use ultraviolet::{IVec2, Mat4, Vec2, Vec3};

use crate::{
    Camera,
    controller::{bacteria::BacteriaController, player::PlayerController, prelude::*},
    game::{GameContext, GameState},
    graphics::prelude::*,
    item::prelude::*,
    map::prelude::*,
    tile::{def::types::METAL_FLOOR, prelude::*, util::SCALE_LENGTH_RATIO},
    ui::prelude::*,
};

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
enum Tool {
    #[default]
    Brush,
    Bucket,
    Light,
    Prop,
    Tile,
    Controller,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
enum ToolMod {
    #[default]
    Add,
    Remove,
    Modify,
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

fn nearest_object<'a, Iter, K, V>(
    context: &GameContext,
    camera: &Camera,
    objects: Iter,
) -> Option<K>
where
    Iter: Iterator<Item = (K, &'a V)> + 'a,
    V: Positional + 'a,
{
    const MARGIN: f32 = 0.075 * 0.075;
    let pos = context
        .input
        .mouse_pos_to_world(camera.projection(), camera.view());

    let mut nearest_object = None;
    let mut nearest_distance = f32::MAX;
    for (i, light) in objects {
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

    lights_debugs: Vec<Sprite>,
    hide_lights: bool,
    light_added: bool,
    editing_object: Option<usize>,

    tool: Tool,
    tool_mod: ToolMod,

    brush_id: TileID,
    current_speed: f32,
}

// Lights
impl Director {
    fn create_light_sprite(light: &Light, texture: Arc<Texture>) -> Sprite {
        let sprite_texture = SpriteTexture {
            frame_width: 40,
            texture,
        };

        Sprite::new(light.position(), 0.0, Vec2::one() * 0.15, 1, sprite_texture)
    }

    fn light_field_end(&self, state: &mut GameState) {
        let Some(light_index) = self.editing_object else {
            return;
        };

        let Some(editing) = state.gui.last_focused_textbox() else {
            return;
        };

        let Some(mut light) = state.map.lights.get_mut(light_index) else {
            return;
        };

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

        match &mut *light {
            Light::Spot(spot) => match field {
                LightField::Red => spot.color.set_red(field_num),
                LightField::Green => spot.color.set_green(field_num),
                LightField::Blue => spot.color.set_blue(field_num),
                LightField::Range => spot.radius = field_num,
                LightField::Intensity => spot.intensity = field_num,
            },
            Light::Point(point) => match field {
                LightField::Red => point.color.set_red(field_num),
                LightField::Green => point.color.set_green(field_num),
                LightField::Blue => point.color.set_blue(field_num),
                LightField::Range => point.radius = field_num,
                LightField::Intensity => point.intensity = field_num,
            },
        }
    }

    fn update_lights(&mut self, state: &GameState) {
        let light_texture = get_texture("light");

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

        let light = PointLight {
            position: pos,
            ..Default::default()
        }
        .into();

        let light_texture = get_texture("light");

        let sprite = Self::create_light_sprite(&light, light_texture);
        self.lights_debugs.push(sprite);
        state.map.lights.insert(light);
    }

    fn show_light_editing(gui: &mut GUI, light: &Light) {
        gui.enable_ui(&UIHandle::LightRed, Some(light.color().red().to_string()));
        gui.enable_ui(
            &UIHandle::LightGreen,
            Some(light.color().green().to_string()),
        );
        gui.enable_ui(&UIHandle::LightBlue, Some(light.color().blue().to_string()));
        gui.enable_ui(&UIHandle::LightRange, Some(light.radius().to_string()));
        gui.enable_ui(
            &UIHandle::LightIntensity,
            Some(light.intensity().to_string()),
        );
    }

    fn modify_light(&mut self, context: &GameContext, state: &mut GameState) {
        let Some(light_index) =
            nearest_object(context, &state.camera, state.map.lights.iter().enumerate())
        else {
            self.editing_object = None;
            Self::hide_editing(&mut state.gui);
            return;
        };

        let light = state.map.lights.get(light_index).unwrap();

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

        let Some(editing) = state.gui.last_focused_textbox() else {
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
        gui.enable_ui(
            &UIHandle::PropTexture,
            Some(prop.get_texture_name().to_owned()),
        );
        gui.enable_ui(&UIHandle::PropScaleX, Some(prop.inner.scale.x.to_string()));
        gui.enable_ui(&UIHandle::PropScaleY, Some(prop.inner.scale.y.to_string()));
        gui.enable_ui(&UIHandle::PropZIndex, Some(prop.inner.z_index.to_string()));
        gui.enable_ui(
            &UIHandle::PropRotation,
            Some(prop.inner.rotation.to_string()),
        );
        gui.enable_ui(&UIHandle::PropFrame, Some(prop.inner.frame.to_string()));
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
        let Some(prop_index) =
            nearest_object(context, &state.camera, state.map.props.iter().enumerate())
        else {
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

enum SpawnType {
    Player,
    Bacteria,
    DroppedItem(&'static ItemDef),
}

impl SpawnType {
    fn from_str(s: &str) -> Option<Self> {
        let s = s.trim();

        match s {
            "player" => Some(Self::Player),
            "bacteria" => Some(Self::Bacteria),
            _ => {
                let (type_, def_name) = s.split_once(':')?;

                if type_ == "item" {
                    let def = get_item_def(def_name)?;
                    Some(Self::DroppedItem(def))
                } else {
                    None
                }
            }
        }
    }
}

// Controller
impl Director {
    fn add_controller(context: &GameContext, game_state: &mut GameState) {
        let Some(input_ui) = game_state
            .gui
            .get_as::<Textbox>(&UIHandle::EditorControllerSelect)
        else {
            return;
        };

        let Some(spawn_type) = SpawnType::from_str(&input_ui.input_text) else {
            eprintln!("{} is not a valid input", input_ui.input_text);
            return;
        };

        let camera = &game_state.camera;
        let pos = context
            .input
            .mouse_pos_to_world(camera.projection(), camera.view());

        let mut controller: ControllerBox = match spawn_type {
            SpawnType::Player => Box::new(PlayerController::new()),
            SpawnType::Bacteria => Box::new(BacteriaController::new()),
            SpawnType::DroppedItem(def) => Box::new(DroppedItem::new(def)),
        };

        controller.set_position(pos);

        let _ = game_state.map.controllers.insert(controller);
    }
}

// General
impl Director {
    /// Creates the [`Director`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            max_speed: 2.0,
            acceleration: 1.0,
            position: Vec2::zero(),
            brush_id: crate::tile::def::types::NONE,
            current_speed: 0.0,
            lights_debugs: Vec::with_capacity(4),
            light_added: true,
            editing_object: None,

            tool: Tool::default(),
            tool_mod: ToolMod::default(),

            hide_lights: false,
        }
    }

    fn rm_obj_near_mouse(
        context: &GameContext,
        camera: &Camera,
        objects: &mut Vec<impl Positional>,
    ) {
        let Some(index) = nearest_object(context, camera, objects.iter().enumerate()) else {
            return;
        };

        objects.swap_remove(index);
    }

    fn move_director(&mut self, dir: Vec2, delta: f32) {
        self.accelerate(dir, delta);
        if dir != Vec2::zero() {
            let move_dir = dir * self.current_speed * delta;

            self.position += move_dir;
        }
    }

    fn handle_click(&mut self, context: &GameContext, state: &mut GameState) {
        let tile_manager = &mut state.map.tile_manager;
        let camera = &mut state.camera;

        match (self.tool, self.tool_mod) {
            (Tool::Brush, _) => self.brush_tile(context, tile_manager, camera),
            (Tool::Bucket, _) => self.bucket_tile(context, tile_manager, camera),

            (Tool::Light, ToolMod::Add) => self.add_light(context, state),
            (Tool::Light, ToolMod::Remove) => {
                Self::rm_obj_near_mouse(context, camera, unsafe {
                    state.map.lights.light_access()
                });
                state.map.lights.load_lights_to_uniform();
                self.light_added = true;
            }
            (Tool::Light, ToolMod::Modify) => self.modify_light(context, state),

            (Tool::Prop, ToolMod::Add) => Self::add_prop(context, state),
            (Tool::Prop, ToolMod::Remove) => {
                Self::rm_obj_near_mouse(context, camera, &mut state.map.props);
            }
            (Tool::Prop, ToolMod::Modify) => self.modify_prop(context, state),

            (Tool::Tile, ToolMod::Add) => Self::add_tile(context, tile_manager, camera),
            (Tool::Tile, ToolMod::Remove) => Self::rm_tile(context, tile_manager, camera),

            (Tool::Controller, ToolMod::Add) => Self::add_controller(context, state),
            (Tool::Controller, ToolMod::Remove) => {
                let Some(key) = nearest_object(
                    context,
                    camera,
                    state
                        .map
                        .controllers
                        .iter()
                        .filter(|(id, _)| !id.is_director()),
                ) else {
                    return;
                };

                state.map.controllers.remove(*key);
            }
            (Tool::Controller | Tool::Tile, ToolMod::Modify) => (),
        }
    }

    fn hide_editing(gui: &mut GUI) {
        gui.disable_ui(&UIHandle::LightRed);
        gui.disable_ui(&UIHandle::LightGreen);
        gui.disable_ui(&UIHandle::LightBlue);
        gui.disable_ui(&UIHandle::LightRange);
        gui.disable_ui(&UIHandle::LightIntensity);

        gui.disable_ui(&UIHandle::PropTexture);
        gui.disable_ui(&UIHandle::PropScaleX);
        gui.disable_ui(&UIHandle::PropScaleY);
        gui.disable_ui(&UIHandle::PropRotation);
        gui.disable_ui(&UIHandle::PropZIndex);
        gui.disable_ui(&UIHandle::PropFrame);
    }

    fn handle_buttons(&mut self, state: &mut GameState) {
        let gui = &mut state.gui;
        match &gui.focused_button() {
            Some(UIHandle::EditorBrush) => {
                self.tool = Tool::Brush;
                self.tool_mod = ToolMod::Add;
                Self::hide_editing(gui);

                gui.disable_ui(&UIHandle::EditorAdd);
                gui.disable_ui(&UIHandle::EditorMinus);
                gui.disable_ui(&UIHandle::EditorModify);
                gui.disable_ui(&UIHandle::EditorHidden);
            }
            Some(UIHandle::EditorBucket) => {
                self.tool = Tool::Bucket;
                self.tool_mod = ToolMod::Add;
                Self::hide_editing(gui);

                gui.disable_ui(&UIHandle::EditorAdd);
                gui.disable_ui(&UIHandle::EditorMinus);
                gui.disable_ui(&UIHandle::EditorModify);
                gui.disable_ui(&UIHandle::EditorHidden);
            }
            Some(UIHandle::EditorLight) => {
                self.tool = Tool::Light;
                self.tool_mod = ToolMod::Add;
                Self::hide_editing(gui);

                gui.enable_ui(&UIHandle::EditorAdd, None);
                gui.enable_ui(&UIHandle::EditorMinus, None);
                gui.enable_ui(&UIHandle::EditorModify, None);
                gui.enable_ui(&UIHandle::EditorHidden, None);
            }
            Some(UIHandle::EditorProp) => {
                self.tool = Tool::Prop;
                self.tool_mod = ToolMod::Add;
                Self::hide_editing(gui);

                gui.enable_ui(&UIHandle::EditorAdd, None);
                gui.enable_ui(&UIHandle::EditorMinus, None);
                gui.enable_ui(&UIHandle::EditorModify, None);
                gui.enable_ui(&UIHandle::EditorHidden, None);
            }
            Some(UIHandle::EditorTile) => {
                self.tool = Tool::Tile;
                self.tool_mod = ToolMod::Add;
                Self::hide_editing(gui);

                gui.enable_ui(&UIHandle::EditorAdd, None);
                gui.enable_ui(&UIHandle::EditorMinus, None);
                gui.disable_ui(&UIHandle::EditorModify);
                gui.disable_ui(&UIHandle::EditorHidden);
            }
            Some(UIHandle::EditorController) => {
                self.tool = Tool::Controller;
                self.tool_mod = ToolMod::Add;
                Self::hide_editing(gui);

                gui.enable_ui(&UIHandle::EditorAdd, None);
                gui.enable_ui(&UIHandle::EditorMinus, None);
                gui.disable_ui(&UIHandle::EditorModify);
                gui.disable_ui(&UIHandle::EditorHidden);
            }
            Some(UIHandle::EditorAdd) => {
                self.tool_mod = ToolMod::Add;
                Self::hide_editing(gui);
            }
            Some(UIHandle::EditorMinus) => {
                self.tool_mod = ToolMod::Remove;
                Self::hide_editing(gui);
            }
            Some(UIHandle::EditorModify) => {
                self.tool_mod = ToolMod::Modify;
            }
            Some(UIHandle::EditorHidden) => match self.tool {
                Tool::Light => self.hide_lights = !self.hide_lights,
                Tool::Prop => state.map.hide_props = !state.map.hide_props,
                _ => (),
            },
            Some(UIHandle::EditorShading) => {
                state.flatlight = !state.flatlight;
            }
            _ => (),
        }
    }

    fn handle_tileid_input(&mut self, state: &mut GameState) {
        let Some(tile_box_handle) = state.gui.last_focused_textbox().cloned() else {
            return;
        };

        if tile_box_handle != UIHandle::EditorTileID {
            return;
        }

        let Some(tile_box) = state.gui.get_as_mut::<Textbox>(&tile_box_handle) else {
            return;
        };

        let input = &tile_box.input_text;
        let Ok(id) = input.parse::<TileID>() else {
            return;
        };

        self.brush_id = id;
        tile_box.input_text = id.to_string();
    }
}

impl Default for Director {
    fn default() -> Self {
        Self::new()
    }
}

impl Controller for Director {
    fn update(&mut self, context: &GameContext, state: &mut GameState) {
        let move_dir = context
            .input
            .key_direction_normalised(Key::A, Key::D, Key::S, Key::W);

        self.handle_buttons(state);
        self.handle_tileid_input(state);

        if self.light_added {
            self.update_lights(state);
            self.light_added = false;
        }

        if self.tool_mod == ToolMod::Modify {
            match self.tool {
                Tool::Light => {
                    self.light_field_end(state);
                }
                Tool::Prop => {
                    self.prop_field_end(state);
                }
                _ => (),
            }
        }

        if context.input.key_pressed(MouseButton::Button1) {
            self.handle_click(context, state);
        }

        self.move_director(move_dir, context.delta as f32);
        let camera_pos = Vec3::new(-self.position().x, -self.position.y, 0.5);
        state
            .camera
            .set_view(Mat4::identity().translated(&camera_pos));
    }

    fn id(&self) -> ControllerID {
        ControllerID::Director
    }

    fn hitbox(&self) -> Option<&crate::physics::Hitbox> {
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_mut_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl Positional for Director {
    fn set_position(&mut self, new: Vec2) {
        self.position = new;
    }

    fn position(&self) -> Vec2 {
        self.position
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
        if self.hide_lights {
            return;
        }

        for light in &self.lights_debugs {
            light.draw(());
        }
    }
}
