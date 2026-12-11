// evani.shader.rc.glass
// Glass (recipe 24, batch 3 build plan 3.3; drawn with B3-P3's see-through
// pass). Written fresh for Evani.Dev: window, bottle and crystal glass,
// stained glass that glows when the sun is behind it, leaded diamond panes,
// wired safety glass and glass blocks, for any uv surface (pattern space is
// uv times pane_scale). The recipe writes a straight colour and its alpha:
// the see-through pass premultiplies and blends it (crate::blend: OVER, or
// REFRACT for frosted, wavy and block glass, which also bend and blur what is
// behind); drawn opaque (blend off), it is a tinted gloss.
//   numbers: na = thickness, frost, waviness, pane scale (1-40 per uv);
//            nb.x = backlight, nb.y = swirl (P8-4: a coloured ribbon inside,
//            colour B, its width; 0 none; every tier)
//   colours: A tint (what comes through; also the body's colour), B came (the
//            lead lines, the wire, a block's joints)
//   variants: 0 window, 1 bottle (darker towards the edges), 2 crystal (facet
//   sparkle), 3 stained (deep colour, seeds and streaks), 4 leaded (diamond
//   panes in lead), 5 wired (a square wire grid inside), 6 block (square units
//   with lumpy faces and a thick edge)
//   extras: backlight (bit 0: the sun's glow through the pane)
// Levels (q, the glass group): every level draws the same panes, lines,
// tint, frost and waviness (the same look on every device; lite's streaks
// come from two sines instead of noise taps); medium adds the
// stained glass's seeds and the crystal's sparkle; high adds a second, finer
// ripple. Lines fade to their share of colour under 1.5 px (rc_aa), so a far
// leaded window reads as an even tint and never shimmers.

// The wave height at p (pattern space): long streaks along v, as drawn
// crown and cylinder glass have.
fn rc_glass_h(p: vec2<f32>, seed: u32, fine: bool) -> f32 {
    var h = rc_vnoise2(vec2<f32>(p.x * 3.0, p.y * 0.8), seed);
    if (fine) {
        h = h + 0.35 * rc_vnoise2(p * 9.0, seed + 5u);
    }
    return h;
}

// Variant 7 puts the Gothic pool in the shared scene-copy pass. Its
// unscaled XZ coordinates keep the water pattern attached to the sample.
fn rc_clear_pool(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    let p = i.uv;
    let ell = p / vec2<f32>(1.52, 1.04);
    let angle = atan2(ell.y, ell.x + 0.00001);
    let shore = 1.0 + 0.077 * sin(3.0 * angle + 0.4) + 0.061 * cos(5.0 * angle - 0.8)
        + 0.036 * sin(8.0 * angle + 1.1) + 0.016 * cos(13.0 * angle - 0.6);
    let radius = length(ell) / shore;
    let depth = 1.0 - smoothstep(0.42, 1.0, radius);
    let ripple_p = (p - vec2<f32>(0.12, -0.22)) * vec2<f32>(1.0, 1.44);
    let r = length(ripple_p);
    let d = ripple_p / max(r, 0.02);
    let phase = r * mix(38.0, 115.0, b.na.w) + sin(p.x * 7.0 - p.y * 6.0) * 0.62 + sin(p.y * 20.0 + p.x * 11.0) * 0.23;
    let broken = rc_vnoise2(p * vec2<f32>(8.0, 16.0), b.seed);
    let streak = rc_vnoise2(vec2<f32>(p.x * 14.0, p.y * 48.0), b.seed + 8u);
    let fine = sin(phase * 3.17 + streak * 2.6);
    let ripple_band = smoothstep(0.04, 0.34, r) * (1.0 - smoothstep(0.72, 1.28, r));
    let crest = smoothstep(0.91, 0.998, cos(phase + 0.21 * streak));
    let body = smoothstep(0.28, 0.96, cos(phase + 0.29));
    let stroke = (0.085 * body + 0.77 * crest * smoothstep(0.39, 0.79, broken + 0.26 * streak))
        * ripple_band * mix(0.22, 1.0, abs(d.y));
    let shore_breaks = mix(0.18, 0.82, smoothstep(0.25, 0.78, broken));
    let bank = exp(-abs(radius - 0.992) * 165.0) * shore_breaks
        + 0.35 * exp(-abs(radius - 0.960 - 0.008 * sin(angle * 19.0)) * 120.0) * shore_breaks;
    let grain = smoothstep(0.35, 0.98, fine) * (0.28 + 0.48 * streak) * (0.20 + 0.80 * ripple_band);

    // Sample the projected caustic field along an approximate ray through
    // the shallows. Its broken cells are bluer and finer than the ripples.
    var blue = 0.0;
    if (q > 0u) {
        let bed = p - f.v.xz * depth * 0.13 / max(0.35, f.v.y);
        let warp = vec2<f32>(sin(bed.y * 12.0 + bed.x * 5.0), cos(bed.x * 10.0 - bed.y * 9.0));
        let cell = rc_voronoi2((bed + 0.043 * warp) * 5.0, b.seed + 11u, 0.89);
        let edge = 1.0 - smoothstep(0.005, 0.040 + f.uv_px * 2.0, cell.z);
        let patches = rc_vnoise2(bed * vec2<f32>(8.0, 11.0), b.seed + 17u);
        blue = edge * smoothstep(0.47, 0.90, r) * (1.0 - smoothstep(0.94, 1.0, radius))
            * mix(0.06, 0.72, smoothstep(0.41, 0.70, patches));
    }
    let silver = stroke + bank * (0.67 + b.nb.x * 1.1) + grain * 0.105;
    let fresnel = pow(1.0 - clamp(dot(i.n, f.v), 0.0, 1.0), 3.0);
    let core_glaze = (1.0 - smoothstep(0.15, 0.75, r)) * (0.09 + 0.05 * streak);
    let opacity = clamp(0.035 + depth * (0.13 + b.na.x * 0.7) + core_glaze + fresnel * 0.23 + silver * 0.47 + blue * 0.11, 0.0, mix(0.82, 0.96, b.na.x));
    let reflection = vec3<f32>(0.87, 0.91, 0.97) * silver + vec3<f32>(0.16, 0.22, 0.29) * core_glaze
        + vec3<f32>(0.13, 0.35, 0.53) * blue;
    let n = normalize(i.n + vec3<f32>(d.x, 0.0, d.y) * (sin(phase) * 0.037 + fine * 0.012) * (1.0 + b.na.z * 5.0));
    return MatOut(vec4<f32>(b.col_a * (0.013 + 0.016 * broken + b.na.x * 0.27), opacity), mix(0.045, 0.75, b.na.y), 0.0, n, i.occ,
        reflection, vec4<f32>(0.0), vec3<f32>(0.0));
}

// Water away from a shaped pool. Silt scatters in suspension, peat
// absorbs the light below the surface, and sea waves expose broken foam.
// The glass blend path composites these over the actual scene.
fn rc_open_water(b: RecBlock, f: MatFrame, i: MatIn) -> MatOut {
    let p = i.uv * rc_range(b.na.w, 1.0, 40.0);
    let t = rc_time();
    let sea = b.variant == 10u;
    let peat = b.variant == 9u;
    let time = t * select(0.35, 1.25, sea);
    let silt = rc_vnoise2(p * 0.45 + vec2<f32>(time * 0.03, -time * 0.025), b.seed);
    let phase = p.y * select(2.2, 1.15, sea) + 1.8 * silt + sin(p.x * 0.73 + time) * 0.92 - time;
    let across = p.x * 1.85 - p.y * 0.46 + time * 0.63;
    let ripple = 0.75 * sin(phase) + 0.25 * sin(across);
    let crest = smoothstep(select(0.71, 0.47, sea), 0.98, ripple) * (0.30 + 0.70 * silt);
    let optical = select(0.38 + 0.36 * silt, 0.69 - 0.24 * silt, peat);
    let opacity = clamp(0.15 + b.na.x * optical + pow(1.0 - abs(dot(f.v, i.n)), 3.0) * 0.43, 0.0, 0.96);
    let foam = crest * b.nb.x;
    let normal = rc_bump(i.n, rc_tuv(f, i.n), vec2<f32>(cos(across) * 0.16, cos(phase) * select(0.24, 0.53, sea)) * b.na.z);
    let colour = b.col_a * select(0.42 + 0.77 * silt, 0.12 + 0.35 * silt, peat);
    let highlight = b.col_b * (foam * 0.85 + crest * 0.20 * b.na.z);
    return MatOut(vec4<f32>(colour + highlight, max(opacity, foam)), mix(0.035, 0.8, b.na.y), 0.0, normal, i.occ,
        highlight, vec4<f32>(0.0), vec3<f32>(0.0));
}

fn rc_glass(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    if (b.variant == 7u) {
        return rc_clear_pool(b, f, i, q);
    }
    if (b.variant >= 8u && b.variant <= 10u) {
        return rc_open_water(b, f, i);
    }
    let th = b.na.x;
    let frost = b.na.y;
    let wav = b.na.z;
    let sc = rc_range(b.na.w, 1.0, 40.0);
    let p = i.uv * sc;
    let ndv = clamp(dot(i.n, f.v), 0.0, 1.0);
    let tint = b.col_a * i.tex.rgb * i.vcol;
    var body = tint * mix(0.12, 0.6, frost);
    var a = 0.05 + 0.08 * th + 0.35 * frost;
    var rough = 0.03 + 0.5 * frost;
    var metal = 0.0;
    var n = i.n;
    var wv = wav;
    var line = 0.0;
    var line_col = b.col_b;
    let px = f.uv_px * sc;
    if (b.variant == 1u) {
        a = mix(0.35, 0.8, (1.0 - ndv) * th + 0.2);
        body = tint * 0.5;
    } else if (b.variant == 3u) {
        a = 0.55 + 0.25 * th;
        body = tint * 0.7;
        if (q >= 2u) {
            let s = rc_vnoise2(p * 2.0, b.seed);
            body = body * (0.8 + 0.4 * s);
            a = a * (0.9 + 0.2 * s);
        }
    } else if (b.variant == 4u) {
        let c = rc_lay_basket(rc_lay_rot45(p), 1.0, 1.0, b.seed);
        line = rc_fade(1.0 - smoothstep(0.045 - px, 0.045 + px, c.e), 0.18, rc_aa(f, 0.09 / sc));
        body = body * (0.85 + 0.3 * c.id);
        wv = wv + 0.25 * (1.0 - smoothstep(0.0, 0.25, c.e));
    } else if (b.variant == 5u) {
        let g = abs(fract(p + 0.5) - 0.5);
        let e = min(g.x, g.y);
        let k = rc_aa(f, 0.05 / sc);
        line = rc_fade(1.0 - smoothstep(0.022 - px, 0.022 + px, e), 0.09, k);
        metal = 0.7 * line;
    } else if (b.variant == 6u) {
        let c = rc_lay_basket(p, 1.0, 1.0, b.seed);
        let k = rc_aa(f, 0.06 / sc);
        line = rc_fade(1.0 - smoothstep(0.03 - px, 0.03 + px, c.e), 0.12, k);
        // The thick edge: darker and less clear towards each unit's sides.
        let edge = 1.0 - smoothstep(0.03, 0.2, c.e);
        a = a + 0.35 * edge + 0.1;
        body = body * (1.0 - 0.4 * edge);
        wv = max(wv, 0.6);
    }
    if (b.nb.y > 0.0) {
        // Swirl: a ribbon of colour B twisted inside (a marble's), three
        // vanes round u turning along v, wider by the swirl number; fainter
        // towards the rim, where the eye looks through more glass.
        let r = (1.0 - smoothstep(b.nb.y * 0.2, b.nb.y * 0.2 + px * 3.0 + 0.02, abs(fract(i.uv.x * 3.0 + i.uv.y * 1.5) - 0.5))) * ndv;
        body = mix(body, b.col_b, r);
        a = mix(a, 0.95, r);
    }
    // Waviness and the block's lumps bend the normal (the refraction offset
    // reads it too), within 25 m.
    if (wv > 0.0) {
        let t = rc_tuv(f, i.n);
        var d: vec2<f32>;
        if (q == 0u) {
            // Lite: the same streaks from two sines, their slope exact (no
            // noise taps).
            let ph = p.x * 3.0 + sin(p.y * 0.8 + f32(b.seed)) * 1.7;
            d = vec2<f32>(cos(ph) * 1.5, cos(p.y * 0.8 + f32(b.seed)) * 1.7 * cos(ph) * 0.4);
        } else {
            let e = 0.04;
            let fine = q >= 3u;
            let h0 = rc_glass_h(p, b.seed, fine);
            d = vec2<f32>(rc_glass_h(p + vec2<f32>(e, 0.0), b.seed, fine) - h0, rc_glass_h(p + vec2<f32>(0.0, e), b.seed, fine) - h0) / e;
        }
        n = rc_bump(i.n, t, d * (wv * 0.08 * rc_near(f)));
    }
    if (b.variant == 2u && q >= 2u) {
        rough = 0.02;
    }
    // Less comes through at a grazing angle (Schlick), so a pane seen edge-on
    // reads as glass, not a hole.
    let fr = pow(1.0 - ndv, 5.0);
    a = clamp(a + (1.0 - a) * fr * 0.6, 0.0, 1.0);
    var o = MatOut(vec4<f32>(body, a * i.base.a), rough, metal, n, i.occ, vec3<f32>(0.0), vec4<f32>(0.0), vec3<f32>(0.0));
    // The sun behind the pane shines through its colour.
    if (rc_extra(b, RC_X_GLASS, 0u)) {
        let back = max(-dot(i.g, frame.light_dir.xyz), 0.0);
        o.emit = tint * frame.light_color.rgb * (back * back * rc_range(b.nb.x, 0.0, 1.0) * (1.0 - a * 0.5) * (1.0 - line) * 0.6);
    }
    if (b.variant == 2u && q >= 2u) {
        let s = rc_voronoi2(i.uv * 40.0, b.seed, 1.0);
        o.glint = vec3<f32>(step(0.97, s.w) * (1.0 - smoothstep(0.0, 0.2, s.x)) * 2.0);
    }
    if (line > 0.0) {
        o.base = mix(o.base, vec4<f32>(line_col * i.tex.rgb, 1.0), line);
        o.rough = mix(rough, 0.55, line);
        o.n = normalize(mix(n, i.n, line));
        o.emit = o.emit * (1.0 - line);
    }
    return o;
}
