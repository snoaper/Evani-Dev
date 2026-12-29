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
// What it draws: the foam lies along the level lines of one wobbled noise (in
// a space that stretches with the distance back, so the lines' loops grow
// with the distance as the view shrinks them): curving lines one inside the
// other, as the fronts of spent waves are. Every second line is a front.
//  - In front the fronts' bands are so wide they run into each other (the
//    fresh foam, thinner between the fronts); behind it they part into
//    thick arcs with water between, and the arcs thin out.
//  - Further back a front carries a lace band here and there, in strips
//    along the wave fronts, with a thread trailing from each end; the lines
//    between the fronts carry short wisps. A band's sides fray into strands
//    that run along the line, the threads are uneven and broken, wider and
//    fainter with the distance, out to the reach.
//  - Where there is less foam it opens into cells of water of three sizes (28,
//    11.5 and 4.8 cm), every cell its own size, pressing on its neighbours;
//    the small ones gather in patches. The less foam, the more cells are open
//    and the thinner the walls between them, down to threads that break.
//  - The foam itself is froth: bubbles of three sizes packed side by side
//    (2.6, 1.1 and .46 cm), each a low dome with a dark gap around it and the
//    sky's shine on its top. Its edge follows whole bubbles (a thin wall is
//    a string of them), and a big bubble on thin foam is see-through.
//  - The foam has lift: a rounded rim, a mound rising into the foam, lumps on
//    top. From Medium the light shades them; from High, near the eye, the
//    eye's ray is followed down to that height (finer steps near the water,
//    then two closing steps: no terraces), so foam hides the water behind it.
//  - Foam is white where it is deep and see-through at its rim (a wider rim
//    further back, so there only a band's middle is white); the water at a
//    wall's foot and among the fresh foam is milky. Foam greys with the
//    distance, and a band thinner than a pixel is a faint line (its share of
//    the pixel), never a sparkle.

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

// The stretched space of p: xy in it, z the distance scale.
fn rc_stone_fq(p: vec2f) -> vec3f {
    let dd = max(p.y, 0.) + 1.5;
    return vec3f(p.x / dd * 4.5, log(dd) * 3.5, dd);
}

// Bubbles at p (in cells): a cell whose own number is lo or more has one, of
// its own size, and they press on each other. o from the nearest one's
// middle to p, v how deep p is in it (under 0 outside them all), m how much
// nearer it is than the next one, id its own number.
struct RcFoamC { o: vec2f, v: f32, m: f32, id: f32 };
fn rc_stone_fc(p: vec2f, seed: u32, lo: f32) -> RcFoamC {
    let fl = floor(p);
    let fr = p - fl;
    let ic = vec2i(fl);
    var c = RcFoamC(vec2f(0.), -8., 0., 0.);
    var v2 = -8.;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let off = vec2i(x, y);
            let h = rc_hash2(ic + off, seed);
            let u = rc_u01(rc_pcg(h));
            if (u >= lo) {
                let q = fr - vec2f(off) - .5 - rc_stone_f2(h) * .85;
                let v = .62 * pow((u - lo) / (1. - lo), .6) - length(q);
                if (v > c.v) {
                    v2 = c.v;
                    c.v = v;
                    c.o = q;
                    c.id = u;
                } else if (v > v2) {
                    v2 = v;
                }
            }
        }
    }
    c.m = c.v - v2;
    return c;
}

// The streak field at p: the foam lies along its level lines, winding,
// joined-up curves one inside the other (the levels of a wobbled noise).
fn rc_stone_fn(p: vec2f, s: u32) -> f32 {
    let g = rc_stone_fq(p).xy;
    let w = g + rc_stone_fw(g * .6, s + 30u) * 1.1 + rc_stone_fw(g * 1.9, s + 31u) * .4 + rc_stone_fw(g * 6.3, s + 29u) * .12;
    return .62 * rc_vnoise2(w * 1.05, s + 32u) + .38 * rc_vnoise2(w * 2.7 + 5., s + 33u) + .08 * rc_vnoise2(w * 11., s + 28u) + .03 * rc_vnoise2(w * 27., s + 27u) - .555;
}

// One more layer of water cells of size cl (m) cut into foam that is d
// metres deep: the new depth (under 0 inside a cell). a how much foam there
// is: the less, the more cells are open and the thinner their walls (t,
// 0..1; w their width's own change, about 1). A cell keeps a wall rim (m)
// wide to the edge the foam already has. px the pixel's reach (m): a layer
// it can't show is left out.
fn rc_stone_fb(p: vec2f, seed: u32, cl: f32, px: f32, a: f32, t: f32, w: f32, rim: f32, d: f32) -> f32 {
    let k = smoothstep(1.2, 2.5, cl / px);
    if (k <= 0. || a > 1.3) {
        return d;
    }
    let c = rc_stone_fc(p / cl, seed, 0.);
    let h = min((c.v + min(.37 - .85 * a, .25)) * cl, .5 * c.m * cl - (.003 + .012 * cl) * w * smoothstep(.1, .5, t) + .03 * (1. - smoothstep(0., .12, t)));
    return min(d, mix(d, max(-h, rim - d), k));
}

// The foam at p + dp. x how deep that point is in it from its nearest edge
// (m; under 0 in the water), y how much foam there is (0 none, 1 dense).
// k: x the streak field at p from its nearest line, y the thread's half
// width (m), z the lace band's half width in the field, w the foam's amount
// in the band's middle. m: x the field from its nearest front, y how much
// fresh foam there is (0..1), z a strand's width in the field, w the place
// along the line. gr the field's slope (a metre) and its size, held off zero.
fn rc_stone_fg(p: vec2f, dp: vec2f, s: u32, px: f32, k: vec4f, m: vec4f, gr: vec3f) -> vec2f {
    // The field's change along the eye's ray, held small: on a steep field
    // the ray must not slide from one front's band into the next.
    let dn = clamp(dot(gr.xy, dp), -.06, .06);
    let ds = abs(k.x + dn);
    let gl = max(length(gr.xy), 1e-5);
    let dt = (k.y - ds) / gl - .05 * (1. - smoothstep(0., .003, k.y / gl));
    let wb = k.z / gr.z;
    let d0 = (k.z - ds) / gr.z - .05 * (1. - smoothstep(0., .003, wb));
    if (max(dt, d0) < -.03 && m.y <= 0.) {
        return vec2f(max(dt, d0), 0.);
    }
    let pp = p + dp;
    let an = .38 + .85 * rc_vnoise2(pp * 1.9 + 7., s + 27u);
    // The lace band: its sides fray into strands that run along the line.
    let ab = k.w * clamp(1. - ds * ds / max(k.z * k.z, 1e-9), 0., 1.) * an;
    let fib = rc_vnoise2(vec2f((k.x + dn) / m.z, m.w), s + 26u);
    // The fresh foam: the fronts' bands run into each other, thinner between.
    let hw = .13 * mix(.35, 1., m.y) * (.65 + .7 * rc_vnoise2(pp * 1.3 + 2., s + 23u)) * max(1., .7 * gl / gr.z);
    let af = 1.25 * an * mix(smoothstep(0., .5, m.y) * mix(.5 + .5 * cos(3.14159 * min(abs(m.x + dn) / hw, 1.)), .55, smoothstep(1.2, 2.2, gl / gr.z)), 1., .7 * smoothstep(.5, 1., m.y));
    let a = max(max(1.1 * clamp(3. - 3. * ds / max(k.y, 1e-7), 0., 1.), ab), af);
    let fy = (1. - m.y) * fib * smoothstep(3.5, 7., pp.y);
    let xb = ab - .1 - (1. - m.y) * .05 - .6 * fy;
    let xf = af - .1 - .35 * fy;
    var d = max(max(dt, min(d0, xb * select(.4, clamp(.6 * wb / max(k.w, .1), .01, .4), xb > 0.))), xf * select(.4, clamp(.5 * hw / gr.z, .01, .4), xf > 0.));
    let wa = rc_stone_fw(pp * 4., s + 40u);
    let wc = rc_stone_fw(pp * 11., s + 45u);
    let t = smoothstep(.06, .3, a + .12 * (rc_vnoise2(pp * 9., s + 46u) - .5));
    let cn = rc_vnoise2(pp * 2.3 + 11., s + 25u);
    let ww = (.35 + 1.5 * rc_vnoise2(pp * 17., s + 24u)) * (1. + .3 * pp.y);
    let wf = max(wb, m.y);
    d = rc_stone_fb(pp + wa * .12 + wc * .03, s + 41u, .28, px, a - .12 + 1. - smoothstep(.14, .28, wf), t, ww, -1., d);
    d = rc_stone_fb(pp + wa * .05 + wc * .018, s + 42u, .115, px, a + .8 * cn - .5 + 1. - smoothstep(.06, .12, wf), t, ww, .008, d);
    d = rc_stone_fb(pp + wc * .014, s + 43u, .048, px, a + 1.2 * cn - .6 + 1. - smoothstep(.025, .05, wf), t, ww, .005, d);
    return vec2f(d, a);
}

// The foam's height (m) where it is g.x deep and g.y much, at p: a rounded
// rim, a mound that rises into the foam and, with lu, lumps on top.
fn rc_stone_fz(g: vec2f, p: vec2f, s: u32, lu: f32) -> f32 {
    let r = clamp(g.x / .008, 0., 1.);
    let m = smoothstep(.3, 1.1, g.y);
    var h = .004 + .009 * m + .009 * m * clamp(g.x / .05, 0., 1.);
    if (lu > 0.) {
        h = h + lu * m * (.008 * rc_vnoise2(p * 11., s + 49u) + .005 * rc_vnoise2(p * 31., s + 47u) + .002 * rc_vnoise2(p * 73., s + 48u) - .0075);
    }
    return r * (2. - r) * h;
}

// The froth at p: bubbles of three sizes packed side by side (2.6, 1.1 and
// .46 cm cells; a smaller one wherever a larger is missing), down to the
// size the pixel (px, m) can show. xy the slope of the bubble's dome, z how
// far in from its edge the point is (0 in the gap around it, 1 on its top),
// w its cell's size (m; 0 where none shows).
fn rc_stone_fr(p: vec2f, s: u32, px: f32) -> vec4f {
    var cl = .026;
    var lo = .5;
    for (var j = 0u; j < 3u; j = j + 1u) {
        let k = smoothstep(1.6, 3.2, cl / px);
        if (k <= 0.) {
            break;
        }
        let c = rc_stone_fc(p / cl, s + 52u + j, lo);
        if (c.v > 0.) {
            let l = length(c.o);
            let t = clamp(min(c.v, .5 * c.m) / (c.v + l), 0., 1.);
            let kk = smoothstep(2.4, 4.8, cl / px);
            return vec4f(c.o * (-kk * (1. - t) / (max(l, 1e-4) * sqrt(t * (2. - t) + .03))), mix(1., t, k * k), cl * kk);
        }
        cl = cl * .42;
        lo = lo - .25;
    }
    return vec4f(0., 0., 1., 0.);
}

fn rc_stone_fm(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    let p = i.uv;
    // The block's seed, turned so the library's own default lays the foam
    // evenly across the plot.
    let s = (b.seed + 130u) & 255u;
    let fresh = 2. * b.na.y;
    let lace = 2. * b.na.z;
    let reach = max(200. * b.na.w, 1.);
    let px = max(f.uv_px, .002);
    let gq = rc_stone_fq(p);
    // The streak field, its nearest line (every second one is a front: the
    // fresh foam's bands, lace bands and threads; the ones between carry
    // only short wisps; each has its own places), its change over the pixel
    // and its slope a metre.
    let n0 = rc_stone_fn(p, s);
    let lv = round(n0 / .13);
    let n = n0 - lv * .13;
    let ev = 1. - abs(lv - 2. * round(lv * .5));
    let g = gq.xy + lv * vec2f(3.7, 1.3);
    let nx = rc_stone_fn(p + f.duvx, s) - n0;
    let ny = rc_stone_fn(p + f.duvy, s) - n0;
    let det = f.duvx.x * f.duvy.y - f.duvx.y * f.duvy.x;
    let g2 = vec2f(nx * f.duvy.y - ny * f.duvx.y, ny * f.duvx.x - nx * f.duvy.x) / select(det, 1e-9, abs(det) < 1e-9);
    let gr = vec3f(g2, 3. / gq.z);
    let fw = max(abs(nx) + abs(ny), 1e-5);
    // The thread's half width (m), in short lengths, with knots, wider with
    // the distance; the lace band's half width (m), here and there along a
    // front. Both lie in strips along the wave fronts and, further back,
    // only where the line runs across the view; neither, near the front,
    // where the lines crowd together (there a band would be a sliver).
    let fd = 1. - smoothstep(.8 * reach, 1.05 * reach, p.y);
    let far = 1. + .05 * p.y;
    let sg = smoothstep(.24, .44, rc_vnoise2(vec2f(g.x * .55, g.y * 1.7 + g.x * .3) + rc_stone_fw(g * .7, s + 37u) * .8, s + 36u));
    let ori = mix(1., smoothstep(.1, .5, abs(g2.y) / max(length(g2), 1e-6)), smoothstep(3., 9., p.y)) * (1. - smoothstep(1.6, 2.6, length(g2) / gr.z) * (1. - smoothstep(2.5, 4.5, p.y)));
    let kn = rc_vnoise2(g * 1.1 + 3., s + 34u);
    let kf = .26 * smoothstep(8., 25., p.y);
    let wt = lace * (.002 + .02 * pow(rc_vnoise2(g * 3.1, s + 33u), 2.)) * (.35 + 1.3 * rc_vnoise2(g * 29., s + 19u)) * smoothstep(.25, .4, rc_vnoise2(g * 6., s + 39u)) * smoothstep(.2, .4, rc_vnoise2(g * 17., s + 18u)) * smoothstep(.18 + kf, .38 + kf, kn) * mix(smoothstep(.55, .7, rc_vnoise2(g * 2.3 + 1., s + 38u)), 1., ev) * sg * ori * (1. + .01 * gq.z * gq.z) * mix(1., .6, smoothstep(10., 30., p.y)) * fd;
    let wl = lace * (.06 + .18 * rc_vnoise2(g * 1.5 + 8., s + 35u)) * smoothstep(.3, .5, kn) * sg * ori * ev * (1. - smoothstep(9., 24., p.y)) * far * fd;
    let eb = 1.8 * fresh * (1.15 + .5 * rc_fbm2(vec2f(p.x * .5, 1.5), s + 20u, 3u));
    let fy = p.y + .9 * (rc_vnoise2(p * .8, s + 21u) - .5);
    let fr = max(1. - smoothstep(.78 * eb, 1.3 * eb, fy), .16 * (1. - smoothstep(1.1 * eb, 1.7 * eb, fy)));
    let k = vec4f(n, wt * length(g2), min(wl * gr.z, .06), .78);
    let m = vec4f(n0 - .26 * round(n0 / .26), fr, (.008 + gq.z * gq.z / 900.) * gr.z, dot(gq.xy, vec2f(5., 2.)));
    let wv = max(k.y, k.z);
    let body = clamp((min(abs(n) + fw * .5, wv) - max(abs(n) - fw * .5, -wv)) / fw, 0., 1.);
    // The lift: near the eye, from High, the eye's ray is followed down to
    // the foam's own height, so the foam hides the water behind it and a
    // cell shows its far wall's side.
    let tu = rc_tuv(f, i.n);
    let nr = rc_near(f) * smoothstep(1.2, 2.5, .2 / px);
    let pn = smoothstep(.02, .01, px);
    var dp = vec2f(0.);
    if (q >= 3u && pn > 0. && (fr > 0. || abs(n) - wv < .06 * gr.z)) {
        let sh = vec2f(dot(f.v, tu[0]), dot(f.v, tu[1])) * (.024 / max(dot(f.v, i.n), .2) * pn);
        var t0 = 1.;
        var e0 = 1.;
        for (var j = 7.; j >= 0.; j = j - 1.) {
            let t = j * j / 64.;
            let e = t * .024 - rc_stone_fz(rc_stone_fg(p, sh * t, s, px, k, m, gr), p + sh * t, s, 0.);
            if (e <= 0.) {
                var t1 = t + (t0 - t) * e / (e - e0);
                let e1 = t1 * .024 - rc_stone_fz(rc_stone_fg(p, sh * t1, s, px, k, m, gr), p + sh * t1, s, 0.);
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
    let g1 = rc_stone_fg(p, dp, s, px, k, m, gr);
    let hz = rc_stone_fz(g1, pp, s, 1.);
    // The froth: the foam's edge follows whole bubbles.
    let fo = rc_stone_fr(pp, s, px);
    let d = g1.x + fo.w * (fo.z - .45) * .6;
    // The cover: near, the foam's own edge, thin and see-through at its rim
    // (a wider rim further back, so there only a band's middle is white);
    // far, the band's share of the pixel.
    let foam = mix(.3 * body, clamp(d / px + .5, 0., 1.) * mix(mix(.7, .4, smoothstep(2.5, 9., p.y)), 1., smoothstep(0., .004 + .006 * p.y, d)), nr);
    // The water: a fine ripple's tone, a little lighter far back; milky at a
    // wall's foot and among the foam, in the foam's shade inside a cell.
    let rp = rc_fbm2(vec2f(p.x * 1.7, p.y * 6.) / (1. + .12 * p.y), s + 50u, 3u);
    let foot = exp(min(d, 0.) / .012) * nr;
    let wc = b.col_a * (.7 + .6 * rp) * (.88 + .24 * rc_vnoise2(vec2f(p.x * 9., p.y * 40.) / (1. + .12 * p.y), s + 51u)) * (1. - .2 * smoothstep(8., 45., p.y)) * (1. - .3 * foot);
    // The foam: white on its mounds, greyer where it is low and further
    // back; a dark gap around every bubble; a big bubble on thin foam, and a
    // dome, see-through in the middle.
    let thick = clamp(hz / .022, 0., 1.);
    let gap = 1. - smoothstep(0., .35, fo.z);
    let win = smoothstep(.3, .75, fo.z) * smoothstep(.012, .024, fo.w) * (1. - smoothstep(.25, .7, thick));
    let fc = b.col_b * vec3f(1.02, 1., .975) * (.385 + .19 * thick + .3 * pn * smoothstep(.75, 1., thick)) * (1. - .3 * smoothstep(2.5, 9., p.y)) * (1. - .28 * gap) * (.9 + .2 * rc_vnoise2(pp * 40., s + 61u));
    let cov = foam * (1. - .7 * win) + (.2 * foot + .08 * nr * fr * smoothstep(.2, .7, g1.y)) * (1. - foam);
    var o = rc_out(i, mix(wc, fc, cov), mix(.12, b.na.x, cov), 0.);
    o.occ = o.occ * mix(1. - .3 * foot, .8 + .2 * thick, foam);
    if (q >= 2u && nr > 0.) {
        let ep = max(.003, px);
        let hx = rc_stone_fz(rc_stone_fg(p, dp + vec2f(ep, 0.), s, px, k, m, gr), pp + vec2f(ep, 0.), s, 1.);
        let hy = rc_stone_fz(rc_stone_fg(p, dp + vec2f(0., ep), s, px, k, m, gr), pp + vec2f(0., ep), s, 1.);
        o.n = normalize(mix(i.n, rc_bump(i.n, tu, (vec2f(hx, hy) - hz) * (.6 * nr / ep) + fo.xy * (.55 * nr)), foam));
        // The sky's shine on a bubble's top.
        o.glint = vec3f(.2 * foam * nr * smoothstep(.8, .98, reflect(-f.v, o.n).y) * (1. - gap));
    }
    return o;
}
