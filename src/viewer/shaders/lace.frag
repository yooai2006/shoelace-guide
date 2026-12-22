
in vec3 worldPosition;
in vec3 worldNormal;
in vec3 worldTangent;
in vec4 surfaceData;

uniform vec3 laceColor;

out vec4 fragmentColor;

const float STRANDS_AROUND = 8.0;
const float PITCH_IN_RADII = 1.13;
const float WEAVE_DEPTH_IN_RADII = 0.087;
const float PI = 3.14159265;

void main() {
  float arcLength = surfaceData.x;
  float turn = surfaceData.y;
  float contact = surfaceData.z;
  float aglet = smoothstep(0.4, 0.6, surfaceData.w);

  vec3 normal = normalize(worldNormal);
  vec3 along = normalize(worldTangent);
  vec3 around = cross(along, normal);

  float pitch = laceRadius * PITCH_IN_RADII;
  float first = turn * STRANDS_AROUND + arcLength / pitch;
  float second = turn * STRANDS_AROUND - arcLength / pitch;
  float firstOnTop = 1.0 - mod(floor(first) + floor(second), 2.0);
  float strand = fract(mix(second, first, firstOnTop));
  float height = sin(PI * strand);
  float slope = PI * cos(PI * strand) * WEAVE_DEPTH_IN_RADII * laceRadius;
  float detail = (1.0 - smoothstep(0.25, 0.75, max(fwidth(first), fwidth(second)))) * (1.0 - aglet);

  float slopeAlong = slope * mix(-1.0, 1.0, firstOnTop) / pitch;
  float slopeAround = slope * STRANDS_AROUND / (2.0 * PI * laceRadius);
  normal = normalize(normal - detail * 0.6 * (slopeAlong * along + slopeAround * around));

  float weaveShade = mix(1.0, (0.62 + 0.45 * height) * mix(0.9, 1.06, firstOnTop), detail);
  vec3 albedo = mix(laceColor * weaveShade, laceColor * 0.45 + 0.02, aglet);

  vec3 view = normalize(eyePosition - worldPosition);
  vec3 halfway = normalize(view + lightDirection);
  float diffuse = max((dot(normal, lightDirection) + 0.2) / 1.2, 0.0);
  float sky = 0.5 + 0.5 * dot(normal, normalize(vec3(0.0, 0.6, 0.8)));
  float ambient = mix(0.22, 0.52, sky);
  float highlight = pow(max(dot(normal, halfway), 0.0), mix(28.0, 90.0, aglet)) * mix(0.09, 0.8, aglet);
  float rim = pow(1.0 - max(dot(normal, view), 0.0), 3.0);

  vec3 color = albedo * (ambient + 0.82 * diffuse) + vec3(highlight) + (laceColor * 0.5 + 0.12) * rim * 0.45;
  color *= 1.0 - contact * 0.75;
  fragmentColor = vec4(displayColor(color), 1.0);
}
