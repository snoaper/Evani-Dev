// evani.shader.rc.glass.water
// Variant 7 puts the Gothic pool in the shared scene-copy pass. Its
// unscaled XZ coordinates keep the water pattern attached to the sample.
fn rc_glass_pool(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    let p = i.uv;
    let ell = p / vec2f(1.52, 1.04);
    let angle = atan2(ell.y, ell.x + .00001);
    let shore = 1. + .077 * sin(3. * angle + .4) + .061 * cos(5. * angle - .8)
        + .036 * sin(8. * angle + 1.1) + .016 * cos(13. * angle - .6);
    let radius = length(ell) / shore;
    let depth = 1. - smoothstep(.42, 1., radius);
    let ripple_p = (p - vec2f(.12, -.22)) * vec2f(1., 1.44);
    let r = length(ripple_p);
    let d = ripple_p / max(r, .02);
    let phase = r * mix(38., 115., b.na.w) + sin(p.x * 7. - p.y * 6.) * .62 + sin(p.y * 20. + p.x * 11.) * .23;
    let broken = rc_vnoise2(p * vec2f(8., 16.), b.seed);
    let streak = rc_vnoise2(vec2f(p.x * 14., p.y * 48.), b.seed + 8u);
    let fine = sin(phase * 3.17 + streak * 2.6);
    let ripple_band = smoothstep(.04, .34, r) * (1. - smoothstep(.72, 1.28, r));
    let crest = smoothstep(.91, .998, cos(phase + .21 * streak));
    let body = smoothstep(.28, .96, cos(phase + .29));
    let stroke = (.085 * body + .77 * crest * smoothstep(.39, .79, broken + .26 * streak))
        * ripple_band * mix(.22, 1., abs(d.y));
    let shore_breaks = mix(.18, .82, smoothstep(.25, .78, broken));
    let bank = exp(-abs(radius - .992) * 165.) * shore_breaks
        + .35 * exp(-abs(radius - .960 - .008 * sin(angle * 19.)) * 120.) * shore_breaks;
    let grain = smoothstep(.35, .98, fine) * (.28 + .48 * streak) * (.20 + .80 * ripple_band);

    // Sample the projected caustic field along an approximate ray through
    // the shallows. Its broken cells are bluer and finer than the ripples.
    var blue = .0;
    if (q > 0u) {
        let bed = p - f.v.xz * depth * .13 / max(.35, f.v.y);
        let warp = vec2f(sin(bed.y * 12. + bed.x * 5.), cos(bed.x * 10. - bed.y * 9.));
        let cell = rc_voronoi2((bed + .043 * warp) * 5., b.seed + 11u, .89);
        let edge = 1. - smoothstep(.005, .040 + f.uv_px * 2., cell.z);
        let patches = rc_vnoise2(bed * vec2f(8., 11.), b.seed + 17u);
        blue = edge * smoothstep(.47, .90, r) * (1. - smoothstep(.94, 1., radius))
            * mix(.06, .72, smoothstep(.41, .70, patches));
    }
    let silver = stroke + bank * (.67 + b.nb.x * 1.1) + grain * .105;
    let fresnel = pow(1. - clamp(dot(i.n, f.v), .0, 1.), 3.);
    let core_glaze = (1. - smoothstep(.15, .75, r)) * (.09 + .05 * streak);
    let opacity = clamp(.035 + depth * (.13 + b.na.x * .7) + core_glaze + fresnel * .23 + silver * .47 + blue * .11, .0, mix(.82, .96, b.na.x));
    let reflection = vec3f(.87, .91, .97) * silver + vec3f(.16, .22, .29) * core_glaze
        + vec3f(.13, .35, .53) * blue;
    let n = normalize(i.n + vec3f(d.x, .0, d.y) * (sin(phase) * .037 + fine * .012) * (1. + b.na.z * 5.));
    return MatOut(vec4f(b.col_a * (.013 + .016 * broken + b.na.x * .27), opacity), mix(.045, .75, b.na.y), .0, n, i.occ,
        reflection, vec4f(.0), vec3f(.0));
}

// Water away from a shaped pool. Silt scatters in suspension, peat
// absorbs the light below the surface, and sea waves expose broken foam.
// The glass blend path composites these over the actual scene.
fn rc_glass_water(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    if (b.variant == 7u) {
        return rc_glass_pool(b, f, i, q);
    }
    let p = i.uv * rc_range(b.na.w, 1., 40.);
    let t = rc_time();
    let sea = b.variant == 10u;
    let peat = b.variant == 9u;
    let time = t * select(.35, 1.25, sea);
    let silt = rc_vnoise2(p * .45 + vec2f(time * .03, -time * .025), b.seed);
    let phase = p.y * select(2.2, 1.15, sea) + 1.8 * silt + sin(p.x * .73 + time) * .92 - time;
    let across = p.x * 1.85 - p.y * .46 + time * .63;
    let ripple = .75 * sin(phase) + .25 * sin(across);
    let crest = smoothstep(select(.71, .47, sea), .98, ripple) * (.30 + .70 * silt);
    let optical = select(.38 + .36 * silt, .69 - .24 * silt, peat);
    let opacity = clamp(.15 + b.na.x * optical + pow(1. - abs(dot(f.v, i.n)), 3.) * .43, .0, .96);
    let foam = crest * b.nb.x;
    let normal = rc_bump(i.n, rc_tuv(f, i.n), vec2f(cos(across) * .16, cos(phase) * select(.24, .53, sea)) * b.na.z);
    let colour = b.col_a * select(.42 + .77 * silt, .12 + .35 * silt, peat);
    let highlight = b.col_b * (foam * .85 + crest * .20 * b.na.z);
    return MatOut(vec4f(colour + highlight, max(opacity, foam)), mix(.035, .8, b.na.y), .0, normal, i.occ,
        highlight, vec4f(.0), vec3f(.0));
}
