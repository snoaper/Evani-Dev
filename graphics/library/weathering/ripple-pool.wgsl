// Metres on a horizontal surface. Returns XZ slope and bright crest coverage.
// Use normalize(vec3f(-s.x,1,-s.y)) for the perturbed normal.
fn poolRipples(xz: vec2f, seconds: f32, seed: f32, rain: f32, footprint: f32) -> vec3f {
    let grid = xz * 3.0;
    var result = vec3f(0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let cell = floor(grid) + vec2f(f32(x), f32(y));
            let r = fract(sin(vec3f(dot(cell, vec2f(31.4,15.7)), dot(cell,vec2f(10.1,92.7)), dot(cell,vec2f(82.7,37.9))) + seed) * 4391.7);
            let age = fract(seconds * 1.7 + r.z);
            let d = grid - cell - r.xy;
            let radius = length(d);
            let offset = radius - 0.84 * age;
            let envelope = exp(-89.0 * offset * offset) * (1.0-age) * smoothstep(0.0,0.07,age);
            let slope = sin(47.0 * offset) * envelope;
            result += vec3f(0.19 * slope * d / max(radius, 0.001), envelope);
        }
    }
    return result * clamp(rain,0.0,1.0) * (1.0-smoothstep(0.008,0.038,footprint));
}
