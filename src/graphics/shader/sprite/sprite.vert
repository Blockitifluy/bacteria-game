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

void main()
{
  tex_coord = aCoord;

  vec4 local_position = vec4(aPos, z_index, 1.0);
  gl_Position = proj * view * model * local_position;
}
