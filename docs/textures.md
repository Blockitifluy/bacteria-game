# Textures

Texture files are added into [resources/](src/resources) and only accepts png files.

# Ship Atlas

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

# Connectivity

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

# Prop Textures

For map props, each frame of the sprite is the orientation, in order of:

1. Top,
2. Right,
3. Bottom,
4. Left
