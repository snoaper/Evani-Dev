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
// What it draws: all the foam lies on the walls of one net of cells, a net
// laid in a space that stretches with the distance back (x over the distance,
// the distance's logarithm), its walls wobbled into arcs, so its cells grow
// with the distance as the view shrinks them.
//  - Along the front the walls are so wide they close: the fresh foam, with
//    pools left open in the cells' middles and scalloped arcs around them.
//    Behind it the walls thin to lace bands, which lie in the corridors of a
//    second, bigger net (long, curving chains of streaks), and then to
//    threads, broken along their length, fading out at the reach. A wall
//    thinner than a pixel is a faint grey line, never a sparkle (its cover is
//    worked out from the pixel's own reach in the net).
//  - The foam is froth: four nested layers of bubbles (cells 30, 11, 4.5 and
//    1.8 cm) are cut into it, each bubble filling its cell up to a thin wall,
//    a smaller bubble keeping a wall of its own to a bigger one's edge. Along
//    the walls' cores and along winding ridges the foam is dense (few, small
//    bubbles); towards its edges it opens into lace. A layer whose cells the
//    pixel can't show is left out and greys the foam a little instead.
//  - The foam has lift: it stands about a centimetre off the water, its rims
//    bevelled, its ridges mounded, small lumps on top. From Medium the light
//    shades that relief; from High, near the eye, the eye's ray is followed
//    down to the foam (the depth into the foam says how far it may step: no
//    terraces), so foam hides the water behind it and a hole shows its far
//    wall's side. The water at a wall's foot is milky, and a hole's water
//    lies in the foam's shade.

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

// The net at q: cells whose walls are wobbled into arcs. x F1, y F2, z the
// distance to the wall (F2 - F1), w the cell's id.
fn rc_stone_fe(q: vec2f, s: u32) -> vec4f {
    return rc_voronoi2(q + rc_stone_fw(q * .7, s + 30u) * .9 + rc_stone_fw(q * 2.3, s + 31u) * .35 + rc_stone_fw(q * 6.1, s + 29u) * .12, s + 32u, 1.);
}

// One more layer of bubbles of cell size cl (m) cut into foam that is d
// metres deep: the new depth (under 0 inside a bubble). A bubble fills its
// cell up to its wall, its corners rounded off, and keeps a wall of its own
// (rim, as a share of its wall) to whatever edge the foam already has; where
// the foam is dense (dn over a smooth field) the walls thicken until the
// cells are shut. px the pixel's reach (m): a layer it can't show is left out.
fn rc_stone_fb(p: vec2f, seed: u32, cl: f32, px: f32, dn: f32, rim: f32, d: f32) -> f32 {
    let k = smoothstep(.75, 1.5, cl / px);
    if (k <= 0.) {
        return d;
    }
    let wm = .004 + .035 * cl;
    let c = rc_voronoi2(p / cl, seed, 1.);
    let wl = 2. * wm / cl + 1.3 * smoothstep(-.15, .15, dn - rc_vnoise2(p * (.6 / cl) + 3., seed + 9u));
    let a = (wl - c.z) * .5 + 2. * max(wl - .8, 0.);
    let r = c.x - .54;
    let h = max(.12 - abs(a - r), 0.);
    return min(d, mix(d, max((max(a, r) + h * h * 2.1) * cl, rim - d), k));
}

// The net's own place for p: xy in the net, z the distance scale.
fn rc_stone_fq(p: vec2f) -> vec3f {
    let dd = max(p.y, 0.) + 1.5;
    return vec3f(p.x / dd * 4.5, log(dd) * 8., dd);
}

// The foam at p (m), its walls w wide (in the net). x how deep p is in it
// from its nearest edge (m; under 0 in the water): the net's walls, with four
// nested layers of bubbles cut into them, fewer along the walls' cores and
// along winding ridges. y how thick the foam is there (0..1): the ridges.
fn rc_stone_fg(p: vec2f, s: u32, px: f32, w: f32) -> vec2f {
    let g = rc_stone_fq(p);
    let e = rc_stone_fe(g.xy, s).z;
    let d0 = (w - e) * g.z / 12. + .01 * (rc_vnoise2(p * 19., s + 25u) - .5);
    if (d0 < -.03 || px > .4) {
        return vec2f(d0, 0.);
    }
    let rb = max((1. - smoothstep(.08, .28, e)) * smoothstep(.35, .6, rc_vnoise2(g.xy * 1.3 + 2., s + 28u)), .6 * (1. - smoothstep(.03, .1, abs(rc_vnoise2(p * 1.5 + rc_stone_fw(p * .8, s + 26u), s + 27u) - .5)))) * smoothstep(0., .06, d0);
    let dn = .08 + .2 * smoothstep(.02, .2, d0) + .7 * rb;
    let wa = rc_stone_fw(p * 5., s + 40u);
    let wc = rc_stone_fw(p * 13., s + 45u);
    let rim = .007 * max(3. * rc_vnoise2(p * 9., s + 46u) - .6, 0.);
    var d = 1.;
    d = rc_stone_fb(p + wa * .12 + wc * .03, s + 41u, .3, px, dn + .12, rim, d);
    d = rc_stone_fb(p + wa * .05 + wc * .02, s + 42u, .11, px, dn + .04, rim, d);
    d = rc_stone_fb(p + wc * .02, s + 43u, .045, px, dn, rim, d);
    d = rc_stone_fb(p, s + 44u, .018, px, dn + .1, rim, d);
    return vec2f(min(d, d0), rb);
}

// The foam's height (m) where it is g.x deep and g.y thick, at p: a rim
// bevelled over 7 mm up to 9 mm, a mound of up to 12 mm more on the ridges,
// small lumps on top.
fn rc_stone_fz(g: vec2f, p: vec2f, s: u32) -> f32 {
    return clamp(g.x / .007, 0., 1.) * (.009 + .012 * g.y + .004 * rc_vnoise2(p * 31., s + 47u) + .002 * rc_vnoise2(p * 67., s + 48u));
}

fn rc_stone_fm(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    let p = i.uv;
    let s = b.seed;
    let fresh = 2. * b.na.y;
    let lace = 2. * b.na.z;
    let reach = max(200. * b.na.w, 1.);
    // The net's space: x over the distance back, the distance's logarithm.
    let g = rc_stone_fq(p);
    let q0 = g.xy;
    let ja = vec2f((f.duvx.x - p.x / g.z * f.duvx.y) * 4.5, f.duvx.y * 8.) / g.z;
    let jb = vec2f((f.duvy.x - p.x / g.z * f.duvy.y) * 4.5, f.duvy.y * 8.) / g.z;
    let e = rc_stone_fe(q0, s).z;
    let fw = max(max(abs(rc_stone_fe(q0 + jb, s).z - e), abs(rc_stone_fe(q0 - jb, s).z - e)) + 1.5 * length(ja), 1e-4);
    // The big net: its walls are the corridors the streaks lie in.
    let eg = rc_stone_fe(q0 * .37 + 7., s + 5u).z;
    let cg = 1. - smoothstep(.04, .3, eg);
    let fd = 1. - smoothstep(.6 * reach, reach, p.y);
    let fb = mix(1., .5, smoothstep(2.5, 7., p.y)) * (1. - .45 * smoothstep(10., 35., p.y));
    // The walls' half width: threads, broken along their length; lace bands in
    // the corridors; the fresh foam, whose walls are so wide they close.
    let bm = max(cg, .35 * smoothstep(.62, .78, rc_vnoise2(q0 * .9 + 11., s + 34u))) * smoothstep(.4, .6, rc_vnoise2(q0 * 1.7 + 4., s + 38u));
    let eb = 2.1 * fresh * (.6 + .8 * rc_fbm2(vec2f(p.x * .5, 1.5), s + 20u, 3u));
    let af = (.75 + .6 * rc_vnoise2(p * 1.3, s + 23u)) * (1. - smoothstep(.3 * eb, 1.35 * eb, p.y + 1.2 * (rc_vnoise2(p * 1.1, s + 21u) - .5) - .8 * cg));
    let pm = cg * smoothstep(.38, .58, rc_vnoise2(q0 * .6 + 3., s + 36u)) * (1. - smoothstep(4., 14., p.y));
    let w = (lace * (.011 * (1. - .4 * smoothstep(15., 40., p.y)) * (.3 + 1.4 * rc_vnoise2(q0 * 3.1, s + 33u)) * (.35 + .65 * smoothstep(.3, .6, rc_vnoise2(q0 * 6.3, s + 39u))) + .05 * smoothstep(.72, .9, rc_vnoise2(q0 * 2.9 + 17., s + 24u))) * bm + lace * pm * (.08 + .3 * rc_vnoise2(q0 * 2.3 + 5., s + 35u)) + af * (.7 + rc_vnoise2(p * 5., s + 22u))) * fd;
    let body = clamp((min(e + fw * .5, w) - max(e - fw * .5, -w)) / fw, 0., 1.);
    let px = max(f.uv_px, .002);
    // The lift: the foam stands about a centimetre off the water, its rims
    // bevelled. Near the eye, from High, the eye's ray is followed down to
    // the foam (the depth says how far it may step), so the foam hides the
    // water behind it and a wall shows its side.
    let tu = rc_tuv(f, i.n);
    let nr = rc_near(f) * smoothstep(.75, 1.5, .11 / px);
    var sh = vec2f(0.);
    if (q >= 3u) {
        sh = vec2f(dot(f.v, tu[0]), dot(f.v, tu[1])) * (min(.011 / max(dot(f.v, i.n), .1), .04) * nr);
    }
    let sl = length(sh);
    var t = step(1e-5, sl);
    var pp = p + sh * t;
    var g1 = rc_stone_fg(pp, s, px, w);
    for (var k = 0; k < 5 && t > 0. && g1.x < .007 * t - .0006; k = k + 1) {
        t = max(t + (g1.x - .007 * t) * .9 / (sl + .007), 0.);
        pp = p + sh * t;
        g1 = rc_stone_fg(pp, s, px, w);
    }
    let d = g1.x;
    let av = 1. - .125 * dot(vec4f(1.), smoothstep(vec4f(1.5), vec4f(.75), vec4f(.3, .11, .045, .018) / px));
    let foam = min(clamp((d - .007 * t + min(4. * t, 1.) * (.5 * px + .0006)) / px + .5, 0., 1.), mix(body, 1., nr)) * av;
    let hz = rc_stone_fz(g1, pp, s);
    // The water: a fine ripple's tone, a little lighter far back; milky at a
    // wall's foot, in the foam's shade inside a hole.
    let rp = rc_fbm2(vec2f(p.x * 1.7, p.y * 6.) / (1. + .12 * p.y), s + 50u, 3u);
    let film = .2 * exp(min(d, 0.) / .012) * nr;
    let pit = nr * (1. - smoothstep(0., .06, -d)) * smoothstep(.0, .05, w - e);
    let wc = b.col_a * (.7 + .6 * rp) * (.88 + .24 * rc_vnoise2(vec2f(p.x * 9., p.y * 40.) / (1. + .12 * p.y), s + 51u)) * (1. - .2 * smoothstep(8., 45., p.y)) * (1. - .3 * pit);
    let cov = foam + film * (1. - foam);
    let c = mix(wc, b.col_b * vec3f(1.04, 1., .94) * (min(.33 + 18. * hz, 1.) * fb), cov);
    var o = rc_out(i, c, mix(.12, b.na.x, cov), 0.);
    o.occ = o.occ * mix(1. - .4 * pit, .82 + .18 * clamp(d / .007, 0., 1.), foam);
    if (q >= 2u && nr > 0.) {
        // The lift's slope tilts the normal: the light shades the foam's
        // rims, mounds and bubbles (softly: foam is lit from inside too).
        let ep = max(.004, px);
        let hx = rc_stone_fz(rc_stone_fg(pp + vec2f(ep, 0.), s, px, w), pp + vec2f(ep, 0.), s);
        let hy = rc_stone_fz(rc_stone_fg(pp + vec2f(0., ep), s, px, w), pp + vec2f(0., ep), s);
        o.n = normalize(mix(i.n, rc_bump(i.n, tu, (vec2f(hx, hy) - hz) * (.35 * nr / ep)), foam));
    }
    return o;
}
