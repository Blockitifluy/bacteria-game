#version 330 core
out vec4 FragColor;

in vec2 tex_coord;

uniform sampler2D texture0;
uniform vec3 light_color;

struct FrameData {
  int width;
  uint current;
};

uniform FrameData frame;

int frame_count(int width) {
  return width / frame.width;
}

vec2 get_frame_coord() {
  float f_frame_width = float(frame.width);

  int texture_width = textureSize(texture0, 0).x;
  float frame_count = float(frame_count(texture_width));

  float texture_x = f_frame_width * float(frame.current);
  vec2 offset = vec2(texture_x / float(texture_width), 0.0);
  vec2 scale = vec2(tex_coord.x / frame_count, tex_coord.y);

  return offset + scale;
}

void main()
{
  vec2 coord = get_frame_coord();

  vec4 color = texture(texture0, coord);

  if (color.w <= 0.1) {
    discard;
  }

  FragColor = color * vec4(light_color, 1.0);
}
