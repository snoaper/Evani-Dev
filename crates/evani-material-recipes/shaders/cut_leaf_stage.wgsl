// evani.shader.recipes.cut_leaf_stage
// The colour pass's shading of an oak leaf spray (cut_leaf.wgsl, cut-out kind
// 7): each leaf its own shade and tilt, folded a little along its midrib, so
// a spray reads as separate small leaves, some catching the light and some
// in their neighbours' shade (g.d.y the leaf's shade); crisp edges, never
// blended with what is behind. Only the foliage
// material's shader carries it, mat_cut spliced to call it for kind 7
// (shader.rs `leaf_cut`). Written fresh for Evani.Dev.

fn rc_cut_leaf_n(f: MatFrame, g: RcCutG, n: vec3<f32>, o: RcCutOut) -> RcCutOut {
    var r = o;
    // Each leaf's own shade, a paler midrib, and the blade folded along it.
    // A far-filled card (extras bit 4: g.top 2 or 3, the rivers' crowns)
    // keeps the same mean shade with less spread, and once its leaves are
    // only a few pixels across they fade to the card's own shade and normal
    // (lv): each sub-pixel leaf's own tilt and shade glinted as grey speckle
    // over every distant crown. Other leaves: lv 1, as before.
    //
    // The hedgerow's broad leaves (bd: rc_cut_broad marks them, g.nb.x 2)
    // instead: a darker, sunken midrib and faint side veins slanting to the
    // tip (vn), shown while the veins are a few pixels apart (a leaf some
    // 0.17 of the card long), each half of the blade tilted its own way so
    // the light and the sheen break up across the leaf. Every other leaf's
    // values are as before (the selects' first arguments, vn 0).
    let fk = g.top > 1.5;
    let bd = g.nb.x > 1.5;
    let ax = abs(g.d.x);
    let px = max(.5 * (length(f.duvx) + length(f.duvy)), 1e-7);
    let lv = select(1., smoothstep(1.5, 5., g.mc / px), fk);
    let vf = fract(g.nb.y * 6. - ax * .9);
    let vn = select(0., (1. - smoothstep(.05, .14, min(vf, 1. - vf))) * smoothstep(.1, .2, ax) * smoothstep(3., 7., .028 / px) * lv, bd);
    // A broad leaf is also shaded along its blade, darker at its base
    // under the leaves above it and lighter to its tip, and its blade
    // curves along its length, so its light and sheen move across it.
    r.k = mix(.75, select(.35, .5, fk) + select(.8, .5, fk) * g.d.y, lv) * (1. + lv * select(.25, -.3, bd) * (1. - smoothstep(0., .12, ax)) - .16 * vn) * select(1., .78 + .36 * g.nb.y, bd);
    // A leaf's edge stays crisp: only its faintest pixels keep the
    // partial-coverage mark, so the tonemap pass doesn't blend most of each
    // leaf's rim with the sky behind (pale fringes round every leaf of a
    // crown), yet a crown's outline isn't dithered.
    r.c = select(1., o.c, o.c < .4);
    let ac = vec2<f32>(-g.na.y, g.na.x);
    let t = rc_tuv(f, n) * (g.na * ((g.d.y - .5) * select(1.1, 1.6, bd) - .25 * vn + select(0., (g.nb.y - .55) * .9, bd)) + ac * (select(g.d.x * .6, sign(g.d.x) * (.45 + .5 * ax), bd) + (fract(g.d.y * 7.) - .5) * 1.3));
    r.n = normalize(n + t * lv);
    return r;
}
