// The sun over paradise, for a small chip: laid over the sky.
precision highp float;
in vec2 vAt; out mediump vec4 o;
void main() { float r2 = dot(vAt, vAt); o = vec4(vec3(0.55, 0.473, 0.341) * exp2(-50.5 * r2 * (1.0 - 0.5 * r2)) + vec3(11.0, 9.6, 7.44) * smoothstep(0.0016, 0.001, r2), 0.0); }
