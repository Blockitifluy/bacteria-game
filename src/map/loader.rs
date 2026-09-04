//! Loads maps using a `xml` file.
//!
//! See README.md for more information.
use std::{
    collections::HashMap,
    error::Error,
    fmt, fs,
    io::{Read, Write},
    path::Path,
    sync::Arc,
};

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
#[serde(rename = "map")]
struct MapData {
    /// The name of the map
    pub name: String,
    pub version: String,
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

    pub fn from_light(light: &Light) -> Self {
        Self {
            x: light.position.x,
            y: light.position.y,

            r: light.color.red(),
            g: light.color.green(),
            b: light.color.blue(),

            radius: light.radius,
            intensity: light.intensity,
        }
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
/// - `atlas`: tile texture atlas
/// # Errors
/// - XML decoding,
/// - Hex decoding,
/// - Tile data length mismatch [`MapLoadError::TileDataIncorrectLength`]
/// # Returns
/// A map loaded from `data`.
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
        props: Vec::default(),
        spawnpoints: HashMap::default(),
    };

    Ok(game_map)
}

/// Loads a map from a path, and loads the tiles into [`TileManager`].
/// # Parameters
/// - `path`: the path to file,
/// - `atlas`: tile texture atlas
/// # Errors
/// - XML decoding,
/// - Hex decoding,
/// - Opening and writing to files.
/// - Tile data length mismatch [`MapLoadError::TileDataIncorrectLength`]
/// # Returns
/// A map loaded from `path`.
pub fn load_map_from_file<P>(path: P, atlas: Arc<Atlas>) -> Result<map::Map, Box<dyn Error>>
where
    P: AsRef<Path>,
{
    let mut b = String::new();

    let mut f = fs::File::open(path)?;
    f.read_to_string(&mut b)?;

    load_map(&b, atlas)
}

fn tile_data_to_u8(b: &[u16]) -> Vec<u8> {
    b.iter().flat_map(|x| x.to_be_bytes()).collect()
}

/// Exports `map` to the `xml` map format.
/// # Parameters
/// - `map`: the map to be exported
/// # Errors
/// - data couldn't be parsed
/// # Returns
/// XML data
pub fn export_map(map: &map::Map) -> Result<String, Box<dyn Error>> {
    let tiles = map
        .tile_manager
        .get_inner_meshs()
        .iter()
        .filter_map(|(&pos, mesh)| {
            let tdata: Vec<u8> = tile_data_to_u8(mesh.get_tile_data());

            if tdata.len() != TILEMESH_AREA as usize * size_of::<TileID>() {
                eprintln!("tile corruption");
                return None;
            }

            let hex = hex::encode(tdata);

            Some(TileData {
                position_x: pos.x,
                position_y: pos.y,
                tile_hex: hex,
            })
        })
        .collect();

    let tiles_data = TilesData { tiles };

    let lights: Vec<_> = map.lights.iter().map(LightData::from_light).collect();

    let map = MapData {
        version: env!("CARGO_PKG_VERSION").into(),
        name: "export".to_owned(),
        tiles: tiles_data,
        lights: LightsData { lights },
    };

    let xml_data = serde_xml_rs::to_string(&map)?;
    Ok(xml_data)
}

/// Exports `map` to `path`.
/// # Parameters
/// - `map`: game map
/// - `path`: the path to file,
/// # Errors
/// - data couldn't be exported,
/// - Tile data length mismatch [`MapLoadError::TileDataIncorrectLength`]
/// # Returns
/// `()`
pub fn export_map_to_file<P>(map: &map::Map, path: P) -> Result<(), Box<dyn Error>>
where
    P: AsRef<Path>,
{
    let data = export_map(map)?;

    let mut f = fs::File::create(path)?;
    f.write_all(data.as_bytes())?;

    Ok(())
}
