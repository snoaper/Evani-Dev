// evani.shader.rc.stone.ink
// Variant 14: engraved river stone. The cobble provides a seam-free
// coordinate measured across and along its mineral seam, in stone lengths.
fn rc_stone_ink(b: RecBlock, f: MatFrame, i: MatIn) -> MatOut {
    let p = i.uv;
    let stroke = vec2f(p.x, p.y + p.x * .38);
    let grain = rc_vnoise3(vec3f(stroke * vec2f(112., 230.), 0.), b.seed + 8u);
    let chips = rc_vnoise3(vec3f(stroke * vec2f(37., 85.), 0.), b.seed + 6u);
    // Break up the wash into flaked patches with ragged edges at two scales.
    let warp = vec2f(grain - .5, chips - .5) * vec2f(.045, .032);
    let wash = rc_vnoise3(vec3f((stroke + warp) * vec2f(17., 28.), 0.), b.seed + 3u);
    let n = select(i.g, i.ln, dot(i.ln, i.ln) > .25);
    let light = dot(normalize(n), normalize(vec3f(-.48, .82, .30)));
    let breakup = .70 * wash + .22 * chips + .08 * grain;
    let pits = 1. - smoothstep(.16, .33, .72 * grain + .28 * chips);
    let shade = smoothstep(-.42, .61, light);
    let raised = smoothstep(.44, .48, breakup + .08 * light);
    let scuff = smoothstep(.60, .65, breakup + .13 * light);
    var paint = mix(b.col_b, b.col_a, .23 + .77 * shade);
    paint *= .69 + .43 * raised;
    paint = mix(paint, vec3f(.65, .67, .72), scuff * smoothstep(.18, .98, light) * .31);

    // Short, broken burin strokes follow the wash. Their cross-section is
    // anti-aliased in the authored coordinates so distant stones stay quiet.
    let bend = rc_vnoise3(vec3f(stroke * vec2f(19., 25.), 1.), b.seed + 10u);
    let line = stroke.y * 160. + bend * 1.45 + grain * .3;
    let cell = floor(line);
    let edge = abs(fract(line) - .5);
    let aa = clamp(f.uv_px * 150., .035, .3);
    let cuts = rc_vnoise3(vec3f(stroke.x * 54., cell * .80, 0.), b.seed + 15u);
    let hatch = (1. - smoothstep(.10 - aa * .32, .14 + aa, edge))
        * smoothstep(.39, .73, cuts) * rc_aa(f, .0056);
    paint = mix(paint, b.col_b * .55, max(hatch * (.39 + .55 * (1. - shade)), .64 * pits));

    // One mineral seam. The wide dark banks remain visible beside its
    // cool quartz, with an offset dark inclusion that alternately splits and rejoins it.
    let drift = rc_vnoise3(vec3f(p.x * 6., 0., 0.), b.seed + 24u) - .5;
    let nick = rc_vnoise3(vec3f(p.x * 39., 0., 0.), b.seed + 25u);
    let center = p.y + drift * .060 + (nick - .5) * .015 + (grain - .5) * .003;
    let width = .0025 + .010 * nick * nick + .002 * chips;
    let pixel = min(f.uv_px, .01);
    let bank = 1. - smoothstep(width, width + .004 + pixel, abs(center));
    let quartz = 1. - smoothstep(width * .50, width + pixel, abs(center));
    let inclusion_offset = width * (.72 - 1.25 * chips);
    let thread = (1. - smoothstep(.0007, .0019 + pixel * .35, abs(center + inclusion_offset)))
        * smoothstep(.36, .60, nick);
    paint = mix(paint, b.col_b, bank * .81);
    paint = mix(paint, b.col_c * (.48 + .29 * shade + .23 * grain), quartz * (1. - .88 * thread));
    return rc_out(i, paint, .78, 0.);
}
