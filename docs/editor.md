# Map Editor

The map editor is an alternative gamemode bundled with the game using the `--editor` flag. It provides the capablities to edit maps and to be later be played using the `--editor` (to edit a map from a file use the `--map <MAP>` flag).

# File Format

This map file is in the `xml` file format. An example of the format:

```xml
<?xml version='1.0' encoding='UTF-8'?>
<map>
  <name>demo</name>
  <version>0.5.1</version>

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

  <!--A map of all controllers including: the bacteria enemy, player and dropped items-->
  <controllers>
    <bacteria pos="0 0.5">
      <max-speed>0.8</max-speed>
      <acceleration>1.5</acceleration>
      <health>100</health>
      <max-health>0.8</max-health>
    </bacteria>
    <player pos="1 0.5">
      <max-speed>1</max-speed>
      <acceleration>1.5</acceleration>
      <health>100</health>
      <max-health>100</max-health>
    </player>
  </controllers>
</map>
```

# Placing Controllers

- `player`: the player (only one),
- `bacteria`: the bacteria enemy (only one),
- `item:`: any dropped item, following the colon the name of an item def is followed
