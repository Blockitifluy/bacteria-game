import xml.etree.ElementTree as ET
import struct
from constants import *

def create_tile_xml(tiles: list[dict]) -> bytes:
    # XML constructing
    root = ET.Element('map')

    name_el = ET.SubElement(root, 'name')
    name_el.text = 'test'

    tiles_el = ET.SubElement(root, 'tiles')

    for tile in tiles:
        tile_data = tile["tdata"]
        at = tile["at"]
        if len(tile_data) != TILEGRID_AREA:
            raise ValueError(f"tile_data incorrect length: {len(tile_data)} not {TILEGRID_AREA}")

        tile_bytes = struct.pack(">100H", *tile_data)
        tile_hex = tile_bytes.hex()
        tiles_li = ET.SubElement(tiles_el, 'li')
        tiles_li.set('x', str(at[0]))
        tiles_li.set('y', str(at[1]))

        t_data_el = ET.SubElement(tiles_li, "tdata")
        t_data_el.text = tile_hex

    xml_data = ET.tostring(root)

    return xml_data
