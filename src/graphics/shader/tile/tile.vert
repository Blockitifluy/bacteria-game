#version 330 core
layout(location = 0) in vec2 aPosition;
layout(location = 1) in vec2 aCoord;

uniform ivec2 grid_pos;
uniform float scale;

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

out vec2 coord;
out vec3 frag_pos;

void main()
{
  vec4 world_pos = vec4(aPosition + vec2(grid_pos) * scale, 0.0, 1.0);
  coord = aCoord;
  frag_pos = world_pos.xyz;
  gl_Position = proj * view * world_pos;
}
