#version 330 core
layout(location = 0) in vec2 aPosition;
layout(location = 1) in vec2 aCoord;

uniform float z_index;
uniform mat4 projection;
out vec2 coord;

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

void main()
{
  coord = aCoord;
  gl_Position = screen_proj * vec4(aPosition, z_index, 1.0);
}
