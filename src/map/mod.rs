//! Map handling
pub use prop::Prop;
use std::{
    collections::HashMap,
    error::Error,
    ffi::CStr,
    fmt::{Display, Write},
    sync::Arc,
};

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2};

use crate::{
    controller::{ControllerID, Controllers}, graphics::{Drawable, Shader, shader::lighting_shader}, light::Light, map::editor::director::create_director, tile::{
        atlas::{Atlas, TILEMESH_AREA},
        def::METAL_FLOOR,
        manager::TileManager,
        util::TileError,
    },
};

/// For editing maps
pub mod editor {
    pub mod director;
    pub mod ui;
}
pub mod prop;
pub mod serialize;

/// Controls where [`crate::controller::Controller`]s spawn at when the game starts.
pub type Spawnpoints = HashMap<ControllerID, Vec2>;

// TODO: implement spawnpoints and props

/// Game map
pub struct Map {
    /// Tile Manager
    pub tile_manager: TileManager,
    /// All of the lights
    lights: Vec<Light>,
    /// Controls where [`crate::controller::Controller`]s spawn at when the game starts.
    pub spawnpoints: Spawnpoints,
    /// Miscellaneous images used used to decorate the map.
    pub props: Vec<Prop>,
    pub controllers: Controllers,
    /// Hide all props from rendering.
    pub hide_props: bool,
}

impl self::Map {
    /// Creates one floor only tile, an single light.
    ///
    /// Used for editing mode.
    /// # Parameters
    /// - `atlas`: tile atlas
    /// # Errors
    /// - [`TileError`]
    /// # Returns
    /// `self`
    pub fn new_editor_map(atlas: Arc<Atlas>) -> Result<Self, TileError> {
        let mut tile_manager = TileManager::new(atlas);
        tile_manager.create_mesh(IVec2::zero(), vec![METAL_FLOOR; TILEMESH_AREA as usize])?;

        let mut controllers = Controllers::default();
        let director = create_director();
        let _ = controllers.insert(director);

        let lights = vec![Light::new(Vec2::zero(), Rgb::new(1.0, 1.0, 1.0), 2.0, 2.0)];

        Ok(Self {
            tile_manager,
            lights,
            controllers,
            spawnpoints: HashMap::default(),
            props: Vec::default(),
            hide_props: false,
        })
    }

    /// Creates an empty map with no lights or map.
    /// # Parameters
    /// - `atlas`: tile atlas
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new_empty(atlas: Arc<Atlas>) -> Self {
        Self {
            tile_manager: TileManager::new(atlas),
            lights: Vec::new(),
            controllers: Controllers::default(),
            props: Vec::default(),
            spawnpoints: HashMap::default(),
            hide_props: false,
        }
    }

    /// Creates a new [`self`].
    #[must_use]
    pub fn new(
        tile_manager: TileManager,
        lights: Vec<Light>,
        props: Vec<Prop>,
        spawnpoints: Spawnpoints,
    ) -> Self {
        Self {
            tile_manager,
            lights,
            spawnpoints,
            props,
            controllers: Controllers::default(),
            hide_props: false,
        }
    }
}

// Lights
impl self::Map {
    /// Edits the light at `index` using the closure of `edit`.
    /// # Parameters
    /// - `index`: the index of the light,
    /// - `edit`: the closure editing the light
    /// # Notes
    /// If `index` is out of range, then the function does nothing
    pub fn edit_light<Edit>(&mut self, index: usize, edit: Edit)
    where
        Edit: FnOnce(&mut Light),
    {
        let Some(light) = self.lights.get_mut(index) else {
            return;
        };

        edit(light);
        let light_copy = *light;

        let _ = self.load_light_to_uniform(lighting_shader(), index, &light_copy);
    }

    /// Removes light at `index`.
    /// # Returns
    /// The light removed
    pub fn rm_light(&mut self, index: usize) -> Option<Light> {
        if !(0..self.lights.len()).contains(&index) {
            return None;
        }
        let light = self.lights.swap_remove(index);
        self.load_lights_to_uniform(lighting_shader());
        Some(light)
    }
    /// Appends a new light.
    /// # Parameters
    /// - `light`: the added light
    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
        self.load_lights_to_uniform(lighting_shader());
    }

    /// Gets all of the lights in the map.
    /// # Returns
    /// Lights as a slice
    #[inline]
    #[must_use]
    pub fn get_lights(&self) -> &[Light] {
        &self.lights
    }

    /// Gets a light at `index`.
    /// # Parameters
    /// - `index`: index of the light
    /// # Returns
    /// [`Light`], if not found then [`None`].
    #[inline]
    #[must_use]
    pub fn get_light(&self, index: usize) -> Option<&Light> {
        self.get_lights().get(index)
    }

    /// Mutable and unrestricted access the light vector.
    /// # Safety
    /// This is considered unsafe because it doesn't automatically update the lights to the GPU.
    /// # Returns
    /// A vector of [`Light`].
    #[must_use]
    pub const unsafe fn light_access(&mut self) -> &mut Vec<Light> {
        &mut self.lights
    }

    /// The maximum of lights that can be loaded into the `lighting` shader.
    pub const MAX_LIGHTS: usize = 32;

    #[inline]
    fn set_active_lights(shader: &Shader, active: usize) {
        let len = active.min(Self::MAX_LIGHTS);
        shader.set_uniform(c"active_lights", &(len as i32));
    }

    /// Loads all lights in the map into the lights array, and loads the size into `active_lights`.
    /// # Parameters
    /// - `shader`: the shader with the `lights` and `active_lights` uniform.
    /// # Notes
    /// This function can only load [`Self::MAX_LIGHTS`] of lights.
    /// # Safety
    /// Uses unsafe [`CStr`] operations such as [`CStr::from_bytes_with_nul_unchecked`], however
    /// safety won't vary between calls.
    pub fn load_lights_to_uniform(&self, shader: &Shader) {
        let mut uniform_name = String::with_capacity(32);

        shader.use_prog();
        for (i, light) in self.lights.iter().enumerate().take(Self::MAX_LIGHTS) {
            let _ = write!(&mut uniform_name, "lights[{i}].position\0");
            unsafe {
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.position,
                );
                uniform_name.clear();
                let _ = write!(&mut uniform_name, "lights[{i}].color\0");
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.color,
                );
                uniform_name.clear();
                let _ = write!(&mut uniform_name, "lights[{i}].radius\0");
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.radius,
                );
                uniform_name.clear();
                let _ = write!(&mut uniform_name, "lights[{i}].intensity\0");
                shader.set_uniform(
                    CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                    &light.intensity,
                );
                uniform_name.clear();
            }
        }

        Self::set_active_lights(shader, self.lights.len());
    }

    /// Loads a `light` to the GPU to `index`.
    /// # Parameters
    /// - `shader`: the shader loaded to, in most cases it's [`lighting_shader`],
    /// - `index`: the index to,
    /// - `light`: the light reference
    /// # Errors
    /// Returns [`MapError::LightOutRange`] if the `index` >= [`Self::MAX_LIGHTS`].
    /// # Returns
    /// `()`
    pub fn load_light_to_uniform(
        &self,
        shader: &Shader,
        index: usize,
        light: &Light,
    ) -> Result<(), MapError> {
        if !(0..Self::MAX_LIGHTS).contains(&index) {
            return Err(MapError::LightOutRange(index));
        }

        let mut uniform_name = String::with_capacity(32);
        let _ = write!(&mut uniform_name, "lights[{index}].position\0");
        shader.use_prog();
        unsafe {
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.position,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "lights[{index}].color\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.color,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "lights[{index}].radius\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.radius,
            );
            uniform_name.clear();
            let _ = write!(&mut uniform_name, "lights[{index}].intensity\0");
            shader.set_uniform(
                CStr::from_bytes_with_nul_unchecked(uniform_name.as_bytes()),
                &light.intensity,
            );
            uniform_name.clear();
        }

        Ok(())
    }
}

impl Drawable for self::Map {
    fn draw(&self, (): ()) {
        self.tile_manager.draw(());
        if self.hide_props {
            return;
        }

        for prop in &self.props {
            prop.draw(());
        }
    }
}

/// Errors relating [`Map`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MapError {
    /// When loading to the GPU, the `index` >= [`Map::MAX_LIGHTS`].
    LightOutRange(usize),
}

impl Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LightOutRange(i) => write!(f, "light out of range {i}"),
        }
    }
}

impl Error for MapError {}
