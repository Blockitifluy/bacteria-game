#version 330 core
layout(location = 0) in vec4 vertex;
out vec2 tex_coord;

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

uniform mat4 projection;

void main() {
  gl_Position = screen_proj * vec4(vertex.xy, 0.5, 1.0);
  tex_coord = vertex.zw;
}
