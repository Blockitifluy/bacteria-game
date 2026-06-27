#version 330 core
layout(location = 0) in vec2 aPos;

uniform float rotation;
uniform vec2 scale;
uniform vec2 position;
uniform int z_index;

void main()
{
  vec2 scaled = scale * aPos;
  float rot_sin = sin(rotation),
  rot_cos = cos(rotation);
  gl_Position = vec4(scaled.x * rot_cos - scaled.y * rot_sin, scaled.x * rot_sin + scaled.y * rot_cos, z_index, 1.0);
}
