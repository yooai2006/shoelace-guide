#version 300 es
precision mediump float;

uniform vec3 flatColor;

out vec4 fragmentColor;

void main() {
  fragmentColor = vec4(flatColor, 1.0);
}
