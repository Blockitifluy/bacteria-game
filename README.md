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

## Contribution

Before committing or merging make sure to run the linter `clippy`:

```bash
cargo clippy
```

### Testing

TODO, no testing modules yet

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

3. Top,
4. Right,
5. Top-right corner,
6. Bottom,
7. Vertical (interally called `TopBottom`),
8. Right-bottom corner,
9. Top-right-bottom intersection,
10. Left,
11. Top-left corner,
12. Horizontal (interally called `RightLeft`),
13. Top-right-left intersection,
14. Bottom-left corner,
15. Top-bottom-left intersection,
16. Right-bottom-left intersection,
17. All sides

18. Offset all `atlas_index` after the target texture by 15

## TODOs

- [x] Collisions
- [x] Pathfinding
- [x] Map loading
- [x] Fonts
- [x] Lights
- [x] Audio
- [ ] More Assets
- [x] UI System
- [x] Map Editor
  - [x] Light Placement
  - [ ] Create Map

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
- `P` - Preview Lights
- `T` - Add Tile Mesh
  - shift to remove
- `L` - Add Light
  - shift to remove
  - alt to modify range, color and intensity

## Format

This map file is in the `xml` file format. An example of the format:

```xml
<map>
  <name>demo</name>

  <!--all the tiles in the map.
  x and y is the 2D position of the tile-->
  <tiles>
    <li x="0" y="0">
      <tdata>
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
</map>
```
