precision highp float;
in vec3 position;
in vec3 normal;
in vec3 color;
in vec2 finish; // gloss, reflectance
uniform mat4 uVP;
uniform mat4 modelMatrix;
out vec3 vP;
out vec3 vN;
out vec3 vC;
out vec3 vL;
out vec2 vF;
void main() {
  vec4 p = modelMatrix * vec4(position, 1.0);
  vP = p.xyz; vN = mat3(modelMatrix) * normal; vC = color; vF = finish; vL = position;
  gl_Position = uVP * p;
}
