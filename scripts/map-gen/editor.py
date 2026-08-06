#!/bin/python3
import xml.etree.ElementTree as ET
import struct

TILEGRID_LENGTH = 10
TILEGRID_AREA = TILEGRID_LENGTH * TILEGRID_LENGTH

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

def gen_line_tile(at: tuple[int, int]) -> dict:
    tile_data = []
    for i in range(0, TILEGRID_AREA):
        x = i % TILEGRID_LENGTH
        y = i / TILEGRID_LENGTH
        id = 1 if x == TILEGRID_LENGTH / 2 and 0 < y < 9 else 2
        tile_data.append(id)
    return {
        "at": at,
        "tdata": tile_data
    }

def gen_square(at: tuple[int, int]) -> dict:
    tile_data = []
    for i in range(0, TILEGRID_AREA):
        x = i % TILEGRID_LENGTH
        y = i / TILEGRID_LENGTH
        id = 1  if 0 <= x < 9 and 0 <= y < 9 else 2
        tile_data.append(id)
    return {
        "at": at,
        "tdata": tile_data
    }

if __name__ == "__main__":
    tiles = [gen_line_tile((0,0)), gen_square((1,1)), gen_line_tile((1,0))]

    xml_data = create_tile_xml(tiles)
    xml_str = xml_data.decode()
    print(xml_str)
