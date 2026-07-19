#!/bin/python3
import xml.etree.ElementTree as ET

TILEGRID_LENGTH = 10
TILEGRID_AREA = TILEGRID_LENGTH * TILEGRID_LENGTH

def create_tile_xml(at: tuple[int, int], tile_data: list[int]) -> bytes:
    if len(tile_data) == TILEGRID_AREA:
        raise ValueError(f"tile_data incorrect length: {len(tile_data)} not {TILEGRID_AREA}")
    tile_bytes = bytes(tile_data)
    tile_hex = tile_bytes.hex()

    # XML constructing
    root = ET.Element('map')
    root.set('name', 'test')
    tiles_el = ET.SubElement(root, 'tiles')

    tiles_li = ET.SubElement(tiles_el, 'li')
    tiles_li.set('x', str(at[0]))
    tiles_li.set('y', str(at[1]))

    t_data_el = ET.SubElement(tiles_li, "tdata")
    t_data_el.text = tile_hex

    xml_data = ET.tostring(root)

    return xml_data

if __name__ == "__main__":
    xml_data = create_tile_xml((1,0), list(range(1, TILEGRID_AREA)))
    xml_str = xml_data.decode()
    print(xml_str)
