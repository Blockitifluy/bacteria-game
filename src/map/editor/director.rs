//! An editing player.
use std::{
    collections::HashSet,
    f32,
    fmt::{self, Debug},
    sync::Arc,
};

use bacteria_derive::SpeedCont;
use glfw::{Key, MouseButton};
use ultraviolet::{IVec2, Mat4, Vec2, Vec3};

use crate::{
    Camera,
    controller::{Controller, ControllerID, HealthController, SpeedCont},
    game::{GameContext, GameState},
    graphics::{Drawable, Texture, texture::get_texture},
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
        Textbox,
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
        position: start_pos,
        brush_id: tile::def::NONE,
        current_speed: 0.0,
        lights_debugs: Vec::with_capacity(4),
        light_added: true,
        editing_object: None,

        tool: Tool::default(),
        tool_mod: ToolMod::default(),

        hide_lights: false,
    })
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
enum Tool {
    #[default]
    Brush,
    Bucket,
    Light,
    Prop,
    Tile,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
enum ToolMod {
    #[default]
    Add,
    Remove,
    Modify,
}

/// Director ID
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
        gui.enable_ui(&UIHandle::LightRed, Some(light.color.red().to_string()));
        gui.enable_ui(&UIHandle::LightGreen, Some(light.color.green().to_string()));
        gui.enable_ui(&UIHandle::LightBlue, Some(light.color.blue().to_string()));
        gui.enable_ui(&UIHandle::LightRange, Some(light.radius.to_string()));
        gui.enable_ui(&UIHandle::LightIntensity, Some(light.intensity.to_string()));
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
                Self::rm_obj_near_mouse(context, camera, &mut state.map.lights);
            }
            (Tool::Light, ToolMod::Modify) => self.modify_light(context, state),

            (Tool::Prop, ToolMod::Add) => Self::add_prop(context, state),
            (Tool::Prop, ToolMod::Remove) => {
                Self::rm_obj_near_mouse(context, camera, &mut state.map.props);
            }
            (Tool::Prop, ToolMod::Modify) => self.modify_prop(context, state),

            (Tool::Tile, ToolMod::Add) => Self::add_tile(context, tile_manager, camera),
            (Tool::Tile, ToolMod::Remove) => Self::rm_tile(context, tile_manager, camera),
            (Tool::Tile, ToolMod::Modify) => (),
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
        // TODO: hide unneeded UI elements
        let gui = &mut state.gui;
        match &gui.focus_button {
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
        let Some(tile_box_handle) = state.gui.focus_textbox.clone() else {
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

    fn set_position(&mut self, new: Vec2) {
        self.position = new;
    }

    fn position(&self) -> Vec2 {
        self.position
    }

    fn id(&self) -> ControllerID {
        ControllerID::Director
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
        if self.hide_lights {
            return;
        }

        for light in &self.lights_debugs {
            light.draw(());
        }
    }
}
