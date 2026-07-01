#version 330 core
out vec4 FragColor;

uniform sampler2D atlas;
// [32 * 32]
// TODO: Convert into tilemap
uniform sampler1DArray tilemap;

in vec2 position;

ivec2 tile_dimension = ivec2(32, 32);

int ivec2_to_tileindex(ivec2 tile_pos) {
  ivec2 atlas_size = textureSize(atlas, 0);
  int index = tile_pos.x + tile_pos.y * atlas_size.x;

  return index;
}

vec2 tileid_to_texture_topleft(int tileid, ivec2 atlas_size) {
  // TODO: complete

  int x = tileid % (atlas_size.x / 32);
  int y = tileid / (atlas_size.x / 32);

  return vec2(x, y);
}

void main()
{
  // 1. Convert the position to the tile index
  // 2. Convert tile index to tile data
  // 3. From the tile data, the get position of the altas texture
  // 4. Assign texture to FragColor

  ivec2 tile_pos = ivec2(position * 32);

  // step 1
  int index = ivec2_to_tileindex(tile_pos);

  // step 2
  int tileid = int(texelFetch(tilemap, ivec2(index, 1), 1).x);

  ivec2 atlas_size = textureSize(atlas, 0);
  // step 3
  vec2 texture_coord = tileid_to_texture_topleft(tileid, atlas_size);

  // step 4
  FragColor = vec4(texture_coord, 0.0, 1.0); //t(atlas, texture_coord);
}
