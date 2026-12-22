#version 300 es
layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec3 tangent;
layout(location = 3) in vec4 surface;

uniform mat4 viewProjection;

out vec3 worldPosition;
out vec3 worldNormal;
out vec3 worldTangent;
out vec4 surfaceData;

void main() {
  worldPosition = position;
  worldNormal = normal;
  worldTangent = tangent;
  surfaceData = surface;
  gl_Position = viewProjection * vec4(position, 1.0);
}
