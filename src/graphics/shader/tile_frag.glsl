#version 330 core
out vec4 FragColor;

uniform sampler2D atlas;
// [32 * 32]
uniform int tilemap[1024];

in vec2 position;

ivec2 tile_dimension = ivec2(32, 32);

void main()
{
  ivec2 tileposition = ivec2(position);
  FragColor = vec4(position.xy, 0.0, 1.0);
}
