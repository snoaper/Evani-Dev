precision mediump float;
in vec3 vA; in vec3 vB; in vec3 vG; in float vY;
out vec4 o;
// What grows here: dark at its foot, and a light at its tip.
void main() { float q = vY * vY; o = vec4(vA + vY * (vB + vG * (q * q)), 1.0); }
