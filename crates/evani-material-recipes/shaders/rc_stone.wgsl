// evani.shader.rc.stone
// Stone (recipe 6, batch 1 build plan section 3, package P4). Written fresh
// for Evani.Dev. World space (plan 2.3): one dominant-axis projection up to
// Medium, two blended from High, so slopes show no hard seam; strata follow
// world height.
//   numbers: na = rough, vein amount, vein scale (1-50 per m), grain scale
//            (1-200 per m); nb = layering, glints, edge translucency, pits;
//            nc = tile size (.1-2 m), chequer (batch 3); crystalline (9)
//            reads 1, 2, 4, 6, 7 as its dark share (0-.5), crystal size
//            spread (0-.5), buff feldspar (0-.8), quartz (0-.6) and the
//            variation inside each crystal (0-2)
//   colours: A colour 1, B colour 2, C vein (and ore, and the clastic matrix)
//   variants: 0 granular, 1 veined, 2 layered, 3 ore; batch 2: 4 porous,
//             5 ropy, 6 clastic, 7 flowstone (the vein scale sets their
//             feature size, `pits` how many holes or clasts); batch 3:
//             8 terrazzo (chips of colours B and C set in a cement of colour
//             A, ground flat; chip size from the grain scale, how many from
//             the vein amount); 9 crystalline (granite: 3D crystals of four
//             minerals, no projection, so curved stone shows no seam);
//             10 bedded (sandstone: uneven, tilted beds of their own tones,
//             iron lines, sand grains and pits); 11 water-worn (pebbles:
//             3D specks, straight veins, fine pits); 12 broken (medium
//             rocks: grains, foliation ribbons, seams or iron fissures)
//   extras: parallax (bit 0), glints (bit 1), translucency (bit 2), tiles
//           (bit 3: square slabs from the layout helper (its basket with one
//           unit a block, the chequer), batch 3 B3-P1, each its own cut of
//           the stone; with chequer, every other slab takes C as its colour,
//           veined in A: black and white marble)
// Levels (q, the detail group): lite draws what low draws
// (every tier keeps the pattern; before critic round 1 lite was a flat two-colour noise); low draws
// the mottle, grains, veins, strata and ore, anti-aliased; medium adds grain
// normals within 25 m and the edge-light rim; high adds glints, the blended
// projection and 2-step parallax within 8 m; ultra parallaxes everywhere.
// Tiles: lite draws the chequer and the joints flat; low adds each slab's own
// cut and tone; medium a bevel at the joints.

// Pieces (docs/materials/SHADER_BUDGET.md "Recipe pieces"): this file is the
// stone recipe's common part (rc_stone, the helpers two pieces share and the
// structs rc_stone reads). Each paint family is its own piece with its own
// material shader and its own 32 KB stage share: granular
// (rc_stone_granular.wgsl: 0-8 and 10), crystalline (rc_stone_crystalline.wgsl:
// 9), water-worn (rc_stone_worn.wgsl: 11) and broken (rc_stone_broken.wgsl:
// 12, a part of its own, `stone-broken`) and foam (rc_stone_foam.wgsl: 13,
// wave foam on dark water, a part of its own, `stone-foam`; Evani.commons
// column 143). A material's shader holds its
// own piece and the other pieces' stand-ins (rc_stone_*_stub.wgsl), which
// rc_stone never reaches for that material's variant.

// The grain cells at plane point p (x F1 .. w the cell's id).
fn rc_stone_g(b: RecBlock, p: vec2f) -> vec4f {
    return rc_voronoi2(p * rc_range(b.na.w, 1., 200.), b.seed, 1.);
}

// Crystalline (variant 9, the granite ball's own; live granite session
// rounds A-B: r9 read as an even pepper of tiny dots on a soft grey): a 3D
// crystal field over the world position, so a curved stone shows no seam.
// Each crystal has its own size (its distance over a weight 1 +- wv: mixed
// sizes, curved boundaries) and the caller warps the point first, so
// boundaries are ragged and interlock instead of running straight. One hash
// per cell gives its seed point (10 bits an axis). f1 the nearest crystal's
// weighted distance (0 at its seed), gap the margin to the second (0 on a
// boundary), a and b the two crystals' ids, c the nearest crystal's seed.
struct RcXtal {
    f1: f32,
    gap: f32,
    a: u32,
    b: u32,
    c: vec3f,
};

fn rc_stone_x3(p: vec3f, seed: u32, wv: f32) -> RcXtal {
    let fl = floor(p);
    let fr = p - fl;
    var o = RcXtal(8., 0., 0u, 0u, fl);
    var f2 = 8.;
    for (var z = -1; z <= 1; z = z + 1) {
        for (var y = -1; y <= 1; y = y + 1) {
            for (var x = -1; x <= 1; x = x + 1) {
                let off = vec3f(f32(x), f32(y), f32(z));
                let h = rc_hash3(vec3i(fl + off), seed);
                let pt = off + vec3f((vec3u(h, h >> 10u, h >> 20u) & vec3u(1023u))) / 1024.;
                let d = length(pt - fr) / (1. + wv * (2. * rc_u01(rc_pcg(h)) - 1.));
                if (d < o.f1) {
                    f2 = o.f1;
                    o.b = o.a;
                    o.f1 = d;
                    o.a = h;
                    o.c = fl + pt;
                } else if (d < f2) {
                    f2 = d;
                    o.b = h;
                }
            }
        }
    }
    o.gap = f2 - o.f1;
    return o;
}

// The granite at a point: its colour, roughness and the polish tilt of the
// crystal there (a slope in the surface's two tangents).
struct RcGranite {
    c: vec3f,
    r: f32,
    t: vec2f,
    d: vec3f,
};

struct RcWorn { c: vec3f, t: vec3f };

// The water-worn stone's noise at p, its seed offset s.
fn rc_stone_wn(b: RecBlock, p: vec3f, s: u32) -> f32 {
    return rc_vnoise3(p, b.seed + s);
}

// Its foliation's normal (seeded, kept off the vertical).
fn rc_stone_wd(b: RecBlock) -> vec3f {
    let h = rc_pcg(b.seed + 97u);
    return normalize((vec3f(vec3u(h, h >> 8u, h >> 16u) & vec3u(255u)) / 127.5 - .99) * vec3f(1., .45, 1.));
}

fn rc_stone(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    if (b.variant == 14u) {
        return rc_stone_ink(b, f, i);
    }
    if (b.variant == 13u) {
        // Wave foam (the foam piece): its own paint over the part's uv.
        return rc_stone_fm(b, f, i, q);
    }
    let gs = rc_range(b.na.w, 1., 200.);
    var w = i.world;
    let ng = normalize(i.g);
    let kg = rc_aa_world(f, 1. / gs);
    if (q >= 3u && rc_extra(b, RC_X_STONE, 0u) && (q == 4u || f.dist < 8.)) {
        // Parallax, two steps: the view slides across raised grains 1 cm high.
        let dn = dot(f.v, ng);
        let ofs = (f.v - ng * dn) / max(dn, .3) * (.01 * kg);
        let h1 = 1. - rc_stone_g(b, rc_proj(w, ng)).x;
        let h2 = 1. - rc_stone_g(b, rc_proj(w - ofs * h1, ng)).x;
        w = w - ofs * (h1 + h2) * .5;
    }
    let kv = rc_aa_world(f, .3 / rc_range(b.na.z, 1., 50.));
    let kt = rc_aa_world(f, .0016);
    let ws = rc_range(b.na.w, 100., 1000.);
    // The water-worn grain fades by the footprint's area, as granite's: by
    // its long side it was wiped off a pale band along each stone's top
    // (column 7 round 2).
    let fa = sqrt(max(length(f.dpx) * length(f.dpy), 1e-14));
    let kw = smoothstep(.75, 1.5, 1. / ws / fa);
    var s: vec4f;
    var gr = 0.;
    var gt = vec2f(0.);
    var ww: RcWorn;
    var bk: RcWorn;
    if (b.variant == 9u) {
        // Faded by the footprint's area: at the silhouette the footprint
        // stretches one way only, and its long side wiped the crystals off
        // a band round the limb (round 7's plain strip along the top).
        // Number 8 shrinks the crystals (pebbles: 0 for the granite ball).
        let g9 = gs * (1. + 3. * b.nc.x);
        let fp = 1. / g9 / fa;
        let g = rc_stone_granite(b, w, g9, fp);
        s = vec4f(g.c, 0.);
        gr = g.r;
        gt = g.t;
        ww.t = g.d;
    } else if (b.variant == 11u) {
        ww = rc_stone_ww(b, w, kw);
        s = vec4f(ww.c, 0.);
    } else if (b.variant == 12u) {
        // Broken (the broken piece): its grains' tilt goes in its own relief
        // below, so ww stays zero for it.
        bk = rc_stone_bk(b, w, kw, ws, f.v);
        s = vec4f(bk.c, 0.);
    } else if (q >= 3u) {
        let pp = rc_proj2(w, ng);
        s = mix(rc_stone_t(b, pp.a, w.y, kg, kv, kt), rc_stone_t(b, pp.b, w.y, kg, kv, kt), pp.w);
    } else {
        s = rc_stone_t(b, rc_proj(w, ng), w.y, kg, kv, kt);
    }
    var o = rc_out(i, s.rgb, select(select(mix(b.na.x, .3, s.w), b.na.x * .35, b.variant == 7u), gr, b.variant == 9u), s.w);
    if (q >= 2u) {
        let t = rc_tw(ng);
        let nr = rc_near(f);
        // Granite: each crystal's polish tilt and weathered dome; the
        // water-worn grains' own tilt (ww.t, zero for the rest).
        o.n = rc_bump(o.n, t, (gt - ww.t * t) * nr);
        let near = nr * kg;
        if (b.variant == 11u) {
            // Water-worn: the relief (about 1 mm at number 7 = 1; .6 mm
            // before round 7).
            let e = .25 / ws;
            let h = rc_stone_wh(b, w);
            o.n = rc_bump(o.n, t, (vec2f(rc_stone_wh(b, w + t[0] * e), rc_stone_wh(b, w + t[1] * e)) - h) * (1e-3 / e) * kw * b.nb.w * nr);

        } else if (b.variant == 12u) {
            // Broken: its relief and each grain's own tilt.
            o.n = rc_stone_bn(b, o.n, t, w, ws, kw, bk.t, nr);
        } else if (near > 0. && b.variant != 9u) {
            // Grain normals: each grain a low dome, flatter the more polished
            // the stone (scaled by its roughness); sandstone's a fine sand
            // (round 9: its domes read as foam), a third as strong. From
            // High both planes blend, so a column shows no seam.
            let e = .2 / gs;
            let h = rc_stone_gh(b, w, ng, q);
            let d = vec2f(rc_stone_gh(b, w + t[0] * e, ng, q), rc_stone_gh(b, w + t[1] * e, ng, q)) - vec2f(h);
            o.n = rc_bump(i.n, t, d * (-.3 * b.na.x * near * select(1., .35, b.variant == 10u) / (gs * e)));
        }
        let nt = nr * kt;
        if (nt > 0. && rc_extra(b, RC_X_STONE, 3u)) {
            // Tiles: each slab's edge eases down into its joint.
            let ts = rc_range(b.nc.x, .1, 2.);
            let h = smoothstep(0., .004, rc_lay_basket(rc_proj(w, ng), ts, 1., b.seed + 13u).e);
            let d = vec2f(smoothstep(0., .004, rc_lay_basket(rc_proj(w + t[0] * .001, ng), ts, 1., b.seed + 13u).e), smoothstep(0., .004, rc_lay_basket(rc_proj(w + t[1] * .001, ng), ts, 1., b.seed + 13u).e)) - vec2f(h);
            o.n = rc_bump(o.n, t, d * (.6 * nt));
        }
        if (b.variant >= 4u && b.variant < 8u && nr * kv > 0.) {
            // Relief of the batch 2 variants: a tenth of a feature step.
            let e = .1 / rc_range(b.na.z, 1., 50.);
            let p = rc_proj(w, ng);
            let h = rc_stone_r(b, p).x;
            let d = vec2f(rc_stone_r(b, rc_proj(w + t[0] * e, ng)).x, rc_stone_r(b, rc_proj(w + t[1] * e, ng)).x) - vec2f(h);
            o.n = rc_bump(o.n, t, d * (1.5 * nr * kv));
        }
        if (rc_extra(b, RC_X_STONE, 2u) && b.nb.z > 0.) {
            // Edge translucency (marble, alabaster, jade): a lit rim.
            o.sheen = vec4f(s.rgb * b.nb.z * 1.5, 3.);
        }
    }
    if (q >= 3u && rc_extra(b, RC_X_STONE, 1u)) {
        // Glints: mica and quartz grains catch the sun from some angles.
        let g = rc_voronoi2(rc_proj(w, ng) * gs * 2., b.seed + 3u, 1.);
        let tw = step(1. - .15 * b.nb.y, fract(g.w * 13. + dot(f.v, vec3f(3.1, 5.3, 7.7))));
        o.glint = vec3f(tw * b.nb.y * 3. * (1. - smoothstep(.1, .3, g.x)) * rc_aa_world(f, .5 / gs));
    }
    return o;
}
