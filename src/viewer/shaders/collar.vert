#version 300 es
layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in float edgeDistance;

uniform mat4 viewProjection;

out vec3 worldNormal;
out float distanceToEdge;

void main() {
  worldNormal = normal;
  distanceToEdge = edgeDistance;
  gl_Position = viewProjection * vec4(position, 1.0);
}
