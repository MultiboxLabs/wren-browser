// A single triangle covering the canvas.
export const VERTEX = `#version 300 es
out vec2 uv;
void main() {
  gl_Position = vec4(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0, 0.0, 1.0);
  uv = 0.5*gl_Position.xy + 0.5;
}`;

// The two maps describe the curtain in space. Project it onto the window only
// in the final pass, so the cost of integrating its light is independent of DPI.
const COMMON = `#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
in vec2 uv;
out vec4 colour;

// The point the rays fan out from and the bounds of the curtain in its own
// coordinates. Leave room above the visible sky for light to spill into it.
const float axis = 0.59;
const vec2 extent = vec2(7.0, 1.4);
const float margin = 0.15;

float hash12(vec2 cell) {
  uvec2 v = uvec2(ivec2(cell));
  uint n = v.x * 0x9e3779b9u + v.y * 0x85ebca6bu;
  n = (n ^ (n >> 16u)) * 0x7feb352du;
  n = (n ^ (n >> 15u)) * 0x846ca68bu;
  return float(n >> 8u) / 16777216.0;
}

float glow(float x) { return exp(-x*x); }
`;

// Look down on a narrow sheet of light. Wind bends the whole sheet and two
// smaller eddies turn it back on itself, creating bright folds where it overlaps.
export const CURTAIN = `${COMMON}
uniform float time;

float noise2D(vec2 p) {
  vec2 i = floor(p);
  vec2 f = smoothstep(0.0, 1.0, fract(p));
  return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x),
             mix(hash12(i + vec2(0, 1)), hash12(i + 1.0), f.x), f.y);
}

vec2 twist(vec2 p, vec2 centre, float radius, float angle) {
  vec2 d = (p - centre) / radius;
  float a = angle * exp(-dot(d, d));
  float c = cos(a), s = sin(a);
  return centre + radius * mat2(c, s, -s, c) * d;
}

void main() {
  // Time is in seconds. One clock drives the wind and both folds.
  float t = time * 0.39;
  vec2 p = uv * extent - vec2(axis * extent.x, margin);
  vec2 wind = p * vec2(2.0, 3.0) + vec2(0.32, 0.15) * t;
  float gust = noise2D(wind) - 0.5 + 0.37 * (noise2D(wind * 2.85) - 0.5);
  vec2 q = p + vec2(0.0, 0.18 * gust);
  q = twist(q, vec2(0.20 + 0.23*sin(t), 0.42 + 0.05*cos(t)), 0.57, 3.05 + 0.45*sin(t));
  q = twist(q, vec2(-1.46 + 0.23*cos(t), 0.38), 0.50, -2.4 + 0.42*sin(1.3*t));

  float ripple = noise2D(q * vec2(12, 6) + vec2(t, 0)) - 0.5;
  // Distance from the centre of the curtain. A broad halo surrounds its two ridges.
  float z = q.y - 0.44 - 0.19*sin(q.x*2.0 - 0.67*t + 1.55) - 0.07*cos(5.2*q.x + t) + 0.05*ripple;
  float density = glow(z*19.0) + 0.15*glow(z*6.0) + 0.41*glow((z + 0.18 + 0.05*gust)*16.0);
  float activity = noise2D(2.3*p + vec2(t, 1));
  float rays = noise2D(p * vec2(48, 5) + vec2(1.6*t, 1));
  density *= (0.32 + 0.85*activity) * (0.15 + 0.85*glow(0.68*q.x)) * (0.78 + 0.4*rays);
  colour = vec4(density, 0, 0, 1);
}`;

// Integrate the light at three altitudes. The lower edge is green, fading
// through turquoise to a much fainter rose higher up.
export const LIGHT = `${COMMON}
uniform sampler2D curtain;

void main() {
  vec3 light = vec3(0.0);
  const int sampleCount = 48;
  const float stepSize = 0.75 / float(sampleCount);
  for (int i = 0; i < sampleCount; i++) {
    float h = (float(i) + 0.5) * stepSize - margin;
    float density = texture(curtain, vec2(uv.x, (uv.y + margin + h) / extent.y)).r;
    vec3 offset = (h - vec3(0.047, 0.16, 0.36)) * vec3(13.5, 6.7, 6.6);
    light += density * exp(-offset * offset);
  }
  vec3 green = vec3(0.14, 1.24, 0.31) * light.r;
  vec3 teal = vec3(0.004, 0.45, 0.34) * light.g;
  vec3 rose = vec3(0.18, 0.033, 0.145) * light.b;
  vec3 radiance = (green + teal + rose) * stepSize * 9.0;
  colour = vec4(sqrt(1.0 - exp(-radiance)), 1.0);
}`;

export const SKY = `${COMMON}
uniform sampler2D light;
uniform vec2 size;
uniform float intensity;

float stars(vec2 p) {
  vec2 grid = p / 27.0;
  vec2 id = floor(grid);
  vec2 centre = 0.16 + 0.68 * vec2(hash12(id), hash12(id.yx + 38.0));
  float d = length(fract(grid) - centre) * 27.0;
  float flux = pow(hash12(id + 81.0), 6.5);
  return flux * (glow(d*1.24) + 0.12*glow(d*0.53));
}

void main() {
  float depth = 1.0 - uv.y;
  float spread = clamp(size.x / size.y, 2.4, 5.8);
  // Spread the folds sideways and lift them without cropping the canvas.
  float x = (uv.x - axis) * (0.64 + 0.48*depth) * spread / extent.x;
  vec3 aurora = texture(light, vec2(x + axis, 0.08 + 1.05*depth)).rgb;
  vec3 sky = vec3(0.002, 0.012, 0.036);
  // The brightest folds emerge first and linger while the fainter rays fade.
  float power = mix(0.08 + 0.65*aurora.g, 1.0, intensity);
  vec3 rgb = sqrt(mix(sky, vec3(1.0), power * aurora * aurora));
  rgb += stars(gl_FragCoord.xy) + 0.032 * (hash12(gl_FragCoord.xy) - 0.5);

  // Keep the toolbar visible and dissolve into the page below the folds.
  float mask = (0.43 + 0.45*smoothstep(0.0, 0.21, depth)) * (1.0 - smoothstep(0.30, 0.91, depth));
  // Premultiplied alpha must cover even the brightest star.
  float alpha = max(0.80, max(max(rgb.r, rgb.g), rgb.b));
  colour = min(vec4(rgb, alpha), vec4(1.0)) * mask;
}`;
