#!/usr/bin/env python3
"""
Convert old map XML format to new map XML format.

Old tiles:  <li x="0" y="0"><tdata>...</tdata></li>
New tiles:  <li pos="0 0">...</li>

Old lights: <light x=".." y=".."><r>..</r><g>..</g><b>..</b><radius>..</radius><intensity>..</intensity></light>
New lights: <light><pos>x y</pos><color>r g b</color><radius>..</radius><intensity>..</intensity></light>

Old props:  <prop x=".." y=".." z=".."><rotation>..</rotation><scale-x>..</scale-x><scale-y>..</scale-y><texture>..</texture><frame>..</frame></prop>
New props:  <prop texture=".."><pos>x y z</pos><rot>..</rot><scale>sx sy</scale><frame>..</frame></prop>
"""

import sys
import xml.etree.ElementTree as ET


def convert_tiles(root: ET.Element) -> None:
    tiles_el = root.find("tiles")
    if tiles_el is None:
        return
    for li in list(tiles_el.findall("li")):
        x = li.attrib.pop("x")
        y = li.attrib.pop("y")
        li.set("pos", f"{x} {y}")

        tdata = li.find("tdata")
        if tdata is not None:
            # Preserve the raw hex text, stripping whitespace/newlines
            text = "".join(tdata.text.split()) if tdata.text else ""
            li.remove(tdata)
            li.text = text


def convert_lights(root: ET.Element) -> None:
    lights_el = root.find("lights")
    if lights_el is None:
        return
    for light in list(lights_el.findall("light")):
        x = light.attrib.pop("x")
        y = light.attrib.pop("y")

        r = light.findtext("r", "")
        g = light.findtext("g", "")
        b = light.findtext("b", "")
        radius = light.findtext("radius", "")
        intensity = light.findtext("intensity", "")

        # Remove old children
        for child in list(light):
            light.remove(child)

        # Add new children
        ET.SubElement(light, "pos").text = f"{x} {y}"
        ET.SubElement(light, "color").text = f"{r} {g} {b}"
        ET.SubElement(light, "radius").text = radius
        ET.SubElement(light, "intensity").text = intensity


def convert_props(root: ET.Element) -> None:
    props_el = root.find("props")
    if props_el is None:
        return
    for prop in list(props_el.findall("prop")):
        x = prop.attrib.pop("x", "")
        y = prop.attrib.pop("y", "")
        z = prop.attrib.pop("z", "")

        texture = prop.findtext("texture", "")
        rotation = prop.findtext("rotation", "0")
        scale_x = prop.findtext("scale-x", "0")
        scale_y = prop.findtext("scale-y", "0")
        frame = prop.findtext("frame", "0")

        # Remove old children
        for child in list(prop):
            prop.remove(child)

        # Set new attribute
        prop.set("texture", texture)

        # Add new children in expected order
        ET.SubElement(prop, "pos").text = f"{x} {y} {z}"
        ET.SubElement(prop, "rot").text = rotation
        ET.SubElement(prop, "scale").text = f"{scale_x} {scale_y}"
        ET.SubElement(prop, "frame").text = frame


def convert(input_path: str, output_path: str) -> None:
    tree = ET.parse(input_path)
    root = tree.getroot()
    version_el = root.find("version")
    if version_el is not None:
        version_el.text = "0.4.1"

    convert_tiles(root)
    convert_lights(root)
    convert_props(root)

    # Write with declaration and pretty printing (Python 3.9+)
    ET.indent(tree, space="  ")
    tree.write(output_path, encoding="UTF-8", xml_declaration=True)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(f"Usage: {sys.argv[0]} <input.xml> <output.xml>")
        sys.exit(1)
    convert(sys.argv[1], sys.argv[2])
