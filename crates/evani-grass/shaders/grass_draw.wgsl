// evani-grass draws, inside the forward pass: the ground carpet under each
// patch, then the blades of each LOD bucket (one indirect draw each), with
// the scene's light and the game's fog slot (spliced in after this file).

struct View {
    view_proj: mat4x4<f32>,
    // eye (world), segments of this bucket's blades
    eye: vec4<f32>,
    // direction towards the sun, translucency
    sun: vec4<f32>,
    // sun colour times intensity, specular strength
    sun_color: vec4<f32>,
    // ambient, wetness
    ambient: vec4<f32>,
    // fog colour, max distance
    fog: vec4<f32>,
    // rounding, root occlusion, wet darkening, wet gloss
    misc: vec4<f32>,
    // the ground round the patches, carpet on
    ground: vec4<f32>,
    // time, bucket, full-density distance, pixels per metre at 1 m
    extra: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> sim: Sim;

struct BladeIn {
    @builtin(vertex_index) vi: u32,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
    @location(2) c: vec4<f32>,
    @location(3) d: vec4<f32>,
    @location(4) e: vec4<u32>,
};

struct BladeOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    // the blade's face normal (towards its facing)
    @location(1) n: vec3<f32>,
    // across the blade
    @location(2) side: vec3<f32>,
    // x across (-1..1; a tiller's fan: metres from its middle), y along
    // (0..1)
    @location(3) uv: vec2<f32>,
    // root colour, tip colour, flags
    @location(4) @interpolate(flat) cols: vec3<u32>,
    // ear start (0: none), occlusion, length, kind
    @location(5) @interpolate(flat) info: vec4<f32>,
    // the tuft's shade on this blade (-0.5 its sunny flank .. 1 its lee;
    // 0 in an even sward), 1 + its rosette's kind (0..3) for a weed's leaf
    @location(6) @interpolate(flat) lit: vec2<f32>,
    // the blade's own two random numbers, the height of its foot (world)
    @location(7) @interpolate(flat) rb: vec3<f32>,
    // a fine sward's light and rank growth where the blade stands
    // ([`sward_far`]); the breadth of a strip leaves are cut out of (m: over
    // 0 a tiller's fan at its top, under 0 a weed's leaf, 0 a plain blade)
    // and where along it its last row lies
    @location(8) @interpolate(flat) far: vec4<f32>,
};

// A weed's leaf, cut out of its strip (the strip is the leaf's full breadth
// to its last row, then draws in to the tip): the share of the breadth the
// leaf fills at `t` along it (0 root, 1 tip): a thin stalk widening into the
// blade, round-shouldered, widest two fifths along, drawn in to a point.
// `segs` are the strip's segments, `r` the leaf's own random number.
fn leaf_outline(t: f32, segs: f32, r: f32) -> f32 {
    // (Each leaf its own: widest a third to half way along, round-tipped
    // or drawn out to a point.)
    let m = 0.3 + 0.22 * r;
    let bq = (t - m) / (1.0 - m);
    var shape = mix(0.1 + 0.08 * r, 1.0, smoothstep(0.04, m - 0.02, t));
    if (t > m) {
        shape = pow(clamp(1.0 - bq * bq, 0.0, 1.0), 0.45 + 0.6 * fract(r * 7.3));
    }
    let t1 = leaf_row(max(segs - 1.0, 0.0) / max(segs, 1.0));
    return min(shape, 0.97 * (1.0 - t) / max(1.0 - t1, 1e-3));
}

// Where along a leaf its strip's row `q` (0 root .. 1 tip) lies: the rows
// crowd a little towards the tip, so the strip is the leaf's full breadth
// most of the way and bends evenly along it.
fn leaf_row(q: f32) -> f32 {
    return 1.0 - pow(1.0 - q, 1.8);
}

// The shade a weed's rosette casts on the ground and the grass beside it (a
// kind's `weeds`, `share`): 0 in the open .. 1 under its leaves and close by
// on the side away from the sun.
fn weed_lee(xz: vec2<f32>, share: f32, pl: f32) -> f32 {
    let l = view.sun.xyz;
    let ll = length(l.xz);
    let lh = l.xz / max(ll, 1e-4);
    // (A plant, the kind's `plants`, stands a hand high: a longer shade.)
    let wd = weed_at(xz + lh * (mix(0.05, 0.13, pl) * ll / max(l.y, 0.2)), share, pl);
    if (wd.z <= 0.0) {
        return 0.0;
    }
    return 1.0 - smoothstep(wd.z * 0.45, wd.z, length(wd.xy));
}

// A fine sward's light and rank growth at `xz`, as a pixel sees it that
// covers `ax` of the ground along the line of sight (m, a vector) and
// `across` m across it: x how far its rises stand in their own lee (over 0)
// or face the sun (under 0), y how rank it grows (-0.5 grazed low and pale
// .. 0.5 rank and deep). Each of the six sizes of rise ([`rank_oct`]) is
// read at four points along the pixel's depth and shows while the pixels
// resolve it across the line of sight and are not many times deeper than it:
// far off, where a pixel is a finger wide and a stride deep, a hand-wide rise
// is a dash, and there is always a size the pixels resolve, on to the
// horizon. The blades (their vertex stage) and the carpet read the same.
fn sward_far(xz: vec2<f32>, ax: vec2<f32>, across: f32) -> vec2<f32> {
    let l = view.sun.xyz;
    let lh = l.xz / max(length(l.xz), 1e-4);
    let deep = length(ax);
    var slope = 0.0;
    var rank = 0.0;
    var f = RANK_F;
    for (var o = 0; o < 6; o += 1) {
        // (A rise the pixels squash to a line up the screen fades to its
        // mean: it would be a dash.)
        let vis = (1.0 - smoothstep(0.2, 0.5, across * f)) * (1.0 - smoothstep(0.8, 2.2, deep * f));
        if (vis > 0.002) {
            var a = 0.0;
            var b = 0.0;
            for (var i = 0; i < 4; i += 1) {
                let q = (xz + ax * (f32(i) * 0.25 - 0.375)) * f;
                let v = rank_oct(q, o);
                a += v;
                b += rank_oct(q + lh * 0.35, o) - v;
            }
            rank += (a * 0.25 - 0.5) * vis * select(0.8, 0.55, o < 2);
            slope += b * 0.25 * vis * select(0.2, 0.7 - 0.15 * f32(o), o < 2);
        }
        f *= 0.25;
    }
    return vec2<f32>(slope, rank);
}

// A fine sward's colour `c` under that light and growth (`t` from
// [`sward_far`], `k` the kind's `fine`): paler and yellower where it is
// grazed low, deeper where it grows rank, darker in a rise's lee.
fn far_tone(c: vec3<f32>, t: vec2<f32>, k: f32) -> vec3<f32> {
    return c * mix(vec3<f32>(1.0), mix(vec3<f32>(1.1, 1.06, 0.94), vec3<f32>(0.84, 0.93, 0.9), smoothstep(-0.3, 0.3, t.y)) * clamp(1.0 - 1.8 * t.x, 0.6, 1.4), k);
}

// The shade of the tuft nearest `xz` (a kind's `tuft`, `amount`): up to 1 on
// its side away from the sun, as far as its shadow reaches (longer under a
// low sun); down to -0.5 on the flank that faces the sun.
fn tuft_shade(xz: vec2<f32>, amount: f32, fine: f32) -> f32 {
    let l = view.sun.xyz;
    let ll = length(l.xz);
    let lh = l.xz / max(ll, 1e-4);
    let c = vec2<i32>(floor(xz / TUFT_CELL));
    var lee = 0.0;
    var sunny = 0.0;
    // Every tuft near enough to reach here (a smooth field: no seams
    // between one tuft's ground and the next).
    for (var j = -1; j <= 1; j += 1) {
        for (var i = -1; i <= 1; i += 1) {
            var tu = tuft_cell(c + vec2<i32>(i, j), xz);
            if (fine > 0.001) {
                // (A fine sward: tufts of every size, none in some cells.)
                tu = ftuft_cell(c + vec2<i32>(i, j), xz);
            }
            let rad = tuft_radius(tu.z);
            let toward = dot(tu.xy, lh);
            let across = length(tu.xy - lh * toward);
            let reach = min(rad * (0.9 + 0.5 * tu.z * ll / max(l.y, 0.12)), TUFT_CELL * 0.9);
            lee = max(lee, tu.z * smoothstep(rad * 0.15, rad * 0.7, toward) * (1.0 - smoothstep(rad * 0.4, rad * 0.9, across)) * (1.0 - smoothstep(reach * 0.55, reach, toward)));
            sunny = max(sunny, tu.z * smoothstep(rad * 0.1, rad * 0.7, -toward) * (1.0 - smoothstep(rad * 0.5, rad, length(tu.xy))));
        }
    }
    return (lee - 0.5 * sunny * (1.0 - lee)) * amount * step(1e-4, ll);
}

// Width along a blade (t 0 root, 1 tip): a plain blade tapers to a point;
// a wheat stalk stays thin, then the ear swells, holds and tapers into the
// awns.
fn width_at(t: f32, w: f32, ear0: f32, earw: f32, fine: f32) -> f32 {
    if (ear0 <= 0.0) {
        // (A fine sward's blade keeps its breadth to half way, then draws in
        // to a point.)
        return w * mix(pow(max(1.0 - t, 0.0), 0.55), (0.7 + 0.3 * smoothstep(0.0, 0.35, t)) * sqrt(max(1.0 - t, 0.0)), fine);
    }
    if (t < ear0) {
        return w * (1.0 - 0.25 * t);
    }
    let q = (t - ear0) / max(1.0 - ear0, 1e-3);
    return mix(w * 0.75, earw, smoothstep(0.0, 0.2, q)) * (1.0 - 0.94 * smoothstep(0.55, 1.0, q));
}

// The voxel style (the field's `voxel`): a blade is a straight square
// column on the voxel grid, drawn as the two faces turned to the eye and its
// flat top in one strip of 9 vertices (a bucket of 4 or more segments): the
// sides on the eye's x and z, then the top (its first triangle a sliver on
// the far side, hidden behind the box). A bucket of fewer segments draws the
// top alone; vertices past the last repeat it (nothing drawn). Never thinner
// than about a pixel, as a blade.
fn vs_voxel(in: BladeIn, segs: u32) -> BladeOut {
    let p0 = in.a.xyz;
    let len = in.d.y;
    let pxm = length(view.eye.xyz - p0) / max(view.extra.w, 1.0);
    let h = max(0.5 * in.a.w, 0.45 * pxm);
    let sx = select(-1.0, 1.0, view.eye.x > p0.x);
    let sz = select(-1.0, 1.0, view.eye.z > p0.z);
    // Corners: A and C the far ends of the two faces seen, N between them,
    // F opposite N.
    let ca = vec2<f32>(sx, -sz) * h;
    let cn = vec2<f32>(sx, sz) * h;
    let cc = vec2<f32>(-sx, sz) * h;
    let cf = vec2<f32>(-sx, -sz) * h;
    var k = in.vi;
    var corner = cn;
    var top = 1.0;
    if (segs >= 4u) {
        k = min(k, 8u);
        switch k {
            case 0u: { corner = ca; top = 0.0; }
            case 1u: { corner = ca; }
            case 2u: { corner = cn; top = 0.0; }
            case 3u: { corner = cn; }
            case 4u: { corner = cc; top = 0.0; }
            case 5u: { corner = cc; }
            case 6u: { corner = cf; }
            case 7u: { corner = cn; }
            default: { corner = ca; }
        }
    } else {
        k = min(k, 3u);
        switch k {
            case 0u: { corner = cc; }
            case 1u: { corner = cf; }
            case 2u: { corner = cn; }
            default: { corner = ca; }
        }
    }
    let pos = p0 + vec3<f32>(corner.x, len * top, corner.y);
    var o: BladeOut;
    o.pos = view.view_proj * vec4<f32>(pos, 1.0);
    o.world = pos;
    o.n = vec3<f32>(0.0, 1.0, 0.0);
    o.side = vec3<f32>(1.0, 0.0, 0.0);
    o.uv = vec2<f32>(0.0, top);
    o.cols = in.e.xyz;
    o.info = vec4<f32>(0.0, in.d.w, len, f32((in.e.z >> 24u) & 3u));
    o.lit = vec2<f32>(0.0);
    o.rb = vec3<f32>(unit_f(hash_u(in.e.w ^ 912367u)), unit_f(hash_u(in.e.w ^ 40291u)), p0.y);
    o.far = vec4<f32>(0.0);
    return o;
}

// A voxel column's pixel: flat-shaded by its face (the top in the sun, the
// sides by how they turn to it), its own green from its foot's shade to its
// top's light, a little darker deeper in the sward and a soft sheen on the
// top under the sun.
fn fs_voxel(in: BladeOut) -> vec4<f32> {
    var n = normalize(cross(dpdx(in.world), dpdy(in.world)) + vec3<f32>(0.0, 1e-7, 0.0));
    let v = normalize(view.eye.xyz - in.world);
    if (dot(n, v) < 0.0) {
        n = -n;
    }
    let t = clamp(in.uv.y, 0.0, 1.0);
    let root = unpack_rgb(in.cols.x);
    let tip = unpack_rgb(in.cols.y);
    let up = smoothstep(0.6, 0.9, n.y);
    // (A side runs from its root's green to its tip's; the top is the tip.)
    let alb = mix(mix(root, tip, smoothstep(0.0, 1.0, t)), tip * 1.06, up);
    let l = view.sun.xyz;
    let lc = view.sun_color.rgb;
    let ndl = max(dot(n, l), 0.0);
    // The sward's own shade: the foot of a column stands in its
    // neighbours' shadow, a short one (`occ`) deeper in it.
    let occ = clamp(in.info.y, 0.25, 1.0);
    let ao = mix(1.0 - view.misc.y, 1.0, smoothstep(0.0, 0.95, t)) * mix(0.75, 1.0, occ);
    let sun_ao = mix(0.3, 1.0, smoothstep(0.1, 0.95, t)) * mix(0.6, 1.0, occ);
    // (The sides take a little less of the sky and the sun than the tops:
    // a soft volume, the tops lightest, the sides never black.)
    let sky = view.ambient.rgb * (0.72 + 0.28 * n.y);
    let side_k = mix(0.82, 1.0, up);
    // (A side turned from the sun still gets light back off the sward.)
    let bounce = alb * vec3<f32>(0.5, 0.62, 0.3) * lc * 0.14 * (1.0 - up);
    let hv = normalize(l + v);
    let spec = pow(max(dot(n, hv), 0.0), 24.0) * 0.08 * view.sun_color.w * up * ndl;
    var c = alb * (sky * ao + lc * ndl * sun_ao * ao * side_k) + bounce * ao + lc * spec;
    // Far off the blocks hand over to the sward as one surface (the carpet's
    // own colour and light), so no line shows where they end.
    let kd = sim.kinds[min(u32(in.info.w), 3u)];
    let dist = length(view.eye.xyz - in.world);
    let ff = smoothstep(view.fog.w * 0.2, view.fog.w * 0.75, dist);
    c = mix(c, sward_light(sward_albedo(kd, in.world.xz), in.world, kd.leaf.z - 1.0), ff);
    return vec4<f32>(fogged(c, in.world), 1.0);
}

@vertex
fn vs_blade(in: BladeIn) -> BladeOut {
    let segs = max(u32(view.eye.w), 1u);
    if (sim.stamps_n.y > 0.0) {
        return vs_voxel(in, segs);
    }
    let last = 2u * segs;
    let v = min(in.vi, last);
    let row = v / 2u;
    var u = select(-1.0, 1.0, (v & 1u) == 1u);
    let ear0 = f32(in.e.z & 255u) / 255.0;
    let earw = in.a.w * f32((in.e.z >> 8u) & 255u) * 0.25;
    // Only bits 24 and 25 carry the kind. Bit 26 marks a dry tip.
    let kind = (in.e.z >> 24u) & 3u;
    let kb = sim.kinds[kind];
    let panicle = ear0 > 0.0 && kb.ear.x <= 0.0 && kb.ear.y > 0.0;
    let rb = vec2<f32>(unit_f(hash_u(in.e.w ^ 912367u)), unit_f(hash_u(in.e.w ^ 40291u)));
    // Rows packed towards the tip, where the blade bends most; a wheat
    // stalk keeps half its rows for the ear.
    var t = pow(f32(row) / f32(segs), 0.75);
    // (A weed's wide leaf keeps its own facing.)
    let leaf = ((in.e.z >> 18u) & 1u) == 1u;
    // (A fine sward's tiller: its leaves are cut out of its strip, a fan;
    // with one segment it is drawn as a single blade.)
    let tiller = ((in.e.z >> 21u) & 1u) == 1u;
    let fan = tiller && segs >= 2u;
    if (leaf || fan) {
        t = leaf_row(f32(row) / f32(segs));
    }
    if (ear0 > 0.0 && segs >= 3u) {
        // A three-segment spray needs a row inside the head. Otherwise
        // only the narrow stalk and the tip are sampled and its spikelets
        // collapse to a line. Keep the same vertex and triangle budget.
        let ne = clamp(segs / 2u, select(1u, 2u, panicle), 4u);
        let ns = segs - ne;
        if (row <= ns) {
            t = ear0 * pow(f32(row) / f32(ns), 0.9);
        } else {
            var q = f32(row - ns) / f32(ne);
            if (panicle) {
                // Spread the lower branches first, varying the shoulder
                // along the head while keeping both ends fixed.
                q -= q * (1.0 - q) * (0.12 + 0.5 * rb.x);
            }
            t = ear0 + (1.0 - ear0) * q;
        }
    }
    if (v == last) {
        t = 1.0;
        u = 0.0;
    }
    let p0 = in.a.xyz;
    let p1 = p0 + in.b.xyz;
    let p2 = p0 + in.c.xyz;
    let p3 = p0 + in.d.xyz;
    let mt = 1.0 - t;
    var pos = mt * mt * mt * p0 + 3.0 * mt * mt * t * p1 + 3.0 * mt * t * t * p2 + t * t * t * p3;
    let dp = 3.0 * mt * mt * (p1 - p0) + 6.0 * mt * t * (p2 - p1) + 3.0 * t * t * (p3 - p2);
    let tan = normalize(dp + vec3<f32>(0.0, 1e-6, 0.0));
    let fine = kb.look.x;
    // A fine sward's blades twist along their length, each its own way.
    let yaw = in.c.w + (rb.x - 0.5) * 3.2 * fine * t * select(1.0, 0.0, leaf) * select(1.0, 0.25, fan);
    var side = vec3<f32>(cos(yaw), 0.0, -sin(yaw));
    let lawn_fan = fan && kind == 1u;
    if (lawn_fan || (panicle && t >= ear0)) {
        // Carry the spray across the curved stem. A horizontal strip shears
        // its outer leaves along the stem as the tip bends over. Keep some
        // of the original axis so even a flattened spray has a stable frame.
        side = normalize(side - tan * (0.8 * dot(side, tan)));
    }
    // Blades seen edge-on turn part way towards the eye, so they never thin
    // to nothing (they still read as flat strips from the side).
    let to_eye = view.eye.xyz - pos;
    let vdir = to_eye / max(length(to_eye), 1e-4);
    let n0 = normalize(cross(side, tan) + vec3<f32>(1e-6, 0.0, 0.0));
    let edge = 1.0 - abs(dot(n0, vdir));
    let want = cross(tan, vdir);
    let wl = length(want);
    if (wl > 1e-4 && !leaf) {
        let wn = want / wl;
        let facing = dot(wn, side);
        let ws = select(wn, -wn, facing < 0.0);
        // A cut-out fan has several distinct leaves. Ease its camera turn
        // through zero at grazing angles so they never flip across the stem
        // when the eye passes it, or adjacent rows face opposite ways.
        let turn = select(0.55, 0.36 * smoothstep(0.0, 0.24, abs(facing)), lawn_fan);
        side = normalize(mix(side, ws, edge * edge * turn));
    }
    // Blue grama turns almost perpendicular at the collar. Keep the
    // stalk intact and transport the head across the final strip rows.
    if (panicle && kb.swath.z > 1.5 && t > ear0 && segs >= 3u) {
        let q = (t - ear0) / max(1.0 - ear0, 0.001);
        let axis = normalize(vec3<f32>(cos(yaw), 0.16 + 0.28 * rb.y, -sin(yaw)));
        pos += (axis - tan * (0.76 + 0.22 * q)) * length(in.d.xyz) * (t - ear0);
        side = vec3<f32>(0.0, 1.0, 0.0);
    }
    let n = normalize(cross(side, tan) + vec3<f32>(1e-6, 0.0, 0.0));
    // Never thinner than about a pixel at the root: thinner blades shimmer
    // (far blades are already fewer and wider, and fade to the sward's
    // colour).
    // (A fine sward's far blades go thinner still and melt into its
    // carpet.)
    let wmin = mix(0.85, 0.7, fine) * length(view.eye.xyz - p0) / max(view.extra.w, 1.0);
    let spread = select(1.0, 0.78 + 0.44 * rb.y, panicle);
    var w = width_at(t, max(select(in.a.w, min(in.a.w, kb.shape.z * 1.3), tiller), wmin), ear0, max(earw * spread, wmin * 1.3), fine);
    if (tiller && !fan && kb.far.z > 0.001) {
        // (The kind's `tangle`: a far tiller, one triangle, is as broad at
        // its foot as the spray it stands for, so the sward's cover does not
        // drop where the sprays end.)
        w = mix(w, width_at(t, min(max(in.a.w, wmin * 3.0), kb.shape.z * 9.0) * 0.9, 0.0, 0.0, fine), kb.far.z);
    }
    var strip = 0.0;
    if (leaf) {
        w = max(in.a.w, wmin * 1.6);
        strip = -w;
    }
    if (fan) {
        strip = max(in.a.w, wmin * 3.0);
        w = strip * (0.3 + 0.7 * t);
    }
    pos += side * (u * 0.5 * w);
    pos.y = max(pos.y, p0.y + 0.002 * t);
    // A tussocky sward: the blade stands in its tuft's shade or on its
    // sunny flank (the blade's own kind: bits 24 and 25).
    let tuft = kb.more.z;
    var shade = 0.0;
    if (tuft > 0.001) {
        let spacing = crown_spacing(kind, kb, sim.stamps_n.y);
        shade = tuft_shade(p0.xz / spacing, tuft, fine);
    }
    // (And the grass beside a weed's rosette stands in its shade.)
    if (kb.more.w > 0.001 && !leaf) {
        shade = max(shade, 0.75 * weed_lee(p0.xz, kb.more.w, kb.edge.z));
    }
    var o: BladeOut;
    // (The kind's `lee`: how deep that shade is.)
    o.lit = vec2<f32>(shade * kb.far.y, select(0.0, 1.0 + f32((in.e.z >> 19u) & 3u), leaf));
    o.rb = vec3<f32>(rb, p0.y);
    o.far = vec4<f32>(0.0, 0.0, strip, leaf_row(f32(segs - 1u) / f32(segs)));
    if (fine > 0.001) {
        let te = p0 - view.eye.xyz;
        let d0 = max(length(te), 1e-3);
        let across = d0 / max(view.extra.w, 1.0);
        let sf = sward_far(p0.xz, te.xz / max(length(te.xz), 1e-3) * (across / clamp(-te.y / d0, 0.03, 1.0)), across);
        o.far = vec4<f32>(sf, o.far.zw);
    }
    o.pos = view.view_proj * vec4<f32>(pos, 1.0);
    o.world = pos;
    o.n = n;
    o.side = side;
    o.uv = vec2<f32>(select(u, u * 0.5 * w, fan), t);
    o.cols = in.e.xyz;
    o.info = vec4<f32>(ear0, in.d.w, in.b.w, f32(kind));
    return o;
}

fn fogged(c: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let dist = length(world - view.eye.xyz);
    let f = clamp(slot_fog(dist, world.y), 0.0, 1.0);
    return mix(c, view.fog.rgb, f);
}

// The sward of a kind seen from far off: its blades' colour from above,
// sun-bleached patches, and the gust waves sweeping it (the same field
// the blades bend in: brighter where the wind lays it over).
fn sward_albedo(kd: Kind, xz: vec2<f32>) -> vec3<f32> {
    let dry = clamp(kd.tip.w * dry_at(xz) * 1.5, 0.0, 1.0);
    let wdir = sim.wind.xy;
    let gn = vnoise(vec2<f32>(dot(xz, wdir) - view.extra.x * sim.wind2.x, dot(xz, vec2<f32>(-wdir.y, wdir.x)) * 0.55) / max(sim.wind2.y, 0.5));
    let wave = smoothstep(0.3, 0.85, gn) * min(sim.wind.w, 1.5);
    return mix(mix(kd.root.rgb, kd.tip.rgb, 0.72), kd.dry.rgb, dry * 0.8) * (0.9 + 0.14 * wave) * swathe_k(kd, xz, wdir);
}

// A sward of upright blades seen from far off, as one surface: the blades
// facing the eye are lit by a low sun when it is behind the eye and glow
// through when the eye looks towards it, the tops by a high sun. The far
// blades hand over to exactly this, and the carpet takes it on beyond
// them, so no line shows where the blades end. `gl` is the light its leaves
// let through from the side and behind over the field's own (a kind's `glow`
// less 1): the mean of what the blades facing the eye show.
fn sward_light(alb: vec3<f32>, world: vec3<f32>, gl: f32) -> vec3<f32> {
    let v = normalize(view.eye.xyz - world);
    let l = view.sun.xyz;
    let lc = view.sun_color.rgb;
    let vh = normalize(vec3<f32>(v.x, 0.0, v.z) + vec3<f32>(1e-5, 0.0, 0.0));
    let face = dot(vh, vec3<f32>(l.x, 0.0, l.z));
    let side = clamp((face + 0.3) / 1.3, 0.0, 1.0);
    let diff = mix(side, max(l.y, 0.0), clamp(l.y * 1.2, 0.25, 0.8));
    let trans = pow(max(0.0, dot(-v, l)), 3.0) * 0.5 * view.sun.w * (1.0 + gl) + max(0.0, -face) * 0.3 * (1.0 - view.sun.w) + 0.12 * gl * (length(l.xz) - face);
    let sky = view.ambient.rgb * 0.92;
    return alb * (sky * 0.85 + lc * diff * 0.8) + alb * vec3<f32>(1.45, 1.55, 0.5) * lc * trans * 0.6;
}

// ---- a fine sward (a kind's `fine`) -----------------------------------------
// Fibres lying one way in the undergrowth: strokes `wide` m across and about
// `lng` m lng along `d`, over ground `q`; `gx` and `gy` are the ground one
// pixel covers across and down the screen. Returns how much of the pixel
// they cover (x), the stroke's own random number (y) and how well the pixels
// resolve them (z): strokes finer than the pixels across their width fade to
// their average, so the carpet never shimmers and thins smoothly with
// distance.
fn fibre(q: vec2<f32>, d: vec2<f32>, wide: f32, lng: f32, th: f32, gx: vec2<f32>, gy: vec2<f32>) -> vec3<f32> {
    let w = vec2<f32>(-d.y, d.x);
    let fw = max(abs(dot(gx, w)), abs(dot(gy, w))) / wide;
    let fl = max(abs(dot(gx, d)), abs(dot(gy, d))) / lng;
    let see = (1.0 - smoothstep(0.35, 0.95, fw)) * (1.0 - smoothstep(0.6, 1.6, fl));
    let cov = 1.0 - smoothstep(0.1, 0.9, th + 0.06);
    if (see <= 0.002) {
        return vec3<f32>(cov, 0.5, 0.0);
    }
    let p = vec2<f32>(dot(q, w) / wide, dot(q, d) / lng);
    let r = lattice(vec2<i32>(floor(p + 0.5)));
    return vec3<f32>(mix(cov, smoothstep(th, th + 0.12, vnoise(p)), see), mix(0.5, r, see), see);
}

// A fine sward's even colour from far off (its standing leaves, too far to
// tell apart).
fn fine_even(kd: Kind) -> vec3<f32> {
    let lo = mix(kd.root.rgb, kd.tip.rgb, 0.3);
    let dryness = clamp(0.06 + kd.tip.w * 0.8, 0.0, 0.6);
    return mix(mix(lo, kd.tip.rgb, 0.62), kd.dry.rgb, dryness * 0.75) * 0.84;
}

// Where a fine sward's pile of standing leaves stands in clumps (0 a gap
// between them .. 1 a clump's heart): clumps a few fingers across, some run
// together.
fn pile_clump(p: vec2<f32>) -> f32 {
    return vnoise(p * 17.0 + vec2<f32>(11.0, 5.0));
}

// How far towards the eye the sward hides open soil behind it, seen from
// `vy` (the sine of the eye's height angle over the ground): the sward's
// edge stands about a third of the kind's height over the soil.
fn hide_len(kd: Kind, vy: f32) -> f32 {
    return 0.35 * kd.shape.x * sqrt(max(1.0 - vy * vy, 1e-4)) / max(vy, 0.03);
}

// How much of open soil shows at `xz` (`on` its open-soil reading there,
// `th` the reading that is open): none where the sward stands `back` nearer
// the eye (it hides the soil behind it).
fn open_seen(xz: vec2<f32>, on: f32, th: f32, back: vec2<f32>) -> f32 {
    return smoothstep(th, th + 0.045, on) * smoothstep(th - 0.02, th + 0.03, open_n(xz - back));
}

// How far `xz` lies inside a weed's rosette (a kind's `weeds`, `share`): 0
// outside .. 1 at its heart.
fn weed_in(xz: vec2<f32>, share: f32, pl: f32) -> f32 {
    let wd = weed_at(xz, share, pl);
    if (wd.z <= 0.0) {
        return 0.0;
    }
    return 1.0 - smoothstep(wd.z * 0.5, wd.z, length(wd.xy));
}

// A weed's leaf green against the kind's tip colour: deeper, less yellow.
fn weed_green(kd: Kind) -> vec3<f32> {
    return kd.tip.rgb * kd.weed.rgb * vec3<f32>(1.0, 1.0, 1.0345);
}

// The standing leaves of a fine sward's undergrowth, drawn in the carpet
// itself (no triangles), at one size: every cell of a grid roots one short
// upright leaf, and the eye's ray to this ground pixel is walked back
// towards the eye over the ground it passed above, meeting the leaves that
// stand in its way, the nearest the eye first. `sc` is the size (1: single
// leaves; 2, 4, 8 and on: the bunches, tufts and clumps the eye makes of
// them from further off, each as broad again, a little taller and less
// different from its neighbours) and `lvl` its number (log2 of `sc`); `fa`
// is the ground one pixel covers across the line of sight (the leaves' edges
// are softened over it). At a low angle the ray passes over more leaves than
// the walk has steps: there the pile is drawn as low as the walk reaches
// (the same leaves, in proportion), so the eye meets their lit tips and the
// shade between them, as it does from a standing height. Returns their
// colour times their cover (rgb) and their cover (a).
// Short turf interlocks at the stolons. Its thatch remains visible between
// clipped tips without the deep shadows of an uncut tussock.
fn close_cut(kd: Kind) -> f32 {
    return (1.0 - smoothstep(0.025, 0.09, kd.shape.x)) * (1.0 - smoothstep(0.0, 0.04, kd.ear.z));
}

fn pile(xz: vec2<f32>, fa: f32, kd: Kind, vy: f32, sc: f32, lvl: f32) -> vec4<f32> {
    let to = xz - view.eye.xz;
    let d = to / max(length(to), 1e-3);
    let w = vec2<f32>(-d.y, d.x);
    // How far the ray climbs for each metre back towards the eye.
    let rise = max(vy / sqrt(max(1.0 - vy * vy, 1e-4)), 1e-3);
    let w0 = max(kd.shape.z * 0.8, 0.001) * sc;
    let g = w0 * 1.45;
    let tuft = kd.more.z;
    let tall = mix(1.0, 2.25, tuft);
    let h0 = min(kd.shape.x * 0.65 * min(1.0 + 0.2 * lvl, 2.0), 18.0 * g * rise / tall);
    let reach = h0 * tall / rise;
    // (Bunches differ less from each other than leaves do.)
    let own = pow(0.68, lvl);
    // (The kind's `calm`: bunches seen from far off stand closer and more
    // alike, so the far sward is a soft surface, not grain.)
    let ck = kd.grow.w * smoothstep(1.0, 5.0, lvl);
    let lo = mix(kd.root.rgb, kd.tip.rgb, 0.3);
    let dryness = clamp(0.06 + kd.tip.w * 0.8, 0.0, 0.6);
    // The ground one pixel covers along the line of sight: tufts and
    // openings finer than it are their average.
    let fd = fa / max(vy, 0.02);
    // (They lean a little with the spray they stand in, and each its own
    // way much more: a tangle, not a combed pile.)
    let sp = dot(spray_dir(xz), w) * 0.3 * own * own;
    // In a tussocky sward the leaves stand tall and close in a tuft, short
    // and thin between the tufts; none stand on open soil; in a weed's
    // rosette they are its broad leaves. (All read at the pixel and at the
    // walk's far end: a leaf takes its share of the two.)
    var tp = vec2<f32>(0.5);
    if (tuft > 0.001) {
        tp = mix(vec2<f32>(ftuft_at(xz).w, ftuft_at(xz - d * reach).w), vec2<f32>(0.22), smoothstep(0.1, 0.42, fd));
    }
    // (A few sprigs stand on the open soil itself.)
    var op = vec2<f32>(0.0);
    if (kd.ear.z > 0.001) {
        let th = open_th(kd.ear.z);
        let back = d * hide_len(kd, vy);
        let p1 = xz - d * reach;
        op = 0.9 * vec2<f32>(open_seen(xz, open_n(xz), th, back), open_seen(p1, open_n(p1), th, back)) * (1.0 - smoothstep(0.06, 0.4, fd));
    }
    var wp = vec2<f32>(0.0);
    if (kd.more.w > 0.001) {
        wp = vec2<f32>(weed_in(xz, kd.more.w, kd.edge.z), weed_in(xz - d * reach, kd.more.w, kd.edge.z)) * (1.0 - smoothstep(0.08, 0.36, fd));
    }
    let weedc = weed_green(kd);
    let n = i32(clamp(ceil(reach / g), 1.0, 18.0));
    let stp = reach / f32(n);
    // (A clump of the pile is a few leaves across and as deep: seen at a low
    // angle it is a pixel or less up the screen and many across, a dash. It
    // shows while it stands a pixel or two tall; past that its gaps are
    // leaves missing one by one, a grain, not a stroke.)
    let cut = close_cut(kd);
    let csee = (1.0 - 0.92 * cut) * smoothstep(0.7, 2.4, sc * vy / (17.0 * max(fa, 1e-5)));
    // A mower shears the tips across the same plane. Short shoots keep
    // much of their width at the cut and overlap the thatch beneath.
    let taper = mix(0.6, 0.21, cut);
    let min_height = mix(0.3, 0.76, cut);
    let salt = u32(lvl) * 7919u;
    var col = vec3<f32>(0.0);
    var acc = 0.0;
    // From the eye's side to the pixel: the nearest leaf first. (A fixed
    // count with no early way out: steps past the pixel add nothing.)
    for (var i = 0; i < 19; i += 1) {
        let k = f32(n - i);
        let p = xz - d * (stp * max(k, 0.0));
        // (The pile stands in clumps a few leaves across, tall in their
        // hearts; in the gaps between them few leaves stand and the thatch
        // shows, in their shade.)
        let clump = mix(0.43, pile_clump(p / sc), csee);
        for (var j = 0; j < 3; j += 1) {
            let cell = vec2<i32>(floor((p + w * (g * f32(j - 1))) / g));
            let h1 = hash_u((u32(cell.x) * 1664525u) ^ hash_u(u32(cell.y) + 3266489917u + salt));
            let h2 = hash_u(h1);
            let h3 = hash_u(h2);
            let rel = (vec2<f32>(cell) + vec2<f32>(unit_f(h1), unit_f(h2))) * g - xz;
            // The leaf's root lies `s` m towards the eye; the ray passes
            // `z` m over it.
            let s = -dot(rel, d);
            let z = s * rise;
            let along = clamp(s / max(reach, 1e-4), 0.0, 1.0);
            let tpl = mix(tp.x, tp.y, along);
            let r4 = f32(h3 & 255u) / 255.0;
            let r5 = f32((h3 >> 8u) & 255u) / 255.0;
            let r6 = f32((h2 >> 3u) & 255u) / 255.0;
            let r7 = f32((h1 >> 22u) & 255u) / 255.0;
            // (A weed's leaf: broad, low and round-tipped, among the grass.)
            let weed = step(1.0 - 0.8 * mix(wp.x, wp.y, along), f32((h3 >> 16u) & 255u) / 255.0);
            let gone = max(max(mix(op.x, op.y, along), 0.55 * (1.0 - min(tpl * 1.5, 1.0)) * tuft), 0.92 * (1.0 - ck) * (1.0 - smoothstep(0.3, 0.5, clump))) * (1.0 - 0.7 * weed);
            let hb = h0 * mix(mix(1.0, 0.45 + 1.5 * min(tpl, 1.2), tuft) * mix(min_height, 1.0, unit_f(h3)) * (0.55 + 0.9 * clump), 0.5 + 0.5 * r4, weed);
            let t = clamp(z / hb, 0.0, 1.0);
            // It leans its own way and bends aside, and draws in to its tip.
            let u = dot(rel, w) + ((r4 - 0.5) * 1.5 + sp) * z + (r5 - 0.5) * 1.7 * z * t;
            let hit = step(0.0, k) * step(0.0, s) * step(z, hb) * (1.0 - step(0.98, acc)) * step(gone, r7);
            let a = clamp((0.5 * w0 * (0.6 + 0.8 * r6) * mix(1.0, 2.2, weed) * pow(1.0 - t, mix(taper, 0.22, weed)) - abs(u)) / max(fa, 1e-5) + 0.5, 0.0, 1.0) * hit;
            var c = mix(lo, kd.tip.rgb, mix(0.625, 0.25 + 0.75 * f32((h1 >> 5u) & 255u) / 255.0, own));
            c = mix(c, kd.dry.rgb * (0.8 + 0.4 * r5), step(1.0 - dryness * 0.6 * own, f32((h1 >> 14u) & 255u) / 255.0));
            c = mix(c, weedc * (0.8 + 0.4 * r5), weed);
            // In shade at the foot (deeper in a tuft); each leaf faces the
            // light its own way.
            c *= mix((mix(0.3, 0.22, min(tpl, 1.0) * tuft) + 0.72 * t) * mix(1.0, 0.62 + 0.76 * r6, own) * (0.82 + 0.4 * clump), 0.72, ck);
            col += (1.0 - acc) * a * c;
            acc += (1.0 - acc) * a;
        }
    }
    return vec4<f32>(col, acc);
}

// Where single leaves hand over to bunches: a size shows alone where its
// leaves are about a pixel and a half broad.
const PILE_LV: f32 = 0.5;

// The standing leaves of a fine sward's undergrowth as the eye sees them
// from any distance: the size of [`pile`] the pixels resolve, faded into the
// next as the eye draws away (each a pixel or two broad where it shows, so
// the sward is leaves, then bunches of leaves, from the feet to the far
// field, with no line where one size ends); too far to tell anything apart
// they are their even colour, hiding the ground at a low angle. From
// overhead they are dots among the matted fibres; from a standing eye a
// dense fine pile, in true parallax as the eye moves.
fn standing(world: vec3<f32>, gx: vec2<f32>, gy: vec2<f32>, kd: Kind, vy: f32) -> vec4<f32> {
    let to = world.xz - view.eye.xz;
    let d = to / max(length(to), 1e-3);
    let w = vec2<f32>(-d.y, d.x);
    let fa = max(abs(dot(gx, w)), abs(dot(gy, w)));
    let w0 = max(kd.shape.z * 0.8, 0.001);
    let lv = max(log2(max(fa / w0, 1e-6)) + PILE_LV, 0.0);
    let gone = smoothstep(10.0, 11.0, lv);
    var o = vec4<f32>(0.0);
    if (gone < 0.998) {
        let l0 = floor(min(lv, 11.0));
        let f = lv - l0;
        o = pile(world.xz, fa, kd, vy, exp2(l0), l0);
        if (f > 0.004) {
            o = mix(o, pile(world.xz, fa, kd, vy, exp2(l0 + 1.0), l0 + 1.0), f);
        }
    }
    if (gone > 0.002) {
        let rise = vy / sqrt(max(1.0 - vy * vy, 1e-4));
        let cover = 1.0 - exp(-0.8 * (kd.shape.x * 0.65 / 0.05) * (w0 / 0.005) / max(rise, 1e-3));
        o = mix(o, vec4<f32>(fine_even(kd) * cover, cover), gone);
    }
    return o;
}

// The undergrowth of a fine sward as the eye meets it from `vy` (the sine
// of its height angle over the ground): matted fibres in three sizes
// (bunches a thumb wide, tufts of a few leaves, single leaves), each lying
// three ways and bending, green from the kind's root to tip colour with dead
// straw among them, over the dark thatch that shows between; and the
// standing leaves ([`standing`]) over them. With `gx` and `gy` huge it is
// the sward's even colour from far off.
fn fine_albedo(world: vec3<f32>, gx: vec2<f32>, gy: vec2<f32>, kd: Kind, vy: f32, soil: vec4<f32>) -> vec3<f32> {
    let xz = world.xz;
    let cut = close_cut(kd);
    // Looking down, the eye sees between the fibres into the thatch; at a
    // low angle they hide it.
    let th = 0.55 + 0.16 * smoothstep(0.0, 0.6, vy);
    let dryness = clamp(0.06 + kd.tip.w * 0.8, 0.0, 0.6);
    let lo = mix(kd.root.rgb, kd.tip.rgb, 0.3);
    let mean = mix(mix(lo, kd.tip.rgb, 0.5), kd.dry.rgb * 0.95, dryness);
    // On clipped ground the gaps between fresh leaves still show green
    // shoots. Scale the matted fibres by cut height so a 15 mm green
    // does not carry the pasture's 26 cm long streaks.
    var col = mix(mix(kd.root.rgb, kd.dry.rgb, 0.25) * 0.28, lo * 0.82, cut);
    var wide = mix(0.032, clamp(kd.shape.z * 4.0, 0.009, 0.023), cut);
    var lng = mix(0.26, clamp(kd.shape.x * 2.5, 0.035, 0.115), cut);
    for (var j = 0; j < 3; j += 1) {
        let fj = f32(j);
        let wq = xz * (0.5 / lng) + vec2<f32>(fj * 19.7, 4.1);
        let q = xz + (vec2<f32>(vnoise(wq), vnoise(wq + vec2<f32>(37.0, 11.0))) - 0.5) * (lng * 0.9);
        for (var i = 0; i < 3; i += 1) {
            let a = f32(i) * 1.0472 + fj * 0.41 + 0.2;
            let f = fibre(q + vec2<f32>(f32(i) * 3.7, fj * 5.3), vec2<f32>(cos(a), sin(a)), wide, lng, th, gx, gy);
            var c = mix(lo, kd.tip.rgb, f.y);
            c = mix(c, kd.dry.rgb * (0.7 + 0.5 * fract(f.y * 13.7 + 0.37)), step(1.0 - dryness, fract(f.y * 5.3 + 0.11)));
            // (The thumb-wide bunches are soft shade more than leaves; the
            // undergrowth lies under the blades, in their shade.)
            col = mix(col, mix(mean, c, f.z * (0.45 + 0.275 * fj)) * (0.6 + 0.13 * fj), f.x);
        }
        wide *= 0.33;
        lng *= 0.6;
    }
    // (In the gaps between the pile's clumps the thatch lies in their
    // shade, while the pixels resolve them.)
    let fa = max(length(gx), length(gy));
    let near = 1.0 - smoothstep(0.012, 0.035, fa);
    col *= mix(1.0, 0.45 + 0.75 * smoothstep(0.25, 0.6, pile_clump(xz)), near * (1.0 - 0.92 * cut));
    col = mix(col, mean, 0.14 * cut);
    // (Open soil, `soil` rgb where its a is 1, lies under the standing
    // leaves: those on the eye's side of an opening hide its near edge.)
    col = mix(col, soil.rgb, soil.a);
    let st = standing(world, gx, gy, kd, vy);
    col = col * (1.0 - st.a) + st.rgb;
    // Dead stems lie matted across the pile here and there: long, thin and
    // pale, each bent its own way (seen while the pixels resolve them).
    let litter = near * (1.0 - cut);
    if (litter > 0.002) {
        let sw = xz * 2.3 + vec2<f32>(8.1, 2.7);
        let sq = xz + (vec2<f32>(vnoise(sw), vnoise(sw + vec2<f32>(37.0, 11.0))) - 0.5) * 0.16;
        for (var i = 0; i < 2; i += 1) {
            let a = f32(i) * 2.1 + 0.7;
            let f = fibre(sq + vec2<f32>(f32(i) * 7.1, 2.3), vec2<f32>(cos(a), sin(a)), 0.0034, 0.3, 0.8, gx, gy);
            col = mix(col, kd.dry.rgb * (0.7 + 0.5 * f.y), f.x * f.z * 0.8 * (1.0 - soil.a * 0.5) * (1.0 - cut));
        }
    }
    return col;
}

// A sward seen at a low angle (`vy` the sine of the eye's height angle over
// it) turns lighter and paler (a kind's `sheen`, `k`): the eye meets the lit
// tips and the sky's gloss on the leaves, not the shade between them. How
// much paler (less green) is the kind's `pale`, `p`: at 0 the far sward
// keeps the near grass's green and is only lighter.
fn sheen(c: vec3<f32>, vy: f32, k: f32, p: f32) -> vec3<f32> {
    let g = 1.0 - smoothstep(0.02, 0.36, vy);
    let lum = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    // (Paler, not bluer: the far sward keeps the near grass's hue.)
    return mix(c, vec3<f32>(lum), p * k * g * g) * (1.0 + 1.1 * k * pow(g, 1.5));
}

// The wheat ear: rows of grains in a chevron down the ear, a few awn
// lines running up off them.
fn ear_shade(q: f32, u: f32) -> vec2<f32> {
    let rows = 10.0;
    let g = fract(q * rows - abs(u) * 0.7);
    let grain = smoothstep(0.0, 0.22, g) * (1.0 - smoothstep(0.78, 1.0, g));
    let bulge = 1.0 - 0.35 * abs(u);
    let awn_line = 1.0 - smoothstep(0.0, 0.07, abs(fract(q * rows * 0.5 + abs(u) * 1.6) - 0.5));
    let awn = awn_line * smoothstep(0.55, 0.95, abs(u)) * smoothstep(0.25, 0.6, q);
    return vec2<f32>(mix(0.62, 1.12, grain) * bulge, awn);
}

// A loose, nodding panicle at `q` along it (0 at its foot) and `u` across
// its strip (-1..1), `r` the blade's own random: its brightness and how much
// of the strip it covers. Six spikelets, on either side in turn, each a
// slender seed lying close along the thin stalk, pointing up it, smaller
// towards the tip.
fn panicle_shade(q: f32, u: f32, r: f32) -> vec2<f32> {
    let rows = 6.0;
    let i = floor(q * rows);
    let g = fract(q * rows);
    let side = select(-1.0, 1.0, fract((i + floor(r * 2.0)) * 0.5) > 0.25);
    let size = mix(1.0, 0.6, q);
    let du = (u - side * (0.18 + 0.32 * g) * size) / (0.34 * size);
    let dg = (g - 0.5) / 0.55;
    let seed = 1.0 - smoothstep(0.5, 1.0, du * du + dg * dg);
    let stalk = 1.0 - smoothstep(0.08, 0.2, abs(u));
    let c = max(seed, stalk);
    return vec2<f32>(mix(0.85, 1.12, seed) * (0.94 + 0.12 * g), c);
}

struct BladeFrag {
    @location(0) color: vec4<f32>,
    // The pixel's samples the blade covers: a leaf cut out of its strip has
    // an edge a pixel soft (all of them for a plain blade).
    @builtin(sample_mask) mask: u32,
};

// `a` of a pixel's four samples (the odd part dithered pixel by pixel).
fn cover_mask(a: f32, p: vec2<f32>) -> u32 {
    let d = fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
    return (1u << u32(clamp(a * 4.0 + d, 0.0, 4.0))) - 1u;
}

@fragment
fn fs_blade(in: BladeOut) -> BladeFrag {
    if (sim.stamps_n.y > 0.0) {
        var vo: BladeFrag;
        vo.color = fs_voxel(in);
        vo.mask = 0xffffffffu;
        return vo;
    }
    var t = in.uv.y;
    var ux = in.uv.x;
    var rb = in.rb.xy;
    var cov = 1.0;
    var turn = 0.0;
    // (A tiller's leaf in the shade of another that crosses it, 0..1.)
    var shadow = 0.0;
    let ear0 = in.info.x;
    let kd = sim.kinds[u32(in.info.w)];
    let fine = kd.look.x;
    var root = unpack_rgb(in.cols.x);
    var tip = unpack_rgb(in.cols.y);
    var dry_tip = ((in.cols.z >> 26u) & 1u) == 1u;
    let dist = length(view.eye.xyz - in.world);
    // What one pixel covers here (m).
    let pxm = dist / max(view.extra.w, 1.0);
    // (A fine sward's leaves differ less from each other far off, where the
    // eye no longer tells them apart: 1 near .. about a half.)
    let calm = 1.0 - 0.5 * fine * smoothstep(5.0, 22.0, dist);
    if (in.far.z > 0.0) {
        // A fine sward's tiller: three to eight thin leaves rising out of
        // its foot, cut out of its strip, each its own place across it,
        // length, breadth (most of them thin, a few broad), sideways curve,
        // green and turn to the light, so no two sprays are alike. A leaf
        // is never under about a pixel broad (far off they close up).
        let hw = 0.5 * in.far.z * (0.3 + 0.7 * in.uv.y);
        let tb = bitcast<u32>(in.rb.x);
        // (The kind's `tangle`: two to five of them, broader, of unequal
        // lengths, each from its own place in the foot to its own place at
        // the top, so they stand unevenly and cross.)
        let tg = kd.far.z;
        let nr0 = unit_f(hash_u(tb ^ 51787u));
        // (The kind's `mixed`: three to seven of them, most of them thin and
        // drawn out to a long point, a few broad, curling more.)
        let mx = kd.edge.w;
        let nl = u32(clamp(mix(mix(3.0 + nr0 * 6.0, 2.0 + nr0 * nr0 * 3.6, tg), 3.0 + nr0 * 4.6, mx), 2.0, 8.0));
        let y2 = in.uv.y * in.uv.y;
        var bh = 0u;
        var halo = 0.0;
        cov = 0.0;
        for (var i = 0u; i < 8u; i += 1u) {
            if (i >= nl) {
                break;
            }
            let h1 = hash_u(tb ^ (i * 2654435769u + 1013904223u));
            let h2 = hash_u(h1);
            let c0 = ((f32(i) + 0.5) / f32(nl) * 2.0 - 1.0) * 0.72 + (unit_f(h1) - 0.5) * (1.1 / f32(nl));
            let ra = f32(h2 & 255u) / 255.0;
            let rs = f32((h2 >> 8u) & 255u) / 255.0;
            let c1 = (f32((h2 >> 16u) & 255u) / 255.0 * 2.0 - 1.0) * 0.9;
            let li = (1.0 - (mix(abs(c0), max(abs(c1), 0.3), tg) + 0.15) * (1.0 - in.far.w)) * mix(0.42 + 0.58 * unit_f(h2), 0.3 + 0.7 * fract(unit_f(h2) * 5.3 + 0.21), tg);
            let q = in.uv.y / li;
            if (q < 1.0) {
                // (Its middle line: curving aside, some in an S; it keeps
                // inside the strip.)
                var mid = c0 + (ra - 0.5) * 1.1 * y2 + (rs - 0.5) * 0.3 * sin(in.uv.y * 5.5);
                if (tg > 0.001) {
                    mid = mix(mid, mix((unit_f(h1) - 0.5) * 1.6, c1, pow(in.uv.y, 0.7 + 1.5 * ra)) + (rs - 0.5) * 0.45 * (1.0 + 0.7 * mx) * sin(in.uv.y * (3.5 + 5.0 * ra)), tg);
                }
                mid = clamp(mid, -0.94, 0.94);
                let off = (in.uv.x - mid * hw) / pxm;
                let wr = f32(h1 & 255u) / 255.0;
                let hp = max(0.5 * kd.shape.z * mix(mix(0.6 + 1.5 * wr * wr * wr, 0.75 + 1.05 * wr, tg), 0.34 + 1.1 * wr * wr * wr, mx) / pxm, 0.45) * (0.7 + 0.3 * smoothstep(0.0, 0.35, q)) * mix(sqrt(1.0 - q), pow(1.0 - q, 0.5 + 0.5 * ra), mx);
                let a = clamp(min(hp - abs(off) + 0.5, 2.0 * hp), 0.0, 1.0);
                if (a > cov) {
                    cov = a;
                    t = q;
                    ux = clamp(off / max(hp, 1e-3), -1.0, 1.0);
                    bh = h2;
                    // (It lies in the shade of the leaves before it that
                    // pass close by.)
                    shadow = halo;
                }
                let hl = clamp(2.0 * hp, 0.8, 3.0);
                halo = max(halo, clamp((hp + hl - abs(off)) / hl, 0.0, 1.0) * smoothstep(0.0, 0.2, q));
            }
        }
        if (cov <= 0.02) {
            discard;
        }
        let h3 = hash_u(bh + 77u);
        rb = vec2<f32>(unit_f(h3), unit_f(hash_u(h3)));
        // (One leaf in four folds over part way up and shows its other
        // side to the light.)
        turn = (rb.x - 0.5) * 1.3 * select(1.0, -0.8, (h3 & 0x300u) == 0u && t > 0.35 + 0.5 * rb.y);
        // (Tangled: more of them dead, and each leaf its own green, a
        // little yellower or deeper than the next.)
        let dead = step(f32(h3 & 255u) / 255.0, (0.01 + 0.08 * kd.tip.w) * calm * (1.0 + 2.0 * tg));
        let hs = (f32((h3 >> 10u) & 255u) / 255.0 - 0.5) * kd.root.w * calm * tg;
        let own = vec3<f32>(1.0 + hs, 1.0, 1.0 - 0.7 * hs);
        tip = mix(tip * own * (1.0 + (rb.y - 0.5) * 0.4 * calm), kd.dry.rgb * (0.75 + 0.5 * rb.x), dead);
        root = mix(root * own * (1.0 + (rb.y - 0.5) * 0.3 * calm), kd.dry.rgb * 0.55, dead);
        dry_tip = f32((bh >> 8u) & 255u) / 255.0 < kd.tip.w * 0.2 * calm * kd.leaf.y;
    }
    var alb = mix(root, tip, smoothstep(0.0, 0.85, t));
    if (dry_tip) {
        alb = mix(alb, kd.dry.rgb, smoothstep(0.7, 0.97, t) * mix(0.85, 0.55, fine));
    }
    // A faint lighter midrib and darker edges.
    alb *= 0.9 + 0.14 * (1.0 - abs(ux));
    var rounding = view.misc.x;
    var awn = 0.0;
    var leafy = 0.0;
    if (ear0 > 0.0 && t > ear0) {
        let q = (t - ear0) / max(1.0 - ear0, 1e-3);
        if (kd.ear.x <= 0.0 && kd.ear.y > 0.0) {
            // A loose panicle (a kind with no wheat ear but an ear width):
            // a thin stalk with small spikelets hanging off it on either
            // side in turn, fewer and smaller towards the drooping tip, the
            // strip cut away between them.
            var ps = panicle_shade(q, ux, rb.x);
            if (kd.swath.z > 0.5 && kd.swath.z < 1.5) {
                // Three fingers opening out from a shared collar.
                let fork = 0.66 * smoothstep(0.0, 0.50, q);
                let dist_to_branch = min(abs(ux), abs(abs(ux) - fork));
                let grain = sin(85.0 * q + rb.y * 6.28 + ux * 9.0);
                ps = vec2<f32>(0.82 + 0.17 * grain,
                    1.0 - smoothstep(0.09, 0.21, dist_to_branch + 0.035 * grain));
            } else if (kd.swath.z > 1.5) {
                // A low rachis with fine teeth all along its upper edge.
                let tooth = abs(fract(q * 19.0 - ux * 0.22 + rb.y) - 0.5);
                let ridge = 0.8 - 1.05 * tooth;
                ps = vec2<f32>(0.65 + tooth, smoothstep(-0.63, -0.45, ux)
                    * (1.0 - smoothstep(ridge - 0.15, ridge, ux)));
            }
            if (ps.y <= 0.02) {
                discard;
            }
            cov = min(cov, ps.y);
            alb = mix(tip, kd.dry.rgb * 0.9, 0.6) * ps.x;
        } else {
            let es = ear_shade(q, ux);
            alb = tip * es.x;
            awn = es.y;
            rounding *= 1.6;
        }
    }
    // With distance the blades lose their deep shade (fk), then hand over
    // to the far sward's shading (fs), so the thinned field never speckles
    // and meets the carpet without a line.
    let reach = max(kd.ear.w, 0.05);
    let dr = dist / reach;
    // (The kind's `tangle`: thinner sprays lose it sooner, so the middle
    // field is not darker than the far one.)
    let fk = smoothstep(view.extra.z * 0.7, view.fog.w * mix(1.0, 0.7, kd.far.z), dr);
    let fs = smoothstep(view.fog.w * 0.5, view.fog.w * 0.9, dr);
    var bump = 0.0;
    if (in.lit.y > 0.5) {
        // A weed's leaf: thin and matt, a pale midrib, faint side veins.
        let ax = abs(ux);
        let wk = u32(in.lit.y - 0.5);
        // Its outline is its own (cut out of the strip, its edge a pixel
        // soft), and each margin of it: wavy (a dock's crisped), bitten
        // here and there, and cut into teeth for two of the kinds: a
        // dandelion's point back to its foot, a thistle's, narrow and
        // jagged, on to its tip; no two teeth the same depth or spacing.
        let ph = rb.x * 40.0 + select(0.0, 5.3, ux < 0.0);
        // (Soft, uneven margins: a slow wave, a finer one, a shallow bite
        // here and there; a thistle's cut into teeth of every depth, a
        // dandelion's into a few shallow lobes.)
        let bite = smoothstep(0.6, 0.95, vnoise(vec2<f32>(t * 5.0 + ph, ph * 0.3)));
        var lobe = 0.0;
        if (wk == 1u || wk == 3u) {
            let lv = vnoise(vec2<f32>(t * 3.1 + ph, 1.5));
            let lf = fract(t * select(3.0, 6.0, wk == 3u) * (0.8 + 0.6 * rb.y) + 0.9 * lv + rb.x);
            let saw = select(lf, 1.0 - lf, wk == 3u) * smoothstep(0.0, 0.2, lf) * (1.0 - smoothstep(0.75, 1.0, lf));
            lobe = saw * saw * select(0.3, 0.55, wk == 3u) * (0.4 + 0.6 * lv) * (1.0 - smoothstep(0.78, 0.97, t));
        }
        let wave = 0.86 + 0.09 * sin(t * (7.0 + 7.0 * rb.y) + ph) + select(0.03, 0.07, wk == 0u) * sin(t * (23.0 + 10.0 * rb.x) + ph * 1.7) + 0.05 * (vnoise(vec2<f32>(t * 13.0 + ph, 3.0)) - 0.5);
        cov = clamp((leaf_outline(t, view.eye.w, rb.y) * (wave - 0.22 * bite) * (1.0 - lobe) - ax) * -0.5 * in.far.z / pxm + 0.5, 0.0, 1.0);
        if (cov <= 0.02) {
            discard;
        }
        // (Side veins run out from the rib towards the tip, pale on the
        // face and sunk a little into it; the rib itself pale and broad at
        // the foot, thinning to the tip.)
        let vq = fract(t * (6.0 + 4.0 * rb.y) - ax * 1.6);
        let vein = smoothstep(0.78, 1.0, abs(vq * 2.0 - 1.0)) * (1.0 - fk) * smoothstep(0.05, 0.2, ax);
        alb *= 1.0 + 0.16 * vein;
        let rib = smoothstep(0.03 + 0.07 * (1.0 - t), 0.01, ax);
        alb = mix(alb, alb * 1.5 + vec3<f32>(0.03, 0.035, 0.008), rib * 0.75);
        // Blotched and mottled, each leaf differently, paler towards the
        // tip, darker and duller at the foot; a few browning at the margin
        // or holed.
        alb *= (0.74 + 0.36 * vnoise(vec2<f32>(t * 4.0 + ph, ux * 1.7 - ph)) + 0.16 * vnoise(vec2<f32>(t * 19.0 - ph, ux * 7.0 + ph))) * (0.82 + 0.3 * t);
        alb = mix(alb, kd.dry.rgb * 0.45, max(smoothstep(0.7, 1.0, ax) * smoothstep(0.55, 0.9, rb.y), smoothstep(0.83, 0.9, vnoise(vec2<f32>(t * 9.0 + ph * 2.0, ux * 3.5 + ph)))) * 0.6);
        // (Its face: folded up a little along the rib, so one half takes the
        // sun and the other less, swelling between the veins and wavy at
        // the margin.)
        rounding = -0.5;
        bump = (0.34 * sin(t * (9.0 + 6.0 * rb.y) + ph) + 0.16 * sin(t * 23.0 - ph)) * ax + 0.3 * (vq - 0.5) * (1.0 - rib) * (1.0 - fk);
        leafy = 1.0;
    }
    let wet = view.ambient.w;
    let darken = 1.0 - view.misc.z * wet;
    alb *= darken;
    let v = normalize(view.eye.xyz - in.world);
    var n = normalize(in.n);
    if (dot(n, v) < 0.0) {
        n = -n;
    }
    let side = normalize(in.side);
    if (turn != 0.0) {
        n = normalize(n + side * turn);
    }
    var nr = normalize(n + side * (ux * rounding + bump));
    // (The kind's `soft`: the field takes the sun as one surface, the
    // ground's, not each blade its own way.)
    if (kd.leaf.w > 0.001) {
        nr = normalize(mix(nr, vec3<f32>(0.0, 1.0, 0.0), kd.leaf.w * (1.0 - 0.6 * leafy)));
    }
    let l = view.sun.xyz;
    let lc = view.sun_color.rgb;
    // Wrapped diffuse: thin blades pass light round their edges.
    let ndl = dot(nr, l);
    let wrap = 0.3 - 0.22 * leafy;
    let diff = clamp((ndl + wrap) / (1.0 + wrap), 0.0, 1.0);
    // Deep in the sward the blades shade each other.
    var depth = clamp(in.uv.y * mix(1.0, 1.4, 1.0 - in.info.y), 0.0, 1.0);
    if (fine > 0.001) {
        // (A fine sward's leaves stand in its shade by their height over
        // the ground, not by how far along they are: a stem lying matted
        // or a weed's leaf lying low is in it from end to end, and only
        // what stands clear of the sward is in full light.)
        // (The kind's `shade`: a tall tuft's leaves are in the tuft's own
        // shade for their lower half; what stands over the sward is lit.)
        depth = mix(depth, clamp((in.world.y - in.rb.z) / mix(kd.shape.x * 0.85, max(kd.shape.x * 0.85, in.info.z * 0.55), kd.far.w), 0.0, 1.0), 0.75 * fine);
        // (A weed's leaf faces the sky: more of the light reaches it.)
        depth = mix(depth, 1.0, 0.15 * leafy);
    }
    // (A fine sward's blades stand in less shade at the foot: its carpet
    // is the shade between them.)
    // (The kind's `root_dark`: darker still at the foot.)
    let ao = mix(mix(1.0 - view.misc.y * mix(1.0, 0.8, fine), 1.0, smoothstep(0.0, 0.85, depth)) * mix(mix(0.7, 0.8, fine), 1.0, in.info.y), 1.0, fk * 0.85) * (1.0 - 0.7 * kd.weed.w * (1.0 - depth) * (1.0 - depth) * (1.0 - fk));
    // (In a tussocky sward: less sun in a tuft's lee, more on its sunny
    // flank; 1 in an even sward.)
    let tuft_k = 1.0 - mix(0.7, 0.9, fine) * max(in.lit.x, 0.0) + mix(0.5, 0.8, fine) * max(-in.lit.x, 0.0);
    // (A fine sward's leaves stand deep in each other's shade at the foot,
    // and one in eight in shade to its tip.)
    // (The kind's `shade`: each leaf keeps its own share of that shade under
    // `soft`, deeper at the foot, and stands in the shade of a leaf that
    // crosses it.)
    let sh = kd.far.w;
    let sun_ao = mix(mix(mix(0.4, 0.35 - 0.1 * sh, fine), 1.0, smoothstep(0.0, mix(0.7, 0.8 + 0.08 * sh, fine), depth)), 1.0, fk * 0.85) * tuft_k * mix(1.0, 0.3 + 0.95 * smoothstep(0.12, 0.45, rb.y), fine * (1.0 - fk) * (1.0 - 0.8 * kd.leaf.w * (1.0 - sh))) * (1.0 - 0.6 * sh * shadow * (1.0 - fk));
    // Translucency: the sun behind a blade glows through it, most at the
    // thin tips and looking towards the sun; and a bright rim along blades
    // seen edge-on against it.
    // Every tier lets light through a blade lit from behind (cheap, view
    // independent); the glow looking into the sun and the rim are the
    // translucency the tier may leave out (Lite and Low).
    let toward = max(0.0, dot(-v, l));
    var behind = max(0.0, -dot(n, l));
    var share = mix(1.0, 0.4 + 1.2 * rb.x, fine);
    if (kd.leaf.w > 0.001) {
        // (The kind's `soft`: every leaf lets through what the field's leaves
        // facing the eye do on average, so the sward glows evenly instead
        // of a few leaves blazing.)
        let vh = normalize(vec2<f32>(v.x, v.z) + vec2<f32>(1e-5, 0.0));
        behind = mix(behind, 0.318 * (length(l.xz) - dot(vh, l.xz)), kd.leaf.w);
        share = mix(share, 1.0, kd.leaf.w * (1.0 - 0.7 * kd.far.w));
    }
    let back = behind * 0.6 + pow(toward, 3.0) * 0.9 * view.sun.w;
    // (In a fine sward each blade lets its own share of light through and
    // has its own gloss.)
    // (The kind's `glow`: how much of it its leaves let through.)
    let trans = back * (0.3 + 0.7 * t) * (1.0 - 0.4 * wet) * share * (1.0 - 0.8 * leafy) * kd.leaf.z;
    // (A fine sward's leaves glow the sun's own warm yellow-green, not lime.)
    let tint = alb * mix(vec3<f32>(1.45, 1.55, 0.5), vec3<f32>(1.36, 1.22, 0.36), fine) + vec3<f32>(0.025, 0.035, 0.0) * darken * (1.0 - 0.6 * fine);
    let rim = pow(1.0 - abs(dot(n, v)), 2.0) * pow(toward, 6.0) * 0.3 * view.sun.w;
    // Highlight: soft when dry, a tight wet sheen when soaked.
    let h = normalize(l + v);
    let gloss = view.misc.w * wet;
    let shin = mix(18.0, 160.0, gloss);
    let fres = 0.04 + 0.96 * pow(1.0 - max(dot(nr, v), 0.0), 5.0);
    // (A fine sward's leaves are matt: the ones turned right catch a faint
    // dry gloss, fewer far off; a weed's leaf has none.)
    let spec = pow(max(dot(nr, h), 0.0), shin) * mix(mix(0.05, 0.07, fine), 0.9, gloss) * (shin + 8.0) / 25.0 * view.sun_color.w * max(ndl, 0.0) * mix(1.0, (0.2 + 2.2 * rb.y * rb.y) * calm * calm * (1.0 - 0.8 * leafy), fine);
    let sky = view.ambient.rgb * (0.65 + 0.35 * nr.y);
    var c = alb * (sky * ao * (1.0 - 0.35 * sh * shadow) + lc * diff * sun_ao * ao) + tint * lc * trans * ao * mix(1.0 - 0.5 * sh * shadow, min(sun_ao, 1.0), 0.65 * fine * (1.0 - fk)) + lc * spec * mix(mix(0.04, 0.3, fine), 1.0, fres) * sun_ao;
    // (A weed lying low in the sward shows less of the sky's gloss: it stays
    // green seen from far off, not pale.)
    c += sky * (fres * gloss * 0.35 + (0.02 + 0.16 * fres) * leafy * fine * (1.0 - 0.6 * kd.edge.x)) * ao;
    c += lc * (awn * 0.06 * (0.3 + diff) + rim * sun_ao);
    // Tall lawn species use single stems. Light penetrates from above the
    // canopy, so a bent tip under its neighbours gets less light than a
    // seed head standing clear. Keep indirect sky fill in the hollows.
    if (in.info.w == 1.0 && fine < 0.001 && kd.shape.x > 0.16) {
        let canopy = (in.world.y - in.rb.z) / kd.shape.x;
        let shelter = 1.0 - smoothstep(0.32, 1.08, canopy - 0.48 * in.lit.x);
        let resolved = (1.0 - fk) * smoothstep(0.16, 0.3, kd.shape.x);
        c *= vec3<f32>(1.0) - vec3<f32>(0.68, 0.61, 0.49) * (shelter * resolved);
    }
    let vy = clamp(v.y, 0.0, 1.0);
    if (fs > 0.0) {
        var far_alb = sward_albedo(kd, in.world.xz);
        if (fine > 0.001) {
            // A fine sward's far blades hand over to its carpet's colour.
            far_alb = toned(mottled(fine_albedo(in.world, vec2<f32>(1e3, 0.0), vec2<f32>(0.0, 1e3), kd, vy, vec4<f32>(0.0)), kd.dry.rgb, mottle_at(in.world.xz), kd.look.y), vary(in.world.xz, pxm / max(vy, 0.03)), kd.tone);
        }
        c = mix(c, sward_light(far_alb * darken, in.world, kd.leaf.z - 1.0), fs);
    }
    // (Tangled: with distance the sprays, lit to the foot, are no lighter
    // than the carpet's own lit leaves: they join it, not pale wisps over
    // it, and leave no bright fringe where they end.)
    c *= 1.0 - 0.13 * kd.far.z * smoothstep(view.extra.z * 0.5, view.fog.w * 0.6, dr);
    if (fine > 0.001) {
        c = far_tone(c, in.far.xy * calm, fine * (1.0 - 0.82 * close_cut(kd)));
    }
    if (kd.look.z > 0.001) {
        c = sheen(c, vy, kd.look.z, kd.far.x);
    }
    var o: BladeFrag;
    o.color = vec4<f32>(fogged(c, in.world), 1.0);
    o.mask = 0xffffffffu;
    if (cov < 1.0) {
        o.mask = cover_mask(cov, in.pos.xy);
    }
    return o;
}

// ---- ground carpet --------------------------------------------------------
// How much of the light reaches a fine sward's undergrowth under its blades.
const UNDER: f32 = 0.85;

struct GroundOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) pidx: u32,
};

@vertex
fn vs_ground(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> GroundOut {
    let pa = sim.patches[ii];
    let fx = select(0.0, 1.0, vi == 1u || vi == 3u || vi == 4u);
    let fz = select(0.0, 1.0, vi == 2u || vi == 4u || vi == 5u);
    let p = vec3<f32>(mix(pa.rect.x, pa.rect.z, fx), pa.info.x + 0.003, mix(pa.rect.y, pa.rect.w, fz));
    var o: GroundOut;
    o.pos = view.view_proj * vec4<f32>(p, 1.0);
    o.world = p;
    o.pidx = ii;
    return o;
}

// The carpet under a patch: near, the dark undergrowth and soil between
// the blades; past the blades' reach, the far sward itself.
@fragment
fn fs_ground(in: GroundOut) -> @location(0) vec4<f32> {
    let pa = sim.patches[in.pidx];
    let kd = sim.kinds[min(u32(pa.info.z), 3u)];
    let xz = in.world.xz;
    // The ground a pixel covers (m): tufts and weeds fade into the even
    // sward before they are finer than the pixels.
    let gx = dpdx(xz);
    let gy = dpdy(xz);
    let px = max(length(gx), length(gy));
    let rc = pa.rect;
    let edge = min(min(xz.x - rc.x, rc.z - xz.x), min(xz.y - rc.y, rc.w - xz.y));
    let e = smoothstep(0.0, max(pa.info.y, 1e-3) * 1.2, edge);
    // A tussocky sward: the ground lies in a tuft's shade or on its sunny
    // flank; under a weed's rosette it is the weed's deeper green.
    var tuft_k = 1.0;
    var weedy = 0.0;
    // (A fine sward's tufts fade by the ground a pixel covers the long way:
    // their lee would be a dash where they are a pixel up the screen.)
    let spacing = crown_spacing(u32(pa.info.z), kd, sim.stamps_n.y);
    let tuft_see = 1.0 - smoothstep(TUFT_CELL * 0.3, TUFT_CELL * 1.1, mix(px, px * 0.85, step(0.001, kd.look.x)) / spacing);
    if (kd.more.z > 0.001 && tuft_see > 0.0) {
        let sh = tuft_shade(xz / spacing, kd.more.z, kd.look.x) * tuft_see;
        tuft_k = 1.0 - 0.7 * max(sh, 0.0) + 0.5 * max(-sh, 0.0);
    }
    // (The kind's `plants`: a crown is a stride across and stays in sight
    // three times as far, a dark dash in the middle distance.)
    let weed_see = 1.0 - smoothstep(mix(0.07, 0.21, kd.edge.z), mix(0.28, 0.84, kd.edge.z), px);
    var weed_sh = 0.0;
    if (kd.more.w > 0.001 && weed_see > 0.0) {
        let wd = weed_at(xz, kd.more.w, kd.edge.z);
        if (wd.z > 0.0) {
            weedy = (1.0 - smoothstep(wd.z * 0.5, wd.z * 0.9, length(wd.xy))) * weed_see;
        }
        // (A fine sward: the ground beside a rosette lies in its shade, on
        // the side away from the sun.)
        if (kd.look.x > 0.001) {
            weed_sh = weed_lee(xz, kd.more.w, kd.edge.z) * weed_see;
        }
    }
    let weedc = kd.tip.rgb * kd.weed.rgb * mix(vec3<f32>(0.45, 0.5714, 0.7112), vec3<f32>(0.544, 0.6095, 0.6207), step(0.001, kd.look.x));
    let cover = cover_at(xz, kd.ear.z) * e * min(kd.shape.w, 1.0);
    let dist = length(in.world - view.eye.xyz);
    let dr = dist / max(kd.ear.w, 0.05);
    let farness = smoothstep(view.fog.w * 0.5, view.fog.w * 0.9, dr);
    let n1 = vnoise(xz * 2.3) * 0.6 + vnoise(xz * 9.0) * 0.4;
    let wet = view.ambient.w;
    // Muddy soil is darker and wetter even without rain; in it, puddles.
    let muddy = max(wet, kd.soil.w);
    let puddle = smoothstep(0.64, 0.7, vnoise(xz * 0.32 + vec2<f32>(4.0, 9.0)) * 0.8 + n1 * 0.2) * smoothstep(0.45, 0.95, muddy) * (1.0 - cover);
    let soil = mix(view.ground.rgb, kd.soil.rgb * (1.0 - 0.3 * kd.soil.w), e) * (0.75 + 0.5 * n1) * (1.0 - 0.55 * puddle);
    let darken = 1.0 - view.misc.z * wet * 0.9;
    // Near: lit as flat ground, darkened under the blades.
    // Under a tussocky sward the ground is matted, grazed grass with its
    // own fine grain (root to tip colour), not the deep shade under a
    // lawn; the grain fades before it is finer than the pixels.
    let grain = mix(0.5, vnoise(xz * 41.0) * 0.55 + vnoise(xz * 97.0 + vec2<f32>(7.0, 3.0)) * 0.45, 1.0 - smoothstep(0.006, 0.03, px));
    let matted = mix(kd.root.rgb, kd.tip.rgb, 0.2 + 0.65 * grain);
    let under = mix(mix(mix(kd.root.rgb, kd.tip.rgb, 0.3) * 0.75, matted, kd.more.z), weedc, weedy);
    let alb_near = mix(soil, under, cover) * darken;
    let n = vec3<f32>(0.0, 1.0, 0.0);
    let l = view.sun.xyz;
    let lc = view.sun_color.rgb;
    let v = normalize(view.eye.xyz - in.world);
    let ndl = max(dot(n, l), 0.0);
    let occl = 1.0 - view.misc.y * 0.6 * cover;
    let near = alb_near * (view.ambient.rgb + lc * ndl * tuft_k) * occl;
    // Far: the sward over the soil where the patch thins out.
    let far = sward_light(mix(soil, mix(sward_albedo(kd, xz), weedc, weedy), cover) * darken, in.world, 0.0);
    var c = mix(near, far, farness);
    // At ankle height, dead leaves beneath mature crowns cross
    // each other in a bed of thatch. Filter each layer in world space.
    if (spacing > 1.0 && px < 0.018) {
        let q = xz + 0.028 * vec2<f32>(vnoise(xz * 6.3), vnoise(xz * 5.4 + vec2<f32>(2.1, 7.2)));
        var mat = kd.root.rgb * 0.46;
        for (var i = 0; i < 5; i += 1) {
            let angle = f32(i) * 1.91;
            let fibre_sample = fibre(q, vec2<f32>(cos(angle), sin(angle)), 0.004 + 0.001 * f32(i), 0.095, 0.49, gx, gy);
            let straw = mix(kd.root.rgb, kd.dry.rgb, fibre_sample.y);
            mat = mix(mat, straw * (0.52 + 0.13 * f32(i)), fibre_sample.x * fibre_sample.z);
        }
        c = mix(c, mat * (view.ambient.rgb + lc * ndl * tuft_k) * occl * darken,
            cover * (1.0 - farness) * (1.0 - smoothstep(0.004, 0.018, px)));
    }
    var open_soil = 1.0 - cover;
    if (kd.look.x > 0.001) {
        // A fine sward: its matted undergrowth and the leaves standing in
        // it, each tuft's lee and each rosette's leaves shading the ground;
        // its soil lies open in irregular openings, a little below the
        // sward.
        let vy = clamp(v.y, 0.0, 1.0);
        let to = xz - view.eye.xz;
        let dh = to / max(length(to), 1e-3);
        // What one pixel covers across the line of sight (m), at this
        // distance.
        let pxv = dist / max(view.extra.w, 1.0);
        var mo = vec3<f32>(0.5, 0.0, 0.0);
        if (kd.look.y > 0.001) {
            mo = mottle_px(xz, px);
        }
        // The soil's openings: seen while they are wider than the pixels.
        // Crumbed and crusted, darker and damper in its pits, in the shade
        // of the sward's edge on the sun's side and dark all round under
        // it; dead straw and a few green leaves lie across it.
        let th = open_th(kd.ear.z);
        var on = 0.0;
        var open = 0.0;
        var earth = soil;
        if (kd.ear.z > 0.001) {
            on = open_n(xz);
            // (The sward on the eye's side stands over an opening's near
            // part and hides it: from a low angle only the far part of a
            // wide one shows.)
            open = open_seen(xz, on, th, dh * hide_len(kd, vy)) * (1.0 - smoothstep(0.06, 0.4, px)) * e;
            if (kd.edge.y > 0.001) {
                // (The kind's `overgrow`: round an opening the sward is thin
                // and the soil shows through it in flecks.)
                let fleck = smoothstep(th - 0.11, th - 0.005, on) * smoothstep(0.5, 0.7, vnoise(xz * 11.0 + vec2<f32>(81.0, 17.0)) * 0.7 + vnoise(xz * 29.0 + vec2<f32>(3.0, 55.0)) * 0.3) * (1.0 - smoothstep(0.02, 0.12, px));
                open = max(open, 0.85 * kd.edge.y * fleck * e);
            }
        }
        if (open > 0.002) {
            let lh = l.xz / max(length(l.xz), 1e-4);
            // Clods a thumb to a fist across with crumbs on them (while the
            // pixels resolve them): each lit on its sun side and shaded on
            // the other, damp and dark in the pits between, a paler dry
            // crust on their tops.
            let res = 1.0 - smoothstep(0.02, 0.1, px);
            let res2 = 1.0 - smoothstep(0.004, 0.02, px);
            let q1 = xz * 17.0 + vec2<f32>(3.0, 8.0);
            let q2 = xz * 61.0 + vec2<f32>(5.0, 1.0);
            let c1 = vnoise(q1);
            let c2 = vnoise(q2);
            let ht = mix(0.5, c1 * 0.65 + mix(0.5, c2, res2) * 0.35, res);
            let slope = (vnoise(q1 + lh * 0.5) - c1) * 0.65 * res + (vnoise(q2 + lh * 0.9) - c2) * 0.35 * res2;
            // (Overgrown soil is crumbed, not cobbled: lower clods, shallower
            // pits.)
            let relief = clamp(1.0 - mix(3.4, 2.2, kd.edge.y) * slope, 0.4, 1.8);
            let pit = (1.0 - smoothstep(0.2, 0.44, ht)) * res;
            let crust = mix(kd.soil.rgb * vec3<f32>(0.5, 0.45, 0.42), kd.soil.rgb * vec3<f32>(1.24, 1.17, 1.1), smoothstep(0.3, 0.78, ht));
            // The sward's edge, a hand high, shades the soil on the sun's
            // side, and all round under it.
            let sunward = smoothstep(th - 0.01, th + 0.05, open_n(xz + lh * (0.07 * length(l.xz) / max(l.y, 0.15))));
            let under = 0.62 + 0.38 * smoothstep(th + 0.01, th + 0.08, on);
            earth = crust * (1.0 - mix(0.72, 0.42, kd.edge.y) * pit) * relief * under * mix(0.42, 1.0, sunward);
            // Litter on it: short straw and a few green leaves, and longer
            // dead stems and roots across it.
            let wq = xz * 5.0 + vec2<f32>(3.3, 8.8);
            let lq = xz + (vec2<f32>(vnoise(wq), vnoise(wq + vec2<f32>(37.0, 11.0))) - 0.5) * 0.11;
            var lit_a = 0.0;
            var lit_r = 0.0;
            for (var i = 0; i < 5; i += 1) {
                let an = f32(i) * 1.9 + 0.5;
                let stem = i >= 3;
                let f = fibre(lq + vec2<f32>(f32(i) * 3.7, 5.3), vec2<f32>(cos(an), sin(an)), select(0.0045, 0.003, stem), select(0.075, 0.19, stem), select(0.78, 0.74, stem), gx, gy);
                if (f.x * f.z > lit_a) {
                    lit_a = f.x * f.z;
                    lit_r = select(f.y, f.y * 0.7, stem);
                }
            }
            earth = mix(earth, mix(kd.dry.rgb * 0.95, kd.tip.rgb * 0.9, step(0.72, lit_r)) * mix(0.55, 1.0, sunward), lit_a * 0.8);
        }
        // The sward: its undergrowth and the leaves standing in it, at the
        // size the pixels resolve, on to the far field; darker under each
        // tuft and in its lee, in its patches' colours (each size of patch
        // fading before it is finer than the pixels).
        var sw = mottled(fine_albedo(in.world, gx, gy, kd, vy, vec4<f32>(earth, open)), kd.dry.rgb, mo, kd.look.y);
        // (The kind's `mixed`: in a dead patch the undergrowth is matted
        // straw; too far to tell the patches apart, their mean.)
        if (kd.edge.w > 0.001) {
            let dp = mix(0.1, dead_at(xz), 1.0 - smoothstep(0.12, 0.5, px)) * kd.edge.w;
            sw = mix(sw, kd.dry.rgb * 0.62, 0.55 * dp * (1.0 - open));
        }
        // (The same grass in other conditions, patch by patch and clump by
        // clump: the kind's `tone`; the open soil keeps its own colour.)
        if (dot(kd.tone, vec4<f32>(1.0)) > 0.001) {
            var clump_light = clumpy(xz) * (1.0 - smoothstep(0.05, 0.25, px));
            // On a closed lawn the unbroken carpet can reveal the square
            // lattice of the blade clumps. Keep their colour at the roots,
            // then break up each hand-wide clump with smaller leaf sprays
            // as the blades thin. Rotate the scales independently in world
            // space and fade each before a pixel spans a whole spray.
            let carpet = (1.0 - smoothstep(0.0, 0.04, kd.ear.z))
                * smoothstep(0.004, 0.016, pxv) * (1.0 - smoothstep(0.055, 0.15, px));
            if (carpet > 0.001 && kd.tone.w > 0.001) {
                let q = vec2<f32>(0.8 * xz.x - 0.6 * xz.y, 0.6 * xz.x + 0.8 * xz.y);
                let spray = vnoise(q * 9.7 + vec2<f32>(11.7, 23.4)) - 0.5;
                let r = vec2<f32>(0.96 * xz.x + 0.28 * xz.y, 0.96 * xz.y - 0.28 * xz.x);
                let tips = vnoise(r * 24.1 + vec2<f32>(37.1, 7.3)) - 0.5;
                let detail = spray * (1.0 - smoothstep(0.035, 0.10, px))
                    + 0.75 * tips * (1.0 - smoothstep(0.012, 0.04, px));
                clump_light = mix(clump_light, 0.50 * clump_light + 0.65 * detail, carpet);
            }
            sw = mix(toned(sw, vary(xz, px), kd.tone) * (1.0 + 0.9 * kd.tone.w * clump_light), sw, open);
        }
        // (The kind's `lee`: how deep a tuft's and a weed's shade is.)
        sw *= clamp(1.0 + (tuft_k - 1.0) * 1.3 * kd.far.y, 0.22, 1.9) * (1.0 - 0.4 * weedy) * (1.0 - 0.5 * weed_sh * kd.far.y);
        // Near, where the blades stand over it, the undergrowth lies in
        // their shade (the open soil does not); and the sward's light and
        // rank growth, as the blades read them (calmer far off, as theirs).
        // (The kind's `root_dark`: deeper shade under the blades' feet.)
        // (Tangled: the shade thins from half the full-density distance and
        // ends where the blades have thinned, not at the end of their
        // reach, so the middle field is not darker than the far one.)
        // Closely clipped blades leave less depth for occlusion beneath them.
        let clipped = close_cut(kd);
        sw *= mix(mix(mix(UNDER, 0.94, clipped) * (1.0 - 0.45 * kd.weed.w), 1.0, smoothstep(view.extra.z * mix(0.8, 0.45, kd.far.z), mix(view.fog.w * 0.75, view.extra.z * 1.4, kd.far.z), dr)), 1.0, open);
        // (Tangled: past the blades' reach the carpet stands for their lit
        // tips too, so the field does not darken where they end.)
        sw *= 1.0 + 0.07 * kd.far.z * smoothstep(view.fog.w * 0.6, view.fog.w * 1.05, dr) * (1.0 - open);
        // Closely clipped tips cast little of the grazing pasture's broad
        // relief. Match the same attenuation on the individual blades.
        sw = far_tone(sw, sward_far(xz, dh * (pxv / max(vy, 0.03)), pxv) * (1.0 - 0.25 * smoothstep(5.0, 22.0, dist)) * (1.0 - 0.7 * kd.grow.w * smoothstep(15.0, 80.0, dist)), kd.look.x * (1.0 - 0.82 * clipped));
        open_soil = open;
        // (Open soil has no sheen at a low angle: it stays dark.)
        c = sheen(sward_light(sw * darken, in.world, kd.leaf.z - 1.0), vy, kd.look.z * (1.0 - open_soil), kd.far.x);
    }
    // Wet bare soil turns to shining mud, puddles to mirrors of the sky.
    let mud = open_soil * muddy;
    let h = normalize(l + v);
    let gloss = max(view.misc.w * mud, puddle);
    let fres = 0.03 + 0.97 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let spec = pow(max(dot(n, h), 0.0), mix(12.0, 300.0, gloss)) * mix(0.02, 1.6, gloss) * view.sun_color.w * ndl;
    c += lc * spec + (view.ambient.rgb * 0.5 + view.fog.rgb * 0.5) * fres * gloss * (0.5 + 0.5 * puddle);
    return vec4<f32>(fogged(c, in.world), 1.0);
}
