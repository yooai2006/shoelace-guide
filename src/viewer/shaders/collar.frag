
in vec3 worldNormal;
in float distanceToEdge;

out vec4 fragmentColor;

const vec3 COLLAR = vec3(0.71, 0.76, 0.82);
const vec3 STAND = vec3(0.52, 0.57, 0.64);
const vec3 STITCH = vec3(0.45, 0.50, 0.57);
const vec3 OUTLINE = vec3(0.30, 0.35, 0.43);

void main() {
  bool isStand = distanceToEdge < 0.0;
  float edge = abs(distanceToEdge);
  float blur = fwidth(edge);
  float stitch = 1.0 - smoothstep(0.006, 0.006 + blur, abs(edge - 0.065));
  vec3 albedo = mix(isStand ? STAND : COLLAR, STITCH, stitch * 0.6);
  albedo = mix(OUTLINE, albedo, smoothstep(0.014, 0.014 + blur, edge));
  float shade = 0.58 + 0.46 * max(dot(normalize(worldNormal), lightDirection), 0.0);
  fragmentColor = vec4(displayColor(albedo * shade), 1.0);
}
