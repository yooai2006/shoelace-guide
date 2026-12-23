
in vec3 worldPosition;
in vec3 worldNormal;
in vec3 worldTangent;
in vec4 materialData;
in vec2 finishData;

uniform vec3 clothColor;
uniform vec3 stripeColor;
uniform float stripeStrength;

out vec4 fragmentColor;

const float STRIPE_PITCH = 0.42;
const float STRIPE_HALF_WIDTH = 0.07;
const float TWILL_PITCH = 0.032;
const float PI = 3.14159265;

void main() {
  float fromTip = materialData.x;
  float acrossDistance = materialData.y;
  float u = materialData.z;
  float pinch = materialData.w;
  float lining = smoothstep(0.4, 0.6, finishData.x);
  float contact = finishData.y;

  float stripePhase = (fromTip + acrossDistance) / STRIPE_PITCH;
  float stripeDistance = abs(fract(stripePhase) - 0.5);
  float stripeBlur = max(fwidth(stripePhase), 0.001);
  float stripe = 1.0 - smoothstep(STRIPE_HALF_WIDTH - stripeBlur, STRIPE_HALF_WIDTH + stripeBlur, stripeDistance);

  float twillPhase = (fromTip - acrossDistance) / TWILL_PITCH;
  float twillDetail = 1.0 - smoothstep(0.2, 0.5, fwidth(twillPhase));
  float twill = 1.0 + 0.09 * sin(2.0 * PI * twillPhase) * twillDetail;

  vec3 face = mix(clothColor, stripeColor, stripe * stripeStrength) * twill;
  vec3 liningColor = mix(mix(clothColor, vec3(dot(clothColor, vec3(0.3, 0.6, 0.1))), 0.35), vec3(0.7), 0.3);
  vec3 albedo = mix(face, liningColor, lining);

  vec3 normal = normalize(worldNormal);
  vec3 view = normalize(eyePosition - worldPosition);
  vec3 halfway = normalize(view + lightDirection);
  vec3 along = normalize(worldTangent - normal * dot(worldTangent, normal));
  float alongHalfway = dot(along, halfway);
  float sheen = pow(sqrt(max(1.0 - alongHalfway * alongHalfway, 0.0)), 40.0)
    * max(dot(normal, halfway), 0.0) * mix(0.16, 0.05, lining);
  float diffuse = max((dot(normal, lightDirection) + 0.25) / 1.25, 0.0);
  float sky = 0.5 + 0.5 * dot(normal, normalize(vec3(0.0, 0.6, 0.8)));
  float rim = pow(1.0 - max(dot(normal, view), 0.0), 3.0);

  float pleat = 0.5 + 0.5 * cos(u * PI * 5.0);
  vec3 color = albedo * (mix(0.25, 0.55, sky) + 0.72 * diffuse)
    + (clothColor * 0.6 + 0.25) * sheen
    + clothColor * rim * 0.2;
  color *= 1.0 - pinch * 0.45 * pleat;
  color *= 1.0 - contact * 0.32;
  fragmentColor = vec4(displayColor(color), 1.0);
}
