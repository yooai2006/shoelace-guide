
in vec3 worldPosition;
in vec3 worldNormal;

out vec4 fragmentColor;

const vec3 SHIRT = vec3(0.64, 0.69, 0.75);
const vec3 PLACKET = vec3(0.67, 0.72, 0.78);
const vec3 STITCH = vec3(0.45, 0.50, 0.57);
const vec3 BUTTON = vec3(0.78, 0.79, 0.80);
const vec3 MANNEQUIN = vec3(0.47, 0.45, 0.43);
const vec3 WALL = vec3(0.80, 0.77, 0.72);
const vec2 SHOULDER_TOP = vec2(1.0, 4.0);
const vec2 SHOULDER_END = vec2(4.0, 3.2);
const float WALL_SOFTNESS = 0.04;
const float PLACKET_HALF_WIDTH = 0.3;
const float NECK_BASE = 3.45;
const float NECK_RISE = 0.3;
const float COLLAR_STAND_HEIGHT = 0.2;

void main() {
  vec2 point = worldPosition.xy;
  float side = abs(point.x);
  float blur = fwidth(point.x);
  float placket = 1.0 - smoothstep(PLACKET_HALF_WIDTH - blur, PLACKET_HALF_WIDTH + blur, side);
  vec3 albedo = mix(SHIRT, PLACKET, placket);
  float stitch = 1.0 - smoothstep(0.008, 0.008 + blur, abs(side - 0.22));
  albedo = mix(albedo, STITCH, stitch * 0.55);
  float fold = 1.0 - smoothstep(0.0, 0.05, abs(side - PLACKET_HALF_WIDTH - 0.02));
  albedo *= 1.0 - 0.08 * fold;

  float buttonRow = mod(point.y - 1.0 + 0.8, 1.6) - 0.8;
  vec2 fromButton = vec2(point.x, buttonRow);
  float onButtonRange = step(-2.6, point.y) * step(point.y, 1.6);
  float radius = length(fromButton);
  float button = (1.0 - smoothstep(0.11 - blur, 0.11 + blur, radius)) * onButtonRange;
  float holes = 1.0 - smoothstep(0.018, 0.018 + blur, length(abs(fromButton) - vec2(0.03)));
  vec3 buttonColor = BUTTON * (0.9 + 1.2 * fromButton.y - 0.6 * fromButton.x) * (1.0 - 0.5 * holes);
  albedo = mix(albedo, buttonColor, button);

  float neckHalfWidth = 1.05;
  float neckline = NECK_BASE + NECK_RISE * pow(min(side / neckHalfWidth, 1.0), 2.0);
  float neck = smoothstep(-blur, blur, point.y - neckline) * (1.0 - smoothstep(neckHalfWidth - blur, neckHalfWidth + blur, side));
  float collarStand = smoothstep(0.0, blur, neckline - point.y) * step(neckline - COLLAR_STAND_HEIGHT, point.y) * step(side, neckHalfWidth);
  albedo *= 1.0 - 0.18 * collarStand;
  float shoulderLine = SHOULDER_TOP.y
    + (side - SHOULDER_TOP.x) * (SHOULDER_END.y - SHOULDER_TOP.y) / (SHOULDER_END.x - SHOULDER_TOP.x);
  float wall = smoothstep(-WALL_SOFTNESS, WALL_SOFTNESS, point.y - shoulderLine) * step(SHOULDER_TOP.x, side);
  albedo = mix(albedo, WALL, wall);
  float roundness = sqrt(max(1.0 - pow(side / neckHalfWidth, 2.0), 0.0));
  albedo = mix(albedo, MANNEQUIN * (0.72 + 0.34 * roundness), neck);

  float shade = 0.58 + 0.46 * max(dot(worldNormal, lightDirection), 0.0);
  fragmentColor = vec4(displayColor(albedo * shade), 1.0);
}
