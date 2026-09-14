#version 330 core
layout(location = 0) in vec2 aPos;
layout(location = 1) in vec2 aCoord;

uniform int z_index;
uniform mat4 model;

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

out vec2 tex_coord;
out vec2 frag_pos;

void main()
{
  tex_coord = aCoord;

  vec4 local_position = vec4(aPos, z_index, 1.0);
  vec4 world_position = model * local_position;
  frag_pos = world_position.xy;
  gl_Position = proj * view * world_position;
}
