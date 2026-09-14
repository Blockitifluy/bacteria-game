#version 330 core
layout(location = 0) out vec4 gPosition;
layout(location = 1) out vec4 gColor;
layout(location = 2) out vec4 gTransparency;

in vec2 tex_coord;
in vec2 frag_pos;

uniform sampler2D texture0;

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

  gPosition = vec4(frag_pos, 0.0, 1.0);
  gColor = color;
  gTransparency = vec4(1.0, 0.0, 0.0, 1.0);
}
