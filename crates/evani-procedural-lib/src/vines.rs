//! Vines, Gothic Hand-Drawn (vegetation-vines; Evani.commons column 173): an
//! old ivy as its reference draws one. Two rope-like woody stems twine up
//! out of a mound of leaves, one of them bends over at the top into a long
//! limb that arches away and thins to a hanging runner; leafy runners hang
//! from the limb and end in curls, side shoots and tendrils leave the trunk,
//! and the mound under it carries ivy, strap-leaved grass, sprigs of blue
//! buds and nodding bluebells that glow.
//!
//! The style is in the shapes and the tones. Every stem is a faceted rope
//! (three strands laid round each other, each strand's crest pale, its
//! flanks grey, the grooves between them dark), so the engine's ink outline
//! finds its edges. Every leaf is a five-lobed blade folded along its
//! veins: each lobe's two halves in two tones of one grey (the half towards
//! the light the paler), raised pale veins, and a dark backing a little
//! larger than the blade, which is the pen line round it. Leaves come in
//! three depths of tone (the outer ones pale, the ones behind them dark),
//! as a wash drawing layers them. The bluebells and buds are the only
//! colour: a pale ice blue that glows. In a game without the recipe stage
//! the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The runners grow as ivy generators grow
//! them (a chain of short steps, each a mix of the way it was heading, a
//! slow random pull and gravity that grows with the length hanging free,
//! the headings averaged so the runner sweeps); stems taper to their tips
//! and the leaves get smaller along a runner; the stems' sections are
//! carried along their curves by double reflection, so only the lay of the
//! strands twists them; the leaf is English ivy's young leaf (five pointed
//! lobes, a heart-shaped base, veins fanning from the stalk) and the
//! flowers are the bluebell's (a stalk bent over at its tip, a narrow bell
//! with six tips turned out).

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the vine's height to its highest leaf (m), how leafy it is
/// (a share of the reference's) and how many bluebells stand in the mound.
pub const HEIGHT: f32 = 1.36;
pub const LEAVES: f32 = 1.0;
pub const BELLS: f32 = 6.0;
/// The leaves' pale grey, the stems' dark grey and the bluebells' light
/// (linear).
pub const COLOR: V3 = [0.225, 0.235, 0.275];
pub const STEM: V3 = [0.045, 0.047, 0.06];
pub const LIGHT: V3 = [0.46, 0.72, 1.0];
/// The ink of the pen lines round the leaves and of the mound's deep shade.
const INK: V3 = [0.006, 0.007, 0.011];
/// The leaves' three depths of tone, each its lit and its shaded half, over
/// the leaf colour; the stems' grooves, flanks and crests over the stem
/// colour; the veins and the grass blades' two halves over the leaf colour.
const LEAF_TONES: [P2; 3] = [[1.0, 0.66], [0.45, 0.28], [0.13, 0.075]];
const STEM_TONES: [f32; 3] = [0.3, 1.0, 4.0];
const VEIN: f32 = 3.4;
const BLADE_TONES: P2 = [0.9, 0.4];
/// Where the drawing's light comes from: above, to the right and in front.
const KEY: V3 = [0.451, 0.752, 0.481];
const UP: V3 = [0.0, 1.0, 0.0];
/// The upright the mound lies round (x, z) and its half sizes (m).
const MID: P2 = [0.02, 0.0];
const MOUND: P2 = [0.96, 0.42];

/// The parts, by tone.
const P_INK: usize = 0;
const P_STEM: usize = 1;
const P_LEAF: usize = 4;
const P_VEIN: usize = 10;
const P_BLADE: usize = 11;
const P_BUD: usize = 13;
const P_BELL: usize = 15;
const P_HEART: usize = 17;
const P_MOUND: usize = 18;
const PARTS: usize = 19;

/// The spine the stems follow (m): up the trunk (its top is `SPINE[TOP]`),
/// over into the limb and out along it to where it thins to a runner.
const SPINE: [V3; 17] = [
    [0.36, 0.0, 0.0],
    [0.325, 0.2, 0.03],
    [0.36, 0.39, 0.05],
    [0.41, 0.58, 0.02],
    [0.39, 0.78, -0.02],
    [0.36, 0.94, -0.03],
    [0.31, 1.06, 0.0],
    [0.22, 1.13, 0.03],
    [0.1, 1.15, 0.05],
    [-0.02, 1.12, 0.06],
    [-0.14, 1.1, 0.05],
    [-0.26, 1.125, 0.03],
    [-0.38, 1.12, 0.03],
    [-0.49, 1.07, 0.05],
    [-0.58, 1.01, 0.07],
    [-0.66, 0.94, 0.08],
    [-0.72, 0.86, 0.09],
];
const TOP: f32 = 6.0 / 16.0;

/// The ivy leaf, lobe by lobe round from the right of its stalk (across,
/// along; the blade is 1 long from its stalk to its tip): the notch before
/// the lobe, a tooth, its tip, a tooth. The next lobe's notch closes it.
const IVY: [[P2; 4]; 5] = [
    [[0.0, 0.07], [0.26, -0.1], [0.56, -0.02], [0.52, 0.22]],
    [[0.4, 0.34], [0.62, 0.42], [0.78, 0.66], [0.48, 0.74]],
    [[0.2, 0.68], [0.2, 0.86], [0.0, 1.08], [-0.2, 0.86]],
    [[-0.2, 0.68], [-0.48, 0.74], [-0.78, 0.66], [-0.62, 0.42]],
    [[-0.4, 0.34], [-0.52, 0.22], [-0.56, -0.02], [-0.26, -0.1]],
];
/// A young leaf near a runner's tip: three lobes.
const YOUNG: [[P2; 4]; 3] = [[[0.0, 0.06], [0.3, 0.02], [0.66, 0.4], [0.46, 0.56]], [[0.22, 0.62], [0.2, 0.84], [0.0, 1.06], [-0.2, 0.84]], [[-0.22, 0.62], [-0.46, 0.56], [-0.66, 0.4], [-0.3, 0.02]]];
/// Where the veins meet (across, along).
const HUB: P2 = [0.0, 0.26];

fn add(a: V3, c: V3) -> V3 {
    [a[0] + c[0], a[1] + c[1], a[2] + c[2]]
}

fn sub(a: V3, c: V3) -> V3 {
    [a[0] - c[0], a[1] - c[1], a[2] - c[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn cross(a: V3, c: V3) -> V3 {
    [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]]
}

fn dot(a: V3, c: V3) -> f32 {
    a[0] * c[0] + a[1] * c[1] + a[2] * c[2]
}

fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
}

fn mix(a: V3, c: V3, t: f32) -> V3 {
    add(mul(a, 1.0 - t), mul(c, t))
}

fn mean(pts: &[V3]) -> V3 {
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / pts.len().max(1) as f32)
}

/// `v` turned about the unit axis `a` by `t` radians.
fn turn(v: V3, a: V3, t: f32) -> V3 {
    let (s, c) = t.sin_cos();
    add(add(mul(v, c), mul(cross(a, v), s)), mul(a, dot(a, v) * (1.0 - c)))
}

/// A seeded pull, each part from -1 to 1.
fn jit(seed: u32, i: u32, k: u32) -> V3 {
    [sh::range(seed, i, k, -1.0, 1.0), sh::range(seed, i, k + 1, -1.0, 1.0), sh::range(seed, i, k + 2, -1.0, 1.0)]
}

/// 0 below `a`, 1 above `c`, smooth between.
fn ramp(a: f32, c: f32, x: f32) -> f32 {
    let t = ((x - a) / (c - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A value read off `keys` (at, value) at `t`, straight between them.
fn keyed(keys: &[P2], t: f32) -> f32 {
    let mut v = keys.first().map_or(0.0, |k| k[1]);
    for w in keys.windows(2) {
        if t >= w[0][0] {
            v = w[0][1] + (w[1][1] - w[0][1]) * ((t - w[0][0]) / (w[1][0] - w[0][0]).max(1e-6)).clamp(0.0, 1.0);
        }
    }
    v
}

/// The meshes the vine is laid into, by tone, the mesh density, the seed
/// and how leafy it is.
struct Kit {
    m: [MeshBuilder; PARTS],
    d: f32,
    seed: u32,
    leaves: f32,
}

impl Kit {
    fn rnd(&self, i: u32, k: u32) -> f32 {
        sh::rnd(self.seed, i, k)
    }

    fn range(&self, i: u32, k: u32, a: f32, c: f32) -> f32 {
        sh::range(self.seed, i, k, a, c)
    }

    /// How many of `n` things at this density and leafiness.
    fn count(&self, n: f32) -> u32 {
        (n * self.leaves * self.d.max(0.4)).round().max(1.0) as u32
    }
}

/// A flat polygon (a fan from its first point) facing `toward`; `soft`
/// leans its shading that way too, so a folded blade shades as one leaf.
fn fan(m: &mut MeshBuilder, pts: &[V3], toward: V3, soft: f32) {
    if pts.len() < 3 {
        return;
    }
    let mut n = [0.0f32; 3];
    for (i, p) in pts.iter().enumerate() {
        let q = pts[(i + 1) % pts.len()];
        n[0] += (p[1] - q[1]) * (p[2] + q[2]);
        n[1] += (p[2] - q[2]) * (p[0] + q[0]);
        n[2] += (p[0] - q[0]) * (p[1] + q[1]);
    }
    if dot(n, n) < 1e-18 {
        return;
    }
    let mut n = normalize(n);
    if dot(n, toward) < 0.0 {
        n = mul(n, -1.0);
    }
    let shade = if soft > 0.0 { normalize(add(n, mul(normalize(toward), soft))) } else { n };
    let base = m.vertex(pts[0], shade);
    for p in &pts[1..] {
        m.vertex(*p, shade);
    }
    for i in 1..pts.len() as u32 - 1 {
        m.tri(base, base + i, base + i + 1);
    }
}

/// A smooth curve through `c` (Catmull-Rom), `per` steps a span.
fn spline(c: &[V3], per: u32) -> Vec<V3> {
    let n = c.len();
    if n < 3 {
        return c.to_vec();
    }
    let per = per.max(1);
    let at = |i: isize| c[i.clamp(0, n as isize - 1) as usize];
    let mut out = Vec::with_capacity((n - 1) * per as usize + 1);
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for s in 0..per {
            let t = s as f32 / per as f32;
            out.push(std::array::from_fn(|k| 0.5 * (2.0 * p1[k] + (p2[k] - p0[k]) * t + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t * t + (3.0 * p1[k] - p0[k] - 3.0 * p2[k] + p3[k]) * t * t * t)));
        }
    }
    out.push(c[n - 1]);
    out
}

/// A frame at every point of `p` (the way it heads, and two directions
/// across it), carried from one point to the next by two reflections, so it
/// never spins about the curve.
fn frames(p: &[V3]) -> Vec<[V3; 3]> {
    let n = p.len();
    let mut out = Vec::with_capacity(n);
    if n < 2 {
        return out;
    }
    let tan = |i: usize| normalize(sub(p[(i + 1).min(n - 1)], p[i.saturating_sub(1)]));
    let t0 = tan(0);
    let mut r = normalize(cross(t0, if t0[1].abs() < 0.9 { UP } else { [1.0, 0.0, 0.0] }));
    out.push([t0, r, cross(t0, r)]);
    for i in 0..n - 1 {
        let (t, next) = (tan(i), tan(i + 1));
        let v1 = sub(p[i + 1], p[i]);
        let c1 = dot(v1, v1).max(1e-12);
        let rl = sub(r, mul(v1, 2.0 / c1 * dot(v1, r)));
        let tl = sub(t, mul(v1, 2.0 / c1 * dot(v1, t)));
        let v2 = sub(next, tl);
        let c2 = dot(v2, v2);
        r = if c2 > 1e-12 { sub(rl, mul(v2, 2.0 / c2 * dot(v2, rl))) } else { rl };
        r = normalize(sub(r, mul(next, dot(r, next))));
        out.push([next, r, cross(next, r)]);
    }
    out
}

/// How far along `p` each of its points is (m).
fn runs(p: &[V3]) -> Vec<f32> {
    let mut run = Vec::with_capacity(p.len());
    let mut at = 0.0f32;
    for (i, q) in p.iter().enumerate() {
        if i > 0 {
            at += len(sub(*q, p[i - 1]));
        }
        run.push(at);
    }
    run
}

/// A faceted tube along `path`: `sides` flat sides, `r(t)` thick (t from 0
/// at its start to 1 at its end), each side laid into the part `tone` names
/// for the way it faces there.
fn tube(k: &mut Kit, path: &[V3], r: &dyn Fn(f32) -> f32, sides: u32, tone: &dyn Fn(V3, usize) -> usize) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let fr = frames(path);
    let s = sides.max(3);
    let at = |i: usize, a: f32| add(mul(fr[i][1], a.cos()), mul(fr[i][2], a.sin()));
    let rad = |i: usize| r(i as f32 / (n - 1) as f32).max(0.0006);
    for i in 0..n - 1 {
        let (r0, r1) = (rad(i), rad(i + 1));
        for j in 0..s {
            let (a0, a1) = (j as f32 / s as f32 * sh::TAU, (j + 1) as f32 / s as f32 * sh::TAU);
            let am = (a0 + a1) * 0.5;
            let (n0, n1) = (at(i, am), at(i + 1, am));
            let m = &mut k.m[tone(n0, i).min(PARTS - 1)];
            let b = m.vertex(add(path[i], mul(at(i, a0), r0)), n0);
            m.vertex(add(path[i], mul(at(i, a1), r0)), n0);
            m.vertex(add(path[i + 1], mul(at(i + 1, a1), r1)), n1);
            m.vertex(add(path[i + 1], mul(at(i + 1, a0), r1)), n1);
            m.quad(b, b + 1, b + 2, b + 3);
        }
    }
}

/// A thin stem's tones: its lit side grey, the rest dark.
fn thin(n: V3, _: usize) -> usize {
    if dot(n, KEY) > 0.35 { P_STEM + 1 } else { P_STEM }
}

/// A rope along `centre`, `r(t)` thick: three strands laid round each
/// other, a turn every `lay` metres, the first at `phase`. Each strand's
/// crest is pale where it faces the light, its flanks grey, the grooves
/// between the strands dark.
fn rope(k: &mut Kit, centre: &[V3], r: &dyn Fn(f32) -> f32, lay: f32, phase: f32) {
    let n = centre.len();
    if n < 2 {
        return;
    }
    let (fr, run) = (frames(centre), runs(centre));
    for j in 0..3u32 {
        let path: Vec<V3> = (0..n)
            .map(|i| {
                let a = phase + j as f32 * sh::TAU / 3.0 + run[i] / lay * sh::TAU;
                add(centre[i], mul(add(mul(fr[i][1], a.cos()), mul(fr[i][2], a.sin())), r(i as f32 / (n - 1) as f32) * 0.5))
            })
            .collect();
        let tone = |nn: V3, i: usize| {
            let out = normalize(sub(path[i], centre[i]));
            if dot(nn, out) < -0.1 {
                P_STEM
            } else if dot(nn, KEY) > 0.25 {
                P_STEM + 2
            } else {
                P_STEM + 1
            }
        };
        tube(k, &path, &|t| r(t) * 0.56, 5, &tone);
    }
}

/// One leaf: where its stalk meets the blade, the way the blade faces, the
/// way its tip points, how long it is (m) and its depth of tone (0 pale, 1
/// grey, 2 dark).
#[derive(Clone, Copy)]
struct Leaf {
    at: V3,
    face: V3,
    tip: V3,
    size: f32,
    tone: usize,
}

/// A leaf's blade: lobes folded along their veins, each lobe's half towards
/// the light the paler; raised veins; a dark backing a little larger than
/// the blade (the pen line round it) and a dark underside.
fn leaf(k: &mut Kit, l: &Leaf, id: u32) {
    let n = normalize(l.face);
    let along = sub(l.tip, mul(n, dot(l.tip, n)));
    if dot(along, along) < 1e-10 || l.size < 1e-4 {
        return;
    }
    let v = normalize(along);
    let u = cross(v, n);
    let tone = l.tone.min(2);
    let full = l.size > 0.075;
    let lobes: &[[P2; 4]] = if full { &IVY } else { &YOUNG };
    let broad = k.range(id, 31, 0.92, 1.1);
    let at = |p: P2, w: f32| add(l.at, add(add(mul(u, p[0] * broad * l.size), mul(v, (p[1] - 0.06) * l.size)), mul(n, w * l.size)));
    let hub = at(HUB, 0.02);
    let rim = (0.0075 / l.size).clamp(0.05, 0.16);
    let mut edge: Vec<(P2, f32)> = Vec::with_capacity(lobes.len() * 4);
    for (i, lobe) in lobes.iter().enumerate() {
        let i = i as u32;
        let close = lobes[(i as usize + 1) % lobes.len()][0];
        // The lobe's own length, and how far its tip hangs back.
        let (long, droop) = (k.range(id, 40 + i, 0.9, 1.12), k.range(id, 50 + i, 0.04, 0.1));
        let tip2 = [HUB[0] + (lobe[2][0] - HUB[0]) * long, HUB[1] + (lobe[2][1] - HUB[1]) * long];
        let (s0, t0, tip, t1, s1) = (at(lobe[0], 0.006), at(lobe[1], -0.012), at(tip2, -droop), at(lobe[3], -0.012), at(close, 0.006));
        let (a, b) = ([hub, s0, t0, tip], [hub, tip, t1, s1]);
        // The half towards the light is the paler one.
        let rib = mul(add(hub, tip), 0.5);
        let lit = dot(sub(mean(&a), rib), [0.6, 0.8, 0.0]) > 0.0;
        fan(&mut k.m[P_LEAF + tone * 2 + usize::from(!lit)], &a, n, 0.9);
        fan(&mut k.m[P_LEAF + tone * 2 + usize::from(lit)], &b, n, 0.9);
        // Its vein, and two side veins on a full leaf's larger lobes.
        let veins = if tone == 2 { P_LEAF + 3 } else { P_VEIN };
        let lift = mul(n, 0.004 * l.size + 0.0006);
        let across = normalize(cross(n, sub(tip, hub)));
        let w = 0.021 * l.size;
        fan(&mut k.m[veins], &[add(add(hub, mul(across, w)), lift), add(mix(hub, tip, 0.93), lift), add(sub(hub, mul(across, w)), lift)], n, 0.9);
        if full && (1..4).contains(&i) {
            let from = mix(hub, tip, 0.42);
            let back = mul(normalize(sub(tip, hub)), 0.016 * l.size);
            for tooth in [t0, t1] {
                fan(&mut k.m[veins], &[add(add(from, back), lift), add(mix(from, tooth, 0.8), lift), add(sub(from, back), lift)], n, 0.9);
            }
        }
        edge.extend([(lobe[0], 0.006), (lobe[1], -0.012), (tip2, -droop), (lobe[3], -0.012)]);
    }
    // The backing and the underside: the outline a little larger, behind.
    // They follow the blade's own relief, a little behind it.
    let wide = |e: &(P2, f32), w: f32| at([HUB[0] + (e.0[0] - HUB[0]) * (1.0 + rim), HUB[1] + (e.0[1] - HUB[1]) * (1.0 + rim)], e.1 + w);
    let mut back = vec![at(HUB, 0.0)];
    back.extend(edge.iter().map(|e| wide(e, -0.022)));
    back.push(wide(&edge[0], -0.022));
    fan(&mut k.m[P_INK], &back, n, 0.0);
    let mut under = vec![at(HUB, -0.006)];
    under.extend(edge.iter().map(|e| wide(e, -0.028)));
    under.push(wide(&edge[0], -0.028));
    fan(&mut k.m[P_LEAF + 5], &under, mul(n, -1.0), 0.0);
}

/// A leaf's stalk from the stem at `from` to the blade at `to`.
fn stalk(k: &mut Kit, from: V3, to: V3, r: f32) {
    let bow = add(mix(from, to, 0.5), [0.0, len(sub(to, from)) * 0.18, 0.0]);
    tube(k, &[from, bow, to], &|t| r * (1.0 - 0.4 * t), 3, &thin);
}

/// The way out from the mound's upright at `p` (level).
fn outward(p: V3) -> V3 {
    let o = [p[0] - MID[0], 0.0, p[2] - MID[1]];
    if dot(o, o) > 1e-8 { normalize(o) } else { [0.0, 0.0, 1.0] }
}

/// The side of the plant `p` is on: its front (+z) or its back.
fn front(p: V3) -> V3 {
    [0.0, 0.0, if p[2] >= MID[1] - 0.03 { 1.0 } else { -1.0 }]
}

/// A curl on the end of `path`: it winds on in the plane facing `face`,
/// `turns` round, tightening from `radius` to a fifth of it.
fn curl(path: &mut Vec<V3>, radius: f32, turns: f32, face: V3, d: f32) {
    let n = path.len();
    if n < 2 || radius <= 0.0 {
        return;
    }
    let mut h = normalize(sub(path[n - 1], path[n - 2]));
    let axis = sub(face, mul(h, dot(face, h)));
    if dot(axis, axis) < 1e-8 {
        return;
    }
    let axis = normalize(axis);
    let steps = ((20.0 * turns) * d.max(0.5)).round().max(6.0) as u32;
    let da = turns * sh::TAU / steps as f32;
    let mut p = path[n - 1];
    for i in 0..steps {
        let rr = radius * (1.0 - 0.8 * (i as f32 + 0.5) / steps as f32);
        h = turn(h, axis, da);
        p = add(p, mul(h, rr * da));
        path.push(p);
    }
}

/// A runner grown from `start` heading `heading`, `length` long: each step
/// mixes the way it was heading, a slow random pull (`sway`) and gravity
/// that grows with the length hanging free (`weight`); the headings are
/// averaged, so it sweeps rather than shakes.
fn grow(k: &Kit, start: V3, heading: V3, length: f32, sway: f32, weight: f32, id: u32) -> Vec<V3> {
    let n = ((length / 0.02) * k.d.max(0.5)).round().max(4.0) as u32;
    let step = length / n as f32;
    let (mut p, mut dir) = (start, normalize(heading));
    let ph = [k.rnd(id, 1) * sh::TAU, k.rnd(id, 2) * sh::TAU, k.rnd(id, 3) * sh::TAU];
    let mut out = vec![p];
    for i in 0..n {
        let t = (i + 1) as f32 / n as f32;
        let pull = [(t * 7.0 + ph[0]).sin(), 0.3 * (t * 5.0 + ph[1]).sin(), (t * 6.0 + ph[2]).cos()];
        let want = normalize(add(add(mul(dir, 0.62), mul(pull, 0.25 * sway)), [0.0, -weight * (0.25 + 1.1 * t) * 0.3, 0.0]));
        dir = normalize(add(dir, want));
        p = add(p, mul(dir, step));
        out.push(p);
    }
    out
}

/// What a runner carries: how thick it is at its start and its tip (m), the
/// radius of the curl on its end (0: none), the way that curl faces, a leaf
/// every so many metres (0: bare), the leaves' sizes at its start and its
/// tip (m) and the share of them that are dark.
#[derive(Clone, Copy)]
struct Dress {
    r: P2,
    curl: f32,
    face: V3,
    every: f32,
    size: P2,
    dark: f32,
}

/// A runner along `path`: its stem, the curl on its end and its leaves, set
/// alternately to either side, smaller towards its tip.
fn runner(k: &mut Kit, mut path: Vec<V3>, d: &Dress, id: u32) {
    if path.len() < 2 {
        return;
    }
    let bare = path.len();
    curl(&mut path, d.curl, k.range(id, 4, 1.1, 1.5), d.face, k.d);
    tube(k, &path, &|t| d.r[0] + (d.r[1] - d.r[0]) * t, 4, &thin);
    if d.every <= 0.0 {
        return;
    }
    let run = runs(&path[..bare]);
    let total = run.last().copied().unwrap_or(0.0);
    let (mut next, mut q, mut i) = (d.every * k.range(id, 5, 0.25, 0.6), 0u32, 1usize);
    while i < bare && next < total - 0.015 {
        if run[i] < next {
            i += 1;
            continue;
        }
        let (p, t) = (path[i], next / total.max(1e-6));
        let heading = normalize(sub(path[i], path[i - 1]));
        let lid = id.wrapping_mul(131).wrapping_add(q);
        let out = normalize(add(mul(outward(p), 0.45), mul(front(p), 0.75)));
        let side = if q.is_multiple_of(2) { 1.0 } else { -1.0 };
        let across = normalize(cross(heading, out));
        let size = (d.size[0] + (d.size[1] - d.size[0]) * t) * k.range(lid, 6, 0.85, 1.15);
        let at = add(p, add(mul(across, side * size * 0.3), mul(out, size * 0.12)));
        let face = add(add(mul(out, 0.8), mul(UP, 0.28)), add(mul(across, side * 0.3), mul(jit(k.seed, lid, 7), 0.22)));
        let tip = add(add([0.0, -0.8, 0.0], mul(across, side * 0.65)), mul(jit(k.seed, lid, 10), 0.3));
        let tone = if k.rnd(lid, 13) < d.dark { 2 } else { usize::from(k.rnd(lid, 14) < 0.28) };
        stalk(k, p, at, 0.0035 + size * 0.012);
        leaf(k, &Leaf { at, face, tip, size, tone }, lid);
        // A dark leaf behind some of them.
        if tone < 2 && k.rnd(lid, 15) < 0.3 {
            let at = add(at, add(mul(out, -size * 0.25), mul(jit(k.seed, lid, 16), size * 0.35)));
            leaf(k, &Leaf { at, face: add(face, mul(jit(k.seed, lid, 19), 0.5)), tip: add(tip, mul(jit(k.seed, lid, 22), 0.8)), size: size * 0.9, tone: 2 }, lid ^ 0x5bd1);
        }
        next += d.every * k.range(lid, 25, 0.75, 1.25) * (1.0 - 0.3 * t);
        q += 1;
    }
}

/// The trunk and the limb: two ropes twined round the spine up the trunk,
/// the thicker one bending over into the limb, the other ending in a
/// tendril; thin stems tangled round them; and their leaves.
fn stems(k: &mut Kit) {
    let spine = spline(&SPINE, (10.0 * k.d).round().max(4.0) as u32);
    let n = spine.len();
    let fr = frames(&spine);
    let tau = |i: usize| i as f32 / (n - 1) as f32;
    // A point `off` from the spine at angle `a` round it.
    let round = |i: usize, a: f32, off: f32| add(spine[i], mul(add(mul(fr[i][1], a.cos()), mul(fr[i][2], a.sin())), off));
    let twine = |t: f32| 0.05 * (1.0 - ramp(TOP * 0.8, TOP * 1.25, t));
    // The limb's rope: it starts beside the other and takes the spine over.
    let a: Vec<V3> = (0..n).map(|i| round(i, 0.6 + tau(i) / TOP * sh::TAU * 1.55, twine(tau(i)))).collect();
    rope(k, &a, &|t| keyed(&[[0.0, 0.047], [TOP, 0.037], [0.7, 0.027], [1.0, 0.012]], t), 0.14, 0.0);
    // The other rope: up the trunk, then a tendril off its top.
    let last = ((TOP * 1.12) * (n - 1) as f32) as usize;
    let b: Vec<V3> = (0..=last.min(n - 1)).map(|i| round(i, 0.6 + sh::PI + tau(i) / TOP * sh::TAU * 1.55, 0.05 * (1.0 - 0.25 * ramp(TOP * 0.7, TOP * 1.12, tau(i))))).collect();
    rope(k, &b, &|t| keyed(&[[0.0, 0.04], [0.8, 0.03], [1.0, 0.011]], t), 0.12, 1.0);
    if let Some(end) = b.last().copied() {
        let path = spline(&[end, add(end, [0.03, 0.07, 0.02]), add(end, [0.075, 0.15, 0.03]), add(end, [0.09, 0.2, 0.03])], (8.0 * k.d).round().max(3.0) as u32);
        runner(k, path, &Dress { r: [0.008, 0.002], curl: 0.04, face: [0.0, 0.0, -1.0], every: 0.0, size: [0.0; 2], dark: 0.0 }, 900);
    }
    // The tangle: thin stems round the trunk, some of them out along the limb.
    for j in 0..5u32 {
        let (off, turns, reach) = (k.range(j, 60, 0.03, 0.085), k.range(j, 61, 0.7, 2.4) * if j.is_multiple_of(2) { 1.0 } else { -1.0 }, k.range(j, 62, TOP * 0.9, 0.85));
        let ph = k.rnd(j, 63) * sh::TAU;
        let last = ((reach * (n - 1) as f32) as usize).min(n - 1);
        let path: Vec<V3> = (0..=last).map(|i| round(i, ph + tau(i) / TOP * sh::TAU * turns, off * (1.0 - 0.45 * ramp(TOP * 0.8, TOP * 1.3, tau(i))))).collect();
        let thick = k.range(j, 64, 0.009, 0.016);
        tube(k, &path, &|t| thick * (1.0 - 0.65 * t), 4, &thin);
    }
    // The trunk's leaves: large ones standing off it all round, dark ones
    // behind them.
    for q in 0..k.count(12.0) {
        let id = 1000 + q;
        let t = TOP * (0.1 + 0.88 * (q as f32 + k.rnd(id, 1)) / k.count(12.0) as f32);
        let i = ((t * (n - 1) as f32) as usize).min(n - 1);
        let ang = q as f32 * 2.4 + k.rnd(id, 2);
        let out = normalize(sub(round(i, ang, 1.0), spine[i]));
        // The leaves stand off to either side rather than straight before
        // the trunk, so its ropes show between them.
        let out = normalize(add(out, [out[0].signum() * 0.8, 0.0, 0.0]));
        let across = cross(fr[i][0], out);
        let size = k.range(id, 3, 0.14, 0.19);
        let at = add(spine[i], mul(out, k.range(id, 4, 0.09, 0.12)));
        let face = add(add(mul(out, 0.8), mul(UP, 0.3)), mul(jit(k.seed, id, 5), 0.2));
        let tip = add(add([0.0, -1.0, 0.0], mul(across, k.range(id, 8, -0.75, 0.75))), mul(out, 0.2));
        stalk(k, add(spine[i], mul(out, 0.05)), at, 0.006);
        leaf(k, &Leaf { at, face, tip, size, tone: usize::from(k.rnd(id, 9) > 0.72) }, id);
        for c in 0..2u32 {
            if k.rnd(id, 10 + c) < 0.35 {
                let at = add(add(spine[i], mul(out, k.range(id, 12 + c, 0.04, 0.065))), add(mul(across, k.range(id, 14 + c, -0.12, 0.12)), mul(UP, k.range(id, 16 + c, -0.1, 0.06))));
                leaf(k, &Leaf { at, face: add(face, mul(jit(k.seed, id, 18 + c * 3), 0.45)), tip: add(tip, mul(jit(k.seed, id, 24 + c * 3), 0.9)), size: size * k.range(id, 30 + c, 0.75, 1.0), tone: 2 }, id ^ (0x9e37 + c));
            }
        }
    }
    // The limb's leaves: over its top and down both its sides, smaller
    // towards its end.
    for q in 0..k.count(16.0) {
        let id = 2000 + q;
        let t = TOP * 1.08 + (0.985 - TOP * 1.08) * (q as f32 + k.rnd(id, 1)) / k.count(16.0) as f32;
        let i = ((t * (n - 1) as f32) as usize).min(n - 1);
        let level = cross(fr[i][0], UP);
        let level = if dot(level, level) > 1e-6 { normalize(level) } else { [0.0, 0.0, 1.0] };
        let a = k.range(id, 2, -2.0, 2.0);
        let out = add(mul(UP, a.cos()), mul(level, a.sin()));
        let size = (0.16 - 0.07 * ramp(TOP, 1.0, t)) * k.range(id, 3, 0.85, 1.15);
        let thick = keyed(&[[TOP, 0.037], [0.7, 0.027], [1.0, 0.012]], t);
        let at = add(spine[i], mul(out, thick + size * 0.3));
        let face = add(add(mul(out, 0.6), mul(UP, 0.35)), add(mul(level, a.sin().signum() * 0.35), mul(jit(k.seed, id, 5), 0.2)));
        let tip = add(add([0.0, -0.7, 0.0], mul(level, a.sin() * 0.5)), mul(fr[i][0], k.range(id, 8, -0.6, 0.6)));
        stalk(k, add(spine[i], mul(out, thick * 0.6)), at, 0.005);
        leaf(k, &Leaf { at, face, tip, size, tone: usize::from(k.rnd(id, 9) > 0.7) }, id);
        if k.rnd(id, 10) < 0.7 {
            let at = add(add(spine[i], mul(out, thick)), mul(jit(k.seed, id, 11), 0.07));
            leaf(k, &Leaf { at, face: add(face, mul(jit(k.seed, id, 14), 0.5)), tip: add(tip, mul(jit(k.seed, id, 17), 0.9)), size: size * 0.9, tone: 2 }, id ^ 0x7f4a);
        }
    }
    // The crown: leaves standing up and out where the trunk bends over.
    const CROWN: [(V3, V3, V3, f32, usize); 6] = [
        ([0.17, 1.22, 0.08], [-0.2, 0.3, 1.0], [-0.6, 0.8, 0.0], 0.14, 0),
        ([0.3, 1.21, 0.1], [0.1, 0.3, 1.0], [0.45, 0.9, 0.0], 0.125, 1),
        ([0.42, 1.12, 0.08], [0.3, 0.2, 1.0], [0.85, -0.3, 0.0], 0.14, 0),
        ([0.14, 1.09, 0.13], [-0.1, 0.2, 1.0], [-0.3, -0.9, 0.0], 0.17, 0),
        ([0.52, 1.08, 0.0], [0.5, 0.2, 0.8], [0.6, -0.7, 0.0], 0.12, 2),
        ([0.27, 1.18, -0.1], [0.0, 0.3, -1.0], [0.2, 0.9, 0.0], 0.14, 1),
    ];
    let top = spine[((TOP * (n - 1) as f32) as usize).min(n - 1)];
    for (q, (at, face, tip, size, tone)) in CROWN.iter().enumerate() {
        stalk(k, add(top, [0.0, 0.03, 0.0]), *at, 0.005);
        leaf(k, &Leaf { at: *at, face: *face, tip: *tip, size: *size, tone: *tone }, 2900 + q as u32);
    }
    // The limb thins to a runner that hangs from its end.
    let end = spine[n - 1];
    let path = grow(k, end, fr[n - 1][0], 0.52, 1.0, 1.3, 3000);
    runner(k, path, &Dress { r: [0.01, 0.002], curl: 0.034, face: [0.0, 0.0, 1.0], every: 0.085, size: [0.11, 0.06], dark: 0.2 }, 3000);
    // The runners that hang from the limb: where along the spine, the way
    // they leave it, how long, how heavy they hang.
    const HANG: [(f32, V3, f32, f32); 6] = [
        (0.83, [-0.1, -0.5, 0.5], 0.5, 1.3),
        (0.66, [0.1, -0.4, 0.6], 0.42, 1.4),
        (0.6, [0.2, -0.3, 0.5], 0.2, 1.5),
        (0.93, [-0.9, -0.1, 0.3], 0.42, 0.7),
        (0.74, [-0.2, -0.5, 0.3], 0.17, 1.5),
        (0.78, [-0.1, -0.4, -0.6], 0.4, 1.4),
    ];
    for (q, (t, heading, length, weight)) in HANG.iter().enumerate() {
        let id = 3100 + q as u32;
        let i = ((t * (n - 1) as f32) as usize).min(n - 1);
        let path = grow(k, add(spine[i], [0.0, -0.01, heading[2].signum() * 0.015]), *heading, *length, 1.0, *weight, id);
        let face = [0.0, 0.0, heading[2].signum()];
        runner(k, path, &Dress { r: [0.007, 0.0018], curl: 0.026, face, every: 0.08, size: [0.105, 0.05], dark: 0.2 }, id);
    }
    // Side shoots and tendrils: their course, how thick they start, their
    // curl, their leaves' spacing and size.
    const SHOOTS: [(&[V3], f32, f32, f32, f32); 9] = [
        (&[[0.45, 0.8, 0.03], [0.56, 0.83, 0.06], [0.68, 0.76, 0.08], [0.78, 0.66, 0.08], [0.84, 0.56, 0.06]], 0.012, 0.04, 0.1, 0.115),
        (&[[0.42, 0.98, 0.0], [0.52, 1.02, 0.03], [0.6, 0.97, 0.05], [0.63, 0.9, 0.05]], 0.009, 0.035, 0.09, 0.13),
        (&[[0.27, 0.9, 0.05], [0.18, 0.9, 0.07], [0.1, 0.86, 0.08]], 0.006, 0.032, 0.0, 0.0),
        (&[[0.3, 0.62, 0.06], [0.2, 0.63, 0.08], [0.13, 0.56, 0.09]], 0.006, 0.028, 0.09, 0.08),
        (&[[0.05, 1.15, 0.05], [0.02, 1.25, 0.05], [-0.04, 1.31, 0.05]], 0.006, 0.036, 0.0, 0.0),
        (&[[-0.58, 1.01, 0.07], [-0.68, 1.06, 0.08], [-0.77, 1.03, 0.08]], 0.006, 0.04, 0.0, 0.0),
        (&[[0.44, 0.45, 0.04], [0.54, 0.5, 0.07], [0.62, 0.46, 0.08]], 0.006, 0.03, 0.08, 0.09),
        (&[[-0.3, 0.3, 0.1], [-0.4, 0.46, 0.14], [-0.52, 0.54, 0.16], [-0.6, 0.5, 0.17]], 0.007, 0.03, 0.085, 0.09),
        (&[[0.3, 0.75, -0.08], [0.2, 0.8, -0.14], [0.12, 0.76, -0.18]], 0.006, 0.03, 0.08, 0.1),
    ];
    for (q, (ctrl, thick, coil, every, size)) in SHOOTS.iter().enumerate() {
        let id = 3300 + q as u32;
        let path = spline(ctrl, (7.0 * k.d).round().max(3.0) as u32);
        let face = [0.0, 0.0, if q % 3 == 1 { -1.0 } else { 1.0 }];
        runner(k, path, &Dress { r: [*thick, 0.0016], curl: *coil, face, every: *every, size: [*size, size * 0.6], dark: 0.4 }, id);
    }
}

/// The mound's height at (x, z) (m): a low dome with a rise under the trunk.
fn ground(x: f32, z: f32) -> f32 {
    let (dx, dz) = ((x - MID[0]) / MOUND[0], (z - MID[1]) / MOUND[1]);
    let q = dx * dx + dz * dz;
    if q >= 1.0 {
        return 0.0;
    }
    let bump = |cx: f32, cz: f32, r: f32, h: f32| h * (-((x - cx) * (x - cx) + (z - cz) * (z - cz)) / (r * r) * 1.2).exp();
    0.2 * (1.0 - q).powf(1.1) + (bump(0.3, 0.02, 0.3, 0.13) + bump(0.08, 0.06, 0.3, 0.12) + bump(-0.28, 0.05, 0.3, 0.06) + bump(0.66, 0.1, 0.22, 0.05)) * ramp(0.0, 0.35, 1.0 - q)
}

/// A point on the mound at (x, z) and the way the mound faces there.
fn on_ground(x: f32, z: f32) -> (V3, V3) {
    let e = 0.02;
    let n = normalize([ground(x - e, z) - ground(x + e, z), 2.0 * e, ground(x, z - e) - ground(x, z + e)]);
    ([x, ground(x, z), z], n)
}

/// The mound: dark earth and deep shade, in flat facets.
fn mound(k: &mut Kit) {
    let (sectors, rings) = ((36.0 * k.d).round().max(12.0) as u32, 6u32);
    let at = |ring: u32, s: u32| {
        let a = s as f32 / sectors as f32 * sh::TAU;
        let q = (ring as f32 / rings as f32).powf(0.8) * (0.93 + 0.07 * (3.0 * a + 0.7).sin());
        let (x, z) = (MID[0] + MOUND[0] * q * a.cos(), MID[1] + MOUND[1] * q * a.sin());
        [x, ground(x, z).max(0.0), z]
    };
    for s in 0..sectors {
        for ring in 0..rings {
            let (a, b, c, d) = (at(ring, s), at(ring + 1, s), at(ring + 1, s + 1), at(ring, s + 1));
            fan(&mut k.m[P_MOUND], &[a, b, c], UP, 0.0);
            if ring > 0 {
                fan(&mut k.m[P_MOUND], &[a, c, d], UP, 0.0);
            }
        }
    }
}

/// The ivy on the mound: leaves standing off it all over, the larger ones
/// towards its middle, dark ones under them, and small dark leaves round
/// its edge.
fn carpet(k: &mut Kit) {
    for q in 0..k.count(210.0) {
        let id = 5000 + q;
        let (a, r) = (k.rnd(id, 1) * sh::TAU, k.rnd(id, 2).sqrt() * 0.95);
        let (p, n) = on_ground(MID[0] + MOUND[0] * r * a.cos(), MID[1] + MOUND[1] * r * a.sin());
        let out = outward(p);
        let size = (0.085 + 0.1 * k.rnd(id, 3)) * (1.0 - 0.45 * r * r) * (1.0 + 0.2 * ramp(0.3, 0.0, (p[0] - 0.1).abs()));
        let at = add(p, mul(UP, 0.04 + 0.07 * k.rnd(id, 4)));
        // The leaves stand up off the heap and look out from it.
        let face = add(add(mul(n, 0.3), mul(UP, 0.4)), add(mul(out, 0.7), mul(jit(k.seed, id, 5), 0.2)));
        let tip = add(turn(out, UP, k.range(id, 8, -1.1, 1.1)), [0.0, -0.3, 0.0]);
        let pick = k.rnd(id, 9);
        let tone = if pick < 0.5 { 0 } else if pick < 0.84 { 1 } else { 2 };
        stalk(k, add(p, [0.0, -0.005, 0.0]), at, 0.004);
        leaf(k, &Leaf { at, face, tip, size, tone }, id);
        if tone < 2 && k.rnd(id, 10) < 0.45 {
            let at = add(add(p, mul(UP, 0.02)), mul(jit(k.seed, id, 11), size * 0.4));
            leaf(k, &Leaf { at, face: add(face, mul(jit(k.seed, id, 14), 0.4)), tip: add(tip, mul(jit(k.seed, id, 17), 0.9)), size: size * 0.95, tone: 2 }, id ^ 0x3c6e);
        }
    }
    // Young leaves round the edge, lying low: the fringe of the mound.
    for q in 0..k.count(170.0) {
        let id = 6000 + q;
        let (a, r) = (k.rnd(id, 1) * sh::TAU, 0.97 - 0.3 * k.rnd(id, 2) * k.rnd(id, 3));
        let (p, n) = on_ground(MID[0] + MOUND[0] * r * a.cos(), MID[1] + MOUND[1] * r * a.sin());
        let size = k.range(id, 4, 0.045, 0.072);
        let face = add(add(n, mul(UP, 1.2)), add(mul(outward(p), 0.4), mul(jit(k.seed, id, 5), 0.3)));
        let tip = add(turn(outward(p), UP, k.range(id, 8, -1.2, 1.2)), [0.0, -0.15, 0.0]);
        let at = add(p, mul(UP, 0.014 + 0.03 * k.rnd(id, 9)));
        leaf(k, &Leaf { at, face, tip, size, tone: if k.rnd(id, 10) < 0.3 { 1 } else { 2 } }, id);
    }
}

/// Strap-leaved grass: clumps of blades that rise and arch over, each
/// folded along its middle, its half towards the light the paler.
fn grass(k: &mut Kit) {
    // Where a clump stands (x, z), its blades, how high they rise (m).
    const CLUMPS: [(P2, f32, f32); 7] = [([-0.66, 0.18], 10.0, 0.3), ([-0.3, -0.05], 12.0, 0.5), ([0.56, 0.28], 11.0, 0.33), ([0.84, 0.02], 9.0, 0.38), ([-0.86, 0.02], 6.0, 0.2), ([0.2, 0.36], 5.0, 0.18), ([0.1, -0.33], 8.0, 0.3)];
    let segs = (7.0 * k.d).round().max(3.0) as u32;
    for (c, (xz, blades, high)) in CLUMPS.iter().enumerate() {
        let blades = (blades * k.leaves.clamp(0.5, 1.5)).round() as u32;
        for q in 0..blades {
            let id = 7000 + c as u32 * 64 + q;
            let a = q as f32 / blades as f32 * sh::TAU + k.rnd(id, 1);
            let out = [a.cos(), 0.0, a.sin()];
            let (base, _) = on_ground(xz[0] + out[0] * 0.03, xz[1] + out[2] * 0.03);
            let (h, reach) = (high * k.range(id, 2, 0.6, 1.2), high * k.range(id, 3, 0.45, 1.1));
            let across = cross(out, UP);
            let width = k.range(id, 4, 0.03, 0.05);
            // The blade's middle line: up, over and down again.
            let line: Vec<V3> = (0..=segs)
                .map(|s| {
                    let t = s as f32 / segs as f32;
                    add(base, add(mul(out, reach * t * (0.25 + 0.75 * t)), mul(UP, h * (1.9 * t - 1.25 * t * t))))
                })
                .collect();
            for s in 0..segs as usize {
                let (t0, t1) = (s as f32 / segs as f32, (s + 1) as f32 / segs as f32);
                let w = |t: f32| width * 0.5 * (1.0 - t).powf(0.7) * (0.6 + 0.4 * ramp(0.0, 0.2, t));
                let heading = normalize(sub(line[s + 1], line[s]));
                let lean = normalize(cross(across, heading));
                // The fold: the middle line lies below the two edges.
                let (m0, m1) = (sub(line[s], mul(lean, w(t0) * 0.35)), sub(line[s + 1], mul(lean, w(t1) * 0.35)));
                for side in [1.0f32, -1.0] {
                    let (e0, e1) = (add(line[s], mul(across, side * w(t0))), add(line[s + 1], mul(across, side * w(t1))));
                    let part = P_BLADE + usize::from(dot(mul(across, side), KEY) <= 0.0);
                    fan(&mut k.m[part], &[m0, e0, e1, m1], lean, 0.5);
                    fan(&mut k.m[P_BLADE + 1], &[m0, e0, e1, m1].map(|x| sub(x, mul(lean, 0.0015))), mul(lean, -1.0), 0.0);
                }
            }
        }
    }
}

/// Sprigs of blue buds: a thin stalk leaning out of the mound, buds set
/// alternately up its top half.
fn sprigs(k: &mut Kit) {
    // Where a sprig stands (x, z) and how long it is (m).
    const SPRIGS: [(P2, f32); 14] = [
        ([-0.25, -0.02], 0.44),
        ([-0.11, 0.12], 0.3),
        ([0.14, -0.05], 0.46),
        ([0.38, 0.34], 0.22),
        ([0.33, 0.37], 0.16),
        ([0.74, 0.1], 0.36),
        ([0.8, 0.2], 0.24),
        ([-0.55, 0.22], 0.2),
        ([-0.42, 0.3], 0.17),
        ([0.62, 0.3], 0.18),
        ([-0.72, 0.1], 0.18),
        ([0.0, 0.38], 0.14),
        ([-0.05, -0.3], 0.3),
        ([0.5, -0.3], 0.28),
    ];
    for (q, (xz, long)) in SPRIGS.iter().enumerate() {
        let id = 8000 + q as u32;
        let (base, _) = on_ground(xz[0], xz[1]);
        let lean = add(mul(outward(base), k.range(id, 1, 0.15, 0.45)), mul(jit(k.seed, id, 2), 0.15));
        let path = spline(&[base, add(base, add(mul(UP, long * 0.4), mul(lean, long * 0.15))), add(base, add(mul(UP, long * 0.75), mul(lean, long * 0.45))), add(base, add(mul(UP, long * 0.97), mul(lean, long * 0.9)))], (4.0 * k.d).round().max(2.0) as u32);
        tube(k, &path, &|t| 0.0045 * (1.0 - 0.6 * t), 3, &thin);
        let buds = (long * 46.0).round().clamp(6.0, 16.0) as u32;
        for j in 0..buds {
            let t = 0.42 + 0.58 * (j as f32 + 0.5) / buds as f32;
            let i = ((t * (path.len() - 1) as f32) as usize).min(path.len() - 2);
            let heading = normalize(sub(path[i + 1], path[i]));
            let side = normalize(cross(heading, add(front(base), mul(jit(k.seed, id, 5 + j), 0.5))));
            let axis = normalize(add(heading, mul(side, if j.is_multiple_of(2) { 0.6 } else { -0.6 })));
            let (l, w) = (k.range(id, 20 + j, 0.018, 0.026) * (1.15 - 0.4 * t), 0.0065);
            let foot = add(mix(path[i], path[i + 1], 0.5), mul(axis, 0.004));
            let (e1, e2) = (normalize(cross(axis, UP)), normalize(cross(axis, cross(axis, UP))));
            let (waist, tip) = (add(foot, mul(axis, l * 0.4)), add(foot, mul(axis, l)));
            let ring = [add(waist, mul(e1, w)), add(waist, mul(e2, w)), sub(waist, mul(e1, w)), sub(waist, mul(e2, w))];
            let part = P_BUD + usize::from((j + q as u32).is_multiple_of(3));
            for c in 0..4 {
                let (r0, r1) = (ring[c], ring[(c + 1) % 4]);
                let face = sub(mul(add(r0, r1), 0.5), waist);
                fan(&mut k.m[part], &[foot, r0, r1], face, 0.0);
                fan(&mut k.m[part], &[tip, r0, r1], face, 0.0);
            }
        }
    }
}

/// The bluebells: a stalk that rises out of the mound and bends over at its
/// tip, and a narrow bell hanging from it, six tips turned out, pale and
/// glowing, deeper blue at its crown, white inside.
fn bells(k: &mut Kit, count: u32) {
    // The stalk's foot on the mound (x, z), the top of its bend and where
    // the bell hangs from.
    const BELLS: [(P2, V3, V3); 6] = [
        ([0.04, 0.22], [-0.05, 0.72, 0.2], [-0.085, 0.675, 0.2]),
        ([0.08, 0.25], [0.03, 0.63, 0.26], [-0.01, 0.585, 0.27]),
        ([0.13, 0.28], [0.13, 0.52, 0.3], [0.165, 0.48, 0.31]),
        ([-0.62, 0.25], [-0.7, 0.31, 0.25], [-0.745, 0.27, 0.25]),
        ([0.7, 0.2], [0.82, 0.5, 0.2], [0.855, 0.455, 0.2]),
        ([0.72, 0.24], [0.77, 0.38, 0.25], [0.8, 0.345, 0.25]),
    ];
    let sides = if k.d > 0.6 { 12u32 } else { 6 };
    for (foot, apex, hang) in BELLS.iter().take(count as usize) {
        let (base, _) = on_ground(foot[0], foot[1]);
        let over = [hang[0] - apex[0], 0.0, hang[2] - apex[2]];
        let rise = add(mix(base, *apex, 0.55), [-over[0] * 0.6, 0.03, 0.0]);
        let before = [apex[0] - over[0] * 0.9, apex[1] - 0.035, apex[2]];
        let path = spline(&[base, rise, before, *apex, *hang], (6.0 * k.d).round().max(3.0) as u32);
        tube(k, &path, &|t| 0.0065 - 0.003 * t, 4, &thin);
        // The bell: rings down its axis (how far down, how wide, as shares
        // of its length).
        const RINGS: [P2; 6] = [[0.0, 0.1], [0.08, 0.22], [0.3, 0.3], [0.6, 0.32], [0.85, 0.36], [1.0, 0.46]];
        let long = 0.088;
        let axis = normalize(add([0.0, -1.0, 0.0], mul(over, 3.0)));
        let e1 = normalize(cross(axis, [0.0, 0.0, 1.0]));
        let e2 = cross(axis, e1);
        let at = |ring: usize, s: u32, shrink: f32| {
            let a = s as f32 / sides as f32 * sh::TAU;
            // The mouth: tips turned out, the joins between them drawn in.
            let (wide, down) = if ring + 1 == RINGS.len() { if s.is_multiple_of(2) { (1.35, 0.12) } else { (0.9, -0.07) } } else { (1.0, 0.0) };
            add(add(*hang, mul(axis, (RINGS[ring][0] + down) * long)), mul(add(mul(e1, a.cos()), mul(e2, a.sin())), RINGS[ring][1] * long * wide * shrink))
        };
        let centre = |ring: usize| add(*hang, mul(axis, RINGS[ring][0] * long));
        for ring in 0..RINGS.len() - 1 {
            for s in 0..sides {
                let quad = [at(ring, s, 1.0), at(ring, s + 1, 1.0), at(ring + 1, s + 1, 1.0), at(ring + 1, s, 1.0)];
                let out = sub(mean(&quad), mul(add(centre(ring), centre(ring + 1)), 0.5));
                fan(&mut k.m[P_BELL + usize::from(ring < 1)], &quad, out, 0.0);
                if ring >= 2 {
                    let quad = [at(ring, s, 0.92), at(ring, s + 1, 0.92), at(ring + 1, s + 1, 0.92), at(ring + 1, s, 0.92)];
                    fan(&mut k.m[P_HEART], &quad, mul(out, -1.0), 0.0);
                }
            }
        }
    }
}

fn done(m: MeshBuilder, scale: f32) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    geo::transform(&mut m, [scale; 3], [0.0; 3]);
    // Nothing dips under the ground it stands on.
    for v in &mut m.vertices {
        v[1] = v[1].max(0.001);
    }
    m
}

/// A painted tone `rgb`: the catalogue's layered concrete surface, aged and
/// tinted, so it draws as a matt wash with a soft mottle and a fine grain
/// (the Gothic bollards' wash, column 166; `rough` is how far the cast
/// shows).
fn wash(rgb: V3, rough: f32, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.72, rgb[1] * 0.73, rgb[2] * 0.76])
        .set_colour(2, [rgb[0] * 1.35, rgb[1] * 1.35, rgb[2] * 1.33])
        .number(0, 0.9)
        .number(1, 0.35)
        .number(2, 0.3)
        .number(5, 0.3)
        .number(6, 0.45)
        .number(7, 0.1)
        .number(8, rough)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.25)
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let scale = (v.f("height") / HEIGHT).max(0.05);
    let (leaf_rgb, stem_rgb, light) = (v.color("color"), v.color("stem"), v.color("light"));
    let mut k = Kit { m: Default::default(), d, seed, leaves: v.f("leaves").clamp(0.2, 1.5) };
    mound(&mut k);
    stems(&mut k);
    carpet(&mut k);
    grass(&mut k);
    sprigs(&mut k);
    bells(&mut k, v.f("bells").round().clamp(0.0, 6.0) as u32);
    let m: Vec<Mesh> = k.m.into_iter().map(|b| done(b, scale)).collect();
    let tint = |c: V3, t: f32| mul(c, t);
    let glow = |rgb: V3, power: f32, sd: u32| presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, rgb).number(0, power / 8.0).seed(seed ^ sd);
    let mut parts = Vec::with_capacity(PARTS);
    for (i, mesh) in m.into_iter().enumerate() {
        let sd = seed ^ (i as u32 + 1);
        parts.push(match i {
            P_INK => Part::new(mesh, INK).material("stone"),
            1..=3 => Part::surfaced(mesh, wash(tint(stem_rgb, STEM_TONES[i - P_STEM]), 0.6, sd)),
            4..=9 => Part::surfaced(mesh, wash(tint(leaf_rgb, LEAF_TONES[(i - P_LEAF) / 2][(i - P_LEAF) % 2]), 0.3, sd)),
            P_VEIN => Part::new(mesh, tint(leaf_rgb, VEIN)).material("stone"),
            11 | 12 => Part::surfaced(mesh, wash(tint(leaf_rgb, BLADE_TONES[i - P_BLADE]), 0.3, sd)),
            P_BUD => Part::surfaced(mesh, glow([light[0] * 0.75, light[1] * 0.85, light[2]], 0.5, 0x21)),
            14 => Part::new(mesh, [light[0] * 0.2, light[1] * 0.3, light[2] * 0.5]).material("stone"),
            P_BELL => Part::surfaced(mesh, glow([light[0] * 1.3, light[1] * 1.15, light[2]], 0.9, 0x22)),
            16 => Part::surfaced(mesh, glow([light[0] * 0.55, light[1] * 0.7, light[2] * 0.9], 0.5, 0x23)),
            P_HEART => Part::surfaced(mesh, glow([0.92, 0.97, 1.0], 1.6, 0x24)),
            _ => Part::new(mesh, [INK[0] * 2.2, INK[1] * 2.2, INK[2] * 2.2]).material("stone"),
        });
    }
    parts.retain(|p| !p.mesh.indices.is_empty());
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(parts: &[Part]) -> usize {
        parts.iter().map(|x| x.mesh.indices.len() / 3).sum()
    }

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("vegetation-vines") else { panic!("the asset is not in this build") };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        match a.generate(&v, u64::from(seed), evani_procedural::REALISM) {
            Output::Parts(p) => p,
            _ => panic!("parts expected"),
        }
    }

    fn bounds(parts: &[Part]) -> (V3, V3) {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in parts.iter().flat_map(|p| p.mesh.vertices.iter()) {
            for c in 0..3 {
                lo[c] = lo[c].min(v[c]);
                hi[c] = hi[c].max(v[c]);
            }
        }
        (lo, hi)
    }

    /// The vine stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground, it is as high and as wide as its reference draws it, every
    /// part is sound and the painted parts carry their materials.
    #[test]
    fn the_vines_stay_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("vegetation-vines: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 15, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1] < 0.02 && hi[1] > HEIGHT * 0.92 && hi[1] < HEIGHT * 1.08, "{} to {} high", lo[1], hi[1]);
        assert!(lo[0] < -0.85 && lo[0] > -1.25 && hi[0] > 0.85 && hi[0] < 1.25, "{} to {} wide", lo[0], hi[0]);
        assert!(lo[2] > -0.9 && hi[2] < 0.9, "{} to {} deep", lo[2], hi[2]);
    }

    /// The same seed makes the same vine; another seed moves its leaves and
    /// runners, never where it stands or how large it is.
    #[test]
    fn the_seed_moves_the_leaves_not_the_plant() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        assert_ne!(a[P_LEAF].mesh, other[P_LEAF].mesh, "the leaves did not move");
        assert_eq!(a[P_MOUND].mesh, other[P_MOUND].mesh, "the mound moved with the seed");
        assert_eq!(a[P_BELL].mesh, other[P_BELL].mesh, "the bluebells moved with the seed");
        let ((lo, hi), (lo2, hi2)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((lo[c] - lo2[c]).abs() < 0.2 && (hi[c] - hi2[c]).abs() < 0.2, "axis {c}: {} to {} against {} to {}", lo[c], hi[c], lo2[c], hi2[c]);
        }
    }

    /// The knobs do what they say: the height scales the whole plant, fewer
    /// leaves draw fewer triangles, and no bluebells leaves no bell.
    #[test]
    fn the_knobs_scale_the_plant() {
        let (base, tall) = (made(&[], 3, 1.0), made(&[("height", HEIGHT * 2.0)], 3, 1.0));
        let ((_, hi), (_, hi2)) = (bounds(&base), bounds(&tall));
        assert!((hi2[1] / hi[1] - 2.0).abs() < 0.02, "{} against {}", hi2[1], hi[1]);
        let sparse = made(&[("leaves", 0.4)], 3, 1.0);
        assert!(count(&sparse) < count(&base) * 3 / 4, "{} against {}", count(&sparse), count(&base));
        let none = made(&[("bells", 0.0)], 3, 1.0);
        assert_eq!(none.len(), PARTS - 3, "the bell's parts are still there");
        let one = made(&[("bells", 1.0)], 3, 1.0);
        assert!(count(&one) > count(&none) && count(&one) < count(&base), "one bell");
    }

    /// A frame carried along a curve stays square to it and does not spin:
    /// along a straight line it never turns, round a level circle its
    /// upright stays upright.
    #[test]
    fn frames_are_carried_without_spin() {
        let line: Vec<V3> = (0..20).map(|i| [i as f32 * 0.1, 0.0, 0.0]).collect();
        let fr = frames(&line);
        assert!(fr.iter().all(|f| len(sub(f[1], fr[0][1])) < 1e-4), "it turned along a straight line");
        let ring: Vec<V3> = (0..=64).map(|i| [(i as f32 / 64.0 * sh::TAU).cos(), 0.0, (i as f32 / 64.0 * sh::TAU).sin()]).collect();
        let fr = frames(&ring);
        for f in &fr {
            assert!(dot(f[0], f[1]).abs() < 1e-3 && dot(f[0], f[2]).abs() < 1e-3 && dot(f[1], f[2]).abs() < 1e-3, "not square");
            assert!((len(f[1]) - 1.0).abs() < 1e-3 && (len(f[2]) - 1.0).abs() < 1e-3, "not units");
        }
        let (first, last) = (fr[0], fr[fr.len() - 1]);
        assert!(dot(first[1], last[1]) > 0.99, "it spun round a level circle: {:?} to {:?}", first[1], last[1]);
    }

    /// A runner left to hang ends lower than it starts and heads down at its
    /// end; its curl stays within its radius of where it began.
    #[test]
    fn runners_hang_and_curl() {
        let k = Kit { m: Default::default(), d: 1.0, seed: 5, leaves: 1.0 };
        let mut path = grow(&k, [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], 0.5, 1.0, 1.4, 9);
        let n = path.len();
        assert!(path[n - 1][1] < 0.8, "it did not hang: {:?}", path[n - 1]);
        assert!(normalize(sub(path[n - 1], path[n - 2]))[1] < -0.7, "it does not head down at its end");
        let total: f32 = path.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
        assert!((total - 0.5).abs() < 0.01, "{total} m long");
        let end = path[n - 1];
        curl(&mut path, 0.03, 1.3, [0.0, 0.0, 1.0], 1.0);
        assert!(path.len() > n, "no curl");
        assert!(path[n..].iter().all(|p| len(sub(*p, end)) < 0.065), "the curl ran away");
    }
}
