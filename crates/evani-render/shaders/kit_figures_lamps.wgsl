// evani.shader.kit_figures_lamps
// The lamps on a kit figure: the walk of shaders/lamps.wgsl, with the answer
// left to `figure_light` and lights from behind let through as far as the
// surface asks.
fn fig_lamps(f: FigFragment, s: FigSurface, side: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    let at = lamp_cluster(f.world, f.frag);
    let count = lamp_count(at);
    for (var k = 1u; k <= count; k++) {
        let i = lamp_index(at, k);
        let l = lights.list[i];
        // A torch held at the eye would burn out what is right before it.
        if (f.hand && distance(l.pos_range.xyz, frame.eye.xyz) < 0.5) {
            continue;
        }
        let d = l.pos_range.xyz - f.world;
        let d2 = dot(d, d);
        let q = d2 / max(l.pos_range.w * l.pos_range.w, 1e-6);
        let fall = clamp(1.0 - q * q, 0.0, 1.0);
        let inv_dist = inverseSqrt(max(d2, 1e-8));
        let to = d * inv_dist;
        if (fall <= 0.0 || dot(s.normal, to) <= -s.reach) {
            continue;
        }
        var power = fall * fall;
        var gloss = 1.0;
        if (l.color.w > 0.5) {
            power *= lamp_beam(i, -dot(to, lamps.list[i].dir.xyz));
            if (power <= 0.0) {
                continue;
            }
            power *= lamp_vis(i, -d, inv_dist, l.pos_range.w, side) / (pow(d2, lamps.list[i].beam.y) + lamps.list[i].beam.z);
            gloss = lamps.list[i].beam.w * lamps.more.y;
        } else {
            power = power / (d2 + 1.0);
        }
        if (power > 0.0) {
            sum += figure_light(s, to, f.view, l.color.rgb * power, gloss);
        }
    }
    return sum;
}
