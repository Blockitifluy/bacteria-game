//! Loads maps using a `xml` file.
//!
//! See README.md for more information.
use std::{error::Error, fmt, sync::Arc};

use prisma::Rgb;
use ultraviolet::{IVec2, Vec2};

use crate::{
    light::Light,
    map,
    tile::{
        atlas::{Atlas, TILEMESH_AREA, TileID},
        manager::TileManager,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct MapData {
    /// The name of the map
    #[serde(rename = "name")]
    pub name: String,
    /// The [`TileMesh`]es
    tiles: TilesData,
    lights: LightsData,
}

impl MapData {
    fn tiles(&self) -> &[TileData] {
        &self.tiles.tiles
    }

    fn lights(&self) -> &[LightData] {
        &self.lights.lights
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct LightsData {
    #[serde(rename = "light")]
    pub lights: Vec<LightData>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct LightData {
    #[serde(rename = "@x")]
    pub x: f32,
    #[serde(rename = "@y")]
    pub y: f32,

    pub r: f32,
    pub g: f32,
    pub b: f32,

    pub radius: f32,
    pub intensity: f32,
}

impl LightData {
    pub const fn position(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    pub fn color(&self) -> Rgb<f32> {
        Rgb::new(self.r, self.g, self.b)
    }

    pub fn to_light(&self) -> Light {
        Light::new(self.position(), self.color(), self.radius, self.intensity)
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct TilesData {
    #[serde(rename = "li")]
    pub tiles: Vec<TileData>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct TileData {
    /// The grid x-axis
    #[serde(rename = "@x")]
    pub position_x: i32,
    /// The grid y-axis
    #[serde(rename = "@y")]
    pub position_y: i32,
    /// The tile's hex data
    #[serde(rename = "tdata")]
    pub tile_hex: String,
}

impl TileData {
    /// The grid position
    pub const fn position(&self) -> IVec2 {
        IVec2::new(self.position_x, self.position_y)
    }
}

/// Errors from [`load_map`].
#[derive(Debug)]
pub enum MapLoadError {
    /// Returned when tile data is the wrong size
    TileDataIncorrectLength(usize),
}

impl fmt::Display for MapLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TileDataIncorrectLength(len) => {
                write!(f, "tile data had a length of {len} not {TILEMESH_AREA}")
            }
        }
    }
}

impl Error for MapLoadError {}

/// Loads a map from `data`, and loads the tiles into [`TileManager`].
/// # Parameters
/// - `data`: the xml map data,
/// - `manager`: the [`TileManager`]
/// # Errors
/// - XML decoding,
/// - Hex decoding,
/// - Tile data length mismatch [`MapLoadError::TileDataIncorrectLength`]
/// # Returns
/// `()`
pub fn load_map(data: &str, atlas: Arc<Atlas>) -> Result<map::Map, Box<dyn Error>> {
    let map_data: MapData = serde_xml_rs::from_str(data)?;

    let mut tile_manager = TileManager::new(atlas);

    for tile in map_data.tiles() {
        let grid_pos = tile.position();

        let tdata: Vec<TileID> = hex::decode(&tile.tile_hex)?
            .chunks_exact(2)
            .map(|x| TileID::from_be_bytes([x[0], x[1]]))
            .collect();
        if tdata.len() != TILEMESH_AREA as usize {
            return Err(Box::new(MapLoadError::TileDataIncorrectLength(tdata.len())));
        }

        TileManager::create_mesh(borrow_dodge!(&raw mut tile_manager), grid_pos, tdata)?;
    }

    let lights: Vec<_> = map_data.lights().iter().map(LightData::to_light).collect();

    let game_map = map::Map {
        tile_manager,
        lights,
    };

    Ok(game_map)
}
