#version 330 core
layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec2 aTexCoords;

out vec2 TexCoords;
out vec3 WorldPos;

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

vec3 coord_to_world(vec2 coord) {
  vec4 ndc = vec4((coord - 0.5) * 2.0, 0.0, 1.0);

  vec4 world = inverse(view) * inverse(proj) * ndc;

  return world.xyz;
}

void main()
{
  TexCoords = aTexCoords;
  WorldPos = coord_to_world(aTexCoords);
  gl_Position = vec4(aPosition, 1.0);
}
