#version 330 core
layout(location = 0) in vec2 aPosition;
layout(location = 1) in vec2 aCoord;

uniform mat4 view;

out vec2 coord;

void main()
{
  coord = aCoord;
  coord.y = 1.0 - coord.y;
  gl_Position = view * vec4(aPosition, 0.0, 1.0);
}
