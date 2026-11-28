// ---- sky cumulus (feature `sky-horizon`, cloud volume on) ---------------------
//
// Fair-weather cumulus as a real volume: a layer of air between a base and a
// top, marched along each view ray from the eye. Each cloud is a heap whose
// footprint comes from a seeded 2D field over the layer (separate heaps of
// mixed sizes, longer along the wind, clusters and clear stretches) and
// whose height rises from a thin rim to a domed crown; billows (3D noise in
// four octaves, each turned against the last; the finer three folded into
// round bumps with creases between, mostly cutting in) heap the crown into
// cauliflower lobes and fray the rims; the base is level under the heap's
// middle and lifts towards its rim, ragged.
// Lit by the sun through the cloud (three probes towards it, multiple
// scattering in three orders, the outer skin's powder), by the sky from
// above (dimmer towards the base) and the ground from below; the air between
// takes far clouds' light and greys them into the horizon haze. A few faint
// feathered patches of cirrus lie far behind them, brightest towards the sun.
//
// Records: 11.z cloud volume (0 off: the flat clouds; 1 on), 11.w the
// field's seed; 12 = [base (km), depth (km), heap size (km), cirrus];
// 13 = [billows, surface softness, base shade, powder]. The clear sky's
// cloud scale is unused here; coverage, density, speed and brightness
// (records 5, 9.w) are. 11.y (the flat clouds' body shade, which the volume
// has no other use for) above 1 is the billows' relief: each billow's sunward
// side brighter, its far side and the creases between the fine billows in
// shade, the shade in the sky's blue (1 or less: none).
// Two more of the flat clouds' numbers serve the volume the same way (their
// defaults leave it as it was): 9.z (the lobes' bite) above 1 tears the
// heaps' margins into wisps (the fine billows' own noise eats into the skin:
// shreds and gaps, the body whole; the base flatter; no loose flecks where
// the footprint barely clears its threshold), and 9.y (the
// outline's soft band) above .16 thins the skin out over a wider band
// (translucent margins).
//
// Written short (`vec3f`, `.5`): the sky-only code has a size cap (the test
// sky_only_code_validates_and_carries_no_painter).

struct MpCu {
    base: f32,
    depth: f32,
    size: f32,
    thr: f32,
    billow: f32,
    soft: f32,
    off: vec2f,
    evolve: f32,
    wisp: f32,
    veil: f32,
}

// From one octave of the billows to the next: a turn (so no two lattices
// line up: level streaks) and 2.4 times finer.
const MP_CU_M = mat3x3f(0., 1.92, 1.44, -1.92, .864, -1.152, -1.44, -1.152, 1.536);

fn mp_cu_on() -> bool {
    return arrayLength(&kit_data) > 13u && kit_data[11].z > .5;
}

fn mp_cu_hash(p: vec3f) -> f32 {
    var q = fract(p * vec3f(.1031, .103, .0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

// 3D value noise, 0..1.
fn mp_cu_noise(x: vec3f) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3. - 2. * f);
    let e = vec2f(0., 1.);
    return mix(
        mix(mix(mp_cu_hash(i), mp_cu_hash(i + e.yxx), u.x), mix(mp_cu_hash(i + e.xyx), mp_cu_hash(i + e.yyx), u.x), u.y),
        mix(mix(mp_cu_hash(i + e.xxy), mp_cu_hash(i + e.yxy), u.x), mix(mp_cu_hash(i + e.xyy), mp_cu_hash(i + 1.), u.x), u.y),
        u.z
    );
}

// The heaps' footprint at `xz` (km): above 0 inside one, higher towards its
// middle (three octaves turned against each other, plus a broad field of
// clusters and clear stretches). The heaps are longer along the wind (x)
// than across it, as cumulus in a steady wind line up in streets.
fn mp_cu_cover(xz: vec2f, c: MpCu) -> f32 {
    // Column 78 round 4: the heaps a fifth shorter along the wind (banks
    // 1.5 times longer than wide, not 1.8), scaled about the eye so a seed
    // keeps its arrangement.
    let q = (xz * vec2f(1.2, 1.) + c.off) / c.size * vec2f(.7, 1.25);
    let v = mp_sky_noise(q) * .6 + mp_sky_noise(mat2x2f(.8, .6, -.6, .8) * q * 2.13 + 5.2) * .27 + mp_sky_noise(mat2x2f(-.6, .8, -.8, -.6) * q * 4.37 + 1.7) * .13;
    return v + mp_sky_noise(q * .21 + 11.3) * .3 - c.thr;
}

// Density (0..1) at `p` (km, the eye at the origin) is mp_cu_shape's x.
// `detail` is how many finer octaves of billows it carries: 3 for the view,
// 1 or 0 for the sun probes (the big billows and their first lobes).

// The density (x) and, in y, the density of the cloud grown by `pad` (in
// layer depths): above 0 near a surface, where the march must take fine
// steps (a thin crest between two long steps is otherwise caught by some
// pixels and missed by their neighbours: grain along the outlines).
// In z, the surface field itself (in layer depths: above 0 inside the heap,
// falling through 0 at its skin, so its slope along a direction says which
// way the skin faces there; -1 well outside).
fn mp_cu_shape(p: vec3f, c: MpCu, detail: f32, pad: f32) -> vec3f {
    let hy = (p.y - c.base) / c.depth;
    if (hy < -.15 - pad || hy > 1.4) {
        return vec3f(0., 0., -1.);
    }
    let cov = mp_cu_cover(p.xz, c);
    // The heap's height: a thin rim rising to a rounded crown (still
    // rising towards the middle of a broad heap: a dome, not a slab).
    let top = .85 * pow(clamp(cov / .45, 0., 1.), .55);
    if (cov < -.08 - pad * .3 || top - hy < -.45 * c.billow - .05 - pad) {
        return vec3f(0., 0., -1.);
    }
    var q = MP_CU_M * p / (c.depth * .72) + vec3f(c.evolve, 0., 0.);
    let n1 = mp_cu_noise(q);
    var disp = (n1 - .5) * .55;
    // The base: level under the heap's middle, lifting towards its rim (no
    // slab), a little ragged and lumpy seen from below.
    var rag = (n1 - .5) * .12 + (.2 - .15 * c.wisp) * (top - 1.);
    var er = 0.;
    if (detail > 0.) {
        // Billows: round bumps with creases between (folded noise). Each
        // octave is 2.4 times finer and half as high, and mostly cuts in (a
        // finer octave as high as it is wide sheds loose crumbs all round
        // the heap); they fray the rims and the base too.
        var a = .2;
        for (var k = 0; k < i32(detail); k++) {
            q = MP_CU_M * q + 3.1;
            let n = mp_cu_noise(q);
            disp += (abs(n * 2. - 1.) - .62) * a;
            rag += (n - .5) * a * .5;
            er += n * (.35 - a);
            a *= .5;
        }
    }
    let s = top - hy + disp * c.billow * mix(.6, 1., clamp(hy * 1.6, 0., 1.));
    // Wisps: the fine billows' noise, and a finer one drawn out one way and
    // sheared by the big billows (torn fibres), eat into the skin (none of
    // the deep body), over a wider band: the margin breaks into shreds.
    if (detail > 2.) {
        er = er * .5 + mp_cu_noise(q * vec3f(.3, 1., 1.) + n1 * 4.) * .35;
    }
    er = saturate(er * 4. - 1.) * c.wisp;
    let sf = c.soft * (1. + c.veil);
    let d = clamp((s / sf - er) / (1. - er * .9), 0., 1.) * smoothstep(0., .05, hy + rag) * smoothstep(-.08, .04, cov - .1 * c.wisp);
    if (pad <= 0.) {
        return vec3f(d, d, s);
    }
    return vec3f(d, clamp((s + pad) / sf, 0., 1.) * smoothstep(0., .05, hy + rag + pad) * smoothstep(-.08 - pad * .3, .04, cov), s);
}

fn mp_cu_hg(mu: f32, g: f32) -> f32 {
    return (1. - g * g) / pow(max(1. + g * g - 2. * g * mu, 1e-4), 1.5);
}

// The sky with the cumulus over it, looking along `dir` (the clear sky's
// colour `col`, its scattered light `lin`, the view's extinction `fex`, the
// sun's intensity `sun_e`).
fn mp_cumulus(dir: vec3f, sun: vec3f, col_in: vec3f, lin: vec3f, fex: vec3f, sun_e: f32, time: f32, r5: vec4f) -> vec3f {
    var col = col_in;
    if (dir.y < .004) {
        return col;
    }
    let rc = kit_data[12];
    let lk = kit_data[13];
    let seed = kit_data[11].w;
    var c: MpCu;
    c.base = max(rc.x, .1);
    c.depth = max(rc.y, .05);
    c.size = max(rc.z, .1);
    c.thr = mix(.55, -.3, clamp(r5.z, 0., 1.));
    c.billow = lk.x;
    c.soft = max(lk.y, .01);
    c.wisp = saturate(kit_data[9].z - 1.);
    c.veil = max(kit_data[9].y - .16, 0.) * 10.;
    // The wind carries the field along +x (cloud speed 2e-5: 10 m/s); the
    // billows turn over more slowly.
    c.off = vec2f(seed * 7.31, seed * -3.17) + vec2f(time * r5.y * 500., 0.);
    c.evolve = time * r5.y * 60.;

    let day = smoothstep(-.08, .3, sun.y);
    // Sunlight as it reaches the clouds: dimmed along the sun's own path
    // through the air (not the view's), kept nearly neutral.
    let r4 = kit_data[4];
    let zs = acos(clamp(sun.y, 0., 1.));
    let fex_s = exp(-(MP_TOTAL_RAYLEIGH * r4.y * 8.4e3 + .434 * (.2 * r4.x * 10e-18) * MP_MIE_CONST * r4.z * 1.25e3) / (cos(zs) + .15 * pow(93.885 - zs * 180. / MP_PI, -1.253)));
    let sun_col = sun_e * mix(vec3f(dot(fex_s, vec3f(.2126, .7152, .0722))), fex_s, .3) * .0103;
    let sky_amb = lin * .04;
    let amb = (mix(vec3f(dot(sky_amb, vec3f(.2126, .7152, .0722))), sky_amb, .45) * 1.75 + vec3f(.058, .064, .076)) * day;
    let gain = select(1., kit_data[9].w, arrayLength(&kit_data) > 11u);
    let relief = saturate(kit_data[11].y - 1.);

    // Cirrus far up: a few faint feathered patches, their strands drawn out
    // along the wind and bent by a broad field (no two patches' strands run
    // quite the same way), brightest towards the sun (thin ice scatters
    // forward), lost in the haze low down.
    let l = normalize(vec3f(sun.x, max(sun.y, .08), sun.z));
    let mu = dot(dir, l);
    if (rc.w > 0.) {
        let tc = 8. / dir.y;
        let pc = dir.xz * tc + c.off * 1.6;
        let qc = (mat2x2f(.94, .34, -.34, .94) * pc + 1.5 * vec2f(mp_sky_noise(pc * .3 + 3.7), mp_sky_noise(pc.yx * .3 + 1.3))) * vec2f(.4, 1.3);
        // Column 78 round 4: fainter and more diffuse (the fine strands
        // weaker, a softer rise from clear sky to veil), and gathered
        // nearer the sun's glow (the sixth power of the forward lean).
        let w = mp_sky_noise(qc) * .6 + mp_sky_noise(qc * 2.7 + 4.1) * .3 + mp_sky_noise(qc * 7.1 + 2.2) * .1;
        let a = smoothstep(-.4, 1., w) * smoothstep(.2, .6, mp_sky_noise(pc * .16 + 9.5) + rc.w - .3) * rc.w * exp(-tc / 25.) * pow(.5 + .5 * mu, 6.) * 2.;
        col = mix(col, (amb * 1.2 + sun_col * .9) * gain, a);
    }

    // The march through the layer, from just under its floor (the bases'
    // ragged undersides hang a little below it: a march from the floor
    // itself cuts them off at its first step, grain along a flat base).
    let t0 = (c.base - .15 * c.depth) / dir.y;
    if (t0 > 80.) {
        return col;
    }
    let t1 = min((c.base + c.depth * 1.4) / dir.y, t0 + 14.);
    let dt = (t1 - t0) / 70.;
    let j = mp_cu_hash(dir * 4096.);
    var t = t0 + dt * j;
    let sigma = max(r5.w, .01) * 60.;
    var tr = 1.;
    var acc = vec3f(0.);
    var th = 0.;
    // Long steps through clear air; near a cloud (inside it grown by a
    // tenth of the layer) the ray backs up and takes eighth steps until it
    // has been clear of it for a while, so crests and outlines are sampled
    // finely: a cloud's skin is so dense that one sample in a thin edge
    // turns a pixel nearly solid while its neighbour misses it (grain).
    var fine = 0;
    for (var i = 0; i < 192; i++) {
        if (t > t1) {
            break;
        }
        let p = dir * t;
        let dd = mp_cu_shape(p, c, 3., .1);
        let d = dd.x;
        if (dd.y > .002 && fine == 0) {
            fine = 8;
            t -= dt * .875;
            continue;
        }
        let h = select(dt, dt * .125, fine > 0);
        if (dd.y <= .002 && fine > 0) {
            fine--;
        }
        if (dd.y > .002) {
            fine = 8;
        }
        if (d > .002) {
            let hy = clamp((p.y - c.base) / c.depth, 0., 1.);
            // Probes towards the sun at distances varied per pixel (fixed
            // ones draw rings where the cloud's thickness crosses them).
            let pj = .7 + .6 * fract(j * 7.13 + f32(i) * .618);
            let s1 = mp_cu_shape(p + l * (.035 * pj), c, 1., 0.);
            let s2 = mp_cu_shape(p + l * (.11 * pj), c, 1., 0.);
            let od = (s1.x * .035 + s2.x * .075 + mp_cu_shape(p + l * (.3 * pj), c, 0., 0.).x * .19) * pj * sigma;
            // Three orders of scattering: each less dimmed, a little weaker
            // and less forward (shadowed sides stay grey-white, not dark).
            var sun_l = 0.;
            var a = 1.;
            var b = 1.;
            for (var k = 0; k < 3; k++) {
                sun_l += b * mix(mp_cu_hg(mu, .6 * b), mp_cu_hg(mu, -.2 * b), .3) * exp(-a * od);
                a *= .18;
                b *= .6;
            }
            // Sky light from above, dimmer towards the base; the sunlit
            // ground's bounce from below.
            let skyl = amb * mix(lk.z, 1., hy) + sun_col * .08 * (1. - hy);
            // The billows' relief: the slope of the big billows' surface
            // field towards the sun (between the first two probes) says
            // which way the skin faces here (falling: towards the sun, lit;
            // rising: away, in the billow's own shade, which takes the
            // sky's blue): broad, soft shading. The step from here to the
            // first probe adds the fine billows: their creases (cut in
            // here, not in the probe's coarser view) fall into shade, their
            // bumps catch the light.
            let rl = mix(1., .15 + 1.5 * saturate(.5 + ((dd.z - s1.z) * 5. + (s1.z - s2.z) * 6.7) * c.depth / pj), relief);
            let ext = exp(-d * sigma * h);
            let w = tr * (1. - ext);
            acc += w * (sun_col * sun_l * (1. - lk.w * exp(-od * 1.5)) * .75 * rl + skyl * (1. - relief * vec3f(.4, .28, 0.))) * gain;
            th += w * t;
            tr *= ext;
            if (tr < .01) {
                break;
            }
        }
        t += h;
    }
    let alpha = 1. - tr;
    if (alpha < 1e-4) {
        return col;
    }
    // The air between: far clouds melt into the horizon's haze.
    // (The clouds' haze record, 8.w: 0.3 takes half a cloud's light 14 km
    // away; the fade band, 8.xy, thins them out over the last degrees.)
    // The air puts its own light in for what it takes, but less than the
    // whole sky's behind (the cloud stands in front of most of that air):
    // far heaps are greyer than near ones, not only paler.
    let hzr = kit_data[8];
    let air = exp(-th / alpha * max(hzr.w, 0.) * .165);
    return mix(col, acc / alpha * air + col * (.7 - .7 * air), alpha * smoothstep(hzr.x, hzr.y, dir.y));
}
