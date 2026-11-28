// evani.shader.rc.stone.granular
// The stone recipe's granular piece (variants 0-8 and 10: granular, veined,
// layered, ore, porous, ropy, clastic, flowstone, terrazzo, bedded; tiles).
// Its stand-in is rc_stone_granular_stub.wgsl. Moved unchanged out of
// rc_stone.wgsl (2026-11-24).

// The batch 2 relief at plane point p: x the height (0..1), y a cell id.
// Porous: holes in a cellular noise; ropy: stretched ridges that fold across
// the flow; clastic: domed pebbles; flowstone: vertical drapery streaks.
fn rc_stone_r(b: RecBlock, p: vec2f) -> vec2f {
    let vs = rc_range(b.na.z, 1., 50.);
    let v = b.variant;
    if (v == 5u) {
        return vec2f(.5 + .5 * sin(6.2832 * (p.y * vs * .8 + p.x * vs * .15 + rc_fbm2(p * vs * .3, b.seed + 12u, 2u) * 2.5)), 0.);
    }
    if (v == 7u) {
        return vec2f(rc_fbm2(vec2f(p.x * vs * 2., p.y * vs * .2), b.seed + 13u, 3u), 0.);
    }
    let c = rc_voronoi2(p * vs, b.seed + 11u, 1.);
    if (v == 6u) {
        let t = c.x / .45;
        return vec2f(max(1. - t * t, 0.) * step(c.w, .35 + .6 * b.nb.w), c.w);
    }
    let rad = .12 + .2 * fract(c.w * 7.);
    return vec2f(1. - (1. - smoothstep(.6 * rad, rad, c.x)) * step(c.w, b.nb.w), c.w);
}

// The stone's colour at plane point p (y the world height, for strata), kg
// and kv how much grain and vein detail survive the anti-alias fade. w is
// the ore mask (metallic flecks).
fn rc_stone_c(b: RecBlock, p: vec2f, y: f32, kg: f32, kv: f32) -> vec4f {
    if (b.variant == 8u) {
        return vec4f(rc_stone_tz(b, p, kg), 0.);
    }
    if (b.variant == 10u) {
        return vec4f(rc_stone_bed(b, p, y, kg, kv), 0.);
    }
    let m = rc_fbm2(p * 1.5, b.seed, 3u);
    var c = mix(b.col_a, b.col_b, smoothstep(.3, .7, m));
    // Grains: each cell a lighter or darker shade of A or B.
    let g = rc_stone_g(b, p);
    let gc = mix(b.col_a, b.col_b, step(.55, g.w)) * (.7 + .6 * fract(g.w * 7.));
    c = mix(c, gc, select(.15, .7, b.variant == 0u || b.variant == 3u) * kg);
    // Strata: bands along world height, warped by the mottle.
    let lay = select(b.nb.x, max(b.nb.x, .5), b.variant == 2u);
    let vs = rc_range(b.na.z, 1., 50.);
    let s = smoothstep(.2, .8, fract(y * vs * .5 + m * .8));
    c = mix(c, mix(b.col_a, b.col_b, s) * (.85 + .3 * m), lay * kv);
    // Veins: thin ridges of a warped noise, wider with the amount.
    let r = 1. - abs(rc_fbm2(p * vs * .25 + vec2f(m * 2.), b.seed + 7u, 4u) * 2. - 1.);
    let vein = smoothstep(.98 - .1 * b.na.y, 1., r) * step(.001, b.na.y) * kv;
    c = mix(c, b.col_c, vein);
    if (b.variant >= 4u) {
        // Batch 2 variants, coloured by their relief (kv keeps its detail).
        let x = rc_stone_r(b, p);
        let hv = rc_fade(x.x, .6, kv);
        if (b.variant == 4u) {
            c = c * (.35 + .65 * hv);
        } else if (b.variant == 5u) {
            c = c * (.55 + .7 * hv);
        } else if (b.variant == 6u) {
            c = mix(b.col_c * (.8 + .4 * m), mix(b.col_a, b.col_b, fract(x.y * 5.)) * (.6 + .6 * hv), rc_fade(smoothstep(0., .1, x.x), .5, kv));
        } else {
            c = mix(c, mix(b.col_a, b.col_c, hv), .6);
        }
    }
    // Ore: some grains are metal flecks in colour C.
    let ore = select(0., step(.85, g.w) * kg, b.variant == 3u);
    return vec4f(mix(c, b.col_c, ore), ore);
}

// Bedded (variant 10, procedural realism round 6: the sandstone's strata
// were evenly spaced, level and alike): beds of uneven thickness (about half
// either way), tilted a degree or two and gently waved, each bed its own
// tone (some more ochre), a few thin rusty iron lines, fine sand grains and
// a sparse scatter of small pits.
fn rc_stone_bed(b: RecBlock, p: vec2f, y: f32, kg: f32, kv: f32) -> vec3f {
    let m = rc_fbm2(p * 1.5, b.seed, 3u);
    let vs = rc_range(b.na.z, 1., 50.);
    let bed = (y + p.x * .05 + p.y * .02 + (m - .5) * .05) * vs * .5;
    let bu = bed + .9 * (rc_vnoise2(vec2f(bed * .37, .5), b.seed + 61u) - .5);
    let bf = fract(bu);
    let bh = rc_u01(rc_hash2(vec2i(i32(floor(bu)), 3), b.seed + 62u));
    var c = mix(b.col_a, b.col_b, .2 + .5 * bh) * (.92 + .16 * m);
    c = mix(c, c * vec3f(1.07, .96, .8), step(.62, fract(bh * 7.)));
    c = c * (1. - .07 * smoothstep(.82, 1., bf) * kv);
    let iron = (1. - smoothstep(0., .03, abs(bf - .5))) * step(.84, fract(bh * 13.)) * kv;
    c = mix(c, b.col_a * vec3f(.55, .36, .22), iron * .75);
    // Laminae (round 9): thin, wavy orange streaks a centimetre or two
    // apart between the beds' edges, broken along their length.
    let lb = bu * 7. + (m - .5) * 1.6;
    let lam = (1. - smoothstep(0., .14, abs(fract(lb) - .5))) * smoothstep(.35, .65, rc_vnoise2(vec2f(p.x * 5., lb * .6), b.seed + 65u)) * kv;
    c = mix(c, c * vec3f(1.1, .84, .6), lam * .5);
    let g = rc_stone_g(b, p);
    c = c * (1. + (fract(g.w * 7.) - .5) * .22 * kg);
    let pc = rc_voronoi2(p * 45., b.seed + 63u, 1.);
    let pit = (1. - smoothstep(.08, .16, pc.x)) * step(pc.w, .08 + .12 * bh) * kv;
    return rc_foot(c * (1. - .45 * pit), y, m);
}

// Terrazzo at plane point p: big chips (cells of the grain, their corners
// ground off) and a scatter of small ones, each chip B or C in its own shade,
// in a lightly mottled cement A. Faded by kg to the cement and chips' mix.
fn rc_stone_tz(b: RecBlock, p: vec2f, kg: f32) -> vec3f {
    let gs = rc_range(b.na.w, 1., 200.);
    var c = b.col_a * (.94 + .12 * rc_vnoise2(p * gs * .2, b.seed));
    let avg = mix(b.col_b, b.col_c, .4);
    for (var k = 0u; k < 2u; k = k + 1u) {
        let s = select(1., 2.7, k == 1u);
        let g = rc_voronoi2(p * gs * s, b.seed + 5u + k, .9);
        let on = smoothstep(.06, .12, g.z) * step(g.w, select(.25 + .6 * b.na.y, .4 * b.na.y, k == 1u));
        let cc = mix(b.col_b, b.col_c, step(.6, fract(g.w * 7.))) * (.7 + .6 * fract(g.w * 13.));
        c = mix(c, mix(avg, cc, kg), rc_fade(on, .45 * b.na.y, kg));
    }
    return c;
}

// The colour at p with the tiles extra: the slab's own cut of the stone (its
// pattern moved by its id), dark slabs of the chequer veined in A, a fine
// dark joint (faded to its average by kt). w is the ore mask.
fn rc_stone_t(b: RecBlock, p: vec2f, y: f32, kg: f32, kv: f32, kt: f32) -> vec4f {
    if (!rc_extra(b, RC_X_STONE, 3u)) {
        return rc_stone_c(b, p, y, kg, kv);
    }
    let ts = rc_range(b.nc.x, .1, 2.);
    let t = rc_lay_basket(p, ts, 1., b.seed + 13u);
    let k = t.k * b.nc.y;
    var bb = b;
    bb.col_a = mix(b.col_a, b.col_c, k);
    bb.col_b = mix(b.col_b, b.col_c * .7, k);
    bb.col_c = mix(b.col_c, b.col_a, k);
    let s = rc_stone_c(bb, p + vec2f(t.id * 41., t.id * 17.), y, kg, kv);
    let j = rc_fade(1. - smoothstep(.0008, .0016, t.e), .003 / ts, kt);
    return vec4f(mix(s.rgb * (.94 + .12 * t.id), (b.col_a + b.col_c) * .3, j), s.w);
}

// The grain's height at world point w on a surface of normal ng: the
// grain cell's F1 (a dome), or for sandstone (10) a fine value-noise sand
// at twice the grain scale; from High (q 3) the two nearest planes blend.
fn rc_stone_gh(b: RecBlock, w: vec3f, ng: vec3f, q: u32) -> f32 {
    let pp = rc_proj2(w, ng);
    let s = rc_range(b.na.w, 1., 200.) * 2.;
    var a = rc_stone_g(b, pp.a).x;
    var c = rc_stone_g(b, pp.b).x;
    if (b.variant == 10u) {
        a = rc_vnoise2(pp.a * s, b.seed + 64u);
        c = rc_vnoise2(pp.b * s, b.seed + 64u);
    }
    return mix(a, c, select(0., pp.w, q >= 3u));
}

