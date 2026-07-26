#version 330 core
layout(location = 0) in vec2 aPos;
layout(location = 1) in vec2 aCoord;

uniform int z_index;

uniform mat4 model;
uniform mat4 view;
uniform mat4 proj;

out vec2 tex_coord;

void main()
{
  // vec2 scaled = scale * aPos;
  // float rot_sin = sin(rotation),
  // rot_cos = cos(rotation);

  tex_coord = aCoord;

  // vec4 local_position = vec4(
  //     scaled.x * rot_cos - scaled.y * rot_sin + position.x,
  //     scaled.x * rot_sin + scaled.y * rot_cos + position.y,
  //     z_index, 1.0
  //   );
  vec4 local_position = vec4(aPos, z_index, 1.0);
  gl_Position = proj * view * model * local_position;
}
