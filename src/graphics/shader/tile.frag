#version 330 core
out vec4 FragColor;

uniform sampler2D atlas;
uniform isamplerBuffer tilemap;

in vec2 coord;

const int TILE_DIMENSION = 10;
const int MAP_SIZE = 32;

int index_from_coord(ivec2 tile_coord)
{
  return tile_coord.x + tile_coord.y * TILE_DIMENSION;
}

bool tile_coord_out_of_range(ivec2 tile_coord)
{
  return tile_coord.x < 0 || tile_coord.y < 0 || tile_coord.x >= TILE_DIMENSION || tile_coord.y >= TILE_DIMENSION;
}

vec2 get_top_left(int tile_value)
{
  float atlas_col = float(tile_value % MAP_SIZE) / MAP_SIZE;
  float atlas_row = float(tile_value / MAP_SIZE) / MAP_SIZE;
  return vec2(atlas_col, atlas_row);
}

vec2 get_uv(int tile_value, vec2 coord)
{
  vec2 top_left_pixel = get_top_left(tile_value);

  vec2 rel_coord = mod(coord * TILE_DIMENSION, vec2(1.0)) / MAP_SIZE;
  vec2 uv = top_left_pixel + rel_coord;
  return uv;
}

void main()
{
  vec2 position = coord * TILE_DIMENSION;
  ivec2 tile_coord = ivec2(floor(position));

  if (tile_coord_out_of_range(tile_coord)) {
    discard;
  }

  int tile_index = index_from_coord(tile_coord);
  int tile_value = texelFetch(tilemap, tile_index).r;

  if (tile_value == 0) discard;

  vec2 uv = get_uv(tile_value, coord);

  FragColor = texture(atlas, uv);
}
