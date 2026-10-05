# Bacteria

> Bacteria is a single player top-down survival game, where you are on a mission to rescue a ship with an anomaly roaming the area. Your mission: eliminate it or take it with you.

## Building

This project uses `cargo` for compiling, so for debug use:

```bash
cargo build
```

, and to run:

```bash
cargo run
```

To build it for release (which bring optimisation and reduces file size) append the `--release` flag to both of the commands.

## Compiling from Linux to x86_64-pc-windows-gnu

The reason why the project uses the `bundled` feature on `freetype-rs` is because of issues with cross compiling with pkg-config, this does cause an increase of file size to the executable.

For compiling freetype, install the mingw-w64-zlib.

For arch-based, use yay or any other AUR helper:

```bash
yay -S mingw-w64-zlib
```

## Contribution

Before committing or merging make sure to run the linter `clippy`:

```bash
cargo clippy
```

## Textures

Texture files are added into [resources/](src/resources) and only accepts png files.

### Ship Atlas

The [atlas](src/resources/atlas)'s tiles are in 32 pixels by 32 pixels in dimensions.

The index of `0` (alias `NONE`) is not rendered.

To add more tiles go to [tile/def.rs](src/tile/def.rs) and add this to `add_defs!` (note the ID and name need to be unique):

```rust
add_defs!(
  // ...
  // Name, unique ID, atlas index, description, parameters;
  NEW_TILE, 10, 10, "this is a new tile", /* for parameters, look at `TileDef` */;
)
```

### Connectivity

For a tile's texture to change based on it's surrounding tiles do:

1. The property `connective` has to be enabled,
2. In the atlas at the `atlas_index` make 15 new textures for:

1) Top,
2) Right,
3) Top-right corner,
4) Bottom,
5) Vertical (interally called `TopBottom`),
6) Right-bottom corner,
7) Top-right-bottom intersection,
8) Left,
9) Top-left corner,
10) Horizontal (interally called `RightLeft`),
11) Top-right-left intersection,
12) Bottom-left corner,
13) Top-bottom-left intersection,
14) Right-bottom-left intersection,
15) All sides

3. Offset all `atlas_index` after the target texture by 15

### Prop Textures

For map props, each frame of the sprite is the orientation, in order of:

1. Top,
2. Right,
3. Bottom,
4. Left

# TODOs

- [x] Collisions
- [x] Pathfinding
- [x] Map loading
- [x] Fonts
- [x] Lights
- [x] Lights on the GPU
- [x] Audio
- [x] More Assets
- [x] UI System
- [x] Map Editor
  - [x] Light Placement
  - [ ] Create Map
- [x] Items
- [ ] Windows Compilation
- [ ] Use XML files for defs
- [ ] Particle Emittion
- [ ] Scene System

## Credits

- blockitifluy: everything so far

## License

This project is licensed in [GNU General Public License](LICENSE).

# Map Editor

The map editor is an alternative gamemode bundled with the game using the `--editor` flag. It provides the capablities to edit maps and to be later be played using the `--map <MAP>` flag.

## Controls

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

## Format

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
