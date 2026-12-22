
in vec3 worldPosition;
in vec3 worldNormal;

out vec4 fragmentColor;

const vec3 LEATHER = vec3(0.76, 0.72, 0.66);
const vec3 TONGUE = vec3(0.69, 0.65, 0.59);
const vec3 STITCH = vec3(0.45, 0.40, 0.34);
const float STAY_EDGE = 0.62;

float stitchLine(float distanceToSeam, float alongSeam) {
  float width = fwidth(distanceToSeam);
  float line = 1.0 - smoothstep(0.012, 0.012 + width, abs(distanceToSeam));
  float dash = step(0.38, fract(alongSeam * 7.0));
  return line * dash;
}

float grain(vec2 cell) {
  return fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453);
}

void main() {
  vec2 point = worldPosition.xy;
  float side = abs(point.x);
  float edge = fwidth(side);
  float stay = smoothstep(STAY_EDGE - edge, STAY_EDGE + edge, side);
  vec3 albedo = mix(TONGUE, LEATHER, stay);
  albedo *= 1.0 - 0.14 * (1.0 - smoothstep(0.0, 0.09, abs(side - STAY_EDGE + 0.04)));
  float stitches = max(stitchLine(side - 0.72, point.y), stitchLine(side - 1.38, point.y));
  albedo = mix(albedo, STITCH, stitches * 0.6);
  albedo *= 0.985 + 0.03 * grain(floor(point * 38.0));

  float shade = 0.58 + 0.46 * max(dot(worldNormal, lightDirection), 0.0);
  fragmentColor = vec4(displayColor(albedo * shade), 1.0);

  if (length(vec2(side - 1.0, point.y)) < laceRadius * 1.9) {
    fragmentColor = vec4(0.11, 0.09, 0.08, 1.0);
  }
}
