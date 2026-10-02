#version 330 core
layout(location = 0) in vec2 aPos;
layout(location = 1) in vec2 aTexCoords;

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

struct Particle {
  mat4 model;
  sampler2D texture;
};

uniform Particle particle;

out vec2 tex_coord;
out vec2 frag_pos;

void main()
{
  vec4 local_position = vec4(aPos, 2.0, 1.0);
  vec4 world_position = particle.model * local_position;

  tex_coord = aTexCoords;
  frag_pos = world_position.xy;
  gl_Position = proj * view * world_position;
}
