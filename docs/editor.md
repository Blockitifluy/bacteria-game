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
<?xml version='1.0' encoding='UTF-8'?>
<map>
  <name>demo</name>
  <version>0.4.1</version>

  <!--all the tiles in the map.
  x and y is the 2D position of the tile-->
  <tiles>
    <!--binary data for tiles in unsigned 16 bit big endian hexdecimal like this-->
    <li pos="0 0">0001000100010001000100010001000100010002000100010001000100010001000100010001000200010001000100010001000100010001000100020001000100010001000100010001000100010002000100010001000100010001000100010001000200010001000100010001000100010001000100020001000100010001000100010001000100010002000100010001000100010001000100010001000200010001000100010001000100010001000100020002000200020002000200020002000200020002</li>
  </tiles>

  <!--all of the lights in the map.

  x and y being the global position,
  rgb is the color ranging [0,1],
  radius is the range of the light,
  intensity how powerful the light is
  -->
  <lights>
    <light>
      <pos>1.0 0.0</pos>
      <color>0.0 1.0 0.0</color>
      <radius>2.0</radius>
      <intensity>2.0</intensity>
    </light>
    <light>
      <pos>3.0 2.0</pos>
      <color>1.0 0.0 0.0</color>
      <radius>2.0</radius>
      <intensity>0.5</intensity>
    </light>
  </lights>

  <!--Decorative sprites-->
  <props>
    <prop texture="filing_cabinet">
      <pos>0 0 1</pos>
      <rot>0</rot>
      <scale>0.2 0.2</scale>
      <frame>2</frame>
    </prop>
  </props>
</map>
```
