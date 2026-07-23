#version 330 core
out vec4 FragColor;

in vec2 tex_coord;

uniform sampler2D texture0;

void main()
{
  vec4 color = texture(texture0, tex_coord);

  if (color.w <= 0.1) {
    discard;
  }

  FragColor = color;
}
