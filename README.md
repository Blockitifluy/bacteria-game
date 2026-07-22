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

Texture files are added into [resources/](src/resources) and only accepts png files. For now, there is no automatic way to add them to you would have to explicitly insert this in [main.rs](src/main.rs)'s `main` function:

```rust
  /// The last parameter is used to flip the texture vertically
  let texture = Texture::from_bytes(include_bytes!("resources/texture_name.png"), false);
```

### Ship Atlas

The [atlas](src/resources/atlas)'s tiles are in 32 pixels by 32 pixels in dimensions.

The index of `0` (alias `none`) is not rendered.

To add more tiles go to [tile/def.rs](src/tile/def.rs) and add this to `add_defs!` (note the ID and name need to be unique):

```rust
add_defs!(
  // ..
  // Name, unique ID, description, parameters;
  NEW_TILE, 10, "this is a new tile", /* for parameters, look at `TileDef` */;
)
```

## TODOs

- [ ] Testing
- [x] Pathfinding
- [ ] Create Map
  - [ ] --Generated maps-- (CANCELLED)
- [ ] Items
- [ ] Optimise Collision

## Credits

- blockitifluy: everything so far

## License

This project is licensed in [GNU General Public License](LICENSE).

# Map Editor

## Format

This map file is in the `xml` file format.

Example of the format:

```xml
<map>
  <name>demo</name>
  <tiles>
    <li x="0" y="0">
      <tdata>
        <!--binary data for tiles-->
      </tdata>
    </li>
  </tiles>
</map>
```

- `map` document root
  - `name`: the name of the map
  - `tiles`: stores of the tiles
    - `li`: a tile
      - `tdata`: stores the tile data in hexdecimal in a u16 integer.
