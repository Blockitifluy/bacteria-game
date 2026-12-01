#version 430 core

out vec4 FragColor;

uniform sampler2D gColor;
uniform sampler2D gTransparency;

uniform bool flatlight;

in vec2 TexCoords;
in vec3 WorldPos;

struct Ambient {
  vec3 fog_of_war_color;
  vec3 light;
};

struct PointLight {
  vec2 position;
  vec3 color;
  float radius;
  float intensity;
};

struct SpotLight {
  vec2 position;
  vec3 color;
  float radius;
  float intensity;
  float angle;
  float spread;
};

layout(std140) uniform Camera {
  mat4 view;
  mat4 proj;
  mat4 screen_proj;
};

uniform Ambient ambient;

layout(std430, binding = 1) buffer SpotLightBuffer {
  uint spot_length;
  SpotLight spot_data[];
};

layout(std430, binding = 2) buffer PointLightBuffer {
  uint point_length;
  PointLight point_data[];
};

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
  step *= 64.0;

  delta /= step;

  vec2 current = from;
  float transparency = 1.0;
  float i = 0.0;

  while (i <= step) {
    vec2 coord = world_to_coord(current);
    if (coord_in_screen(coord)) {
      transparency = min(texture(gTransparency, coord).r, transparency);
    }

    current += delta;
    i += 1.0;
  }

  return transparency;
}

vec3 get_light_color(PointLight light, vec2 at) {
  float distance = distance(light.position, at);
  if (distance > light.radius) {
    return vec3(0.0);
  }

  vec2 light_coord = world_to_coord(light.position);
  if (!coord_in_screen(light_coord)) { // TODO: Use bake
    return vec3(0.0);
  }

  float ratio = 1.0 - pow(distance / light.radius, light.intensity);
  float t_factor = get_transparency_factor(light.position, at);

  return light.color * ratio * t_factor;
}

PointLight spot_to_point(SpotLight spot) {
  PointLight point = PointLight(spot.position, spot.color, spot.radius, spot.intensity);

  return point;
}

vec3 get_light_color_spot(SpotLight light, vec2 at) {
  // TODO: get angle
  float angle = atan(at.y, at.x);

  float min_a = light.angle - light.spread / 2.0;
  float max_a = light.angle + light.spread / 2.0;
  if (min_a > angle || angle > max_a) {
    return vec3(0.0);
  }

  PointLight point = spot_to_point(light);

  return get_light_color(point, at);
}

vec3 light_influence(vec2 position) {
  vec3 final_light = ambient.light;
  for (int i = 0; i < point_length; i++) {
    PointLight light = point_data[i];

    final_light += get_light_color(light, position.xy);
  }

  for (int i = 0; i < spot_length; i++) {
    SpotLight light = spot_data[i];

    final_light += get_light_color_spot(light, position.xy);
  }
  return final_light;
}

vec3 extract_pos(mat4 model_view) {
  mat4 model_view_t = transpose(model_view);

  vec3 n1 = model_view_t[0].xyz;
  vec3 n2 = model_view_t[1].xyz;
  vec3 n3 = model_view_t[2].xyz;

  float d1 = model_view_t[0].w;
  float d2 = model_view_t[1].w;
  float d3 = model_view_t[2].w;

  vec3 n2n3 = cross(n2, n3);
  vec3 n3n1 = cross(n3, n1);
  vec3 n1n2 = cross(n1, n2);

  vec3 top = (n2n3 * d1) + (n3n1 * d2) + (n1n2 * d3);
  float denom = dot(n1, n2n3);

  return top / -denom;
}

vec3 fog_of_war(vec2 view_pos, vec2 position) {
  float is_visable = get_transparency_factor(view_pos, position);

  return min(vec3(is_visable) + ambient.fog_of_war_color, 1.0);
}

void main()
{
  vec3 color = texture(gColor, TexCoords).rgb;

  vec3 view_pos = extract_pos(view);

  if (flatlight) {
    FragColor = vec4(color, 1.0);
  } else {
    vec3 light_color = light_influence(WorldPos.xy);
    FragColor = vec4(color * light_color * fog_of_war(view_pos.xy, WorldPos.xy), 1.0);
  }
}
