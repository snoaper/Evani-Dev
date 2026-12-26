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
//   number 4 selects the Gothic ink and silver foam paint.
//   numbers: 0 the foam's roughness, 1 the fresh foam's depth (over 2: 1 is
//            about 3 m), 2 the lace's width (over 2), 3 the reach (over 200 m)
// What it draws: the foam lies along one winding line (the middle level of
// a wobbled noise, in a space that stretches with the distance back, so the
// line's loops grow with the distance as the view shrinks them).
//  - Along the line the foam is a band whose amount is highest on the line
//    and falls off to its sides. In front the band is so wide it closes over
//    all but the pools (the fresh foam); behind it there are lace bands here
//    and there, and thin threads, broken along their length, out to the reach.
//  - The foam is froth: four nested layers of bubbles (cells 20, 8.5, 3.6
//    and 1.5 cm), every bubble of its own size, pressing on its neighbours
//    (rounded cells, walls curved, thick at their knots). The less foam, the
//    more bubbles are open and the thinner their walls: dense foam has
//    pin-point bubbles, its sides open into lace, and the lace's walls thin
//    and break before the foam ends, so no edge is a cut line.
//  - The foam has lift: a rounded rim, a mound rising into the foam, lumps on
//    top. From Medium the light shades them; from High, near the eye, the
//    eye's ray is followed down to that height (finer steps near the water,
//    then two closing steps: no terraces), so foam hides the water behind it.
//  - Thin foam is grey and half see-through, mounds are white; the water at
//    a wall's foot is milky. Foam greys with the distance, and a band thinner
//    than a pixel is a faint line (its share of the pixel), never a sparkle.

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

// The streak field at p: the foam lies along its zero line, a winding,
// joined-up curve (the middle level of a wobbled noise).
fn rc_stone_fn(p: vec2f, s: u32) -> f32 {
    let g = rc_stone_fq(p).xy;
    let w = g + rc_stone_fw(g * .6, s + 30u) * 1.1 + rc_stone_fw(g * 1.9, s + 31u) * .4 + rc_stone_fw(g * 6.3, s + 29u) * .1;
    return .62 * rc_vnoise2(w * 1.05, s + 32u) + .38 * rc_vnoise2(w * 2.7 + 5., s + 33u) + .05 * rc_vnoise2(w * 11., s + 28u) - .525;
}

// Bubbles at p (in cells): every cell has one, of its own size, and they
// press on each other. x how deep p is in the nearest one (under 0 outside
// them all), y how much nearer it is than the next one, z its own number.
fn rc_stone_fc(p: vec2f, seed: u32) -> vec3f {
    let fl = floor(p);
    let fr = p - fl;
    let ic = vec2i(fl);
    var v1 = -8.;
    var v2 = -8.;
    var id = 0.;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let off = vec2i(x, y);
            let h = rc_hash2(ic + off, seed);
            let u = rc_u01(rc_pcg(h));
            let v = .62 * pow(u, .6) - length(vec2f(off) + .5 + rc_stone_f2(h) * .85 - fr);
            if (v > v1) {
                v2 = v1;
                v1 = v;
                id = u;
            } else if (v > v2) {
                v2 = v;
            }
        }
    }
    return vec3f(v1, v1 - v2, id);
}

// One more layer of bubbles of cell size cl (m) cut into foam that is d
// metres deep: the new depth (under 0 inside a bubble). a how much foam
// there is: the less, the more bubbles are open and the thinner their walls
// (t, 0..1). A bubble keeps a wall rim (m) wide to the edge the foam already
// has. px the pixel's reach (m): a layer it can't show is left out.
fn rc_stone_fb(p: vec2f, seed: u32, cl: f32, px: f32, a: f32, t: f32, rim: f32, d: f32) -> f32 {
    let k = smoothstep(1.2, 2.5, cl / px);
    if (k <= 0. || a > 1.3) {
        return d;
    }
    let c = rc_stone_fc(p / cl, seed);
    let h = min((c.x + min(.37 - .85 * a, .25)) * cl, .5 * c.y * cl - (.003 + .012 * cl) * smoothstep(.1, .5, t) + .03 * (1. - smoothstep(0., .12, t)));
    return min(d, mix(d, max(-h, rim - d), k));
}

// The foam at p + dp. x how deep that point is in it from its nearest edge
// (m; under 0 in the water), y how much foam there is (0 none, 1 dense).
// k: x the streak field at p, y the thread's half width (m), z the band's
// half width in the field, w the foam's amount in the band's middle. gr the
// field's slope (a metre) and its size, held off zero.
fn rc_stone_fg(p: vec2f, dp: vec2f, s: u32, px: f32, k: vec4f, gr: vec3f) -> vec2f {
    let ds = abs(k.x + dot(gr.xy, dp));
    let d0 = max((k.y - ds) / max(length(gr.xy), 1e-5), (k.z - ds) / gr.z);
    if (d0 < -.03) {
        return vec2f(d0, 0.);
    }
    let pp = p + dp;
    let wb = k.z / gr.z;
    let a = max(1.1 * clamp(3. - 3. * ds / max(k.y, 1e-7), 0., 1.), k.w * clamp(1. - ds * ds / max(k.z * k.z, 1e-9), 0., 1.) * (.42 + .8 * rc_vnoise2(pp * 1.9 + 7., s + 27u)));
    let wa = rc_stone_fw(pp * 4., s + 40u);
    let wc = rc_stone_fw(pp * 11., s + 45u);
    let t = smoothstep(.06, .3, a + .12 * (rc_vnoise2(pp * 9., s + 46u) - .5));
    var d = min(d0, (a - .1) * .4);
    d = rc_stone_fb(pp + wa * .1 + wc * .025, s + 41u, .2, px, a + 1. - smoothstep(.12, .24, wb), t, -1., d);
    d = rc_stone_fb(pp + wa * .04 + wc * .015, s + 42u, .085, px, a - .08 + 1. - smoothstep(.05, .1, wb), t, .008, d);
    d = rc_stone_fb(pp + wc * .012, s + 43u, .036, px, a - .12 + 1. - smoothstep(.02, .04, wb), t, .005, d);
    d = rc_stone_fb(pp, s + 44u, .015, px, a - .05 + 1. - smoothstep(.009, .018, wb), t, .004, d);
    return vec2f(d, a);
}

// The foam's height (m) where it is g.x deep and g.y much, at p: a rounded
// rim, a mound that rises into the foam and, with lu, lumps on top.
fn rc_stone_fz(g: vec2f, p: vec2f, s: u32, lu: f32) -> f32 {
    let r = clamp(g.x / .008, 0., 1.);
    let m = smoothstep(.3, 1.1, g.y);
    var h = .004 + .009 * m + .009 * m * clamp(g.x / .05, 0., 1.);
    if (lu > 0.) {
        h = h + lu * m * (.006 * rc_vnoise2(p * 31., s + 47u) + .003 * rc_vnoise2(p * 73., s + 48u) - .0045);
    }
    return r * (2. - r) * h;
}

// A dome seen at a shallow angle, expressed in screen-facing strokes on the
// sheet: a dark cap, a pale rim and a shorter reflected glint. The four
// channels are interior, rim, reflection and the bubble's size.
fn rc_stone_foam_ink_bubble(p: vec2f, cell: f32, px: f32, seed: u32) -> vec4f {
    let g = p / cell;
    let id = vec2i(floor(g));
    let h = rc_hash2(id, seed);
    let size = rc_u01(rc_pcg(h));
    let centre = .5 + rc_stone_f2(h) * .33;
    let pt = (fract(g) - centre) * vec2f(1., 1.14);
    let radius = .07 + .24 * size * size;
    let edge = length(pt) / radius;
    let aa = clamp(px / (cell * radius), .025, .24);
    let dome = 1. - smoothstep(.96 - aa, .96 + aa, edge);
    let rim = dome * smoothstep(.69 - aa, .86 + aa, edge);
    let cap = pt / radius;
    let light = length((cap - vec2f(-.26, -.4)) * vec2f(.71, 1.7));
    let glint = dome * (1. - smoothstep(.14, .26 + aa, light)) * (.6 + .4 * size);
    return vec4f(dome, rim * (.35 + .65 * smoothstep(-.4, .45, cap.x - cap.y)), glint, size);
}

fn rc_stone_foam_ink(b: RecBlock, f: MatFrame, i: MatIn) -> MatOut {
    let p = i.uv;
    let seed = b.seed;
    let px = max(f.uv_px, .001);
    let depth = max(p.y, 0.);
    let reach = max(200. * b.na.w, 1.);
    let fresh = 2. * b.na.y;
    let lace = 2. * b.na.z;

    // Broad openings among the foam. Stretch along the swell, then pull the
    // strands off their straight cell edges with two scales of drift.
    let span = 1. + .115 * depth;
    let flow = vec2f((p.x + .39 * depth) * .93 / span, 2.3 * log(span) / .115);
    let drift = rc_stone_fw(flow * .64, seed + 71u) * .82
              + rc_stone_fw(flow * 2.65 + 4., seed + 72u) * .29;
    let cell = rc_voronoi2(flow + drift, seed + 73u, .94);
    let grain = rc_vnoise2(flow * 8.5 + 2., seed + 74u);
    let ribbon = rc_vnoise2(flow * 1.43 + 4.7, seed + 76u);
    let tide = rc_vnoise2(flow * .35 + 17., seed + 77u);
    let front = 1. - smoothstep(1.45 * fresh, 3.65 * fresh + .01, depth + .72 * (tide - .5));
    let life = 1. - smoothstep(.5 * reach, reach, depth);
    let seam = cell.z + .08 * (grain - .5);
    let thin = lace * mix(.037, .145, ribbon) * smoothstep(.20, .58, tide + .28 * grain);
    let width = front * mix(.19, .45, ribbon) + thin * life;
    let edge_dist = width - seam;
    let aa = clamp(px * 2.3 / span, .004, .16);
    let presence = max(front, life * clamp(lace * 3., 0., 1.));
    let body = smoothstep(-aa, aa, edge_dist) * presence;
    let ink = smoothstep(-.031 - aa, -.011 + aa, edge_dist) * (1. - smoothstep(-.006 - aa, .014 + aa, edge_dist));
    let lip = smoothstep(.002 - aa, .018 + aa, edge_dist) * (1. - smoothstep(.031 - aa, .069 + aa, edge_dist));
    let pigment = mix(.38, .90, front) * (.79 + .21 * smoothstep(.32, .66, ribbon));

    // Long strokes follow the water, with a second layer of short broken
    // strokes. Fade the finest marks once they cover less than a pixel.
    let wash = vec2f(p.x * .91 + .44 * depth, depth * 3.6 - .43 * p.x) / sqrt(span);
    let brush = rc_fbm2(wash, seed + 81u, 3u);
    let wash_line = vec2f(wash.x * 2.9, wash.y * 6.7 + 4. * brush);
    let stroke = smoothstep(.46, .71, rc_vnoise2(wash_line, seed + 82u));
    let wash_detail = 1. - smoothstep(.036, .17, px);
    let water = b.col_a * vec3f(.64, .70, .83)
              * (.62 + .60 * smoothstep(.21, .77, brush) + .13 * stroke * wash_detail);
    let paper = b.col_b * vec3f(.95, .984, 1.08);
    let fleck = rc_vnoise2(vec2f(p.x * 43. + depth * 17., depth * 86.), seed + 84u);
    let powder = (1. - smoothstep(.003, .019, px)) * smoothstep(.52, .78, fleck);
    let laid = paper * (pigment * (.66 + .14 * grain + .13 * powder) + .24 * lip);
    var colour = mix(water * (1. - .35 * ink * presence), laid, body * mix(.58, .98, front));

    // Large domes collect on the edges of the fresh raft. Smaller holes
    // perforate the film, using independent spacing and filtered cut-outs.
    if (depth < min(12., reach) && edge_dist > -.18 && presence > .02) {
        let small = rc_stone_foam_ink_bubble(p + vec2f(.031, .068), .067, px, seed + 86u);
        let large = rc_stone_foam_ink_bubble(p + vec2f(.163, .049), .31, px, seed + 87u);
        let lace_holes = body * (1. - smoothstep(.007, .045, px))
                       * (1. - .45 * smoothstep(.12, .48, edge_dist));
        let small_cap = mix(water * .64, paper * .58, small.y) + paper * small.z * .52;
        colour = mix(colour, small_cap, small.x * lace_holes * .88);
        let pocket = (1. - smoothstep(.15, .41, edge_dist)) * smoothstep(-.15, .015, edge_dist);
        let glass = mix(water * 1.27, paper * .59, large.y) + paper * large.z * .77;
        colour = mix(colour, glass, large.x * smoothstep(.62, .84, large.w) * pocket * front);
    }

    return rc_out(i, colour, mix(.37, .82, body), 0.);
}

fn rc_stone_fm(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    if (b.nb.x > .5) {
        return rc_stone_foam_ink(b, f, i);
    }
    let p = i.uv;
    let s = b.seed;
    let fresh = 2. * b.na.y;
    let lace = 2. * b.na.z;
    let reach = max(200. * b.na.w, 1.);
    let px = max(f.uv_px, .002);
    let gq = rc_stone_fq(p);
    let g = gq.xy;
    // The streak field, its change over the pixel and its slope a metre.
    let n0 = rc_stone_fn(p, s);
    let n = sign(n0) * min(abs(n0), abs(abs(n0) - .13 - 2. * (1. - smoothstep(8., 16., p.y))));
    let nx = rc_stone_fn(p + f.duvx, s) - n0;
    let ny = rc_stone_fn(p + f.duvy, s) - n0;
    let det = f.duvx.x * f.duvy.y - f.duvx.y * f.duvy.x;
    let g2 = vec2f(nx * f.duvy.y - ny * f.duvx.y, ny * f.duvx.x - nx * f.duvy.x) / select(det, 1e-9, abs(det) < 1e-9);
    let gr = vec3f(g2, 3. / gq.z);
    let fw = max(abs(nx) + abs(ny), 1e-5);
    // The thread's half width (m), broken along its length, with knots; the
    // band's half width (m): lace bands here and there along the line, and
    // the fresh foam, so wide it closes over all but the pools.
    let fd = 1. - smoothstep(.6 * reach, reach, p.y);
    let far = 1. + .05 * p.y;
    let bm = smoothstep(.45, .6, rc_vnoise2(g * 2.1 + 4., s + 38u)) * smoothstep(.3, .55, rc_vnoise2(g * .45 + 9., s + 34u));
    let wt = lace * (.004 + .012 * rc_vnoise2(g * 3.1, s + 33u)) * smoothstep(.3, .55, rc_vnoise2(g * 7., s + 39u)) * bm * far * fd;
    let wl = lace * ((.02 + .07 * rc_vnoise2(g * 1.3 + 8., s + 35u)) * smoothstep(.56, .76, rc_vnoise2(g * .8 + 3., s + 36u)) * (1. - smoothstep(8., 22., p.y)) + .03 * smoothstep(.72, .9, rc_vnoise2(g * 2.9 + 17., s + 24u)) * bm) * far * fd;
    let eb = 1.8 * fresh * (.75 + .5 * rc_fbm2(vec2f(p.x * .5, 1.5), s + 20u, 3u));
    let fr = 1. - smoothstep(1.05 * eb, 1.6 * eb, p.y + .9 * (rc_vnoise2(p * .8, s + 21u) - .5));
    let k = vec4f(n, wt * length(g2), max(wl, fr * (.17 + .45 * rc_vnoise2(p * .9 + 3., s + 22u))) * gr.z, mix(1., 1.2, fr));
    let wv = max(k.y, k.z);
    let body = clamp((min(abs(n) + fw * .5, wv) - max(abs(n) - fw * .5, -wv)) / fw, 0., 1.);
    // The lift: near the eye, from High, the eye's ray is followed down to
    // the foam's own height, so the foam hides the water behind it and a
    // hole shows its far wall's side.
    let tu = rc_tuv(f, i.n);
    let nr = rc_near(f) * smoothstep(1.2, 2.5, .2 / px);
    let pn = smoothstep(.02, .01, px);
    var dp = vec2f(0.);
    if (q >= 3u && pn > 0. && abs(n) - wv < .06 * gr.z) {
        let sh = vec2f(dot(f.v, tu[0]), dot(f.v, tu[1])) * (.024 / max(dot(f.v, i.n), .2) * pn);
        var t0 = 1.;
        var e0 = 1.;
        for (var j = 7.; j >= 0.; j = j - 1.) {
            let t = j * j / 64.;
            let e = t * .024 - rc_stone_fz(rc_stone_fg(p, sh * t, s, px, k, gr), p + sh * t, s, 0.);
            if (e <= 0.) {
                var t1 = t + (t0 - t) * e / (e - e0);
                let e1 = t1 * .024 - rc_stone_fz(rc_stone_fg(p, sh * t1, s, px, k, gr), p + sh * t1, s, 0.);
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
    let hz = rc_stone_fz(g1, pp, s, 1.);
    // The cover: near, the foam's own edge; far, the band's share of the
    // pixel.
    let foam = mix(body, clamp(d / px + .5, 0., 1.), nr) * (1. - .68 * smoothstep(2.5, 6.5, p.y) - .17 * smoothstep(6.5, 25., p.y));
    // The water: a fine ripple's tone, a little lighter far back; milky at a
    // wall's foot, in the foam's shade inside a hole.
    let rp = rc_fbm2(vec2f(p.x * 1.7, p.y * 6.) / (1. + .12 * p.y), s + 50u, 3u);
    let foot = exp(min(d, 0.) / .012) * nr;
    let wc = b.col_a * (.7 + .6 * rp) * (.88 + .24 * rc_vnoise2(vec2f(p.x * 9., p.y * 40.) / (1. + .12 * p.y), s + 51u)) * (1. - .2 * smoothstep(8., 45., p.y)) * (1. - .3 * foot);
    // The foam: grey and half see-through where it is thin, white on its
    // mounds; froth all over it.
    let mb = rc_voronoi2(pp / .009, s + 60u, 1.);
    let km = smoothstep(2., 4., .009 / px);
    let fro = mix(1., (.92 + .16 * smoothstep(.55, .1, mb.x)) * (1. - .4 * step(.85, mb.w) * smoothstep(.35, .15, mb.x)), km) * (.88 + .24 * rc_vnoise2(pp * 40., s + 61u));
    let thick = clamp(hz / .022, 0., 1.);
    let fc = b.col_b * vec3f(.97, 1., 1.03) * (.44 + .45 * thick + .3 * pn * smoothstep(.7, 1., thick)) * fro;
    let cov = foam * mix(1., .6 + .4 * smoothstep(0., .008, hz), nr) + .2 * foot * (1. - foam);
    var o = rc_out(i, mix(wc, fc, cov), mix(.12, b.na.x, cov), 0.);
    o.occ = o.occ * mix(1. - .3 * foot, .8 + .2 * thick, foam);
    if (q >= 2u && nr > 0.) {
        let ep = max(.003, px);
        let hx = rc_stone_fz(rc_stone_fg(p, dp + vec2f(ep, 0.), s, px, k, gr), pp + vec2f(ep, 0.), s, 1.);
        let hy = rc_stone_fz(rc_stone_fg(p, dp + vec2f(0., ep), s, px, k, gr), pp + vec2f(0., ep), s, 1.);
        o.n = normalize(mix(i.n, rc_bump(i.n, tu, (vec2f(hx, hy) - hz) * (.6 * nr / ep)), foam));
    }
    return o;
}
