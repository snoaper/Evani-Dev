// evani.shader.rc.glass.pane
// The wave height at p (pattern space): long streaks along v, as drawn
// crown and cylinder glass have.
fn rc_glass_h(p: vec2f, seed: u32, fine: bool) -> f32 {
    var h = rc_vnoise2(vec2f(p.x * 3., p.y * .8), seed);
    if (fine) {
        h = h + .35 * rc_vnoise2(p * 9., seed + 5u);
    }
    return h;
}

fn rc_glass_pane(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    let th = b.na.x;
    let frost = b.na.y;
    let sc = rc_range(b.na.w, 1., 40.);
    let p = i.uv * sc;
    let ndv = clamp(dot(i.n, f.v), .0, 1.);
    let tint = b.col_a * i.tex.rgb * i.vcol;
    var body = tint * mix(.12, .6, frost);
    var a = .05 + .08 * th + .35 * frost;
    let rough = .03 + .5 * frost;
    var metal = .0;
    var n = i.n;
    var wv = b.na.z;
    var line = .0;
    let px = f.uv_px * sc;
    if (b.variant == 1u) {
        a = mix(.35, .8, (1. - ndv) * th + .2);
        body = tint * .5;
    } else if (b.variant == 3u) {
        a = .55 + .25 * th;
        body = tint * .7;
        if (q >= 2u) {
            let s = rc_vnoise2(p * 2., b.seed);
            body = body * (.8 + .4 * s);
            a = a * (.9 + .2 * s);
        }
    } else if (b.variant == 4u) {
        let c = rc_lay_basket(rc_lay_rot45(p), 1., 1., b.seed);
        line = rc_fade(1. - smoothstep(.045 - px, .045 + px, c.e), .18, rc_aa(f, .09 / sc));
        body = body * (.85 + .3 * c.id);
        wv = wv + .25 * (1. - smoothstep(.0, .25, c.e));
    } else if (b.variant == 5u) {
        let g = abs(fract(p + .5) - .5);
        let e = min(g.x, g.y);
        line = rc_fade(1. - smoothstep(.022 - px, .022 + px, e), .09, rc_aa(f, .05 / sc));
        metal = .7 * line;
    } else if (b.variant == 6u) {
        let c = rc_lay_basket(p, 1., 1., b.seed);
        line = rc_fade(1. - smoothstep(.03 - px, .03 + px, c.e), .12, rc_aa(f, .06 / sc));
        // The thick edge: darker and less clear towards each unit's sides.
        let edge = 1. - smoothstep(.03, .2, c.e);
        a = a + .35 * edge + .1;
        body = body * (1. - .4 * edge);
        wv = max(wv, .6);
    }
    if (b.nb.y > .0) {
        // Swirl: a ribbon of colour B twisted inside (a marble's), three
        // vanes round u turning along v, wider by the swirl number; fainter
        // towards the rim, where the eye looks through more glass.
        let r = (1. - smoothstep(b.nb.y * .2, b.nb.y * .2 + px * 3. + .02, abs(fract(i.uv.x * 3. + i.uv.y * 1.5) - .5))) * ndv;
        body = mix(body, b.col_b, r);
        a = mix(a, .95, r);
    }
    // Waviness and the block's lumps bend the normal (the refraction offset
    // reads it too), within 25 m.
    if (wv > .0) {
        var d: vec2f;
        if (q == 0u) {
            // Lite: the same streaks from two sines, their slope exact (no
            // noise taps).
            let ph = p.x * 3. + sin(p.y * .8 + f32(b.seed)) * 1.7;
            d = vec2f(cos(ph) * 1.5, cos(p.y * .8 + f32(b.seed)) * 1.7 * cos(ph) * .4);
        } else {
            let e = .04;
            let fine = q >= 3u;
            let h0 = rc_glass_h(p, b.seed, fine);
            d = vec2f(rc_glass_h(p + vec2f(e, .0), b.seed, fine) - h0, rc_glass_h(p + vec2f(.0, e), b.seed, fine) - h0) / e;
        }
        n = rc_bump(i.n, rc_tuv(f, i.n), d * (wv * .08 * rc_near(f)));
    }
    // Less comes through at a grazing angle (Schlick), so a pane seen edge-on
    // reads as glass, not a hole.
    let fr = pow(1. - ndv, 5.);
    a = clamp(a + (1. - a) * fr * .6, .0, 1.);
    var o = MatOut(vec4f(body, a * i.base.a), rough, metal, n, i.occ, vec3f(.0), vec4f(.0), vec3f(.0));
    // The sun behind the pane shines through its colour.
    if (rc_extra(b, RC_X_GLASS, 0u)) {
        let back = max(-dot(i.g, frame.light_dir.xyz), .0);
        o.emit = tint * frame.light_color.rgb * (back * back * b.nb.x * (1. - a * .5) * (1. - line) * .6);
    }
    if (b.variant == 2u && q >= 2u) {
        o.rough = .02;
        let s = rc_voronoi2(i.uv * 40., b.seed, 1.);
        o.glint = vec3f(step(.97, s.w) * (1. - smoothstep(.0, .2, s.x)) * 2.);
    }
    if (line > .0) {
        o.base = mix(o.base, vec4f(b.col_b * i.tex.rgb, 1.), line);
        o.rough = mix(rough, .55, line);
        o.n = normalize(mix(n, i.n, line));
        o.emit = o.emit * (1. - line);
    }
    return o;
}
