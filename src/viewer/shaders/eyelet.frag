
in vec3 worldPosition;
in vec3 worldNormal;

out vec4 fragmentColor;

const vec3 STEEL = vec3(0.42, 0.43, 0.45);

void main() {
  vec3 normal = normalize(worldNormal);
  vec3 view = normalize(eyePosition - worldPosition);
  vec3 reflected = reflect(-view, normal);
  float environment = mix(0.35, 1.25, smoothstep(-0.4, 0.8, reflected.y));
  float highlight = pow(max(dot(reflected, lightDirection), 0.0), 30.0);
  vec3 color = STEEL * environment + vec3(highlight * 0.6);
  fragmentColor = vec4(displayColor(color), 1.0);
}
