#version 330 core
layout(location = 0) in vec2 aPosition;
layout(location = 1) in vec2 aCoord;

uniform float z_index;
uniform mat4 projection;
out vec2 coord;

void main()
{
  coord = aCoord;
  gl_Position = projection * vec4(aPosition, z_index, 1.0);
}
