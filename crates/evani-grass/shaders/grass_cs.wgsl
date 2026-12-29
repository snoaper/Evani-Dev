// evani-grass compute: the trample window, blade generation and culling
// into three LOD buckets, then the indirect counts clamped to the buckets.

struct Blade {
    // root (world) and width (m)
    a: vec4<f32>,
    // control point 1 from the root, blade length (m)
    b: vec4<f32>,
    // control point 2 from the root, facing yaw (rad)
    c: vec4<f32>,
    // tip from the root, occlusion (shorter than the sward: darker)
    d: vec4<f32>,
    // root colour, tip colour (sqrt-encoded rgb8), flags, seed
    e: vec4<u32>,
};

@group(0) @binding(0) var<uniform> sim: Sim;
// Per job: tile x, tile z (i32 bits), patch | first blade << 8,
// full-density count | blades in this job << 16.
@group(0) @binding(1) var<storage, read> jobs: array<vec4<u32>>;
@group(0) @binding(2) var<storage, read_write> blades: array<Blade>;
// Three draw-indirect records: vertex count, instance count, 0, 0.
@group(0) @binding(3) var<storage, read_write> args: array<atomic<u32>, 12>;
// The trample window: per cell the flattening (direction times amount).
@group(0) @binding(4) var<storage, read_write> trample: array<vec2<f32>>;
// Every patch's height grid (CORE_REQUESTS grass-heightfield).
@group(0) @binding(5) var<storage, read> ground: array<f32>;

// The ground under xz: a patch with a height grid puts its blades on it
// (bilinear between samples), a flat one on its ground height.
fn ground_at(pa: Patch, xz: vec2<f32>) -> f32 {
    let n = u32(pa.hf.y);
    if (n < 2u) {
        return pa.info.x;
    }
    let uv = clamp((xz - pa.rect.xy) / max(pa.rect.zw - pa.rect.xy, vec2<f32>(1e-3)), vec2<f32>(0.0), vec2<f32>(1.0)) * f32(n - 1u);
    let c = min(vec2<u32>(uv), vec2<u32>(n - 2u));
    let f = uv - vec2<f32>(c);
    let o = u32(pa.hf.x) + c.y * n + c.x;
    return pa.info.x + mix(mix(ground[o], ground[o + 1u], f.x), mix(ground[o + n], ground[o + n + 1u], f.x), f.y);
}

fn wrap(v: vec2<i32>, n: i32) -> vec2<i32> {
    return ((v % n) + n) % n;
}

// ---- trample window -------------------------------------------------------
// The window is toroidal: a world cell always lives at (cell mod n), so when
// the window scrolls only the cells that come in are cleared, and nothing
// pops. Each frame every cell relaxes (half-life), then the characters'
// capsules (swept from last frame) press it flat, away from their path and
// along their motion.
@compute @workgroup_size(8, 8)
fn cs_trample(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = u32(sim.trample.w);
    if (id.x >= n || id.y >= n) {
        return;
    }
    let ni = i32(n);
    let w = vec2<i32>(id.xy);
    let o = vec2<i32>(sim.trample.xy);
    let po = vec2<i32>(sim.trample2.xy);
    let cell = o + wrap(w - o, ni);
    let was = po + wrap(w - po, ni);
    let at = id.y * n + id.x;
    var v = trample[at];
    if (any(cell != was)) {
        v = vec2<f32>(0.0);
    }
    v *= sim.trample2.z;
    let p = (vec2<f32>(cell) + 0.5) * sim.trample.z;
    let count = min(u32(sim.stamps_n.x), 16u);
    for (var s = 0u; s < count; s += 1u) {
        let s0 = sim.stamps[s * 2u];
        let s1 = sim.stamps[s * 2u + 1u];
        let ab = s0.zw - s0.xy;
        let t = clamp(dot(p - s0.xy, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
        let off = p - (s0.xy + ab * t);
        let d = length(off);
        let r = s1.x;
        if (d >= r * 1.2) {
            continue;
        }
        // A full press across most of the footprint, fading at its rim.
        let amt = (1.0 - smoothstep(r * 0.75, r * 1.2, d)) * s1.y;
        let away = select(vec2<f32>(0.0), off / max(d, 1e-4), d > 1e-3);
        var dir = away * 0.7 + s1.zw * 0.8;
        if (dot(dir, dir) < 1e-6) {
            dir = vec2<f32>(1.0, 0.0);
        }
        dir = normalize(dir);
        let cur = length(v);
        let m = min(max(cur, amt), 1.0);
        let nd = v + dir * amt * 2.0;
        v = select(dir, normalize(nd), dot(nd, nd) > 1e-8) * m;
    }
    trample[at] = v;
}

fn trample_cell(c: vec2<i32>) -> vec2<f32> {
    let n = i32(sim.trample.w);
    let rel = c - vec2<i32>(sim.trample.xy);
    if (n <= 0 || rel.x < 0 || rel.y < 0 || rel.x >= n || rel.y >= n) {
        return vec2<f32>(0.0);
    }
    let w = wrap(c, n);
    return trample[u32(w.y * n + w.x)];
}

fn trample_at(xz: vec2<f32>) -> vec2<f32> {
    if (sim.trample.w < 0.5) {
        return vec2<f32>(0.0);
    }
    let g = xz / sim.trample.z - 0.5;
    let i = vec2<i32>(floor(g));
    let f = g - floor(g);
    let a = trample_cell(i);
    let b = trample_cell(i + vec2<i32>(1, 0));
    let c = trample_cell(i + vec2<i32>(0, 1));
    let d = trample_cell(i + vec2<i32>(1, 1));
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

fn pack_rgb(c: vec3<f32>) -> u32 {
    let v = vec3<u32>(clamp(sqrt(max(c, vec3<f32>(0.0))), vec3<f32>(0.0), vec3<f32>(1.0)) * 255.0 + 0.5);
    return v.x | (v.y << 8u) | (v.z << 16u);
}

// ---- blades ---------------------------------------------------------------
// One thread per candidate blade of a tile (64 per job). Everything about a
// blade comes from a hash of its tile, patch and index, so a blade is the
// same every frame and on every device; the blades of a tile are a random
// order, so any prefix of them is an even thinning (LOD keeps a prefix).
@compute @workgroup_size(64)
fn cs_blades(@builtin(workgroup_id) wid: vec3<u32>, @builtin(num_workgroups) nwg: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    let j = wid.y * nwg.x + wid.x;
    if (j >= sim.caps.w) {
        return;
    }
    let job = jobs[j];
    if (lid >= (job.w >> 16u)) {
        return;
    }
    let pi = job.z & 255u;
    let i = (job.z >> 8u) + lid;
    let full = max(job.w & 65535u, 1u);
    let pa = sim.patches[pi];
    let kd = sim.kinds[min(u32(pa.info.z), 3u)];
    let tile = sim.lod.w;
    var s = hash_u((job.x * 2654435769u) ^ hash_u(job.y ^ hash_u(i * 31u + pi * 2246822519u)));
    let xz = (vec2<f32>(f32(bitcast<i32>(job.x)), f32(bitcast<i32>(job.y))) + vec2<f32>(rnd(&s), rnd(&s))) * tile;
    let rc = pa.rect;
    let edge = min(min(xz.x - rc.x, rc.z - xz.x), min(xz.y - rc.y, rc.w - xz.y));
    if (edge < 0.0) {
        return;
    }
    let e = smoothstep(0.0, max(pa.info.y, 1e-3), edge);
    var root = vec3<f32>(xz.x, ground_at(pa, xz), xz.y);
    let d = distance(root, sim.eye.xyz);
    // Short kinds are drawn less far (`reach`); LOD by the scaled distance.
    let dr = d / max(kd.ear.w, 0.05);
    let far_d = sim.lod.z;
    if (dr >= far_d) {
        return;
    }
    // (Well outside the view: no blade of the kind reaches in from here.
    // The blade's own test, by its length, is further down.)
    if (sim.stamps_n.z > 0.5) {
        let rad0 = kd.shape.x * 8.0 + 1.0;
        for (var p = 0u; p < 6u; p += 1u) {
            let pl = sim.planes[p];
            if (dot(pl.xyz, root) + pl.w < -rad0) {
                return;
            }
        }
    }
    var bk = 2u;
    if (d < sim.lod2.x) {
        bk = 0u;
    } else if (d < sim.lod.y) {
        bk = 1u;
    }
    let keep = keep_at(dr, sim.lod.x, far_d) * sim.scales[bk];
    // A fine sward (the kind's `fine`; its own random numbers too, so every
    // other kind's blades are as they were): its soil lies open in
    // irregular openings, the sward thinning towards their rims, and it
    // stands thick in its tufts and thin between them.
    let fine = kd.look.x;
    var cover = cover_at(xz, kd.ear.z);
    var rim = 0.0;
    var ftu = vec4<f32>(0.0);
    var crowd = 1.0;
    if (fine > 0.001) {
        var op = open_rim(xz, kd.ear.z);
        // (A few sprigs stand on the open soil itself.)
        var bared = 0.93;
        if (kd.edge.y > 0.001 && op.y > 0.0) {
            // (The kind's `overgrow`: the blades reach on over the soil's
            // edge, further here than there, and stand on the soil in
            // clumps with none between them, not as even sprigs.)
            let th = open_th(kd.ear.z) + kd.edge.y * (0.015 + 0.11 * vnoise(xz * 6.1 + vec2<f32>(15.0, 44.0)));
            op.x = mix(op.x, smoothstep(th, th + 0.07, open_n(xz)), kd.edge.y);
            bared = mix(0.93, 1.0 - 0.6 * smoothstep(0.52, 0.74, vnoise(xz * 2.7 + vec2<f32>(63.0, 8.0))), kd.edge.y);
        }
        cover = 1.0 - bared * op.x;
        rim = op.y;
        if (kd.more.z > 0.001) {
            ftu = ftuft_at(xz);
            crowd = mix(1.0, 0.6 + 1.0 * min(ftu.w * 1.5, 1.0), kd.more.z);
        }
        // (Overgrown: the sward thins well before the soil's edge.)
        crowd *= 1.0 - mix(0.25, 0.5, kd.edge.y) * rim;
    }
    let thresh = keep * mix(0.15, 1.0, e) * cover * crowd * step(0.02, e);
    let rank = (f32(i) + 0.5) / f32(full);
    if (rank >= thresh) {
        return;
    }
    // The last quarter of the kept share grows in as the camera nears, and
    // the last fifth of the distance shrinks away: no blade pops.
    let thin = clamp((thresh - rank) / max(thresh * 0.25, 1e-5), 0.0, 1.0);
    let far = 1.0 - smoothstep(far_d * kd.grow.z, far_d, dr);
    let cl = kd.dry.w;
    let cn = vnoise(xz * 0.9 + vec2<f32>(3.3, 9.1));
    let hn = vnoise(xz * 0.22 + vec2<f32>(31.0, 17.0));
    // A few stalks stand above the leaves carrying a small seed head
    // (meadow); in wheat every stalk carries its ear.
    // Broadleaf weeds (the kind's `weeds`): inside a rosette a few of the
    // candidates are its leaves (their own random numbers, so the grass
    // round them is the same with and without weeds); the grass under the
    // leaves is shaded out and stays short.
    var leaf = false;
    var weed = vec4<f32>(0.0);
    var vigour = 0.0;
    var ws = hash_u(s ^ 2654435769u);
    var fr = hash_u(s ^ 1597334677u);
    if (kd.more.w > 0.001) {
        weed = weed_at(xz, kd.more.w, kd.edge.z);
        if (weed.z > 0.0) {
            // In rank lawns neighbouring crowns compete in loose drifts.
            // Sample at the heart, so every leaf of a plant agrees even
            // across tile boundaries. Keep weed_at's ground shadow and
            // patch centres; trade grass candidates for leaves in place.
            if (kd.more.w > 0.45 && fine > 0.0 && kd.edge.z > 0.0 && sim.stamps_n.y <= 0.0) {
                let centre = xz + weed.xy;
                let drift = vnoise(vec2<f32>(0.62 * centre.x + 0.33 * centre.y, 0.47 * centre.y - 0.25 * centre.x));
                vigour = (2.0 * smoothstep(0.18, 0.82, drift) - 1.0) * smoothstep(0.45, 0.85, kd.more.w) * fine * kd.edge.z;
            }
            let inside = max(kd.shape.w * max(pa.info.w, 0.05) * 3.1416 * weed.z * weed.z, 1.0);
            // The first candidates in the tile's order, so the leaves are
            // the last of the rosette to thin out with distance; each
            // rosette has its own number of leaves, five to a dozen.
            // (A plant in stem, the kind's `tall`, carries more of them.)
            // (The kind's `low`: from three leaves to a dozen.)
            // (The kind's `plants`: a crown carries leaves by its size, a
            // dozen to a small one, two or three dozen to a big one.)
            let wn = fract(weed.w * 9.7);
            let count = mix(5.0 + 7.0 * wn, 4.0 + 8.0 * wn * wn, kd.edge.x) * select(1.0, mix(1.6, 2.4, kd.edge.x), fract(weed.w * 37.3) < kd.grow.y) * mix(1.0, 1.0 + 14.0 * weed.z, kd.edge.z);
            leaf = rank < count * (1.0 + 0.42 * vigour) / inside;
        }
    }
    let head_r = rnd(&s);
    let head = !leaf && head_r < kd.more.x;
    // (The kind's `mixed`: a few thin stems stand over a fine sward's
    // leaves, green or dead and pale, with no head.)
    let stem = !leaf && !head && fine > 0.001 && head_r > 1.0 - 0.035 * kd.edge.w;
    var len = kd.shape.x * (1.0 + kd.shape.y * (rnd(&s) * 2.0 - 1.0)) * select(1.0, 1.2, head) * select(1.0, 1.4, stem);
    len *= mix(1.0, 0.5 + 0.95 * (hn * 0.6 + cn * 0.4), cl);
    // Tussocks (the kind's `tuft`): long blades in a tuft's heart fanning
    // out from it, the grazed sward short between the tufts.
    var tuft_out = vec2<f32>(0.0);
    let spacing = select(crown_spacing(u32(pa.info.z), kd, sim.stamps_n.y), 1.0, leaf);
    let tall_crown = spacing > 1.0;
    var crown_ray = vec2<f32>(0.0);
    var crown_rim = 0.0;
    var crown_strength = 1.0;
    if (kd.more.z > 0.001 && fine > 0.001) {
        // (A fine sward: tufts of every size, none in the grazed gaps.)
        len *= tuft_height(ftu.w, kd.more.z);
        if (ftu.z > 0.0) {
            let td = length(ftu.xy);
            tuft_out = -ftu.xy / max(td, 1e-4) * (min(ftu.w, 1.0) * smoothstep(0.0, tuft_radius(ftu.z) * 0.5, td) * kd.more.z);
            if (kd.far.z > 0.001) {
                // (The kind's `tangle`: one tuft fans out, the next hardly,
                // and each leans one way as a whole, read at its heart.)
                let hq = (xz + ftu.xy) * 2.9;
                let tn = vnoise(hq + vec2<f32>(27.0, 91.0));
                let ta = vnoise(hq + vec2<f32>(83.0, 5.0)) * 12.566;
                tuft_out = mix(tuft_out, tuft_out * (0.1 + 0.9 * tn * tn) + vec2<f32>(sin(ta), cos(ta)) * (0.55 * min(ftu.w, 1.0) * kd.more.z * (1.0 - tn)), kd.far.z);
            }
        }
    } else if (kd.more.z > 0.001) {
        // Mature lawn grasses form wider crowns. Reuse this one nearest
        // tuft search for both the growth profile and each blade's bearing.
        let tu = tuft_at(xz / spacing);
        let td = length(tu.xy);
        let rad = tuft_radius(tu.z);
        let prof = 1.0 - smoothstep(rad * 0.15, rad, td);
        len *= mix(1.0, 0.42 + 1.25 * prof * tu.z, kd.more.z);
        tuft_out = -tu.xy / max(td, 1e-4) * (prof * smoothstep(0.0, rad * 0.5, td) * kd.more.z);
        if (tall_crown) {
            // Vary the balance of upright stems and spreading leaves in
            // neighbouring plants. Evaluate at the centre, not per leaf.
            let centre = xz + tu.xy * spacing;
            let vigour = vnoise(centre * 0.82 + vec2<f32>(5.3, 16.9));
            crown_strength = 0.38 + 0.62 * smoothstep(0.12, 0.88, vigour * 0.62 + tu.z * 0.38);
            len *= (0.80 + 0.35 * vigour) * select(1.0, 1.08, head);
            crown_ray = -tu.xy / max(td, 1e-4);
            crown_rim = smoothstep(0.0, rad, td);
            // Cluster the feet of the taller plants; leave a skirt of
            // lower grass between them. Never move a root off its patch.
            let gather = crown_strength * cl * (0.17 + 0.48 * prof) * e;
            let foot = clamp(xz + tu.xy * spacing * gather, rc.xy, rc.zw);
            root = vec3<f32>(foot.x, ground_at(pa, foot), foot.y);
        }
    }
    if (weed.z > 0.0) {
        // (A fine sward's grass stands among a rosette's leaves, short only
        // at its heart.)
        // (Among the leaves of a weed that lies low it stands nearly its
        // height: the weed is in the sward, not on a bare plot.)
        // (Under a plant's crown, the kind's `plants`, it is shaded out and
        // stays short.)
        len *= mix(mix(0.4, mix(0.55, 0.85, kd.edge.x) * (1.0 - 0.4 * kd.edge.z), fine), 1.0, smoothstep(weed.z * mix(0.6, 0.25, fine), weed.z * mix(1.0, 0.8, fine), length(weed.xy)));
    }
    // A fine sward stands taller where it grows rank, over a hand's breadth
    // and over a stride, and each blade has its own length: most near the
    // sward's, a few long ones over it.
    if (fine > 0.001) {
        let fl = rnd(&fr);
        // Trimming limits individual outliers without removing the broad contours.
        let cut = (1.0 - smoothstep(0.14, 0.4, kd.shape.y)) * (1.0 - smoothstep(0.08, 0.2, kd.shape.x));
        len *= mix(1.0, (0.72 + 0.56 * (rank_oct(xz * RANK_F, 0) * 0.6 + rank_oct(xz * (RANK_F * 0.25), 1) * 0.4)) * (0.62 + 0.9 * fl * fl), fine * (1.0 - 0.78 * cut));
    }
    // (The kind's `mixed`: patches of dead, matted growth, lower than the
    // living sward round them.)
    var deadp = 0.0;
    if (fine > 0.001 && kd.edge.w > 0.001) {
        deadp = dead_at(xz) * kd.edge.w;
        len *= 1.0 - 0.3 * deadp * select(1.0, 0.0, stem);
    }
    // The sward's patches (the kind's `mottle`): taller, coarser growth in
    // its clumps, shorter in its dry patches.
    var mo = vec3<f32>(0.5, 0.0, 0.0);
    if (kd.look.y > 0.001) {
        mo = mottle_at(xz);
        len *= 1.0 + (mix(0.55, 0.4, fine) * mo.y - 0.25 * mo.z) * kd.look.y;
    }
    // An uneven sward (the kind's `uneven`): grazed short here, grown long
    // there, in patches a hand to a few strides across, the blades of each
    // leaning one way.
    var un = vec2<f32>(0.0);
    if (kd.grow.x > 0.001) {
        let u1 = vnoise(xz * 0.9 + vec2<f32>(57.0, 13.0));
        let u2 = vnoise(xz * 0.31 + vec2<f32>(7.0, 81.0));
        let u3 = vnoise(xz * 3.1 + vec2<f32>(21.0, 33.0));
        len *= mix(1.0, mix(0.55, 1.45, smoothstep(0.3, 0.72, u1 * 0.45 + u2 * 0.35 + u3 * 0.2)), kd.grow.x);
        let ua = (u2 + u1 * 0.5) * 9.0;
        un = vec2<f32>(sin(ua), cos(ua)) * (kd.grow.x * 0.5 * (0.4 + u3));
    }
    len *= mix(0.5, 1.0, e) * mix(0.55, 1.0, cover) * (1.0 - mix(0.4, 0.62, kd.edge.y) * rim);
    len *= mix(0.35, 1.0, thin) * mix(0.45, 1.0, far);
    len = max(len, 0.008);
    if (fine > 0.001) {
        len = min(len, kd.shape.x * 2.6);
    }
    // (A fine sward's far blades hardly widen: its carpet carries the
    // cover, and its blades run from thread-thin to a few broad ones.)
    let boost = min(inverseSqrt(max(keep, 1e-4)), mix(sim.lod2.y, 1.3, fine));
    let fw = rnd(&fr);
    var bw = kd.shape.z * (0.7 + 0.6 * rnd(&s)) * select(1.0, 0.4, head) * select(1.0, 0.3, stem) * boost * mix(0.35, 1.0, thin) * mix(0.3, 1.0, far) * mix(1.0, (0.55 + 1.1 * fw * fw) * (1.0 + 0.35 * min(ftu.w, 1.0) * kd.more.z), fine);
    if (sim.stamps_n.z > 0.5) {
        let cen = root + vec3<f32>(0.0, len * 0.5, 0.0);
        let rad = len * 0.8 + 0.05;
        for (var p = 0u; p < 6u; p += 1u) {
            let pl = sim.planes[p];
            if (dot(pl.xyz, cen) + pl.w < -rad) {
                return;
            }
        }
    }
    // Facing, with clumps that share a direction.
    let cdir = cn * 12.566;
    var yaw = mix(rnd(&s) * 6.2832, cdir, cl * 0.55);
    var face = vec2<f32>(sin(yaw), cos(yaw));
    // Bends as 2D vectors on the ground: `phi` tilts the root, `theta`
    // arcs the blade; the blade is a circular arc of its own length.
    var phi = face * kd.bend.x * (0.2 + 0.9 * rnd(&s));
    let fc = rnd(&fr);
    var theta = face * kd.bend.y * (0.35 + 0.9 * rnd(&s)) * select(1.0, 0.3, head || stem) * mix(1.0, 0.2 + 1.9 * fc * fc, fine);
    if (head || stem) {
        phi *= 0.4;
    }
    phi += tuft_out * 0.6;
    let lie = rnd(&s);
    let lie_a = rnd(&s) * 6.2832;
    let lie_k = rnd(&s);
    if (lie < kd.bend.w) {
        phi += vec2<f32>(sin(lie_a), cos(lie_a)) * (1.05 + 0.4 * lie_k);
        theta *= 0.5;
        len *= 0.85;
    }
    // A fine sward's blades hold themselves every way: most lie in sprays,
    // leaning the way their neighbours lean and arcing on over, each a
    // little aside, so they cross; some stand with their own lean and curl,
    // some stand and fold over to hang their tips, some lie matted on the
    // undergrowth (more of them at an opening's rim, over the soil).
    // (The matted ones are mostly dead stems: `lying`.)
    var lying = false;
    if (fine > 0.001 && !head && !leaf && !stem) {
        let pr = rnd(&fr);
        let pa = rnd(&fr) * 6.2832;
        let pk = rnd(&fr);
        var pd = vec2<f32>(sin(pa), cos(pa));
        // At an opening's rim the sward lies over the soil: its blades lean
        // in over the opening's edge (up the open-soil reading).
        if (rim > 0.05) {
            let on = open_n(xz);
            let og = vec2<f32>(open_n(xz + vec2<f32>(0.05, 0.0)) - on, open_n(xz + vec2<f32>(0.0, 0.05)) - on);
            let ol = length(og);
            if (ol > 1e-4) {
                pd = normalize(pd * 0.6 + og / ol * (1.6 * rim));
            }
        }
        // (In a dead patch, the kind's `mixed`, half of them lie matted.)
        let matted = (0.07 + 0.33 * rim) * fine + 0.5 * deadp;
        if (pr < matted) {
            phi = pd * (1.0 + 0.4 * pk);
            theta = pd * (0.1 + 0.3 * pk);
            len *= mix(0.85, 1.15, rim);
            lying = true;
        } else if (pr < matted + 0.12 * fine) {
            phi = phi * 0.5 + pd * 0.15;
            theta = normalize(theta + pd * 0.5 + vec2<f32>(1e-4, 0.0)) * (1.3 + 1.0 * pk);
        } else if (pr < matted + 0.72 * fine) {
            let sd = normalize(spray_dir(xz) + pd * 0.6);
            phi = sd * (0.35 + 0.7 * pk) + tuft_out * 0.5;
            theta = sd * (0.25 + 1.25 * fc * fc) * kd.bend.y;
        }
    }
    phi += un;
    if (tall_crown) {
        // Flower stalks rise through the middle. Outside leaves lean
        // outward and curl back, with a little crosswise scatter. Rotate
        // the flat blade with its arch so it catches light on both sides.
        let skirt = select(crown_rim, 0.16 * crown_rim, head);
        let fan = crown_ray + face * (0.23 + 0.14 * fc);
        let arch = fan / max(length(fan), 1e-4);
        let habit = (0.47 + 0.5 * cl) * crown_strength;
        phi = mix(phi, arch * (0.05 + kd.bend.x * (0.12 + 0.78 * skirt)) + un * 0.36, habit);
        theta = mix(theta, arch * kd.bend.y * (0.14 + 1.19 * skirt) * (0.78 + 0.44 * fc), habit);
        yaw = atan2(arch.x, arch.y) + (fw - 0.5) * 1.6;
    }
    if (leaf) {
        // A leaf of the rosette: rooted at its heart, pointing outwards
        // (each a little aside), lying low in the sward and arcing over to
        // the ground.
        let wl = length(weed.xy);
        let o0 = -weed.xy / max(wl, 1e-4);
        let la = (rnd(&ws) - 0.5) * 1.5;
        let out = vec2<f32>(o0.x * cos(la) - o0.y * sin(la), o0.x * sin(la) + o0.y * cos(la));
        // (The kind's `plants`: a plant's leaves rise from all over its
        // crown, not from one point. Its own random numbers, so a rosette
        // without it is as it was.)
        var ps = hash_u(ws ^ 2246822519u);
        let pl = kd.edge.z;
        let rf = rnd(&ps);
        let rxz = xz + weed.xy * (0.9 - 0.5 * pl * rf);
        root = vec3<f32>(rxz.x, ground_at(pa, rxz), rxz.y);
        yaw = atan2(out.x, out.y);
        face = out;
        // Each leaf its own length, breadth and lift: the outer ones lie
        // on the ground, the inner ones lift a little; a rosette is of one
        // kind (its random number's quarter): long wavy leaves that lift
        // (dock), lobed ones (dandelion), oval ones (plantain), narrow
        // jagged ones (thistle).
        let wk = u32(weed.w * 4.0);
        // (A plant's leaves are a hand to a span long, longer on a big crown,
        // not as long as the crown is wide.)
        let l0 = rnd(&ws);
        len = max(mix(weed.z * (0.4 + 0.85 * l0), 0.06 + 0.5 * weed.z * (0.35 + 0.65 * l0), pl) * mix(0.5, 1.0, thin) * mix(0.6, 1.0, far), 0.02);
        let lw = rnd(&ws);
        var broad = 0.44;
        if (wk == 1u) {
            broad = 0.28;
        } else if (wk == 2u) {
            broad = 0.62;
        } else if (wk == 3u) {
            broad = 0.36;
        }
        // (The kind's `low`: narrower leaves.)
        bw = len * broad * mix(1.0, 0.7, kd.edge.x) * (0.7 + 0.6 * lw) * min(boost, 1.6);
        let lift = rnd(&ws);
        // (A dock's and a thistle's leaves stand up out of the grass, a
        // dandelion's lift a little, a plantain's lie on it.)
        var low = 0.5;
        if (wk == 1u) {
            low = 0.75;
        } else if (wk == 2u) {
            low = 0.95;
        }
        let arc = rnd(&ws);
        phi = out * (low + 0.6 * lift);
        theta = out * (0.15 + 0.6 * arc);
        if (kd.edge.x > 0.001) {
            // (Lying low: each leaf starts well over and arcs on to the
            // ground, one a little, the next right over, of unequal
            // lengths.)
            phi = mix(phi, out * (0.5 * low + 0.6 + 0.55 * lift), kd.edge.x);
            theta = mix(theta, out * (0.2 + 1.2 * arc * arc), kd.edge.x);
            len *= mix(1.0, 0.7 + 0.6 * fract(lift * 7.31 + arc * 3.17), kd.edge.x);
        }
        if (wk == 0u) {
            len *= 1.15;
        }
        // (The kind's `tall`: a share of the rosettes are plants in stem,
        // their leaves longer and standing up out of the sward.)
        // (Lying low, such a plant is a mound: more and shorter leaves,
        // from upright at its heart to flat at its skirt, all arcing over.)
        if (fract(weed.w * 37.3) < kd.grow.y) {
            len *= mix(1.45, 0.85, kd.edge.x);
            phi = mix(phi * 0.5, out * (0.45 + 1.0 * lift), kd.edge.x);
            theta = mix(theta, out * (0.45 + 0.9 * arc), kd.edge.x);
        }
        if (pl > 0.001) {
            // (The kind's `plants`: the leaves at a crown's heart stand up
            // out of the grass and arc over, those round its skirt lie lower
            // and bend down into the sward, each its own way; a plant in
            // stem stands taller still.)
            let ro = clamp(wl / max(weed.z, 1e-3) * (0.1 + 0.5 * rf) / 0.6, 0.0, 1.0);
            let pu = rnd(&ps);
            let pb = rnd(&ps);
            var up_a = 0.3 + 0.7 * ro + 0.4 * pu * pu;
            var ln = (1.1 - 0.25 * ro) * (1.0 + 0.21 * vigour);
            if (fract(weed.w * 37.3) < kd.grow.y) {
                up_a *= 0.6;
                ln *= 1.3;
            }
            phi = mix(phi, out * up_a, pl);
            theta = mix(theta, out * (0.6 + 1.1 * pb), pl);
            // (Broad leaves; and a plant draws down into the sward well
            // before the blades' reach ends, so the last plants in sight
            // are small ones, not a line of big ones.)
            len *= mix(1.0, ln * mix(1.0, 0.45, smoothstep(0.28, 0.52, dr / far_d)), pl);
            bw *= 1.0 + 0.5 * pl;
        }
    }
    // Wind: a slow sway, gust waves travelling downwind and a flutter;
    // the bend angle grows with the blade's length, so the tip moves with
    // the square of the height.
    let wdir = sim.wind.xy;
    let wside = vec2<f32>(-wdir.y, wdir.x);
    let along = dot(xz, wdir);
    let t = sim.eye.w;
    let gn = vnoise(vec2<f32>(along - t * sim.wind2.x, dot(xz, wside) * 0.55) / max(sim.wind2.y, 0.5));
    let gust = smoothstep(0.3, 0.85, gn);
    let ph = rnd(&s);
    let stiff = kd.bend.z;
    // Tall lawn stands (Kind::Lawn) sway together over a few metres,
    // slower in long reeds. Smaller eddies travel inside the main gust.
    // Use the nominal height so neighbouring stems never drift out of phase.
    var sway_rate = sim.wind2.w;
    var crosswind = 0.0;
    var response = 1.0;
    if (u32(pa.info.z) == 1u && kd.shape.x > 0.16 && fine < 0.001) {
        let stand = smoothstep(0.16, 1.6, kd.shape.x);
        sway_rate *= mix(1.0, 0.56, stand) * (0.8 + 0.25 * stiff);
        let eddy_uv = vec2<f32>(along - t * sim.wind2.x * 0.32, dot(xz, wside));
        let eddy = vnoise(eddy_uv / (1.2 + stand) + vec2<f32>(3.7, 8.2)) * 2.0 - 1.0;
        crosswind = eddy * 0.66 + (cn - 0.5) * 0.58;
        // Exposed stalks give way, sheltered ones stand upright. Limit
        // the leverage of long stems so the whole stand does not flatten.
        response = (1.0 - 0.46 * stand) * (0.78 + 0.44 * (ph - 0.5) + 0.35 * (cn - 0.5))
            / (1.0 + 0.64 * max(len - 0.45, 0.0));
    }
    let sway = sin(6.2832 * (t * sway_rate - along * 0.045) + ph * 1.3);
    let push = (sim.wind.z * (0.6 + 0.4 * sway) + sim.wind.w * gust) * response;
    let wet = sim.lod2.z;
    let soft = (len / 0.5 + 0.3) / (1.0 + 2.5 * stiff) * (1.0 - 0.2 * wet);
    let fl = sin(t * (5.5 + 5.0 * ph) + ph * 40.0) * sim.wind2.z * (0.35 + gust);
    theta += ((wdir + wside * crosswind) * push * 0.5 + wside * fl * 0.12) * soft;
    // Soaked blades droop over along their bend.
    let bd0 = theta + phi + face * 0.01;
    theta += normalize(bd0) * wet * sim.lod2.w * (1.0 - 0.6 * stiff) * clamp(len / max(kd.shape.x, 0.01), 0.3, 1.3);
    // Trampled: the root lies over along the press, the arc relaxes.
    let tr = trample_at(xz);
    let ta = min(length(tr), 1.0);
    let tk = rnd(&s);
    if (ta > 0.002) {
        let k = smoothstep(0.0, 1.0, ta) * (0.8 + 0.2 * tk);
        let td = tr / max(ta, 1e-4);
        phi = mix(phi, td * 1.42, k);
        theta = theta * (1.0 - 0.8 * k) + td * 0.2 * k;
    }
    let bv = phi + theta;
    let bl = length(bv);
    let bdir = select(face, bv / max(bl, 1e-5), bl > 1e-4);
    // A fine sward's blade is a tiller: a few thin leaves rising out of one
    // foot, close together and spreading a little, drawn in one strip as
    // broad at its top as they spread (the draw cuts the leaves out of it).
    // It bends over flatwise, the way it leans, each a little turned.
    let tiller = fine > 0.001 && !head && !leaf && !stem;
    if (tiller) {
        // (Each its own spread; a dead stem's leaves lie close along it.)
        // (The kind's `tangle`: narrower sprays, turned every way to
        // their bend, so one shows its leaves side by side and the next
        // one over another.)
        let tw = rnd(&fr);
        let ty = rnd(&fr);
        bw = len * mix(0.2 + 0.42 * tw, 0.14 + 0.34 * tw * tw, kd.far.z) * select(1.0, 0.5, lying);
        yaw = atan2(bdir.x, bdir.y) + (ty - 0.5) * mix(0.9, 2.8, kd.far.z);
    }
    let a0 = clamp(dot(phi, bdir), 0.0, 1.5);
    let ab = clamp(dot(theta, bdir), 0.0, 2.7 - a0);
    let b3 = vec3<f32>(bdir.x, 0.0, bdir.y);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let t0 = sin(a0) * b3 + cos(a0) * up;
    let t1 = sin(a0 + ab) * b3 + cos(a0 + ab) * up;
    var p1 = t0 * (len / 3.0);
    var p2 = t0 * (len * 2.0 / 3.0);
    var p3 = t0 * len;
    if (ab > 1e-3) {
        let r = len / ab;
        p3 = r * ((cos(a0) - cos(a0 + ab)) * b3 + (sin(a0 + ab) - sin(a0)) * up);
        let hk = 4.0 / 3.0 * tan(ab * 0.25) * r;
        p1 = t0 * hk;
        p2 = p3 - t1 * hk;
    }
    // Long leaves sag over at the tip under their own weight (more when
    // wet); stalks and ears stand stiffer.
    let sag = kd.more.y * (0.4 + 0.9 * rnd(&s)) * clamp(len / 0.5, 0.3, 2.0) * (1.0 + wet * 0.8) * select(1.0, 0.15, head) * (1.0 - 0.6 * ta);
    p3 += (b3 * 0.4 - up) * len * sag * 0.32;
    p2 += (b3 * 0.2 - up * 0.3) * len * sag * 0.22;
    // A fine sward's blades turn aside out of their bend, each its own
    // way: tips point every way, some blades in an S.
    if (fine > 0.001 && !leaf) {
        let sd = vec3<f32>(bdir.y, 0.0, -bdir.x);
        let k1 = (rnd(&fr) - 0.5) * fine;
        let k2 = (rnd(&fr) - 0.5) * fine;
        p2 += sd * (len * k1 * 0.3);
        p3 += sd * (len * (k1 * 0.15 + k2 * 0.4));
    }
    p3.y = max(p3.y, len * 0.04);
    // Wheat: the heavy ear nods over (more when wet).
    var ear = kd.ear.x;
    var earw_m = kd.ear.y;
    // (A kind with no wheat ear but an ear width carries its seed heads as
    // loose panicles that width across: longer and nodding further over.)
    let panicle = head && kd.ear.x <= 0.0 && kd.ear.y > 0.0;
    if (head) {
        ear = select(0.17, 0.14, panicle);
        earw_m = select(bw * 2.6, kd.ear.y, panicle);
    }
    let nod = (0.45 + 0.8 * rnd(&s)) * (1.0 + wet * 1.2) * (1.0 - 0.7 * ta) * select(1.0, 1.3, panicle);
    if (ear > 0.0) {
        p3 += (b3 * 0.55 - up * 0.8) * len * ear * 0.6 * nod;
        p2 += (b3 * 0.3 - up * 0.2) * len * ear * 0.3 * nod;
    }
    // Colour: per-blade brightness and hue, sun-bleached patches.
    // (A fine sward's blades differ less from each other far off, where
    // the eye no longer tells them apart: its distance is calm, not
    // speckled.)
    let calm = 1.0 - 0.55 * fine * smoothstep(5.0, 22.0, d);
    let vr = kd.root.w * calm;
    let br = 1.0 + vr * (rnd(&s) - 0.5) * 0.9;
    let hue = (rnd(&s) - 0.5) * vr;
    let dry = clamp(kd.tip.w * dry_at(xz) * 1.5 + (rnd(&s) - 0.72) * kd.tip.w * 0.7, 0.0, 1.0);
    // Each blade has an age: fresh and yellow-green, mature and a deeper
    // blue-green, or old and olive; seed heads ripen towards the dry colour.
    let age = rnd(&s);
    var agec = vec3<f32>(1.0);
    if (age < 0.3) {
        agec = vec3<f32>(1.1, 1.12, 0.8);
    } else if (age < 0.75) {
        agec = vec3<f32>(0.78, 0.94, 1.08);
    } else {
        agec = vec3<f32>(0.82, 0.74, 0.52);
    }
    agec = mix(vec3<f32>(1.0), agec, clamp(vr * 1.2, 0.0, 1.0));
    var tipc = mix(kd.tip.rgb * agec, kd.dry.rgb, dry) * br * vec3<f32>(1.0 + hue * 0.7, 1.0, 1.0 - hue * 0.9) * (1.0 + 0.1 * ta);
    if (head) {
        // (A panicle's stalk stays green; only the panicle itself is
        // straw-green, drawn in the fragment shader.)
        tipc = mix(tipc, kd.dry.rgb * br, select(0.65, 0.12, panicle));
    }
    var rootc = mix(kd.root.rgb * mix(vec3<f32>(1.0), agec, 0.5), kd.dry.rgb * 0.45, dry * 0.4) * br * (1.0 - 0.1 * ta);
    var dead = false;
    // A fine sward: its patches' colours; a share of blades dead and straw
    // coloured from root to tip; roots nearer the tips' colour (no dark
    // foot under each blade).
    if (fine > 0.001) {
        if (kd.look.y > 0.001) {
            tipc = mottled(tipc, kd.dry.rgb, mo, kd.look.y);
            rootc = mottled(rootc, kd.dry.rgb * 0.6, mo, kd.look.y);
        }
        // (Dead and straw coloured: most of the stems that lie matted, few
        // of the leaves that stand.)
        let straw = rnd(&fr);
        // (In a dead patch, the kind's `mixed`, half of the standing leaves
        // and nearly all the matted ones are dead; a thin stem is dead more
        // often than not.)
        if (straw < max(select((0.02 + 0.3 * kd.tip.w + 0.1 * mo.z * kd.look.y) * calm + 0.5 * deadp, 0.6 + 0.35 * deadp, lying) * fine, select(0.0, 0.6, stem))) {
            tipc = kd.dry.rgb * (0.75 + 0.5 * rnd(&fr));
            rootc = tipc * 0.7;
            dead = true;
        }
        rootc = mix(rootc, tipc * 0.62, 0.55 * fine);
    }
    // A living blade takes the ground's own green from foot to tip, a
    // little lighter at the tip (the kind's `blend`), and the sward's tone
    // where it stands, each clump its own (the kind's `tone`).
    if (kd.look.w > 0.001 && !dead && !head) {
        let g = mix(kd.root.rgb, kd.tip.rgb, 0.7) * mix(1.0, br, 0.5);
        tipc = mix(tipc, g * (1.0 + kd.leaf.x), kd.look.w);
        rootc = mix(rootc, g, kd.look.w);
    }
    if (dot(kd.tone, vec4<f32>(1.0)) > 0.001) {
        let tv = vary(xz, 0.0);
        let ct = 1.0 + 0.9 * kd.tone.w * clumpy(xz);
        tipc = toned(tipc, tv, kd.tone) * ct;
        rootc = toned(rootc, tv, kd.tone) * ct;
    }
    // Broad swathes lighter and darker across the wind (the kind's
    // `swathe`).
    if (kd.swath.x > 0.0) {
        let sf = swathe_k(kd, xz, sim.wind.xy);
        tipc *= sf;
        rootc *= mix(1.0, sf, 0.7);
    }
    // Some blades have dried, bleached tips (the kind's `dry_tips`).
    let dry_tip = (rnd(&s) < kd.tip.w * mix(0.45, 0.3, fine) * calm * kd.leaf.y) && !leaf;
    // Shorter than the sward around it: deeper in shade.
    var occ = clamp(len / max(kd.shape.x, 0.01), 0.25, 1.0);
    if (leaf) {
        // A weed's leaves: a little deeper and greyer a green than the
        // grass (a thistle's the greyest), the same from foot to tip. Each
        // leaf its own shade; a few old ones yellow.
        let lb = 0.66 + 0.5 * rnd(&ws);
        let old = smoothstep(0.82, 0.97, rnd(&ws));
        let lg = kd.tip.rgb * kd.weed.rgb * mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.9524, 1.3448), weed.w * weed.w);
        // (The kind's `plants`: each plant its own muted green, a little
        // yellower or greyer and lighter or darker than the next.)
        let pt = fract(weed.w * 5.77);
        let pv = mix(vec3<f32>(1.0), mix(vec3<f32>(1.12, 1.05, 0.84), vec3<f32>(0.9, 0.97, 1.1), pt) * (0.88 + 0.26 * fract(weed.w * 13.3)), 0.8 * kd.edge.z);
        // (A plant's leaves stand in the full sun, clear of the sward's own
        // shade: a deeper green, so they read darker than the grass.)
        tipc = mix(lg * pv * (1.0 - 0.3 * kd.edge.z), kd.dry.rgb * 0.7, old * 0.6) * lb;
        rootc = tipc * 0.9;
        occ = 1.0;
    }
    // The voxel style (the field's `voxel`, the grid's edge): the blade is
    // a straight square column standing in the middle of its grid cell, a
    // whole number of half-voxels tall (at least one), axis-aligned, its own
    // breadth under the cell's, so two in one cell nest, never coincide.
    let vx = sim.stamps_n.y;
    if (vx > 0.0) {
        let cell = (floor(xz / vx) + 0.5) * vx;
        root = vec3<f32>(cell.x, ground_at(pa, cell), cell.y);
        let step = vx * 0.5;
        // Mostly short and medium blocks between fewer tall stems (the
        // cube of a random number: a quarter of the kind's height on
        // average), shorter with distance, so the far sward settles into an
        // even, low texture before the blocks end.
        let hr = rnd(&s);
        let fade = smoothstep(sim.lod.x * 0.5, far_d, dr);
        len = kd.shape.x * (0.3 + 1.3 * hr * hr) * (1.0 - 0.55 * fade);
        len = max(round(len / step), 1.0) * step;
        bw = vx * (0.56 + 0.34 * rnd(&s));
        yaw = 0.0;
        p1 = vec3<f32>(0.0, len / 3.0, 0.0);
        p2 = vec3<f32>(0.0, len * 2.0 / 3.0, 0.0);
        p3 = vec3<f32>(0.0, len, 0.0);
    }
    // Flags: ear start (share of the length, 8 bits), ear width as a
    // multiple of the stalk's (quarter steps), the bucket, a weed's leaf
    // (bit 18) and its rosette's kind (bits 19 and 20), a fine sward's tiller
    // (bit 21), the kind, a dried tip.
    let ear0 = select(0u, u32(clamp(1.0 - ear, 0.0, 1.0) * 255.0), ear > 0.0);
    let earw = u32(clamp(earw_m / max(bw, 1e-4) * 4.0, 0.0, 255.0));
    let flags = ear0 | (earw << 8u) | (bk << 16u) | (select(0u, 1u | (min(u32(weed.w * 4.0), 3u) << 1u), leaf) << 18u) | (select(0u, 1u, tiller) << 21u) | (min(u32(pa.info.z), 3u) << 24u) | (select(0u, 1u, dry_tip) << 26u);
    let slot = atomicAdd(&args[bk * 4u + 1u], 1u);
    if (slot >= sim.caps[bk]) {
        return;
    }
    blades[sim.bases[bk] + slot] = Blade(
        vec4<f32>(root, bw),
        vec4<f32>(p1, len),
        vec4<f32>(p2, yaw),
        vec4<f32>(p3, occ),
        vec4<u32>(pack_rgb(rootc), pack_rgb(tipc), flags, s),
    );
}

// ---- clamp the counts to the buckets --------------------------------------
@compute @workgroup_size(1)
fn cs_finish() {
    for (var b = 0u; b < 3u; b += 1u) {
        let n = atomicLoad(&args[b * 4u + 1u]);
        atomicStore(&args[b * 4u + 1u], min(n, sim.caps[b]));
    }
}
