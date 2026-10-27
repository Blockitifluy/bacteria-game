# Bacteria

> Bacteria is a single player top-down survival game, where you are on a mission to rescue a ship with an anomaly roaming the area. Your mission: eliminate it or take it with you.

## Reference

- [Map Editor](docs/editor.md)
- [Texture](docs/textures.md)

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

### Compiling from Linux to x86_64-pc-windows-gnu

The reason why the project uses the `bundled` feature on `freetype-rs` is because of issues with cross compiling with pkg-config, this does cause an increase of file size to the executable.

For compiling freetype, install the mingw-w64-zlib.

For arch-based, use yay or any other AUR helper:

```bash
yay -S mingw-w64-zlib
```

### Contribution

Before committing or merging make sure to run the linter `clippy`:

```bash
cargo clippy
```

## TODOs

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
  - [x] Controller Placement
  - [ ] Create Map
- [x] Items
- [x] Windows Compilation
- [x] Use XML files for defs
- [x] Particle Emittion
- [x] Custom serializers and deserializers
- [ ] 3D Meshes
- [ ] Lua Scripting

## Credits

- blockitifluy: everything so far

## License

This project is licensed in [GNU General Public License](LICENSE).
