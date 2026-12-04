//! Bushes, Gothic Hand-Drawn (vegetation-bushes; Evani.commons column 193):
//! a patch of undergrowth as its reference draws one. A bramble stands left
//! of the middle: woody canes rise out of one crown, arch over and branch,
//! hooked thorns all along them, toothed five-lobed leaves on short twigs,
//! pale outside and dark within. Right of it a clump of broad, ribbed
//! hosta-like leaves arches out of the ground; strap-leaved grass, nodding
//! bluebells that glow, sprigs of pale beads and of blue buds stand round
//! it, and the low ground under it all is carpeted with small leaves and
//! edged with stones.
//!
//! The style is in the shapes and the tones, as the Gothic vines draw it
//! (column 173, `crate::vines`, whose leaf, tube and wash tools this module
//! copies and adapts): every leaf is folded along its veins (the half
//! towards the light the paler) over a dark backing a little larger than
//! the blade, the pen line round it; every stem is faceted in three tones,
//! so the engine's ink outline finds its edges; the leaves come in three
//! depths of tone, as a wash drawing layers them. The bluebells and buds
//! are the only colour: a pale ice blue that glows. In a game without the
//! recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. A bramble's habit (canes that arch from one
//! crown, hooked prickles, palmate toothed leaflets) and a hosta's leaf
//! (broad, heart-based, deep arching parallel veins) follow their botany;
//! the canes are laid by hand-placed control points, as an illustrator
//! composes them, and their twigs grow as the vines' runners do (a chain of
//! short steps steered by the heading, a slow random pull and gravity).

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the bramble's height to its highest leaf (m), how leafy
/// the patch is (a share of the reference's) and how many bluebells nod.
pub const HEIGHT: f32 = 1.76;
pub const LEAVES: f32 = 1.0;
pub const BELLS: f32 = 8.0;
/// The leaves' pale grey, the canes' dark grey and the bluebells' light
/// (linear).
pub const COLOR: V3 = [0.215, 0.222, 0.258];
pub const STEM: V3 = [0.042, 0.044, 0.056];
pub const LIGHT: V3 = [0.46, 0.72, 1.0];
/// The ink of the pen lines round the leaves and of the deep shade.
const INK: V3 = [0.006, 0.007, 0.011];
/// The leaves' three depths of tone, each its lit and its shaded half, over
/// the leaf colour; the canes' back, flank and crest over the stem colour;
/// the veins and the grass blades' two halves over the leaf colour.
const LEAF_TONES: [P2; 3] = [[1.0, 0.66], [0.45, 0.28], [0.13, 0.075]];
const STEM_TONES: [f32; 3] = [0.35, 1.0, 3.6];
const VEIN: f32 = 3.0;
const BLADE_TONES: P2 = [0.85, 0.36];
/// The ground's dark earth, the stones' grey and the beads' pale grey.
const EARTH: V3 = [0.03, 0.031, 0.037];
const STONE: V3 = [0.1, 0.102, 0.114];
const BEAD: V3 = [0.62, 0.64, 0.7];
/// Where the drawing's light comes from: above, to the right and in front.
const KEY: V3 = [0.451, 0.752, 0.481];
const UP: V3 = [0.0, 1.0, 0.0];
/// The ground patch's half sizes (x, z; m) and how square its outline is
/// (a rounded diamond under the reference's three-quarter view).
const PATCH: P2 = [1.18, 0.82];
const ROUND: f32 = 1.45;
/// Where the bramble's crown is (x, z).
const CROWN: P2 = [-0.34, -0.14];

/// The parts, by tone.
const P_INK: usize = 0;
const P_STEM: usize = 1;
const P_LEAF: usize = 4;
const P_VEIN: usize = 10;
const P_BLADE: usize = 11;
const P_BUD: usize = 13;
const P_BELL: usize = 15;
const P_HEART: usize = 17;
const P_GROUND: usize = 18;
const P_BEAD: usize = 19;
const P_STONE: usize = 20;
const PARTS: usize = 21;

/// The bramble's leaf, lobe by lobe round from the right of its stalk
/// (across, along; 1 long from the stalk to the tip): the sinus before the
/// lobe, two teeth, its tip, two teeth. The next lobe's sinus closes it.
const MAPLE: [[P2; 6]; 5] = [
    [[0.0, 0.07], [0.24, -0.05], [0.44, 0.04], [0.64, 0.18], [0.5, 0.27], [0.44, 0.33]],
    [[0.32, 0.4], [0.5, 0.46], [0.56, 0.6], [0.7, 0.8], [0.5, 0.72], [0.38, 0.72]],
    [[0.19, 0.63], [0.24, 0.79], [0.13, 0.86], [0.0, 1.08], [-0.13, 0.86], [-0.24, 0.79]],
    [[-0.19, 0.63], [-0.38, 0.72], [-0.5, 0.72], [-0.7, 0.8], [-0.56, 0.6], [-0.5, 0.46]],
    [[-0.32, 0.4], [-0.44, 0.33], [-0.5, 0.27], [-0.64, 0.18], [-0.44, 0.04], [-0.24, -0.05]],
];
/// A small ground leaf: three rounded, toothed lobes.
const TREFOIL: [[P2; 6]; 3] = [
    [[0.0, 0.06], [0.32, 0.0], [0.56, 0.16], [0.66, 0.38], [0.56, 0.52], [0.36, 0.56]],
    [[0.2, 0.6], [0.34, 0.78], [0.22, 0.94], [0.0, 1.04], [-0.22, 0.94], [-0.34, 0.78]],
    [[-0.2, 0.6], [-0.36, 0.56], [-0.56, 0.52], [-0.66, 0.38], [-0.56, 0.16], [-0.32, 0.0]],
];
/// Where the veins meet (across, along).
const HUB: P2 = [0.0, 0.3];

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

/// The meshes the patch is laid into, by tone, the mesh density, the seed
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
fn tube(k: &mut Kit, path: &[V3], r: &dyn Fn(f32) -> f32, sides: u32, tone: &dyn Fn(V3) -> usize) {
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
            let m = &mut k.m[tone(n0).min(PARTS - 1)];
            let b = m.vertex(add(path[i], mul(at(i, a0), r0)), n0);
            m.vertex(add(path[i], mul(at(i, a1), r0)), n0);
            m.vertex(add(path[i + 1], mul(at(i + 1, a1), r1)), n1);
            m.vertex(add(path[i + 1], mul(at(i + 1, a0), r1)), n1);
            m.quad(b, b + 1, b + 2, b + 3);
        }
    }
}

/// A thin stem's tones: its lit side grey, the rest dark.
fn thin(n: V3) -> usize {
    if dot(n, KEY) > 0.35 { P_STEM + 1 } else { P_STEM }
}

/// A cane's tones: a pale crest where it faces the light, a grey flank,
/// a dark back (a pen drawing's hatched cane).
fn cane(n: V3) -> usize {
    let l = dot(n, KEY);
    if l > 0.55 {
        P_STEM + 2
    } else if l > -0.05 {
        P_STEM + 1
    } else {
        P_STEM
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
/// the blade (the pen line round it) and a dark underside. Small leaves
/// are trefoils.
fn leaf(k: &mut Kit, l: &Leaf, id: u32) {
    let n = normalize(l.face);
    let along = sub(l.tip, mul(n, dot(l.tip, n)));
    if dot(along, along) < 1e-10 || l.size < 1e-4 {
        return;
    }
    let v = normalize(along);
    let u = cross(v, n);
    let tone = l.tone.min(2);
    let full = l.size > 0.07;
    let lobes: &[[P2; 6]] = if full { &MAPLE } else { &TREFOIL };
    let broad = k.range(id, 31, 0.9, 1.1);
    let at = |p: P2, w: f32| add(l.at, add(add(mul(u, p[0] * broad * l.size), mul(v, (p[1] - 0.06) * l.size)), mul(n, w * l.size)));
    let hub = at(HUB, 0.02);
    let rim = (0.0075 / l.size).clamp(0.05, 0.16);
    let mut edge: Vec<(P2, f32)> = Vec::with_capacity(lobes.len() * 6);
    for (i, lobe) in lobes.iter().enumerate() {
        let i = i as u32;
        let close = lobes[(i as usize + 1) % lobes.len()][0];
        // The lobe's own length, and how far its tip hangs back.
        let (long, droop) = (k.range(id, 40 + i, 0.9, 1.12), k.range(id, 50 + i, 0.04, 0.1));
        let tip2 = [HUB[0] + (lobe[3][0] - HUB[0]) * long, HUB[1] + (lobe[3][1] - HUB[1]) * long];
        let pts = [(lobe[0], 0.006), (lobe[1], -0.008), (lobe[2], -0.016), (tip2, -droop), (lobe[4], -0.016), (lobe[5], -0.008), (close, 0.006)];
        let p: Vec<V3> = pts.iter().map(|(q, w)| at(*q, *w)).collect();
        let tip = p[3];
        let (a, b) = ([hub, p[0], p[1], p[2], p[3]], [hub, p[3], p[4], p[5], p[6]]);
        // The half towards the light is the paler one.
        let rib = mul(add(hub, tip), 0.5);
        let lit = dot(sub(mean(&a), rib), [0.6, 0.8, 0.0]) > 0.0;
        fan(&mut k.m[P_LEAF + tone * 2 + usize::from(!lit)], &a, n, 0.9);
        fan(&mut k.m[P_LEAF + tone * 2 + usize::from(lit)], &b, n, 0.9);
        // Its vein, and two side veins on a full leaf's larger lobes.
        let veins = if tone == 2 { P_LEAF + 3 } else { P_VEIN };
        let lift = mul(n, 0.004 * l.size + 0.0006);
        let across = normalize(cross(n, sub(tip, hub)));
        let w = 0.02 * l.size;
        fan(&mut k.m[veins], &[add(add(hub, mul(across, w)), lift), add(mix(hub, tip, 0.93), lift), add(sub(hub, mul(across, w)), lift)], n, 0.9);
        if full && (1..4).contains(&i) {
            let from = mix(hub, tip, 0.42);
            let back = mul(normalize(sub(tip, hub)), 0.015 * l.size);
            for tooth in [p[2], p[4]] {
                fan(&mut k.m[veins], &[add(add(from, back), lift), add(mix(from, tooth, 0.8), lift), add(sub(from, back), lift)], n, 0.9);
            }
        }
        edge.extend(pts[..6].iter().copied());
    }
    // The backing and the underside: the outline a little larger, behind.
    let wide = |e: &(P2, f32), w: f32| at([HUB[0] + (e.0[0] - HUB[0]) * (1.0 + rim), HUB[1] + (e.0[1] - HUB[1]) * (1.0 + rim)], e.1 + w);
    let mut back = vec![at(HUB, 0.0)];
    back.extend(edge.iter().map(|e| wide(e, -0.022)));
    back.push(wide(&edge[0], -0.022));
    fan(&mut k.m[P_INK], &back, n, 0.0);
    // The underside only needs the sinuses and tips: it is seen from behind.
    let mut under = vec![at(HUB, -0.006)];
    under.extend(edge.iter().step_by(3).map(|e| wide(e, -0.028)));
    under.push(wide(&edge[0], -0.028));
    fan(&mut k.m[P_LEAF + 5], &under, mul(n, -1.0), 0.0);
}

/// A leaf's stalk from the stem at `from` to the blade at `to`.
fn stalk(k: &mut Kit, from: V3, to: V3, r: f32) {
    let bow = add(mix(from, to, 0.5), [0.0, len(sub(to, from)) * 0.18, 0.0]);
    tube(k, &[from, bow, to], &|t| r * (1.0 - 0.4 * t), 3, &thin);
}

/// A hooked thorn on a cane at `p`, pointing out `out` and back down the
/// cane (`back`), `size` long: a three-sided cone in ink.
fn thorn(k: &mut Kit, p: V3, out: V3, back: V3, size: f32) {
    let dir = normalize(add(mul(out, 0.8), mul(back, 0.55)));
    let tip = add(p, mul(dir, size));
    let e1 = normalize(cross(dir, if dir[1].abs() < 0.9 { UP } else { [1.0, 0.0, 0.0] }));
    let e2 = cross(dir, e1);
    let w = size * 0.32;
    let ring: [V3; 3] = std::array::from_fn(|j| {
        let a = j as f32 / 3.0 * sh::TAU;
        add(p, add(mul(e1, a.cos() * w), mul(e2, a.sin() * w)))
    });
    for j in 0..3 {
        let (a, b) = (ring[j], ring[(j + 1) % 3]);
        let face = sub(mul(add(a, b), 0.5), p);
        fan(&mut k.m[P_INK], &[a, b, tip], face, 0.0);
    }
}

/// A twig grown from `start` heading `heading`, `length` long: each step
/// mixes the way it was heading, a slow random pull and gravity that grows
/// with the length hanging free (`weight`); the headings are averaged, so
/// it sweeps rather than shakes.
fn grow(k: &Kit, start: V3, heading: V3, length: f32, weight: f32, id: u32) -> Vec<V3> {
    let n = ((length / 0.035) * k.d.max(0.5)).round().max(3.0) as u32;
    let step = length / n as f32;
    let (mut p, mut dir) = (start, normalize(heading));
    let ph = [k.rnd(id, 1) * sh::TAU, k.rnd(id, 2) * sh::TAU, k.rnd(id, 3) * sh::TAU];
    let mut out = vec![p];
    for i in 0..n {
        let t = (i + 1) as f32 / n as f32;
        let pull = [(t * 7.0 + ph[0]).sin(), 0.3 * (t * 5.0 + ph[1]).sin(), (t * 6.0 + ph[2]).cos()];
        let want = normalize(add(add(mul(dir, 0.62), mul(pull, 0.22)), [0.0, -weight * (0.25 + 1.1 * t) * 0.3, 0.0]));
        dir = normalize(add(dir, want));
        p = add(p, mul(dir, step));
        out.push(p);
    }
    out
}

/// The bramble's main canes, by control points (m): out of the crown, up,
/// over and down. Each a thickness at its foot.
const CANES: [(&[V3], f32); 8] = [
    // The tall arch over the top, out to the right.
    (&[[-0.34, 0.0, -0.14], [-0.4, 0.5, -0.1], [-0.42, 0.95, -0.05], [-0.28, 1.3, 0.0], [-0.04, 1.44, 0.04], [0.2, 1.36, 0.05], [0.4, 1.17, 0.08], [0.48, 1.02, 0.1]], 0.034),
    // The long arch out to the left, hanging at its end.
    (&[[-0.36, 0.0, -0.12], [-0.5, 0.42, -0.06], [-0.7, 0.78, 0.0], [-0.92, 0.94, 0.05], [-1.1, 0.86, 0.08], [-1.22, 0.7, 0.1], [-1.26, 0.56, 0.1]], 0.03),
    // Up and over to the upper left.
    (&[[-0.38, 0.0, -0.18], [-0.46, 0.4, -0.2], [-0.6, 0.78, -0.16], [-0.78, 1.12, -0.1], [-0.94, 1.27, -0.05], [-1.06, 1.24, 0.0]], 0.028),
    // Up the middle and over to the right.
    (&[[-0.3, 0.0, -0.1], [-0.22, 0.45, -0.06], [-0.08, 0.86, -0.02], [0.08, 1.12, 0.0], [0.28, 1.22, -0.04], [0.42, 1.2, -0.04]], 0.026),
    // Low, out over the ground to the left front.
    (&[[-0.36, 0.0, -0.16], [-0.5, 0.3, 0.04], [-0.78, 0.5, 0.16], [-1.02, 0.48, 0.22], [-1.16, 0.36, 0.24]], 0.024),
    // Up the back and over.
    (&[[-0.34, 0.0, -0.15], [-0.3, 0.6, -0.26], [-0.24, 1.06, -0.3], [-0.1, 1.32, -0.25], [0.06, 1.42, -0.2], [0.2, 1.36, -0.16]], 0.026),
    // A short one into the leaves on the right.
    (&[[-0.32, 0.0, -0.12], [-0.16, 0.36, 0.0], [0.04, 0.62, 0.06], [0.2, 0.76, 0.06]], 0.02),
    // Up to the top on the left, a spray at its end.
    (&[[-0.37, 0.0, -0.13], [-0.52, 0.55, -0.02], [-0.6, 1.02, 0.02], [-0.52, 1.36, 0.06], [-0.4, 1.5, 0.06]], 0.024),
];

/// The bramble: its canes with their thorns, twigs grown off them, a leaf
/// at every twig's end and along it, dark leaves filling its middle.
fn bramble(k: &mut Kit) {
    for (c, (ctrl, thick)) in CANES.iter().enumerate() {
        let c = c as u32;
        let path = spline(ctrl, (7.0 * k.d).round().max(3.0) as u32);
        let n = path.len();
        let thick = *thick;
        let r = |t: f32| thick * (1.0 - 0.72 * t);
        tube(k, &path, &r, 6, &cane);
        let fr = frames(&path);
        let run = runs(&path);
        let total = run.last().copied().unwrap_or(0.0);
        // Thorns all along it, hooked back, round it in turn.
        let mut next = 0.05;
        let mut q = 0u32;
        for i in 1..n {
            while run[i] >= next && next < total - 0.03 {
                let t = next / total.max(1e-6);
                let a = q as f32 * 2.2 + k.rnd(c * 977 + q, 1);
                let out = add(mul(fr[i][1], a.cos()), mul(fr[i][2], a.sin()));
                let at = add(path[i], mul(out, r(t) * 0.9));
                thorn(k, at, out, mul(fr[i][0], -1.0), 0.016 + 0.028 * (1.0 - t));
                next += k.range(c * 977 + q, 2, 0.045, 0.07);
                q += 1;
            }
        }
        // Twigs off it, each with leaves, more towards its end.
        let twigs = k.count(4.0 + total * 4.5);
        for j in 0..twigs {
            let id = 20_000 + c * 200 + j;
            // The last stretch of every cane stays bare: its thorns show.
            let t = 0.22 + 0.62 * (j as f32 + k.rnd(id, 1)) / twigs as f32;
            let i = ((t * (n - 1) as f32) as usize).min(n - 1);
            let a = k.range(id, 2, 0.0, sh::TAU);
            let side = add(mul(fr[i][1], a.cos()), mul(fr[i][2], a.sin()));
            // Twigs head out and up a little, away from the bush's middle.
            let away = normalize([path[i][0] - CROWN[0], 0.25, path[i][2] - CROWN[1]]);
            let heading = normalize(add(add(mul(side, 0.7), mul(fr[i][0], 0.5)), mul(away, 0.6)));
            let long = k.range(id, 3, 0.1, 0.26);
            let twig = grow(k, path[i], heading, long, 0.5, id);
            let tn = twig.len();
            tube(k, &twig, &|s| r(t) * 0.42 * (1.0 - 0.6 * s), 3, &thin);
            if long > 0.17 {
                let p = twig[tn / 2];
                thorn(k, p, side, mul(heading, -1.0), 0.014);
            }
            // The twig's leaves: one at its end, one or two along it.
            let along = if long > 0.18 { 2 } else { 1 };
            for e in 0..=along {
                let lid = id * 7 + e;
                let p = if e == 0 { twig[tn - 1] } else { twig[(tn * e as usize / (along as usize + 1)).min(tn - 1)] };
                let out = normalize(add(mul(away, 0.8), mul(jit(k.seed, lid, 5), 0.5)));
                let size = if e == 0 { k.range(lid, 3, 0.13, 0.19) } else { k.range(lid, 3, 0.1, 0.15) };
                let at = add(p, mul(out, size * 0.22));
                let face = add(add(mul(out, 0.7), mul(UP, 0.45)), add([0.0, 0.0, 0.35], mul(jit(k.seed, lid, 8), 0.3)));
                let tip = add(add(mul(out, 0.6), [0.0, 0.2, 0.0]), mul(jit(k.seed, lid, 11), 0.5));
                // The leaves towards the light and out front are pale.
                let front = (p[2] - CROWN[1]) + 0.4 * (p[1] - 0.6) + 0.25 * (p[0] - CROWN[0]);
                let pick = k.rnd(lid, 14) - 0.35 * front;
                let tone = if pick < 0.4 { 0 } else if pick < 0.8 { 1 } else { 2 };
                stalk(k, p, at, 0.0035);
                leaf(k, &Leaf { at, face, tip, size, tone }, lid);
            }
        }
    }
    // The bush's dark middle: leaves in shadow filling the space between the
    // canes, so it reads as one mass behind the pale leaves.
    for q in 0..k.count(150.0) {
        let id = 40_000 + q;
        let (a, h, r) = (k.rnd(id, 1) * sh::TAU, k.rnd(id, 2), k.rnd(id, 3).sqrt());
        let centre = [CROWN[0] - 0.12, 0.25 + 1.05 * h, CROWN[1] + 0.02];
        let rad = [0.55 * (1.0 - 0.45 * h), 0.42 * (1.0 - 0.4 * h)];
        let at = [centre[0] + a.cos() * rad[0] * r, centre[1], centre[2] + a.sin() * rad[1] * r];
        let out = normalize([at[0] - centre[0] + 0.01, 0.3, at[2] - centre[2] + 0.01]);
        let face = add(add(mul(out, 0.8), mul(UP, 0.3)), mul(jit(k.seed, id, 5), 0.4));
        let tip = add(add(mul(out, 0.5), [0.0, -0.2, 0.0]), mul(jit(k.seed, id, 8), 0.7));
        let size = k.range(id, 11, 0.11, 0.17);
        let tone = if r > 0.85 && k.rnd(id, 12) < 0.45 { 1 } else { 2 };
        leaf(k, &Leaf { at, face, tip, size, tone }, id);
    }
}

/// The ground's height at (x, z) (m): a low, lumpy rise inside the patch's
/// rounded-diamond outline, higher under the bramble.
fn ground(x: f32, z: f32) -> f32 {
    let q = (x / PATCH[0]).abs().powf(ROUND) + (z / PATCH[1]).abs().powf(ROUND);
    if q >= 1.0 {
        return 0.0;
    }
    let bump = |cx: f32, cz: f32, r: f32, h: f32| h * (-((x - cx) * (x - cx) + (z - cz) * (z - cz)) / (r * r)).exp();
    let lumps = 0.012 * ((x * 13.0).sin() * (z * 11.0 + 1.3).cos() + 0.5 * (x * 29.0 + 2.0).sin() * (z * 31.0).sin());
    (0.07 * (1.0 - q).powf(0.6) + bump(CROWN[0], CROWN[1], 0.4, 0.07) + bump(0.3, 0.1, 0.35, 0.03) + lumps * ramp(0.0, 0.2, 1.0 - q)).max(0.0)
}

/// A point on the ground at (x, z) and the way the ground faces there.
fn on_ground(x: f32, z: f32) -> (V3, V3) {
    let e = 0.02;
    let n = normalize([ground(x - e, z) - ground(x + e, z), 2.0 * e, ground(x, z - e) - ground(x, z + e)]);
    ([x, ground(x, z), z], n)
}

/// A point inside the patch: `r` 0 at its middle to 1 at its edge, at
/// angle `a`.
fn in_patch(a: f32, r: f32) -> P2 {
    let (c, s) = (a.cos(), a.sin());
    // Scale the direction so it reaches the rounded diamond's edge at r = 1.
    let edge = ((c.abs()).powf(ROUND) + (s.abs()).powf(ROUND)).powf(-1.0 / ROUND);
    [PATCH[0] * c * edge * r, PATCH[1] * s * edge * r]
}

/// The ground: dark earth in flat facets, its edge ragged.
fn earth(k: &mut Kit) {
    let (sectors, rings) = ((48.0 * k.d).round().max(16.0) as u32, 8u32);
    let at = |ring: u32, s: u32| {
        let a = s as f32 / sectors as f32 * sh::TAU;
        let rag = 0.94 + 0.06 * (5.0 * a + 0.7).sin() + 0.03 * (13.0 * a).sin();
        let r = (ring as f32 / rings as f32).powf(0.75) * if ring == rings { rag } else { 1.0 };
        let p = in_patch(a, r);
        [p[0], ground(p[0], p[1]), p[1]]
    };
    for s in 0..sectors {
        for ring in 0..rings {
            let (a, b, c, d) = (at(ring, s), at(ring + 1, s), at(ring + 1, s + 1), at(ring, s + 1));
            fan(&mut k.m[P_GROUND], &[a, b, c], UP, 0.0);
            if ring > 0 {
                fan(&mut k.m[P_GROUND], &[a, c, d], UP, 0.0);
            }
        }
    }
}

/// Stones half sunk round the patch's edge and among its plants.
fn stones(k: &Kit) -> Mesh {
    let mut m = Mesh::default();
    for q in 0..k.count(22.0) {
        let id = 50_000 + q;
        let a = k.rnd(id, 1) * sh::TAU;
        // Mostly round the front edge, where the reference shows them.
        let a = if k.rnd(id, 2) < 0.7 { sh::PI * 0.5 + (a - sh::PI) * 0.4 } else { a };
        let p = in_patch(a, k.range(id, 3, 0.72, 0.98));
        let s = k.range(id, 4, 0.05, 0.11);
        let rock = sh::rock([s * 1.3, s * 0.7, s], k.seed ^ id, 0.6, true);
        let mut r = sh::place(&rock, 1.0, k.rnd(id, 5) * sh::TAU, 0.0, [p[0], ground(p[0], p[1]) - s * 0.2, p[1]]);
        for v in &mut r.vertices {
            v[1] = v[1].max(0.0);
        }
        geo::merge(&mut m, &r);
    }
    m
}

/// The small leaves carpeting the ground: trefoils standing low off it all
/// over, pale and grey towards the front, dark under the plants.
fn carpet(k: &mut Kit) {
    for q in 0..k.count(320.0) {
        let id = 60_000 + q;
        let (a, r) = (k.rnd(id, 1) * sh::TAU, 0.15 + 0.83 * k.rnd(id, 2).sqrt());
        let xz = in_patch(a, r);
        let (p, n) = on_ground(xz[0], xz[1]);
        let out = normalize([xz[0] + 0.001, 0.0, xz[1]]);
        let size = k.range(id, 3, 0.06, 0.11) * (1.0 - 0.3 * r * r) + if k.rnd(id, 15) < 0.25 { 0.04 } else { 0.0 };
        let at = add(p, mul(UP, 0.012 + 0.05 * k.rnd(id, 4) * (1.0 - r)));
        let face = add(add(mul(n, 0.8), mul(UP, 0.7)), add(mul(out, 0.45), mul(jit(k.seed, id, 5), 0.3)));
        let tip = add(turn(out, UP, k.range(id, 8, -1.3, 1.3)), [0.0, -0.1, 0.0]);
        let front = xz[1] / PATCH[1];
        let pick = k.rnd(id, 9) - 0.3 * front;
        let tone = if pick < 0.42 { 0 } else if pick < 0.8 { 1 } else { 2 };
        leaf(k, &Leaf { at, face, tip, size, tone }, id);
    }
}

/// The broad leaves right of the bramble: a clump of heart-based, pointed
/// blades on arching stalks, each folded along its midrib, with pale ribs
/// arching from it to the edge, the half towards the light the paler.
fn hostas(k: &mut Kit) {
    // Where a leaf's stalk leaves the ground (x, z), the way it reaches
    // (degrees from +x towards +z), its length and how high it rises (m).
    const BROAD: [(P2, f32, f32, f32); 9] = [
        ([0.22, 0.02], 150.0, 0.42, 0.5),
        ([0.28, 0.0], 100.0, 0.46, 0.46),
        ([0.32, 0.02], 40.0, 0.44, 0.5),
        ([0.3, -0.04], -60.0, 0.4, 0.62),
        ([0.36, 0.0], 10.0, 0.42, 0.4),
        ([0.25, 0.04], 75.0, 0.38, 0.3),
        ([0.34, 0.04], 130.0, 0.36, 0.34),
        ([0.4, -0.02], -20.0, 0.4, 0.55),
        ([0.2, -0.04], -130.0, 0.38, 0.58),
    ];
    let segs = (12.0 * k.d).round().max(5.0) as u32;
    for (q, (foot, deg, long, rise)) in BROAD.iter().enumerate() {
        let id = 70_000 + q as u32;
        let (base, _) = on_ground(foot[0], foot[1]);
        let a = deg.to_radians() + k.range(id, 1, -0.12, 0.12);
        let out = [a.cos(), 0.0, a.sin()];
        let across = normalize(cross(out, UP));
        let long = long * k.range(id, 2, 0.92, 1.08) * k.leaves.clamp(0.6, 1.2);
        // The stalk: up out of the ground and over to where the blade starts.
        let start = add(base, add(mul(out, long * 0.3), mul(UP, rise * 0.72)));
        let stalk_path = spline(&[base, add(base, add(mul(out, long * 0.05), mul(UP, rise * 0.4))), add(base, add(mul(out, long * 0.16), mul(UP, rise * 0.66))), start], 3);
        tube(k, &stalk_path, &|t| 0.011 - 0.004 * t, 4, &thin);
        // The blade's midrib: out from the stalk, rising a little, then
        // arching down to its tip.
        let rib: Vec<V3> = (0..=segs)
            .map(|s| {
                let t = s as f32 / segs as f32;
                add(start, add(mul(out, long * t), mul(UP, long * (0.32 * t - 0.62 * t * t))))
            })
            .collect();
        let width = long * k.range(id, 3, 0.3, 0.36);
        // Half widths along the blade: a heart-shaped base, broadest a third
        // of the way, a long pointed tip.
        let w = |t: f32| width * (0.42 + 0.58 * ramp(0.0, 0.3, t)) * (1.0 - ramp(0.32, 1.0, t)).powf(0.75);
        let mut outline_l = Vec::with_capacity(segs as usize + 1);
        let mut outline_r = Vec::with_capacity(segs as usize + 1);
        let mut normals = Vec::with_capacity(segs as usize + 1);
        for s in 0..=segs as usize {
            let t = s as f32 / segs as f32;
            let heading = normalize(sub(rib[(s + 1).min(segs as usize)], rib[s.saturating_sub(1)]));
            let lean = normalize(cross(across, heading));
            normals.push(lean);
            // The fold: the edges stand above the midrib, and curl down a
            // little at their rims.
            let lift = mul(lean, w(t) * 0.32);
            outline_l.push(add(add(rib[s], mul(across, w(t))), lift));
            outline_r.push(add(sub(rib[s], mul(across, w(t))), lift));
        }
        let lit_left = dot(across, KEY) > 0.0;
        for s in 0..segs as usize {
            let lean = normals[s];
            for (side, outline) in [(true, &outline_l), (false, &outline_r)] {
                let quad = [rib[s], outline[s], outline[s + 1], rib[s + 1]];
                let part = if side == lit_left { P_LEAF } else { P_LEAF + 3 };
                fan(&mut k.m[part], &quad, lean, 0.6);
                // The ink backing a little wider behind, the dark underside.
                let wide = |p: V3, c: V3| add(add(c, mul(sub(p, c), 1.08)), mul(lean, -0.004));
                fan(&mut k.m[P_INK], &[wide(rib[s], rib[s]), wide(outline[s], rib[s]), wide(outline[s + 1], rib[s + 1]), wide(rib[s + 1], rib[s + 1])], lean, 0.0);
                fan(&mut k.m[P_LEAF + 5], &quad.map(|p| sub(p, mul(lean, 0.006))), mul(lean, -1.0), 0.0);
            }
            // The pale midrib.
            let lift = mul(lean, 0.003);
            let rw = 0.006 * (1.0 - s as f32 / segs as f32) + 0.002;
            fan(&mut k.m[P_VEIN], &[add(add(rib[s], mul(across, rw)), lift), add(add(rib[s + 1], mul(across, rw * 0.8)), lift), add(sub(rib[s + 1], mul(across, rw * 0.8)), lift), add(sub(rib[s], mul(across, rw)), lift)], lean, 0.6);
        }
        // The ribs: arching from the midrib out to the rim towards the tip.
        for side in [1.0f32, -1.0] {
            let outline = if side > 0.0 { &outline_l } else { &outline_r };
            for j in 0..5u32 {
                let t0 = 0.04 + 0.12 * j as f32;
                let t1 = (t0 + 0.42).min(0.97);
                let pts: Vec<V3> = (0..=6)
                    .map(|s| {
                        let f = s as f32 / 6.0;
                        let t = t0 + (t1 - t0) * f;
                        let i = (t * segs as f32).min(segs as f32 - 0.001);
                        let (i0, fr) = (i as usize, i.fract());
                        let r = mix(rib[i0], rib[i0 + 1], fr);
                        let o = mix(outline[i0], outline[i0 + 1], fr);
                        add(mix(r, o, 0.92 * f.powf(1.4)), mul(normals[i0], 0.004))
                    })
                    .collect();
                for s in 0..6 {
                    let (a, b) = (pts[s], pts[s + 1]);
                    let wd = 0.0028;
                    let lean = normals[((t0 * segs as f32) as usize).min(segs as usize)];
                    let across2 = normalize(cross(lean, sub(b, a)));
                    fan(&mut k.m[P_VEIN], &[add(a, mul(across2, wd)), add(b, mul(across2, wd)), sub(b, mul(across2, wd)), sub(a, mul(across2, wd))], lean, 0.6);
                }
            }
        }
    }
}

/// Strap-leaved grass: clumps of blades that rise and arch over, each
/// folded along its middle, its half towards the light the paler.
fn grass(k: &mut Kit) {
    // Where a clump stands (x, z), its blades, how high they rise (m).
    const CLUMPS: [(P2, f32, f32); 9] = [
        ([0.78, -0.12], 16.0, 0.58),
        ([0.62, -0.32], 10.0, 0.66),
        ([1.0, 0.06], 9.0, 0.36),
        ([-0.7, 0.3], 12.0, 0.46),
        ([-0.92, 0.1], 9.0, 0.36),
        ([-0.5, 0.42], 7.0, 0.3),
        ([0.42, 0.46], 6.0, 0.26),
        ([0.52, 0.18], 8.0, 0.42),
        ([-0.05, 0.18], 6.0, 0.34),
    ];
    let segs = (7.0 * k.d).round().max(3.0) as u32;
    for (c, (xz, blades, high)) in CLUMPS.iter().enumerate() {
        let blades = (blades * k.leaves.clamp(0.5, 1.5)).round() as u32;
        for q in 0..blades {
            let id = 80_000 + c as u32 * 64 + q;
            let a = q as f32 / blades as f32 * sh::TAU + k.rnd(id, 1);
            let out = [a.cos(), 0.0, a.sin()];
            let (base, _) = on_ground(xz[0] + out[0] * 0.03, xz[1] + out[2] * 0.03);
            let (h, reach) = (high * k.range(id, 2, 0.6, 1.2), high * k.range(id, 3, 0.4, 1.0));
            let across = cross(out, UP);
            let width = k.range(id, 4, 0.024, 0.04);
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

/// Sprigs: a thin stalk leaning out of the ground, set alternately up its
/// top half with blue buds (`beads` false) or pale round beads on short
/// pedicels (`beads` true).
fn sprigs(k: &mut Kit) {
    // Where a sprig stands (x, z), how long it is (m), and whether it
    // carries pale beads.
    const SPRIGS: [(P2, f32, bool); 14] = [
        ([-0.06, 0.08], 0.5, true),
        ([0.0, 0.12], 0.36, true),
        ([-0.12, 0.2], 0.28, true),
        ([0.48, 0.3], 0.28, true),
        ([0.56, 0.36], 0.2, true),
        ([-0.64, 0.42], 0.22, true),
        ([0.14, 0.4], 0.18, true),
        ([0.86, -0.08], 0.5, false),
        ([0.96, -0.02], 0.42, false),
        ([0.7, -0.3], 0.36, false),
        ([1.02, 0.12], 0.3, false),
        ([0.08, -0.2], 0.66, false),
        ([0.16, -0.24], 0.48, false),
        ([-0.78, 0.3], 0.2, false),
    ];
    for (q, (xz, long, beads)) in SPRIGS.iter().enumerate() {
        let id = 90_000 + q as u32;
        let (base, _) = on_ground(xz[0], xz[1]);
        let out = normalize([base[0] + 0.01, 0.0, base[2] + 0.2]);
        let lean = add(mul(out, k.range(id, 1, 0.1, 0.35)), mul(jit(k.seed, id, 2), 0.12));
        let path = spline(&[base, add(base, add(mul(UP, long * 0.4), mul(lean, long * 0.15))), add(base, add(mul(UP, long * 0.75), mul(lean, long * 0.45))), add(base, add(mul(UP, long * 0.97), mul(lean, long * 0.9)))], (4.0 * k.d).round().max(2.0) as u32);
        tube(k, &path, &|t| 0.0042 * (1.0 - 0.6 * t), 3, &thin);
        let count = (long * 40.0).round().clamp(5.0, 16.0) as u32;
        for j in 0..count {
            let t = 0.4 + 0.6 * (j as f32 + 0.5) / count as f32;
            let i = ((t * (path.len() - 1) as f32) as usize).min(path.len() - 2);
            let heading = normalize(sub(path[i + 1], path[i]));
            let side = normalize(cross(heading, add([0.0, 0.0, 1.0], mul(jit(k.seed, id, 5 + j), 0.5))));
            let axis = normalize(add(heading, mul(side, if j.is_multiple_of(2) { 0.7 } else { -0.7 })));
            let foot = mix(path[i], path[i + 1], 0.5);
            let (e1, e2) = (normalize(cross(axis, UP)), normalize(cross(axis, cross(axis, UP))));
            if *beads {
                // A pedicel and a bead at its end: a little faceted ball.
                let ped = k.range(id, 20 + j, 0.012, 0.022) * (1.2 - 0.5 * t);
                let c = add(foot, mul(axis, ped));
                tube(k, &[foot, c], &|_| 0.0013, 3, &thin);
                let rr = k.range(id, 40 + j, 0.006, 0.009);
                let c = add(c, mul(axis, rr));
                let pts = [add(c, mul(e1, rr)), add(c, mul(e2, rr)), sub(c, mul(e1, rr)), sub(c, mul(e2, rr))];
                let (top, bottom) = (add(c, mul(axis, rr)), sub(c, mul(axis, rr)));
                for s in 0..4 {
                    let (r0, r1) = (pts[s], pts[(s + 1) % 4]);
                    let face = sub(mul(add(r0, r1), 0.5), c);
                    fan(&mut k.m[P_BEAD], &[top, r0, r1], add(face, sub(top, c)), 0.0);
                    fan(&mut k.m[P_BEAD], &[bottom, r0, r1], add(face, sub(bottom, c)), 0.0);
                }
            } else {
                let (l, w) = (k.range(id, 20 + j, 0.018, 0.026) * (1.15 - 0.4 * t), 0.0065);
                let foot = add(foot, mul(axis, 0.004));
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
}

/// The bluebells: a stalk that rises out of the ground and bends over at
/// its tip, and a narrow bell hanging from it, six tips turned out, pale
/// and glowing, deeper blue at its crown, white inside.
fn bells(k: &mut Kit, count: u32) {
    // The stalk's foot on the ground (x, z), the top of its bend and where
    // the bell hangs from.
    const BELLS: [(P2, V3, V3); 8] = [
        ([0.46, -0.2], [0.52, 1.0, -0.12], [0.58, 0.955, -0.1]),
        ([0.5, -0.16], [0.44, 0.86, -0.02], [0.4, 0.815, 0.0]),
        ([0.54, -0.14], [0.6, 0.72, -0.04], [0.65, 0.68, -0.02]),
        ([0.58, -0.18], [0.66, 0.6, -0.1], [0.7, 0.56, -0.08]),
        ([-0.66, 0.34], [-0.7, 0.58, 0.36], [-0.75, 0.54, 0.37]),
        ([-0.6, 0.38], [-0.58, 0.46, 0.42], [-0.62, 0.42, 0.43]),
        ([0.94, 0.0], [1.0, 0.56, 0.02], [1.04, 0.515, 0.03]),
        ([0.9, 0.06], [0.88, 0.4, 0.1], [0.85, 0.36, 0.11]),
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
        let long = 0.09;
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

fn done(mut m: Mesh, scale: f32) -> Mesh {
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
/// (the Gothic vines' and bollards' wash; `rough` is how far the cast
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
    earth(&mut k);
    let rocks = stones(&k);
    bramble(&mut k);
    carpet(&mut k);
    hostas(&mut k);
    grass(&mut k);
    sprigs(&mut k);
    bells(&mut k, v.f("bells").round().clamp(0.0, 8.0) as u32);
    let mut meshes: Vec<Mesh> = k.m.into_iter().map(MeshBuilder::finish).collect();
    if let Some(m) = meshes.get_mut(P_STONE) {
        geo::merge(m, &rocks);
    }
    let tint = |c: V3, t: f32| mul(c, t);
    let glow = |rgb: V3, power: f32, sd: u32| presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, rgb).number(0, power / 8.0).seed(seed ^ sd);
    let mut parts = Vec::with_capacity(PARTS);
    for (i, mesh) in meshes.into_iter().enumerate() {
        let mesh = done(mesh, scale);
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
            P_GROUND => Part::surfaced(mesh, wash(EARTH, 0.85, sd)),
            P_BEAD => Part::surfaced(mesh, wash(BEAD, 0.2, sd)),
            _ => Part::surfaced(mesh, wash(STONE, 0.9, sd)),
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
        let Some(a) = reg.get("vegetation-bushes") else { panic!("the asset is not in this build") };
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

    /// The bushes stay inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, they stand on the
    /// ground, the patch is as high and as wide as its reference draws it,
    /// every part is sound and the painted parts carry their materials.
    #[test]
    fn the_bushes_stay_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("vegetation-bushes: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 95_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 18, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        println!("  bounds {lo:?} to {hi:?}");
        assert!(lo[1] < 0.02 && hi[1] > HEIGHT * 0.95 && hi[1] < HEIGHT * 1.05, "{} to {} high", lo[1], hi[1]);
        assert!(lo[0] < -1.1 && lo[0] > -1.9 && hi[0] > 1.05 && hi[0] < 1.7, "{} to {} wide", lo[0], hi[0]);
        assert!(lo[2] > -1.2 && hi[2] < 1.2, "{} to {} deep", lo[2], hi[2]);
    }

    /// The same seed makes the same patch; another seed moves its leaves,
    /// never where it stands or how large it is.
    #[test]
    fn the_seed_moves_the_leaves_not_the_plants() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        assert_ne!(a[P_LEAF].mesh, other[P_LEAF].mesh, "the leaves did not move");
        assert_eq!(a[P_GROUND].mesh, other[P_GROUND].mesh, "the ground moved with the seed");
        assert_eq!(a[P_BELL].mesh, other[P_BELL].mesh, "the bluebells moved with the seed");
        let ((lo, hi), (lo2, hi2)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((lo[c] - lo2[c]).abs() < 0.2 && (hi[c] - hi2[c]).abs() < 0.2, "axis {c}: {} to {} against {} to {}", lo[c], hi[c], lo2[c], hi2[c]);
        }
    }

    /// The knobs do what they say: the height scales the whole patch, fewer
    /// leaves draw fewer triangles, and no bluebells leaves no bell.
    #[test]
    fn the_knobs_scale_the_patch() {
        let (base, tall) = (made(&[], 3, 1.0), made(&[("height", HEIGHT * 2.0)], 3, 1.0));
        let ((_, hi), (_, hi2)) = (bounds(&base), bounds(&tall));
        assert!((hi2[1] / hi[1] - 2.0).abs() < 0.02, "{} against {}", hi2[1], hi[1]);
        let sparse = made(&[("leaves", 0.4)], 3, 1.0);
        assert!(count(&sparse) < count(&base) * 3 / 4, "{} against {}", count(&sparse), count(&base));
        let none = made(&[("bells", 0.0)], 3, 1.0);
        assert_eq!(none.len(), PARTS - 3, "the bells' parts are still there");
        let one = made(&[("bells", 1.0)], 3, 1.0);
        assert!(count(&one) > count(&none) && count(&one) < count(&base), "one bell");
    }

    /// A thorn is a closed little cone off its cane; a twig left to hang
    /// ends lower than a level start would and keeps its length.
    #[test]
    fn thorns_and_twigs_are_sound() {
        let mut k = Kit { m: Default::default(), d: 1.0, seed: 5, leaves: 1.0 };
        thorn(&mut k, [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.03);
        assert_eq!(k.m[P_INK].mesh.indices.len(), 9, "three faces");
        let twig = grow(&k, [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], 0.3, 1.2, 9);
        let total: f32 = twig.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
        assert!((total - 0.3).abs() < 0.01, "{total} m long");
        assert!(twig[twig.len() - 1][1] < 1.0, "it did not hang");
    }

    /// Every point the patch's outline hands out lies on or inside it.
    #[test]
    fn the_patch_outline_holds() {
        for i in 0..64 {
            let p = in_patch(i as f32 / 64.0 * sh::TAU, 1.0);
            let q = (p[0] / PATCH[0]).abs().powf(ROUND) + (p[1] / PATCH[1]).abs().powf(ROUND);
            assert!((q - 1.0).abs() < 1e-3, "{q} at {i}");
        }
    }
}
