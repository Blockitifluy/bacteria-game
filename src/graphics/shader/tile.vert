#version 330 core
layout(location = 0) in vec2 aPosition;
layout(location = 1) in vec2 aCoord;

uniform mat4 view;
uniform mat4 proj;
uniform ivec2 grid_pos;
uniform float scale;

out vec2 coord;

void main()
{
  coord = aCoord;
  gl_Position = proj * view * vec4(aPosition + vec2(grid_pos) * scale, 0.0, 1.0);
}
