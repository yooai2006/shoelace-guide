#version 300 es
precision highp float;

uniform vec3 lightDirection;
uniform vec3 eyePosition;
uniform float laceRadius;

vec3 displayColor(vec3 linear) {
  vec3 shoulder = 0.8 + 0.2 * (1.0 - exp(-(linear - 0.8) / 0.2));
  vec3 mapped = mix(linear, shoulder, step(0.8, linear));
  return pow(mapped, vec3(1.0 / 2.2));
}
