use std::{collections::HashMap, ffi::CStr, fmt::Write, ptr, sync::Arc};

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2};

use crate::{
    controller::ControllerID,
    graphics::{Drawable, Shader},
    light::Light,
    map::Prop,
    tile::{
        atlas::{Atlas, TILEMESH_AREA},
        def::METAL_FLOOR,
        manager::TileManager,
        util::TileError,
    },
};

/// Controls where [`crate::controller::Controller`]s spawn at when the game starts.
pub type Spawnpoints = HashMap<ControllerID, Vec2>;

// TODO: implement spawnpoints and props

/// Game map
pub struct Map {
    /// Tile Manager
    pub tile_manager: TileManager,
    /// All of the lights
    pub lights: Vec<Light>,
    /// Controls where [`crate::controller::Controller`]s spawn at when the game starts.
    pub spawnpoints: Spawnpoints,
    /// Miscellaneous images used used to decorate the map.
    pub props: Vec<Prop>,
}

impl self::Map {
    /// Updates the lighting to the map.
    /// # Parameters
    /// - `force`: force light update for all tiles, no matter if the tile data has updated.
    pub fn update_lighting(&mut self, force: bool) {
        self.tile_manager.update_lighting(&self.lights, force);

        let ptr = borrow_dodge!(ptr::from_mut::<Self>(self));
        for prop in &mut self.props {
            prop.update_brightness(ptr);
        }
    }

    /// Creates one floor only tile, an single light.
    ///
    /// Used for editing mode.
    /// # Parameters
    /// - `atlas`: tile atlas
    /// # Errors
    /// - [`TileError`]
    /// # Returns
    /// `self`
    pub fn one_tile(atlas: Arc<Atlas>) -> Result<Self, TileError> {
        let mut tile_manager = TileManager::new(atlas);
        tile_manager.create_mesh(IVec2::zero(), vec![METAL_FLOOR; TILEMESH_AREA as usize])?;

        let lights = vec![Light::new(Vec2::zero(), Rgb::new(1.0, 1.0, 1.0), 2.0, 2.0)];

        Ok(Self {
            tile_manager,
            lights,
            spawnpoints: HashMap::default(),
            props: Vec::default(),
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
            props: Vec::default(),
            spawnpoints: HashMap::default(),
        }
    }

    /// The maximum of lights that can be loaded into the `lighting` shader.
    pub const MAX_LIGHTS: usize = 32;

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

        let len = self.lights.len().min(Self::MAX_LIGHTS);
        shader.set_uniform(c"active_lights", &(len as i32));
    }
}

impl Drawable for self::Map {
    fn draw(&self, (): ()) {
        self.tile_manager.draw(());
        // TODO: Re-enable
        // for prop in &self.props {
        //     prop.draw(());
        // }
    }
}
