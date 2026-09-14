#version 400 core
#define NUM_LIGHTS 32

out vec4 FragColor;

uniform sampler2D gPosition;
uniform sampler2D gColor;
uniform sampler2D gTransparency;

uniform bool flatlight;

in vec2 TexCoords;

struct Light {
  vec2 position;
  vec3 color;
  float radius;
  float intensity;
};

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

uniform Light lights[NUM_LIGHTS];
uniform int active_lights;

vec2 world_to_coord(vec2 world) {
  vec4 clip_pos = proj * view * vec4(world, 0.0, 1.0);

  vec3 ndc = clip_pos.xyz / clip_pos.w;

  return ndc.xy * 0.5 + 0.5;
}

bool coord_in_screen(vec2 coord) {
  return 0 < coord.x && coord.x < 1 && 0 < coord.y && coord.y < 1;
}

float get_transparency_factor(vec2 from, vec2 to) {
  vec2 delta = to - from;

  float step;
  if (abs(delta.x) >= abs(delta.y)) {
    step = abs(delta.x);
  } else {
    step = abs(delta.y);
  }
  step *= 200.0;

  delta /= step;

  vec2 current = from;
  float transparency = 1.0;
  float i = 0.0;

  while (i <= step) {
    vec2 coord = world_to_coord(current);
    if (coord_in_screen(coord)) {
      transparency *= texture(gTransparency, coord).r;
    }

    current += delta;
    i += 1.0;
  }

  // TODO: fix transparency
  return transparency;
}

vec3 get_light_color(Light light, vec2 at) {
  float distance = distance(light.position, at);
  if (distance > light.radius) {
    return vec3(0.0);
  }

  vec2 light_coord = world_to_coord(light.position);
  if (!coord_in_screen(light_coord)) {
    return vec3(0.0);
  }

  float ratio = 1.0 - pow(distance / light.radius, light.intensity);
  float t_factor = get_transparency_factor(light.position, at);

  return light.color * ratio * t_factor;
}

vec3 light_influence(vec2 position) {
  vec3 final_light = vec3(0.0);
  for (int i = 0; i < active_lights; i++) {
    Light light = lights[i];

    final_light += get_light_color(light, position.xy);
  }
  return final_light;
}

void main()
{
  vec4 position = texture(gPosition, TexCoords);
  vec3 color = texture(gColor, TexCoords).rgb;
  float transparency = texture(gTransparency, TexCoords).r;

  if (flatlight) {
    FragColor = vec4(color, 1.0);
  } else {
    vec3 light_color = light_influence(position.xy);
    FragColor = vec4(color * light_color, 1.0);
  }
}
