// evani.shader.rc.stone.foam
// The stone recipe's foam piece (variant 13: wave foam painted on dark water;
// Evani.commons column 143, the library's `water-wave-foam`). Its stand-in is
// rc_stone_foam_stub.wgsl. A part of its own (`stone-foam`, feature
// `recipe-stone-foam`), so a game that doesn't list it never downloads it.
// Written fresh for Evani.Dev.
//
// It paints over the part's own uv: x metres across the plot, y metres back
// from its front edge (the sheet's maker lays them so, one uv unit a metre).
//   colours: A the water, B the foam
//   numbers: 0 the foam's roughness, 1 the fresh foam's depth (over 2: 1 is
//            about 3 m), 2 the lace's width (over 2), 3 the reach (over 200 m)
// What it draws: one number at every point, how much foam there is.
//  - Along the front the fresh foam: much foam, thinning out behind in
//    tongues. Behind it streaks: foam along winding lines (the level lines
//    of a noise read in a space bent twice over), in lumps here and there
//    with thin threads between them, wider and fainter with the distance.
//  - The amount decides the foam's make: much foam is a closed white froth;
//    less, and round water holes open in it, in four sizes (cells 50, 21, 9
//    and 3.8 cm), small ones in the walls between large ones; still less,
//    and the holes are pools with only walls of foam between them (lace);
//    then the walls thin, break into threads and end.
//  - The foam has lift: a rounded rim, a body the thicker the more foam
//    there is, bubbles on top (cells 2.6 and 1.1 cm). From Medium the light
//    shades them; from High, near the eye, the eye's ray is followed down to
//    the foam's height, so foam hides the water behind it.
//  - Thin foam is grey and half see-through, thick foam white. Far from
//    the eye every pixel is drawn with the share of it the foam covers.

// Hash h as two numbers, -.5 .. .5.
fn rc_stone_f2(h: u32) -> vec2f {
    return vec2f(vec2u(h, h >> 12u) & vec2u(4095u)) / 4095. - .5;
}

// A smooth 2D wobble at p, -.5 .. .5 an axis (one hash a corner).
fn rc_stone_fw(p: vec2f, seed: u32) -> vec2f {
    let fl = floor(p);
    let i = vec2i(fl);
    let u = rc_fade5(vec3f(p - fl, 0.)).xy;
    let a = rc_stone_f2(rc_hash2(i, seed));
    let b = rc_stone_f2(rc_hash2(i + vec2i(1, 0), seed));
    let c = rc_stone_f2(rc_hash2(i + vec2i(0, 1), seed));
    let d = rc_stone_f2(rc_hash2(i + vec2i(1, 1), seed));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// The smaller of a and b, rounded where they meet (over k).
fn rc_stone_fs(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.) / k;
    return min(a, b) - h * h * k * .25;
}

// The streak space of p: both axes shrink with the square root of the
// distance back, so the streaks' loops grow slowly with the distance.
fn rc_stone_fq(p: vec2f) -> vec2f {
    let r = sqrt(max(p.y, 0.) + 3.);
    return vec2f(p.x / r * 1.1, r * 3.4);
}

// The streak field at p: the foam lies along its level lines, winding,
// joined-up curves.
fn rc_stone_fn(p: vec2f, s: u32) -> f32 {
    let g = rc_stone_fq(p);
    let w = g + rc_stone_fw(g * .6, s + 30u) * 1.1 + rc_stone_fw(g * 1.9, s + 31u) * .4 + rc_stone_fw(g * 6.3, s + 29u) * .12 + rc_stone_fw(g * 17., s + 26u) * .035;
    return .62 * rc_vnoise2(w * 1.05, s + 32u) + .38 * rc_vnoise2(w * 2.7 + 5., s + 33u) - .5;
}

// Bubbles at p (in cells): every cell has one, of its own size, and they
// press on each other. x how deep p is in the nearest one (under 0 outside
// them all), y how far it is from the wall to the next one, z its number.
fn rc_stone_fc(p: vec2f, seed: u32) -> vec3f {
    let fl = floor(p);
    let fr = p - fl;
    let ic = vec2i(fl);
    var v1 = -8.;
    var v2 = -8.;
    var c1 = vec2f(1., 0.);
    var c2 = vec2f(0., 1.);
    var id = 0.;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let off = vec2i(x, y);
            let h = rc_hash2(ic + off, seed);
            let u = rc_u01(rc_pcg(h));
            let c = vec2f(off) + .5 + rc_stone_f2(h) * .85 - fr;
            let l = length(c);
            let v = .3 + .45 * u - l;
            if (v > v1) {
                v2 = v1;
                c2 = c1;
                v1 = v;
                c1 = c / max(l, 1e-4);
                id = u;
            } else if (v > v2) {
                v2 = v;
                c2 = c / max(l, 1e-4);
            }
        }
    }
    return vec3f(v1, (v1 - v2) / max(length(c1 - c2), .3), id);
}

// One more layer of water holes of cell size cl (m) cut into the foam st
// (x how deep the point is in the foam, m, under 0 in the water; y the cover
// of the layers the pixel can't show). a how much foam there is: the less,
// the larger the holes, the thinner the walls between them and the more of
// the walls is gone. A hole keeps m cells off the edge the foam already
// has. px the pixel's reach (m).
fn rc_stone_fb(p: vec2f, seed: u32, cl: f32, px: f32, a: f32, m: f32, st: vec2f) -> vec2f {
    let k = smoothstep(1.2, 2.5, cl / px);
    let ae = a + 1.5 * clamp(1. - st.x / (m * cl), 0., 1.);
    let mean = st.y * mix(.7 + .3 * smoothstep(.2, .72, ae), 1., k);
    if (k <= 0. || ae > .9) {
        return vec2f(st.x, mean);
    }
    let c = rc_stone_fc(p / cl, seed);
    let q = p * (1.3 / cl);
    let gone = .15 + .65 * clamp(1. - a / .28, 0., 1.);
    let w = mix(-.3, min(.012 + .12 * a, .1) * (.5 + rc_vnoise2(q * 2.3, seed + 7u)), smoothstep(gone - .1, gone + .1, rc_vnoise2(q, seed + 9u)));
    let h = rc_stone_fs(c.x - (1.4 * ae - .45 - 1.2 * max(.25 - ae, 0.)), c.y - w, .14) * cl;
    return vec2f(min(st.x, mix(st.x, -h, k)), mean);
}

// The foam at p + dp. x how deep that point is in it from its nearest edge
// (m; under 0 in the water), y the cover of the holes too small for the
// pixel, z how much foam there is (0 none, 1 dense).
// k: x the streak field at p (folded on its lines), y the streak's half
// width in the field, z the streak's amount on its line, w the fresh foam's
// amount. gr the field's slope a metre and its size.
fn rc_stone_fg(p: vec2f, dp: vec2f, s: u32, px: f32, k: vec4f, gr: vec3f) -> vec3f {
    let m = abs(k.x + dot(gr.xy, dp)) / k.y;
    let sa = k.z * (1. - m * m);
    let a = max(k.w, sa);
    let ah = max(k.w, sa + .35);
    if (a <= .02) {
        return vec3f(-1., 1., 0.);
    }
    let pp = p + dp;
    let wa = rc_stone_fw(pp * 2.2, s + 40u);
    let wb = rc_stone_fw(pp * 5.5, s + 44u);
    let wc = rc_stone_fw(pp * 9., s + 45u);
    var st = vec2f(max((k.w - .02) * .5, (1. - m) * k.y / gr.z), 1.);
    st = rc_stone_fb(pp + wa * .22 + wb * .06 + wc * .02, s + 41u, .5, px, max(k.w, sa + .7) - .1 + .5 * (rc_vnoise2(pp * 1.1 + 3., s + 46u) - .5), .08, st);
    st = rc_stone_fb(pp + wa * .09 + wc * .03, s + 42u, .21, px, ah + .5 * (rc_vnoise2(pp * 2.6 + 9., s + 47u) - .5), .35, st);
    st = rc_stone_fb(pp + wb * .03 + wc * .02, s + 43u, .09, px, ah + .5 * (rc_vnoise2(pp * 6. + 5., s + 48u) - .5), .35, st);
    st = rc_stone_fb(pp + wc * .012, s + 49u, .038, px, ah + .5 * (rc_vnoise2(pp * 14. + 1., s + 39u) - .5), .35, st);
    return vec3f(st, a);
}

// The foam's height (m) where it is g.x deep and g.z much: a rounded rim
// and a body the thicker the more foam there is.
fn rc_stone_fz(g: vec3f) -> f32 {
    let r = clamp(g.x / .012, 0., 1.);
    return r * (2. - r) * (.004 + .018 * smoothstep(.15, 1., g.z));
}

// The froth's bubbles at p: x their height (m), y the shade of the gaps
// between them and of the burst ones (0 none .. 1).
fn rc_stone_fp(p: vec2f, s: u32, px: f32) -> vec2f {
    var o = vec2f(0.);
    for (var j = 0u; j < 2u; j = j + 1u) {
        let cl = select(.03, .012, j == 1u);
        let k = smoothstep(1.2, 2.5, cl / px) * (1. - .4 * f32(j));
        if (k > 0.) {
            let c = rc_stone_fc(p / cl + 3., s + 55u + j);
            let t = clamp(min(c.x, 1.6 * c.y) / .3, 0., 1.);
            let pit = step(.8, c.z) * smoothstep(.02, .2, c.x);
            o = o + k * vec2f(cl * (.28 * sqrt(t) - .3 * pit), max(.8 * (1. - smoothstep(0., .25, t)), pit));
        }
    }
    return o;
}

fn rc_stone_fm(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    let p = i.uv;
    let s = b.seed;
    let fresh = 2. * b.na.y;
    let lace = 2. * b.na.z;
    let reach = max(200. * b.na.w, 1.);
    let px = max(f.uv_px, .002);
    let g = rc_stone_fq(p);
    // The streak field, its change over the pixel and its slope a metre.
    let n0 = rc_stone_fn(p, s);
    let nx = rc_stone_fn(p + f.duvx, s) - n0;
    let ny = rc_stone_fn(p + f.duvy, s) - n0;
    let det = f.duvx.x * f.duvy.y - f.duvx.y * f.duvy.x;
    let g2 = vec2f(nx * f.duvy.y - ny * f.duvx.y, ny * f.duvx.x - nx * f.duvy.x) / select(det, 1e-9, abs(det) < 1e-9);
    let gl = max(length(g2), 1e-4);
    let fw = max(abs(nx) + abs(ny), 1e-6);
    // The streaks lie on the field's zero line and, thinner, on a line to
    // each side of it.
    let an = abs(n0);
    let side = step(.06, an);
    let nf = mix(n0, sign(n0) * (an - .12), side);
    // The streak's half width (m) and how much foam it has on its line:
    // lumps here and there along it, threads between, broken along their
    // length; wider and fainter with the distance, ending at the reach.
    let fd = 1. - smoothstep(.6 * reach, reach, p.y);
    let bm = smoothstep(.25, .5, rc_vnoise2(g * .9 + 4., s + 38u));
    let lump = smoothstep(.4, .75, rc_vnoise2(g * 2.6 + 8., s + 35u)) * bm * (1. - .6 * side);
    let far = smoothstep(3., 7., p.y) - 2.5 * smoothstep(8., 24., p.y);
    let dash = smoothstep(.25 - .12 * far, .45 - .12 * far, rc_vnoise2(g * 5. + 2., s + 36u)) * mix(1., bm * smoothstep(.45, .65, rc_vnoise2(g * 3.3 + 11., s + 25u)), side);
    let rag = rc_vnoise2(p * 7., s + 34u) * rc_vnoise2(p * 19. + 3., s + 37u);
    let wd = lace * ((.012 + .1 * rag) * (1. + .2 * min(p.y, 6.)) * (1. - .75 * smoothstep(7., 18., p.y)) + .17 * lump * (.4 + rc_vnoise2(p * 2.3 + 5., s + 27u)) * (1. - .8 * smoothstep(8., 22., p.y))) * dash * fd;
    let amt = lace * fd * dash * (.3 + .5 * rag + .55 * lump / (1. + .12 * p.y)) / (1. + .03 * p.y);
    // The fresh foam along the front: full, then thinning out behind in
    // tongues.
    let eb = fresh * (2.9 + 2.6 * (rc_fbm2(vec2f(p.x * .5, 1.5), s + 20u, 3u) - .5) + 1.1 * (1. - smoothstep(0., .1, an)));
    let fr = clamp(.42 + (eb - p.y - .9 * (rc_vnoise2(p * .9, s + 21u) - .5)) / (1.7 * fresh + .01), 0., 1.) * (.42 + .6 * rc_vnoise2(p * 1.4 + 3., s + 22u)) * (1. - .4 * smoothstep(2.6, 5., p.y));
    let k = vec4f(nf, max(wd * gl, 1e-6), amt, fr);
    let gr = vec3f(g2, gl);
    // The streak's share of the pixel: the band's width against the
    // field's change over the pixel.
    let band = clamp((min(abs(nf) + fw * .5, k.y) - max(abs(nf) - fw * .5, -k.y)) / fw, 0., 1.);
    // The lift: near the eye, from High, the eye's ray is followed down to
    // the foam's own height, so the foam hides the water behind it and a
    // hole shows its far wall's side.
    let tu = rc_tuv(f, i.n);
    let nr = rc_near(f) * smoothstep(1.2, 2.5, .2 / px);
    let pn = smoothstep(.02, .01, px);
    var dp = vec2f(0.);
    if (q >= 3u && pn > 0. && (k.w > .02 || abs(nf) < k.y + .08 * gl)) {
        let sh = vec2f(dot(f.v, tu[0]), dot(f.v, tu[1])) * (.022 / max(dot(f.v, i.n), .3) * pn);
        var t0 = 1.;
        var e0 = 1.;
        for (var j = 7.; j >= 0.; j = j - 1.) {
            let t = j * j / 64.;
            let e = t * .022 - rc_stone_fz(rc_stone_fg(p, sh * t, s, px, k, gr));
            if (e <= 0.) {
                var t1 = t + (t0 - t) * e / (e - e0);
                let e1 = t1 * .022 - rc_stone_fz(rc_stone_fg(p, sh * t1, s, px, k, gr));
                if (e1 > 0.) {
                    t1 = t + (t1 - t) * e / (e - e1);
                } else {
                    t1 = t1 + (t0 - t1) * e1 / (e1 - e0);
                }
                dp = sh * t1;
                break;
            }
            t0 = t;
            e0 = e;
        }
    }
    let pp = p + dp;
    let g1 = rc_stone_fg(p, dp, s, px, k, gr);
    let d = g1.x;
    let hz = rc_stone_fz(g1);
    let bu = rc_stone_fp(pp, s, px);
    // The cover: the foam's own edge, the streak's share of the pixel and
    // the share of the holes the pixel can't show.
    let foam = min(max(band, clamp((k.w - .02) * .5 / px + .5, 0., 1.)), clamp(d / px + .5, 0., 1.)) * g1.y;
    // The water: a fine ripple's tone, a little lighter far back; milky at a
    // wall's foot, in the foam's shade inside a hole.
    let rp = rc_fbm2(vec2f(p.x * 1.7, p.y * 6.) / (1. + .12 * p.y), s + 50u, 3u);
    let foot = exp(min(d, 0.) / .012) * nr;
    let wc = b.col_a * (.7 + .6 * rp) * (.88 + .24 * rc_vnoise2(vec2f(p.x * 9., p.y * 40.) / (1. + .12 * p.y), s + 51u)) * (1. - .2 * smoothstep(8., 45., p.y)) * (1. - .3 * foot);
    // The foam: grey and half see-through where it is thin, white where it
    // is thick; shaded in the gaps between its bubbles.
    let thick = clamp(hz / .022, 0., 1.);
    let fc = b.col_b * vec3f(1.02, 1., .975) * (.3 + .47 * thick) * (1. - .22 * bu.y * thick) * (1. - .65 * smoothstep(2.6, 13., p.y)) * (.94 + .12 * rc_vnoise2(pp * 60., s + 61u));
    let cov = foam * (.3 + .7 * smoothstep(0., .6, thick)) + .2 * foot * (1. - foam);
    var o = rc_out(i, mix(wc, fc, cov), mix(.12, b.na.x, cov), 0.);
    o.occ = o.occ * mix(1. - .3 * foot, .8 + .2 * thick, foam);
    if (q >= 2u && nr > 0.) {
        let ep = max(.003, px);
        let hx = rc_stone_fz(rc_stone_fg(p, dp + vec2f(ep, 0.), s, px, k, gr)) + rc_stone_fp(pp + vec2f(ep, 0.), s, px).x;
        let hy = rc_stone_fz(rc_stone_fg(p, dp + vec2f(0., ep), s, px, k, gr)) + rc_stone_fp(pp + vec2f(0., ep), s, px).x;
        o.n = normalize(mix(i.n, rc_bump(i.n, tu, (vec2f(hx, hy) - hz - bu.x) * (.6 * nr / ep)), foam));
    }
    return o;
}
