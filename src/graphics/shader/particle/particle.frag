#version 330 core
layout(location = 0) out vec4 gColor;
layout(location = 1) out vec4 gTransparency;

in vec2 tex_coord;
in vec2 frag_pos;

struct Particle {
  mat4 model;
  sampler2D texture;
};

uniform Particle particle;

void main()
{
  vec4 color = texture(particle.texture, tex_coord);

  if (color.w <= 0.1) {
    discard;
  }

  gColor = color;
  gTransparency = vec4(1.0, 0.0, 0.0, 1.0);
}
