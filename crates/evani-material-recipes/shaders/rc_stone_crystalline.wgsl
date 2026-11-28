// evani.shader.rc.stone.crystalline
// The stone recipe's crystalline piece (variant 9: granite in 3D crystals).
// Its stand-in is rc_stone_crystalline_stub.wgsl. Moved unchanged out of
// rc_stone.wgsl (2026-11-24); the crystal field (rc_stone_x3) and the noise
// it shares with the water-worn piece stay in rc_stone.wgsl.

// The granite's minerals' shares at crystal point c: x black biotite and
// hornblende, y smoky quartz, z buff K-feldspar, the rest white
// plagioclase; each share swells and shrinks over a few crystals (its own
// noise), so neighbours often match and the minerals gather in patches and
// clusters, as in real granite, instead of an even pepper.
fn rc_stone_gp(b: RecBlock, c: vec3f) -> vec3f {
    let cl = rc_stone_wn(b, c * .3, 71u);
    return vec3f(rc_range(b.na.y, 0., .5) * (.45 + 1.2 * cl * cl), rc_range(b.nb.z, 0., .6) * (.3 + 1.4 * rc_stone_wn(b, c * .23, 70u)), rc_range(b.nb.x, 0., .8) * 2. * smoothstep(.35, .75, rc_stone_wn(b, c * .13, 72u)));
}

// Crystal h's colour at crystal point q (f its weighted distance from the
// crystal's seed, c the seed, n a fine texture -.5..0.5 at a quarter and an
// eighth of a crystal, fl its bright flecks 0..1): its mineral by its id and
// the shares where it sits (only the largest dark grains are whole crystals;
// most are the flakes in rc_stone_granite), its own shade and hue and,
// scaled by k (number 7), the texture inside it: the feldspars cloudy,
// zoned from the centre, finely twinned along their own direction and
// flecked; quartz glassy blue-grey, darker at its heart. w its roughness
// offset (quartz and mica polish glossier, cloudy patches duller).
fn rc_stone_min(b: RecBlock, h: u32, c: vec3f, q: vec3f, f: f32, n: f32, fl: f32) -> vec4f {
    let u = rc_u01(rc_pcg(h ^ 81u));
    let v = rc_u01(rc_pcg(h ^ 147u));
    let p = rc_stone_gp(b, c);
    let k = rc_range(b.nb.w, 0., 2.);
    let dir = vec3f((vec3u(h >> 3u, h >> 13u, h >> 23u) & vec3u(511u))) / 256. - vec3f(1.);
    let cv = .5 + .5 * sin(dot(q, dir) * 30. + n * 4.);
    let dk = p.x * .35;
    if (u < dk) {
        return vec4f(b.col_b * mix(vec3f(.46, .42, .38), vec3f(.36, .41, .38), step(.5, v)) * max(1. + k * (.6 * n + .3 * cv * cv), .3), -.05);
    }
    if (u < dk + p.y) {
        return vec4f(mix(b.col_b, b.col_a, .62 + .3 * v) * vec3f(.95, .98, 1.05) * (1. + k * (.5 * n - .22 * (1. - smoothstep(0., .5, f)))), -.1 + .05 * n);
    }
    let m = max(1. + k * (.6 * n + .04 * sin(f * 19.) + .05 * (cv - .5) + .15 * fl), .45);
    if (u < dk + p.y + p.z) {
        return vec4f(mix(b.col_a, b.col_c, .22 + .2 * v) * vec3f(1.1, .97, .86) * m, .08 * n);
    }
    return vec4f(mix(b.col_a, b.col_c, .34 + .26 * v) * vec3f(.99, .99, 1.) * m, .04 + .08 * n);
}

// Granite at world point w (crystal scale gs per m; fp the crystal's size
// over the pixel's footprint). Crystals of four minerals, 8 to 18 mm at the
// default 12 mm (the field above at a gently warped point, so they stay
// angular but their edges bend and interlock, never a straight mosaic), meet in a soft
// half-blend about a millimetre wide (no line); inside each a fine texture
// at 1.5 and 3 mm (cloud, flecks); black biotite and hornblende grains,
// 3 to 7 mm, angular and gathered in clusters, lie across them; each crystal's polished face is
// tilted a little its own way, so the highlight breaks up crystal by
// crystal as on honed stone; a faint tone drift over decimetres. Each
// detail fades to its mix as it nears a pixel (no shimmer, and no pale band
// at the limb: the far colour is the minerals' mix by their shares).
fn rc_stone_granite(b: RecBlock, w: vec3f, gs: f32, fp: f32) -> RcGranite {
    // Number 9 (pebbles only; 0 on the ball): a foliation, the crystals
    // flattened across the seeded plane, so a gneiss shows streaks.
    let dv = rc_stone_wd(b);
    let q = (w + dv * dot(w, dv) * b.nc.y * 3.) * gs;
    let kg = smoothstep(.75, 1.5, .7 * fp);
    let kf = smoothstep(.75, 1.5, .3 * fp);
    let kt = smoothstep(.75, 1.5, .125 * fp);
    let n2 = vec2f(rc_stone_wn(b, q * 2.6, 77u), rc_stone_wn(b, q * 2.6, 78u)) - vec2f(.5);
    let wq = q + (vec3f(rc_stone_wn(b, q * .8, 74u), rc_stone_wn(b, q * .8, 75u), rc_stone_wn(b, q * .8, 76u)) - vec3f(.5)) * .38 + vec3f(n2, -n2.x) * .1;
    let p = rc_stone_gp(b, q);
    let dk = p.x * .35;
    let sd = min(dk, 1.);
    let sq = min(dk + p.y, 1.) - sd;
    let sk = min(dk + p.y + p.z, 1.) - sd - sq;
    var c = vec4f(mix(b.col_b * .42 * sd + mix(b.col_b, b.col_a, .77) * sq + mix(b.col_a, b.col_c, .32) * vec3f(1.1, .97, .86) * sk + mix(b.col_a, b.col_c, .47) * (1. - sd - sq - sk), b.col_b * .4, min(p.x * .75, 1.)), 0.);
    var t = vec2f(0.);
    var d = vec3f(0.);
    if (kg > 0.) {
        let x = rc_stone_x3(wq, b.seed + 57u, rc_range(b.na.z, 0., .5));
        // Number 5 (pebbles only; 0 on the ball): weathering, each crystal
        // a low dome, the dark ones worn hollow (column 7 round 7: the
        // granite read as painted onto smooth pebbles).
        d = (wq - x.c) * .3 * b.nb.y * kg;
        let t2 = rc_stone_wn(b, q * 8., 69u);
        let n = ((rc_stone_wn(b, q * 3.5, 73u) - .5) * .6 + (t2 - .5) * .4 * kt) * 2.2;
        let fl = smoothstep(.74, .8, t2) * kt;
        let ma = rc_stone_min(b, x.a, x.c, q, x.f1, n, fl);
        let ta = vec2f(vec2u(x.a >> 5u, x.a >> 15u) & vec2u(1023u)) / 512. - vec2f(1.);
        var g = ma;
        t = ta;
        if (x.gap < .08) {
            let e = .5 + .5 * smoothstep(0., .08, x.gap);
            g = mix(rc_stone_min(b, x.b, x.c, q, x.f1 + x.gap, n, fl), ma, e);
            t = mix(vec2f(vec2u(x.b >> 5u, x.b >> 15u) & vec2u(1023u)) / 512. - vec2f(1.), ta, e);
        }
        // Biotite and hornblende grains: a finer crystal field (about 2.4
        // to a crystal, so 3 to 7 mm), its cells dark where the dark
        // minerals gather; neighbours merge into angular clusters.
        let y = rc_stone_x3(wq * 2.4 + vec3f(17.), b.seed + 58u, .4);
        let dy = step(rc_u01(rc_pcg(y.a ^ 45u)), p.x * .75);
        // Number 8 (pebbles only; 0 on the ball) also softens their edges.
        let sp = mix(step(rc_u01(rc_pcg(y.b ^ 45u)), p.x * .75), dy, .5 + .5 * smoothstep(0., .1 + b.nc.x, y.gap)) * kf;
        c = mix(c, mix(g, vec4f(b.col_b * .4 * max(1. + .4 * n, .4), -.05), sp), kg);
        t = t * .035 * kg;
        d = d * (1. - 2. * sp);
    }
    // Number 8 (pebbles only; 0 on the ball, where this is exactly 1) also
    // gathers the minerals into lighter and darker clusters of a few
    // crystals and weathers them over a few centimetres (column 7 rounds
    // 4-5: an even confetti).
    // Number 5 also stains the weathered crust buff and ochre in ragged
    // patches a few centimetres across (best.png's cobble); number 9's
    // foliation also gathers pale feldspar and quartz into linked strands
    // along it (round 10: the cobble read as even chips).
    let st = smoothstep(.5, .65, rc_stone_wn(b, q * .05, 62u) * .65 + rc_stone_wn(b, q * .3, 63u) * .25 + n2.x * .2) * b.nb.y;
    return RcGranite(mix(mix(c.rgb, b.col_c, smoothstep(.64, .7, rc_stone_wn(b, q * .12, 65u)) * b.nc.y), c.rgb * vec3f(1.3, 1.1, .78), st) * (.95 + .1 * rc_stone_wn(b, q * .04, 59u)) * (1. + (rc_stone_wn(b, q * .25, 60u) * .6 + rc_stone_wn(b, q * .06, 61u) * .4 - .5) * b.nc.x * 2.6), b.na.x + c.w, t, d);
}

