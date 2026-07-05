#version 330 core
out vec4 FragColor;

uniform sampler2D atlas;
uniform samplerBuffer tilemap;

in vec2 coord;

const int TILE_DIMENSION = 32;
const int ATLAS_LENGTH = 1024;

void main()
{
  // 1. Convert tile index to tile data
  // 2. From the tile data, the get position of the altas texture
  // 3. Assign texture to FragColor

  vec2 position = coord * TILE_DIMENSION;
  ivec2 tile_coord = ivec2(floor(position));

  if (tile_coord.x < 0 || tile_coord.y < 0 || tile_coord.x >= TILE_DIMENSION || tile_coord.y >= TILE_DIMENSION) {
    discard;
  }

  int tile_index = tile_coord.x + tile_coord.y * TILE_DIMENSION;

  int tile_value = int(texelFetch(tilemap, tile_index).r);

  // if (tile_value == 0) discard;

  ivec2 atlas_size = textureSize(atlas, 0);
  int tiles_per_row = atlas_size.x / TILE_DIMENSION;

  int atlas_col = tile_value % tiles_per_row;
  int atlas_row = tile_value / tiles_per_row;
  vec2 top_left_pixel = vec2(atlas_col, atlas_row) * TILE_DIMENSION;

  vec2 local_pixel = fract(position) * TILE_DIMENSION;

  vec2 uv = (top_left_pixel + local_pixel) / vec2(atlas_size);

  // FragColor = texture(atlas, uv);
  FragColor = vec4(float(tile_index) / 1024.0, 0.0, 0.0, 1.0);
}
