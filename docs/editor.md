# Map Editor

The map editor is an alternative gamemode bundled with the game using the `--editor` flag. It provides the capablities to edit maps and to be later be played using the `--map <MAP>` flag.

# Controls

- WASD for movement,
- `-` and `+` - increment and decrement brush id,
- `B` - tile Brush,
  - shift for bucket tool
- `F` - Preview Lights
- `T` - Add Tile Mesh
  - shift to remove
- `L` - Add Light
  - shift to remove
  - alt to modify range, color and intensity
- `P` - Add prop
  - shift to remove
  - alt to modify sprite, scale and frame

# File Format

This map file is in the `xml` file format. An example of the format:

```xml
<map>
  <name>demo</name>

  <!--all the tiles in the map.
  x and y is the 2D position of the tile-->
  <tiles>
    <li x="0" y="0"> <tdata>
        <!--binary data for tiles in unsigned 16 bit big endian hexdecimal like this-->
        0001000100010001000100010001000100010002000100010001000100010001000100010001000200010001000100010001000100010001000100020001000100010001000100010001000100010002000100010001000100010001000100010001000200010001000100010001000100010001000100020001000100010001000100010001000100010002000100010001000100010001000100010001000200010001000100010001000100010001000100020002000200020002000200020002000200020002
      </tdata>
    </li>
  </tiles>

  <!--all of the lights in the map.

  x and y being the global position,
  rgb is the color ranging [0,1],
  radius is the range of the light,
  intensity how powerful the light is
  -->
  <lights>
    <light x="1.0" y="0.0">
      <r>0.0</r>
      <g>1.0</g>
      <b>0.0</b>

      <radius>2.0</radius>
      <intensity>2.0</intensity>
    </light>
    <light x="3.0" y="2.0">
      <r>1.0</r>
      <g>0.0</g>
      <b>0.0</b>

      <radius>2.0</radius>
      <intensity>0.5</intensity>
    </light>
  </lights>

  <!--Decorative sprites-->
  <props>
    <prop x="0" y="0" z="1">
      <!--Rotation in radians-->
      <rotation>0</rotation>
      <scale-x>0.2</scale-x>
      <scale-y>0.2</scale-y>
      <texture>filing_cabinet</texture>
      <frame>2</frame>
    </prop>
  </props>
</map>
```
