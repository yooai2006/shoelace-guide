#version 300 es
layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;

uniform mat4 viewProjection;

uniform float laceRadius;

const float EDGE_WIDTH_IN_RADII = 0.19;

void main() {
  gl_Position = viewProjection * vec4(position + normal * (laceRadius * EDGE_WIDTH_IN_RADII), 1.0);
}
