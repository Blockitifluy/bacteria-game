#version 330 core
out vec4 FragColor;

uniform sampler2D gPosition;
uniform sampler2D gColor;

in vec2 TexCoords;

void main()
{
  vec4 position = texture(gPosition, TexCoords);
  vec3 color = texture(gColor, TexCoords).rgb;
  // TODO: Fix transparency
  float transparency = texture(gColor, TexCoords).a;

  FragColor = vec4(color, 1.0);
}
