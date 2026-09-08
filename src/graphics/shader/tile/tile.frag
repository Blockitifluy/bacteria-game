#version 330 core
// layout(location = 0) out vec3 gPosition;
// layout(location = 1) out float gTransparency;
// layout(location = 2) out vec3 gColor;

out vec4 FragColor;

uniform sampler2D atlas;
uniform sampler2D transparency;
uniform isamplerBuffer tilemap;
uniform bool flat_light;

uniform int tile_length;

in vec2 coord;
in vec3 frag_pos;

const int MAP_SIZE = 32;

int index_from_coord(ivec2 tile_coord)
{
  return tile_coord.x + tile_coord.y * tile_length;
}

bool tile_coord_out_of_range(ivec2 tile_coord)
{
  return tile_coord.x < 0 || tile_coord.y < 0 || tile_coord.x >= tile_length || tile_coord.y >= tile_length;
}

vec2 get_top_left(int tile_value)
{
  float atlas_col = float(tile_value % MAP_SIZE) / MAP_SIZE;
  float atlas_row = float(tile_value / MAP_SIZE) / MAP_SIZE;
  return vec2(atlas_col, atlas_row);
}

vec2 get_uv(int tile_value, vec2 coord)
{
  coord.y = -coord.y;
  vec2 top_left_pixel = get_top_left(tile_value);

  vec2 rel_coord = mod(coord * tile_length, 1.0) / MAP_SIZE;
  vec2 uv = top_left_pixel + rel_coord;
  return uv;
}

void main()
{
  vec2 position = coord * tile_length;
  ivec2 tile_coord = ivec2(floor(position));

  if (tile_coord_out_of_range(tile_coord)) {
    discard;
  }

  int tile_index = index_from_coord(tile_coord);
  int tile_value = texelFetch(tilemap, tile_index).r;

  if (tile_value == 0) discard;

  vec2 uv = get_uv(tile_value, coord);

  vec4 atlas_sample = texture(atlas, uv);

  FragColor = atlas_sample;
  // gPosition = frag_pos;
  // gColor = atlas_sample.xyz;
  // gTransparency = texture(transparency, uv).r;
}
