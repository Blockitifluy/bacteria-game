use std::{error::Error, fmt};

use ultraviolet::IVec2;

use crate::tile::{
    atlas::{TILEMESH_AREA, TileID},
    manager::TileManager,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct MapData {
    /// The name of the map
    #[serde(rename = "name")]
    pub name: String,
    /// The [`TileMesh`]es
    pub tiles: TilesData,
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
pub fn load_map(data: &str, manager: &mut TileManager) -> Result<(), Box<dyn Error>> {
    let map_data: MapData = serde_xml_rs::from_str(data)?;

    for tile in &map_data.tiles.tiles {
        let grid_pos = tile.position();

        let tdata: Vec<TileID> = hex::decode(&tile.tile_hex)?
            .chunks_exact(2)
            .map(|x| TileID::from_be_bytes([x[0], x[1]]))
            .collect();
        if tdata.len() != TILEMESH_AREA as usize {
            return Err(Box::new(MapLoadError::TileDataIncorrectLength(tdata.len())));
        }

        TileManager::create_mesh(
            borrow_dodge!(std::ptr::from_mut::<TileManager>(manager)),
            grid_pos,
            tdata,
        )?;
    }

    Ok(())
}
