// evani.shader.rc.stone.worn
// The stone recipe's water-worn piece (variant 11: the pebbles' paint). Its
// stand-in is rc_stone_worn_stub.wgsl. Moved unchanged out of rc_stone.wgsl
// (2026-11-24).

// Water-worn (variant 11, the pebbles' own; Asset Studio pebbles session):
// in 3D over the world position, so a small curved stone shows no seam. A
// two-scale cloud (pale towards C by number 6), a fine foliation (number 9:
// streaks, and the cloud drawn out along it), weathering (number 8, column 7
// round 7, in place of rounds 3-6's angular patches: a broad tone over about
// 4 cm, darker where the stains are (round 10; 8 cm before: a broad pale
// patch) and ragged patches 2-6 cm across, stained where the weathering is
// high, rust on sandstone and a darker skin on the rest, and a pale crust
// towards C, by number 6, where it is low, broken up at a few millimetres
// (round 9: it read as large chalky patches)), veins, and grains at number 3's
// scale (100-1000 per m; dark B share number 4, pale C number 5, gathered
// where the cloud is pale). Every grain is a speck of its own size with a
// ragged outline, in a fine matrix texture about half a grain across
// (column 7 round 3: whole cells read as polygon flecks; round 4: the matrix
// finer and stronger, no separate coarse dark dots). The rock type (extras
// bits 4-5) shapes the veins: sandstone's (0) faint streaks in short
// traces, a band interrupted on gneiss (1, unused since round 7) and fine
// greywacke and basalt (3), slate's (2) splaying into short thinner
// branches. Veins (C, number 1 their width, number 2 per m; kept off the
// horizontal, so a lying pebble shows them crossing it) wander, swell, taper
// to nothing, break into lengths and short gaps and have ragged edges (their
// small wander in metres, so sparse veins don't wriggle); pale grains gather
// beside them, their opacity varying along them (round 8). The relief
// (number 7): a soft sand grain at two scales, a
// crinkle about 4 mm across (round 7: the stones read as smoothly moulded),
// sparse pores, each grain's face tilted its own way.
// Extras bit 6 (Asset Studio column 71, the pebbles; off everywhere else,
// where nothing changes): straight veins. The cloud bends the veins a twelfth
// as far, so greywacke shows one thin band (unset, the band wandered 7 cm on
// a 14 cm stone and read as brushed smears).
// Extras bit 7 (column 71 round 3, the pebbles; off everywhere else, where
// every term below reduces to what it was): a crinkled skin. Each grain is a
// raised cell over its whole area, not only its speck (cr, its own strength
// from the grain's id, so no two neighbours stand alike), with a darker
// crease where it meets the next. It reuses the grain field: the stone stage
// is at its 32 KB share (docs/materials/SHADER_BUDGET.md), and the bytes for
// it came from the granite's noise calls going through rc_stone_wn (the same
// call, shorter).
// A broken band (0..1) at f (one band a unit), e its width there: it
// swells, tapers to nothing, breaks into lengths and has short gaps; its
// margins crisp and broken at a few millimetres (round 4: airbrushed).
fn rc_stone_wb(b: RecBlock, w: vec3f, f: f32, e: f32, s: u32) -> f32 {
    let g = e * (.2 + 1.6 * rc_stone_wn(b, w * 13., s)) + 1e-5;
    return (1. - smoothstep(g * .6, g, abs(fract(f) - .5) + (rc_stone_wn(b, w * 400., s) - .5) * g * .6)) * smoothstep(.4, .52, rc_stone_wn(b, w * 8., s + 1u)) * smoothstep(.2, .35, rc_stone_wn(b, w * 45., s + 2u));
}

// The relief's height.
fn rc_stone_wh(b: RecBlock, w: vec3f) -> f32 {
    let q = w * (100. + 900. * b.na.w);
    return rc_stone_wn(b, (q + q.yzx) * .45, 99u) * .5 + rc_stone_wn(b, (q.zxy * 2. - q) * .55, 95u) * .38 + (.5 - abs(rc_stone_wn(b, w * 230., 80u) - .5)) * .6 - .5 * smoothstep(.8, .88, rc_stone_wn(b, w * 420., 74u));
}

fn rc_stone_ww(b: RecBlock, w: vec3f, k: f32) -> RcWorn {
    let l = (b.extras >> 4u) & 3u;
    let q = w * (100. + 900. * b.na.w);
    let dv = rc_stone_wd(b);
    let fo = dot(w, dv);
    let wm = w + dv * fo * 4. * b.nc.y;
    let m = rc_stone_wn(b, wm * 7., 90u) * .6 + rc_stone_wn(b, wm * 19., 91u) * .4;
    let n2 = rc_stone_wn(b, w * 170., 79u);
    var c = mix(b.col_a, b.col_c, smoothstep(.45, .75, m) * b.nb.z);
    c *= 1. + (rc_stone_wn(b, w * 9. + dv * fo * 260., 84u) - .5) * .4 * b.nc.y * k;
    // The weathering (number 8; the round 6 review: brown even, grey's
    // contrast in a broad mottle).
    let z = rc_stone_wn(b, w * 25., 75u) * .7 + n2 * .3;
    c = mix(mix(c, c * select(vec3f(.72, .72, .7), vec3f(.92, .78, .66), l == 0u), smoothstep(.5, .7, z) * b.nc.x), b.col_c, smoothstep(.6, .76, 1. - z + (n2 - .5) * .5) * b.nb.z * .35) * (1. + (.5 - z) * .6 * b.nc.x);
    // The veins, their breaks and swelling at each rock type's own scale
    // (round 5: sandstone's in short crust traces, greywacke's band
    // interrupted); slate's branches splay off and wander between them.
    let vs = rc_range(b.na.z, 1., 50.);
    let f = (fo + (rc_stone_wn(b, w * 30., 82u) - .5) * .008 + (n2 - .5) * .0012) * vs + (m - .5) * (.7 - .01 * f32(b.extras & 64u));
    let v = max(rc_stone_wb(b, w * vec4f(4.5, 1.5, 3., 2.2)[l], f, .12 * b.na.y, 83u), rc_stone_wb(b, w * 1.6, f + rc_stone_wn(b, w * 6., 81u) * 2.5, .05 * b.na.y, 85u) * f32(l == 2u)) * k;
    let bz = (1. - smoothstep(0., .05, abs(fract(f) - .5))) * b.na.y * 2.;
    // The grains.
    let p = q * .6;
    let qw = q + (vec3f(rc_stone_wn(b, p, 86u), rc_stone_wn(b, p, 87u), .5) - .5) * .7;
    let x = rc_stone_x3(qw, b.seed + 92u, .35);
    let ua = rc_u01(rc_pcg(x.a ^ 45u));
    let cr = f32(b.extras >> 7u) * fract(ua * 5.);
    let d = .35 + 1.3 * m;
    let fz = rc_stone_wn(b, q * 2., 96u);
    let rr = .25 + .35 * fract(ua * 29.);
    let gm = 1. - smoothstep(rr * .6, rr, x.f1 + (fz - .5) * .3);
    let mk = vec2f(step(ua, b.nb.x * .5 * d), step(1. - (b.nb.y * .4 + bz) * d, ua)) * gm;
    let sh = .8 + .4 * fract(ua * 13.);
    c = mix(c, b.col_b * sh, mix(b.nb.x * .3, mk.x, k) * .7);
    c = mix(c, b.col_c * sh, mix(b.nb.y * .2, mk.y, k) * .7);
    // A fine matrix texture about half a grain across, which also roughens
    // each grain's outline (round 4: round 3's left the stones smooth with
    // isolated dark dots).
    c *= 1. + ((fz - .5) * .8 - cr * max(.5 - 2. * x.gap, 0.)) * k;
    // The 3-8 mm tone (the pores show in the relief alone).
    c *= 1. + (n2 - .5) * .55 * k;
    return RcWorn(mix(c, b.col_c * sh, v * vec4f(.4, .6, .6, .6)[l] * (.4 + n2)), ((fract(ua * vec3f(7., 11., 17.)) - .5) * .25 + (qw - x.c) * (.1 + cr)) * k * max(gm, cr) * b.nb.w);
}

