//! Map handling
use std::{error::Error, fmt::Display};

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2};

use crate::{
    controller::Controllers,
    graphics::prelude::*,
    map::{prelude::*, prop::Props},
    tile::prelude::*,
};

/// For editing maps
pub mod editor {
    pub mod director;
    pub mod ui;
}
pub mod light;
pub mod light_load;
pub mod prop;
pub mod serialize;
/// Prelude exports for [`crate::map`].
pub mod prelude {
    pub use super::{
        Map as GameMap, MapError,
        light::{Light, Lights, PointLight, SpotLight},
        prop::Prop,
    };
}

/// Game map
pub struct Map {
    /// Tile Manager
    pub tile_manager: TileManager,
    /// All of the lights
    pub lights: Lights,
    /// Miscellaneous images used used to decorate the map.
    pub props: Props,
    /// A map of all controllers.
    pub controllers: Controllers,
    /// Hide all props from rendering.
    pub hide_props: bool,
}

impl self::Map {
    /// Creates one floor only tile, and a single light.
    ///
    /// Used for editing mode.
    /// # Parameters
    /// - `atlas`: tile atlas
    /// # Errors
    /// - [`TileError`]
    /// # Returns
    /// `self`
    pub fn new_editor_map() -> Result<Self, TileError> {
        let mut tile_manager = TileManager::new();
        tile_manager.create_mesh(
            IVec2::zero(),
            vec![crate::tile::def::types::METAL_FLOOR; TILEMESH_AREA as usize],
        )?;

        let lights: Lights = vec![Light::Point(PointLight::new(
            Vec2::zero(),
            Rgb::new(1.0, 1.0, 1.0),
            2.0,
            2.0,
        ))]
        .into();

        Ok(Self {
            tile_manager,
            lights,
            controllers: Controllers::default(),
            props: Props::default(),
            hide_props: false,
        })
    }

    /// Creates an empty map with no lights or map.
    /// # Returns
    /// `self`
    #[must_use]
    pub fn new_empty() -> Self {
        Self {
            tile_manager: TileManager::new(),
            lights: Lights::default(),
            controllers: Controllers::default(),
            props: Props::default(),
            hide_props: false,
        }
    }

    /// Creates a new [`self`].
    #[must_use]
    pub const fn new(
        tile_manager: TileManager,
        lights: Lights,
        props: Props,
        controllers: Controllers,
    ) -> Self {
        Self {
            tile_manager,
            lights,
            props,
            controllers,
            hide_props: false,
        }
    }
}

impl Drawable for self::Map {
    fn draw(&self, (): ()) {
        self.tile_manager.draw(());
        if self.hide_props {
            return;
        }

        for prop in self.props.iter() {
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
