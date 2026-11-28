//! Shrubs, photoreal (vegetation-shrubs; Evani.commons column 101): a shrub
//! group on its own low mound of soil, as its reference shows one: a broad
//! deciduous shrub (several woody stems from one root, leaning out and
//! branching into leafy shoots that turn up at their tips; every leaf its
//! own ovate blade, folded along its midrib, its tip curled, the crown's
//! sunny outside lighter and yellower, its inside darker and sparser), a
//! smaller shrub beside it, tussocks of long arching grass (some with nodding
//! feathery seed heads), low pinnate herbs, a few white daisies and yellow
//! buttercups, and mossy stones half sunk in the mound with crumbs of stone
//! along its edge. `undergrowth` 0 leaves the shrubs alone on the ground (a
//! scatter in a landscape); 0..1 thins the undergrowth.
//!
//! The leaves and blades carry their own uvs (u across, 0.5 the midrib; v
//! along, 1 at the stalk, 0 at the tip), so the foliage recipe's leaf
//! (catalogue oak leaf, variant 0, no cut) paints each one's midrib, side
//! veins, gloss, underside and back-light. Every leaf is drawn from both
//! sides, each side's light normal bent towards the crown's outside (after
//! the oak, oak.rs), so the crown shades as a leafy mound and no leaf goes
//! black seen from behind. The wood and soil are the catalogue's forest
//! floor (after the mountain's shrubs, mountain.rs), the stones its mossy
//! boulder.
//!
//! Written fresh for Evani.Dev; inspired by three.js TubeGeometry (MIT) and
//! threejs-trees' idea of stems that branch into leafy tips.

use evani_procedural::geo::{Mesh, MeshBuilder, normalize, smooth_normals};
use evani_procedural::surface::{Surface, presets as sp};
use evani_procedural::{Output, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];

/// The leaf colour's default (linear): a summer shrub's mid olive green.
pub const LEAF: V3 = [0.075, 0.095, 0.016];
/// The stems' default (linear): grey-brown young bark.
pub const WOOD: V3 = [0.075, 0.062, 0.048];
/// The patch's default half width (m): the layout below is drawn at it.
pub const SPREAD: f32 = 1.75;
/// Where the light comes from in the reference (upper left, a little in
/// front): the crown's sunny side, for the leaves' tones.
const SUN: V3 = [-0.55, 0.72, 0.42];
const UP: V3 = [0.0, 1.0, 0.0];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn mul3(a: V3, b: V3) -> V3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}

/// A seeded vector, each component -1..1.
fn jitter(s: u32, i: u32, k: u32) -> V3 {
    [sh::rnd(s, i, k) * 2.0 - 1.0, sh::rnd(s, i, k + 1) * 2.0 - 1.0, sh::rnd(s, i, k + 2) * 2.0 - 1.0]
}

/// A unit vector square to unit `d`.
fn perp(d: V3) -> V3 {
    normalize(cross(d, if d[1].abs() < 0.9 { UP } else { [1.0, 0.0, 0.0] }))
}

/// A mesh with a uv per vertex.
#[derive(Debug, Default)]
struct Layer {
    m: Mesh,
    uv: Vec<[f32; 2]>,
}

impl Layer {
    fn vert(&mut self, p: V3, n: V3, uv: [f32; 2]) -> u32 {
        self.m.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        self.uv.push(uv);
        (self.m.vertices.len() - 1) as u32
    }

    /// A triangle wound counter-clockwise seen from the side `want` points to.
    fn tri(&mut self, a: u32, b: u32, c: u32, want: V3) {
        let p = |i: u32| self.m.vertices.get(i as usize).map_or([0.0; 3], |v| [v[0], v[1], v[2]]);
        let n = cross(sub(p(b), p(a)), sub(p(c), p(a)));
        if dot(n, want) >= 0.0 {
            self.m.indices.extend_from_slice(&[a, b, c]);
        } else {
            self.m.indices.extend_from_slice(&[a, c, b]);
        }
    }
}

/// The outline of a leaf: (along 0..1, across -0.5..0.5 of its width),
/// ovate, widest a third of the way up, and its four triangles.
const OUTLINE: [[f32; 2]; 6] = [[0.0, 0.0], [0.3, -0.5], [0.3, 0.5], [0.7, -0.36], [0.7, 0.36], [1.0, 0.0]];
const LEAF_TRIS: [[u32; 3]; 4] = [[0, 2, 1], [1, 2, 4], [1, 4, 3], [3, 4, 5]];

/// One leaf blade from `base` along `d`, its upper face towards `f` (made
/// square to `d`): `len` long, `w` wide, its halves cupped up from the
/// midrib by `fold` (in the light normals: each half turns its face towards
/// the midrib), its tip curled down by `curl` (a share of its length). Both
/// sides are drawn; each side's light normal is its face bent by `bend`
/// towards `out`. `cell` (0..1) slides its uvs along the leaf, so every
/// leaf takes its own shade of the paint's variation while its midrib stays
/// at u 0.5.
#[allow(clippy::too_many_arguments)]
fn leaf(l: &mut Layer, base: V3, d: V3, f: V3, len: f32, w: f32, fold: f32, curl: f32, out: V3, bend: f32, cell: f32) {
    let d = normalize(d);
    let mut f = sub(f, mul(d, dot(f, d)));
    if length(f) < 1e-4 {
        f = perp(d);
    }
    let f = normalize(f);
    let side = normalize(cross(d, f));
    let at = |t: f32, u: f32| -> V3 { add(add(add(base, mul(d, t * len)), mul(side, u * w)), mul(f, -curl * len * t * t)) };
    for sgn in [1.0f32, -1.0] {
        let face = mul(f, sgn);
        let b0 = l.m.vertices.len() as u32;
        for p in OUTLINE {
            let cup = mul(side, -p[1] * fold * 2.0 * sgn);
            let n = normalize(add(mul(add(face, cup), 1.0 - bend), mul(out, bend)));
            l.vert(at(p[0], p[1]), n, [p[1] + 0.5, 1.0 - p[0] + cell]);
        }
        for t in LEAF_TRIS {
            l.tri(b0 + t[0], b0 + t[1], b0 + t[2], face);
        }
    }
}

/// A ribbon along `path` (a grass blade, a stalk), `width(t)` wide across
/// `across` (made square to the path), both sides, its light normals bent
/// to the sky as grass shades; uvs as a leaf's (u across, v 1 at the root).
fn ribbon(l: &mut Layer, path: &[V3], width: &dyn Fn(f32) -> f32, across: V3, cell: f32) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let tangent = |i: usize| normalize(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
    for sgn in [1.0f32, -1.0] {
        let b0 = l.m.vertices.len() as u32;
        let mut face = UP;
        for (i, p) in path.iter().enumerate() {
            let t = i as f32 / (n - 1) as f32;
            let tg = tangent(i);
            let mut ac = sub(across, mul(tg, dot(across, tg)));
            if length(ac) < 1e-4 {
                ac = perp(tg);
            }
            let ac = normalize(ac);
            face = mul(normalize(cross(ac, tg)), sgn);
            let nn = normalize(add(face, [0.0, 1.4, 0.0]));
            let hw = 0.5 * width(t);
            l.vert(sub(*p, mul(ac, hw)), nn, [0.0, 1.0 - t + cell]);
            l.vert(add(*p, mul(ac, hw)), nn, [1.0, 1.0 - t + cell]);
        }
        for i in 0..(n - 1) as u32 {
            let a = b0 + i * 2;
            l.tri(a, a + 1, a + 3, face);
            l.tri(a, a + 3, a + 2, face);
        }
    }
}

/// A point and its direction `t` (0..1) along a path of evenly spaced points.
fn along(path: &[V3], t: f32) -> (V3, V3) {
    let n = path.len();
    if n < 2 {
        return (path.first().copied().unwrap_or([0.0; 3]), UP);
    }
    let x = t.clamp(0.0, 1.0) * (n - 1) as f32;
    let i = (x.floor() as usize).min(n - 2);
    let f = x - i as f32;
    let (a, b) = (path[i], path[i + 1]);
    (add(a, mul(sub(b, a), f)), normalize(sub(b, a)))
}

/// The low mound the group grows from: an uneven oval, `h` high in the
/// middle, its rim sunk just under the floor.
#[derive(Debug, Clone, Copy)]
struct Ground {
    rx: f32,
    rz: f32,
    h: f32,
    s: u32,
}

impl Ground {
    /// The rim's reach at angle `a` (1 the oval): broad bays and lobes and
    /// finer nicks.
    fn edge(&self, a: f32) -> f32 {
        let (c, s) = (a.cos(), a.sin());
        1.0 + 0.2 * (noise::value2(c * 1.2 + 3.0, s * 1.2 + 3.0, self.s) - 0.5) + 0.09 * (noise::value2(c * 4.0 + 9.0, s * 4.0 + 9.0, self.s ^ 7) - 0.5)
    }

    /// 0 at the middle, 1 on the rim.
    fn q(&self, x: f32, z: f32) -> f32 {
        ((x / self.rx).powi(2) + (z / self.rz).powi(2)).sqrt() / self.edge(z.atan2(x))
    }

    fn y(&self, x: f32, z: f32) -> f32 {
        let q = self.q(x, z);
        if q >= 1.0 {
            return -0.006;
        }
        let dome = (1.0 - q * q).max(0.0).powf(0.7);
        let lumps = noise::fbm2(x * 2.4 + 11.0, z * 2.4 + 5.0, self.s ^ 0x31, 3, 2.0, 0.5);
        self.h * dome * (1.0 + 0.45 * lumps) - 0.006 * q
    }

    fn at(&self, x: f32, z: f32) -> V3 {
        [x, self.y(x, z), z]
    }

    /// The mound's surface: rings out to the rim and a skirt under the floor.
    fn mesh(&self, d: f32) -> Mesh {
        let rings = (22.0 * d.sqrt()).round().max(8.0) as u32;
        let segs = (96.0 * d.sqrt()).round().max(24.0) as u32;
        let mut b = MeshBuilder::new();
        let c = b.vertex(self.at(0.0, 0.0), UP);
        for i in 1..=rings + 1 {
            // Finer towards the rim, where the edge's shape is.
            let q = if i > rings { 1.05 } else { 1.0 - (1.0 - i as f32 / rings as f32).powf(1.4) };
            for j in 0..segs {
                let a = j as f32 / segs as f32 * sh::TAU;
                let r = q * self.edge(a);
                let (x, z) = (r * self.rx * a.cos(), r * self.rz * a.sin());
                let y = if i > rings { -0.03 } else { self.y(x, z) };
                b.vertex([x, y, z], UP);
            }
        }
        for j in 0..segs {
            b.tri(c, c + 1 + j, c + 1 + (j + 1) % segs);
        }
        for i in 0..rings {
            let r0 = 1 + i * segs;
            let r1 = r0 + segs;
            for j in 0..segs {
                let k = (j + 1) % segs;
                b.quad(r0 + j, r1 + j, r1 + k, r0 + k);
            }
        }
        let mut m = b.finish();
        sh::fix_winding(&mut m);
        smooth_normals(&mut m);
        m
    }

    /// The mound split in two: the moss and low growth covering its middle
    /// (in uneven drifts), and the bare soil of its edge and the gaps.
    fn cover(&self, m: &Mesh) -> (Mesh, Mesh) {
        let (mut moss, mut soil) = (Vec::new(), Vec::new());
        for t in m.indices.as_chunks::<3>().0 {
            let c = t.iter().fold([0.0f32; 3], |a, &i| m.vertices.get(i as usize).map_or(a, |v| [a[0] + v[0] / 3.0, a[1] + v[1] / 3.0, a[2] + v[2] / 3.0]));
            let drift = noise::fbm2(c[0] * 1.7 + 4.0, c[2] * 1.7 - 2.0, self.s ^ 0x77, 3, 2.0, 0.5);
            // Bare soil shows more along the front edge (towards +z).
            let q = self.q(c[0], c[2]) + 0.12 * (c[2] / self.rz).max(0.0);
            if q + 0.45 * drift < 0.66 { moss.push(*t) } else { soil.push(*t) }
        }
        (compact(m, &moss), compact(m, &soil))
    }
}

/// The triangles `tris` of `m`, with only the vertices they use.
fn compact(m: &Mesh, tris: &[[u32; 3]]) -> Mesh {
    let mut map = vec![u32::MAX; m.vertices.len()];
    let mut out = Mesh::default();
    for t in tris {
        for &i in t {
            let Some(slot) = map.get_mut(i as usize) else { continue };
            if *slot == u32::MAX {
                *slot = out.vertices.len() as u32;
                if let Some(v) = m.vertices.get(i as usize) {
                    out.vertices.push(*v);
                }
            }
            out.indices.push(*slot);
        }
    }
    out
}

/// The ellipsoid a shrub's branches fill.
#[derive(Debug, Clone, Copy)]
struct Crown {
    c: V3,
    e: V3,
}

impl Crown {
    fn local(&self, p: V3) -> V3 {
        [(p[0] - self.c[0]) / self.e[0], (p[1] - self.c[1]) / self.e[1], (p[2] - self.c[2]) / self.e[2]]
    }

    /// 0 at the middle, 1 on the shell.
    fn q(&self, p: V3) -> f32 {
        length(self.local(p))
    }

    /// How far from `p` along unit `d` to where it leaves the crown (0 if
    /// it misses it).
    fn reach(&self, p: V3, d: V3) -> f32 {
        let q = self.local(p);
        let dd = [d[0] / self.e[0], d[1] / self.e[1], d[2] / self.e[2]];
        let (a, b, c) = (dot(dd, dd), 2.0 * dot(q, dd), dot(q, q) - 1.0);
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 || a < 1e-9 {
            return 0.0;
        }
        ((-b + disc.sqrt()) / (2.0 * a)).max(0.0)
    }

    /// The shell's outward direction at `p`.
    fn out(&self, p: V3) -> V3 {
        let q = self.local(p);
        normalize([q[0] / self.e[0], q[1] / self.e[1], q[2] / self.e[2]])
    }
}

/// Everything the group is made of.
#[derive(Debug, Default)]
struct Build {
    wood: Mesh,
    /// Shrub leaves: dark, mid, light, young.
    leaves: [Layer; 4],
    /// Herb leaflets and stalks: green, dark blue-green.
    herbs: [Layer; 2],
    /// Grass blades: green, olive, straw.
    grass: [Layer; 3],
    seeds: Layer,
    white: Layer,
    yellow: Layer,
    eye: Mesh,
    moss: Mesh,
    soil: Mesh,
    rocks: Mesh,
    crumbs: Mesh,
    cells: u32,
}

impl Build {
    /// The next leaf's slide along its uvs (0..0.6): its own shade.
    fn cell(&mut self) -> f32 {
        self.cells = self.cells.wrapping_add(1);
        sh::rnd(0x5eed, self.cells, 3) * 0.6
    }
}

/// One shrub being grown.
#[derive(Debug, Clone, Copy)]
struct Bush {
    crown: Crown,
    h: f32,
    leaf: f32,
    d: f32,
    s: u32,
}

/// A leaf's tone (0 dark .. 3 young) by where it hangs: lighter on the
/// crown's shell, its top and its sunny side, darker deep inside.
fn tone(cr: &Crown, p: V3, s: u32, i: u32) -> usize {
    let q = cr.q(p).min(1.2);
    let sun = dot(cr.out(p), normalize(SUN)).max(0.0);
    let top = ((p[1] - cr.c[1]) / cr.e[1]).clamp(-1.0, 1.0) * 0.5 + 0.5;
    let x = 0.4 * q + 0.22 * sun + 0.18 * top + (sh::rnd(s, i, 77) - 0.5) * 0.55;
    if x > 0.86 {
        3
    } else if x > 0.62 {
        2
    } else if x > 0.38 {
        1
    } else {
        0
    }
}

/// Grow a branch of `bush` from `from` along `dir`, `len` long, `r` thick at
/// its foot, and what grows off it: side branches off the stems, twigs off
/// those, and leaves along the shoots and in a cluster at each tip.
#[allow(clippy::too_many_arguments)]
fn branch(b: &mut Build, bush: &Bush, from: V3, dir: V3, len: f32, r: f32, level: u32, id: u32) {
    let s = bush.s.wrapping_add(id.wrapping_mul(7919));
    let cr = &bush.crown;
    let pts = [9u32, 6, 4][level.min(2) as usize];
    // Stems curve out from the root; shoots turn up towards their tips.
    let outward = normalize([from[0] - cr.c[0] + 1e-3, 0.0, from[2] - cr.c[2]]);
    let curve = if level == 0 { add(mul(outward, 0.1), [0.0, -0.05, 0.0]) } else { [0.0, 0.22, 0.0] };
    let path = sh::path(from, dir, len, pts, curve, len * [0.05, 0.08, 0.06][level.min(2) as usize], s);
    let sides = [7u32, 4, 3][level.min(2) as usize];
    let tip = [0.3f32, 0.35, 0.5][level.min(2) as usize];
    let mut wood = sh::tube(&path, |t| r * (1.0 - (1.0 - tip) * t), sides);
    if level == 0 {
        // The stem's foot runs into the ground.
        for v in &mut wood.vertices {
            v[1] = v[1].max(from[1] - 0.02);
        }
    }
    evani_procedural::geo::merge(&mut b.wood, &wood);
    // Side branches off the stems, twigs off the side branches.
    if level < 2 {
        let (n, t0, t1) = if level == 0 { (((len / 0.075) * bush.d).round().max(3.0) as u32, 0.2, 0.97) } else { ((sh::range(s, 0, 3, 2.0, 3.99) * bush.d.sqrt()).floor().max(1.0) as u32, 0.25, 0.8) };
        for j in 0..n {
            let t = t0 + (t1 - t0) * (j as f32 + sh::range(s, j, 4, 0.1, 0.9)) / n as f32;
            let (p, tg) = along(&path, t);
            let az = id as f32 * 1.7 + j as f32 * 2.399_963 + sh::range(s, j, 5, -0.3, 0.3);
            let (p1, p2) = (perp(tg), cross(tg, perp(tg)));
            let radial = add(mul(p1, az.cos()), mul(p2, az.sin()));
            let cd = normalize(add(add(add(mul(tg, 0.6), mul(radial, 0.9)), mul(cr.out(p), 0.35)), add(mul(UP, 0.12), mul(jitter(s, j, 6), 0.15))));
            let room = cr.reach(p, cd);
            let cl = if level == 0 { (room * sh::range(s, j, 9, 0.6, 1.0)).clamp(bush.h * 0.06, bush.h * 0.55) } else { len * sh::range(s, j, 9, 0.3, 0.5) };
            let cr_r = if level == 0 { r * (1.0 - 0.7 * t) * 0.5 } else { r * 0.5 };
            branch(b, bush, p, cd, cl, cr_r.max(0.0012), level + 1, id.wrapping_mul(31).wrapping_add(j + 1));
        }
    }
    // Leaves: along the shoots (and a stem's top), alternate round it, and a
    // cluster at the tip; sparser deep inside the crown.
    let (t0, step) = if level == 0 { (0.6, bush.leaf * 0.5) } else { (0.25, bush.leaf * 0.36) };
    let count = ((1.0 - t0) * len / step * bush.d).round() as u32;
    let emit = |b: &mut Build, p: V3, tg: V3, az: f32, size: f32, fwd: f32, k: u32| {
        let q = cr.q(p);
        if sh::rnd(s, k, 40) > 0.45 + 0.55 * noise::smoothstep(0.25, 0.75, q) {
            return;
        }
        let (p1, p2) = (perp(tg), cross(tg, perp(tg)));
        let radial = add(mul(p1, az.cos()), mul(p2, az.sin()));
        let out = cr.out(p);
        let d = normalize(add(add(mul(tg, fwd), mul(radial, 0.8)), add(mul(out, 0.25), mul(jitter(s, k, 41), 0.3))));
        let f = normalize(add(add(mul(UP, 0.9), mul(out, 0.55)), mul(jitter(s, k, 44), 0.55)));
        let ln = bush.leaf * size * sh::range(s, k, 47, 0.75, 1.2);
        let base = add(p, mul(radial, 0.006));
        let cell = b.cell();
        let t = tone(cr, p, s, k);
        leaf(&mut b.leaves[t], base, d, f, ln, ln * sh::range(s, k, 48, 0.46, 0.58), sh::range(s, k, 49, 0.1, 0.4), sh::range(s, k, 50, 0.0, 0.25), out, 0.55, cell);
    };
    for j in 0..count {
        let t = t0 + (1.0 - t0) * (j as f32 + 0.5) / count.max(1) as f32;
        let (p, tg) = along(&path, t);
        emit(&mut *b, p, tg, j as f32 * 2.6 + id as f32, 1.0 - 0.15 * t, 0.55, j);
    }
    let (p, tg) = along(&path, 1.0);
    let nt = if level == 0 { 4 } else { 4 + (sh::rnd(s, 1, 51) * 2.99) as u32 };
    for j in 0..nt {
        emit(&mut *b, p, tg, j as f32 * sh::TAU / nt as f32 + sh::rnd(s, j, 52), 0.8, 1.0, count + j);
    }
}

/// A shrub `h` tall and `wide` across, its root at `at`.
#[allow(clippy::too_many_arguments)]
fn shrub(b: &mut Build, at: V3, h: f32, wide: f32, stems: u32, leaf_len: f32, d: f32, s: u32) {
    let crown = Crown { c: add(at, [0.0, h * 0.58, 0.0]), e: [wide * 0.5, h * 0.43, wide * 0.42] };
    let bush = Bush { crown, h, leaf: leaf_len, d, s };
    let n = stems.max(1);
    for i in 0..n {
        let a = i as f32 / n as f32 * sh::TAU + sh::rnd(s, i, 1) * 0.9;
        let lean = sh::range(s, i, 2, 0.12, 0.5);
        let horiz = [a.cos(), 0.0, a.sin()];
        let dir = normalize([horiz[0] * lean.sin(), lean.cos(), horiz[2] * lean.sin()]);
        let from = add(at, [horiz[0] * 0.03, -0.02, horiz[2] * 0.03]);
        let room = crown.reach(from, dir);
        let len = if room > 0.0 { (room * sh::range(s, i, 3, 0.8, 0.95)).clamp(h * 0.45, h * 1.05) } else { h * 0.75 };
        branch(b, &bush, from, dir, len, h * 0.011 * sh::range(s, i, 4, 0.8, 1.15), 0, i + 1);
    }
}

/// A tussock of long grass at `p` (x, z): `n` blades up to `h` tall,
/// arching out, `heads` of them nodding seed heads; `dry` the share of
/// straw-coloured blades.
#[allow(clippy::too_many_arguments)]
fn tussock(b: &mut Build, g: &Ground, p: [f32; 2], h: f32, n: u32, heads: u32, dry: f32, s: u32) {
    let base = g.at(p[0], p[1]);
    for i in 0..n {
        let a = sh::rnd(s, i, 1) * sh::TAU;
        let rr = 0.06 * sh::rnd(s, i, 2).sqrt() * (h / 0.8).sqrt();
        let foot = add(base, [rr * a.cos(), -0.01, rr * a.sin()]);
        // Middle blades stand up; outer ones lean and arch out.
        let lean = sh::range(s, i, 3, 0.03, 0.35) + 0.6 * (rr / 0.06).min(1.0) * sh::rnd(s, i, 4);
        let hh = h * sh::range(s, i, 5, 0.4, 1.0) * (1.0 - 0.25 * lean);
        let arch = hh * sh::range(s, i, 6, 0.1, 0.6) * (0.3 + lean);
        let out = [a.cos(), 0.0, a.sin()];
        let up = normalize(add(mul(UP, lean.cos()), mul(out, lean.sin())));
        // Short tufts need few bends; long arching blades more.
        let segs = if h < 0.3 { 2 } else { 5 };
        let path: Vec<V3> = (0..=segs)
            .map(|k| {
                let t = k as f32 / segs as f32;
                add(add(foot, mul(up, t * hh)), add(mul(out, arch * t * t), [0.0, -arch * 0.55 * t * t * t, 0.0]))
            })
            .collect();
        let w = sh::range(s, i, 7, 0.007, 0.013);
        let across = cross(out, UP);
        let twist = normalize(add(across, mul(out, sh::range(s, i, 8, -0.6, 0.6))));
        let tn = if sh::rnd(s, i, 9) < dry { 2 } else if sh::rnd(s, i, 10) < 0.35 { 1 } else { 0 };
        let cell = b.cell();
        ribbon(&mut b.grass[tn], &path, &|t| w * (1.0 - 0.92 * t), twist, cell);
    }
    for j in 0..heads {
        seed_head(b, base, h * sh::range(s, j + 100, 1, 1.05, 1.4), s.wrapping_add(j * 131 + 7));
    }
}

/// A grass stalk `h` tall from `base` with a nodding, feathery seed head.
fn seed_head(b: &mut Build, base: V3, h: f32, s: u32) {
    let a = sh::rnd(s, 0, 1) * sh::TAU;
    let out = [a.cos(), 0.0, a.sin()];
    let lean = sh::range(s, 0, 2, 0.08, 0.35);
    let up = normalize(add(mul(UP, lean.cos()), mul(out, lean.sin())));
    let nod = h * sh::range(s, 0, 3, 0.06, 0.18);
    let path: Vec<V3> = (0..=8)
        .map(|k| {
            let t = k as f32 / 8.0;
            add(add(base, mul(up, t * h)), add(mul(out, nod * t * t * t), [0.0, -nod * 0.6 * t.powi(4), 0.0]))
        })
        .collect();
    let cell = b.cell();
    ribbon(&mut b.seeds, &path, &|_| 0.003, cross(out, UP), cell);
    // Spikelets along the top fifth, on short branches turned up and out.
    let n = 18;
    for k in 0..n {
        let t = 0.8 + 0.2 * k as f32 / n as f32;
        let (p, tg) = along(&path, t);
        let az = k as f32 * 2.399_963 + sh::rnd(s, k, 4);
        let (p1, p2) = (perp(tg), cross(tg, perp(tg)));
        let radial = add(mul(p1, az.cos()), mul(p2, az.sin()));
        let d = normalize(add(mul(tg, 0.85), mul(radial, 0.55 * (1.0 - 0.5 * (t - 0.8) / 0.2))));
        let ln = h * 0.035 * sh::range(s, k, 5, 0.7, 1.2) * (1.15 - 0.6 * (t - 0.8) / 0.2);
        let cell = b.cell();
        leaf(&mut b.seeds, add(p, mul(radial, 0.004)), d, radial, ln, ln * 0.28, 0.0, 0.0, UP, 0.5, cell);
    }
}

/// A low pinnate herb at `p`: `n` leaves, each a stalk arching out with two
/// or three pairs of leaflets and one at its end.
fn herb(b: &mut Build, g: &Ground, p: [f32; 2], size: f32, n: u32, s: u32) {
    let base = g.at(p[0], p[1]);
    let t = if sh::rnd(s, 0, 1) < 0.35 { 1 } else { 0 };
    for i in 0..n {
        let a = i as f32 / n as f32 * sh::TAU + sh::range(s, i, 2, -0.5, 0.5);
        let out = [a.cos(), 0.0, a.sin()];
        let side = cross(UP, out);
        let ln = size * sh::range(s, i, 3, 0.7, 1.1);
        let rise = sh::range(s, i, 4, 0.45, 0.95);
        let path: Vec<V3> = (0..=5)
            .map(|k| {
                let u = k as f32 / 5.0;
                add(base, add(mul(out, ln * u), [0.0, ln * (rise * u - 0.55 * u * u), 0.0]))
            })
            .collect();
        let cell = b.cell();
        ribbon(&mut b.herbs[t], &path, &|_| 0.003, side, cell);
        let pairs = 2 + (sh::rnd(s, i, 5) * 1.99) as u32;
        let ll = size * sh::range(s, i, 6, 0.26, 0.36);
        for j in 0..pairs {
            let u = 0.4 + 0.55 * j as f32 / pairs as f32;
            let (q, tg) = along(&path, u);
            for sg in [-1.0f32, 1.0] {
                let d = normalize(add(add(mul(side, sg), mul(tg, 0.55)), mul(jitter(s, i * 8 + j, 7 + sg as u32), 0.2)));
                let f = normalize(add(UP, mul(jitter(s, i * 8 + j, 11), 0.35)));
                let cell = b.cell();
                leaf(&mut b.herbs[t], q, d, f, ll * (1.0 - 0.2 * u), ll * 0.5, 0.25, 0.12, UP, 0.35, cell);
            }
        }
        let (q, tg) = along(&path, 1.0);
        let cell = b.cell();
        leaf(&mut b.herbs[t], q, tg, normalize(add(UP, mul(jitter(s, i, 13), 0.3))), ll * 1.15, ll * 0.55, 0.25, 0.12, UP, 0.35, cell);
    }
}

/// A flower at `p` on a stalk `h` tall: a daisy (white rays round a yellow
/// eye) or a buttercup (five yellow cupped petals).
fn flower(b: &mut Build, g: &Ground, p: [f32; 2], h: f32, daisy: bool, s: u32) {
    let base = g.at(p[0], p[1]);
    let a = sh::rnd(s, 0, 1) * sh::TAU;
    let lean = [a.cos() * 0.12, 0.0, a.sin() * 0.12];
    let path: Vec<V3> = (0..=4).map(|k| { let t = k as f32 / 4.0; add(base, add(mul(UP, t * h), mul(lean, t * t * h))) }).collect();
    let cell = b.cell();
    ribbon(&mut b.herbs[0], &path, &|_| 0.0025, [1.0, 0.0, 0.0], cell);
    let top = path.last().copied().unwrap_or(base);
    let (n, pl, pw, cup): (u32, f32, f32, f32) = if daisy { (13, 0.021, 0.006, 0.12) } else { (5, 0.011, 0.009, 0.55) };
    for k in 0..n {
        let az = k as f32 / n as f32 * sh::TAU + sh::rnd(s, k, 2) * 0.2;
        let out = [az.cos(), 0.0, az.sin()];
        let d = normalize(add(mul(out, cup.cos()), mul(UP, cup.sin() + sh::range(s, k, 3, -0.1, 0.1))));
        let f = normalize(sub(UP, mul(d, dot(UP, d))));
        let cell = b.cell();
        let l = if daisy { &mut b.white } else { &mut b.yellow };
        leaf(l, add(top, mul(out, 0.003)), d, f, pl * sh::range(s, k, 4, 0.85, 1.1), pw, 0.15, 0.05, UP, 0.5, cell);
    }
    let r = if daisy { 0.0055 } else { 0.0035 };
    let mut eye = sh::icosphere(1);
    for v in &mut eye.vertices {
        *v = [top[0] + v[0] * r, top[1] + 0.002 + v[1] * r * 0.55, top[2] + v[2] * r, v[3], v[4], v[5]];
    }
    evani_procedural::geo::merge(&mut b.eye, &eye);
}

/// A stone `size` across, half sunk in the mound at `p`.
fn stone(m: &mut Mesh, g: &Ground, p: [f32; 2], size: V3, facets: bool, s: u32) {
    let r = sh::rock(size, s, if facets { 0.7 } else { 0.55 }, facets);
    let at = g.at(p[0], p[1]);
    let sink = if size[0] < 0.2 { 0.18 } else { 0.38 };
    let placed = sh::place(&r, 1.0, sh::rnd(s, 0, 1) * sh::TAU, 0.0, [at[0], at[1] - size[1] * sink, at[2]]);
    evani_procedural::geo::merge(m, &placed);
}

/// The group's layout at the default spread (m; x right, z towards the
/// viewer): tussocks (x, z, height, blades, seed heads), herbs (x, z,
/// size), daisies and buttercups (x, z, height), stones (x, z, size).
const TUSSOCKS: [[f32; 5]; 8] = [
    [-0.64, -0.3, 0.95, 100.0, 5.0],
    [-0.33, 0.3, 0.72, 115.0, 3.0],
    [1.38, -0.22, 0.72, 80.0, 3.0],
    [-0.98, 0.38, 0.32, 36.0, 0.0],
    [0.08, 0.02, 0.45, 40.0, 1.0],
    [1.02, 0.42, 0.28, 30.0, 0.0],
    [-1.48, -0.42, 0.5, 40.0, 1.0],
    [0.75, -0.75, 0.55, 36.0, 2.0],
];
const HERBS: [[f32; 3]; 22] = [
    [0.28, 0.38, 0.26], [0.58, 0.22, 0.3], [0.92, 0.02, 0.24], [-0.1, 0.6, 0.2], [0.8, 0.55, 0.18], [1.2, 0.3, 0.2],
    [-1.25, 0.25, 0.18], [-1.55, 0.05, 0.16], [-0.55, 0.62, 0.16], [0.25, 0.85, 0.14], [0.6, 0.78, 0.15], [1.45, 0.25, 0.14],
    [-0.15, 0.2, 0.22], [0.35, -0.05, 0.25], [-0.85, -0.05, 0.2], [1.05, -0.35, 0.2], [-0.4, -0.65, 0.18], [0.15, -0.8, 0.16],
    [-1.1, 0.75, 0.12], [-0.25, 0.9, 0.12], [1.55, -0.1, 0.14], [0.45, 0.55, 0.2],
];
const DAISIES: [[f32; 3]; 6] = [[-1.08, 0.22, 0.2], [-0.9, 0.18, 0.24], [-0.72, 0.24, 0.18], [-0.8, 0.46, 0.15], [-0.56, 0.4, 0.2], [-1.22, 0.45, 0.14]];
const BUTTERCUPS: [[f32; 3]; 5] = [[0.32, 0.45, 0.16], [0.46, 0.5, 0.13], [0.38, 0.64, 0.12], [0.62, 0.4, 0.15], [0.22, 0.58, 0.11]];
const STONES: [[f32; 5]; 6] = [
    [-1.5, 0.22, 0.36, 0.2, 0.3],
    [-0.62, 0.74, 0.42, 0.22, 0.32],
    [-1.25, 0.66, 0.14, 0.09, 0.12],
    [1.3, 0.08, 0.32, 0.2, 0.28],
    [0.85, -0.6, 0.22, 0.13, 0.2],
    [-1.05, -0.62, 0.2, 0.12, 0.18],
];

/// The library asset.
pub fn make(v: &Values, s: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let h = v.f("height").max(0.3);
    let spread = v.f("spread").max(0.3);
    let k = spread / SPREAD;
    let under = v.f("undergrowth").clamp(0.0, 1.0);
    let mut b = Build::default();
    let g = Ground { rx: spread, rz: spread * 0.72, h: if under > 0.0 { 0.12 * k } else { 0.0 }, s };
    let stems = v.f("stems").round().clamp(1.0, 16.0) as u32;
    // The main shrub, a little right of the middle and back; a smaller one
    // to the left.
    let main = g.at(0.45 * k, -0.3 * k);
    shrub(&mut b, main, h, h * 1.3, stems, 0.09 * (h / 1.6).sqrt(), d, s);
    if under > 0.0 {
        let small = g.at(-1.2 * k, -0.05 * k);
        let hs = h * 0.55;
        shrub(&mut b, small, hs, hs * 1.15, (stems / 2).max(2), 0.07 * (h / 1.6).sqrt(), d, s ^ 0x5a5a);
        (b.moss, b.soil) = g.cover(&g.mesh(d));
        let thin = |n: f32| (n * under * d).round().max(0.0) as u32;
        for (i, t) in TUSSOCKS.iter().enumerate() {
            let i = i as u32;
            tussock(&mut b, &g, [t[0] * k, t[1] * k], t[2] * k, thin(t[3]), (t[4] * under).round() as u32, 0.14, s.wrapping_add(1000 + i * 97));
        }
        for (i, hb) in HERBS.iter().enumerate() {
            let i = i as u32;
            if sh::rnd(s, i, 200) < under {
                herb(&mut b, &g, [hb[0] * k, hb[1] * k], hb[2] * k, 4 + (sh::rnd(s, i, 201) * 3.0) as u32, s.wrapping_add(2000 + i * 61));
            }
        }
        // More low herbs scattered over the middle, under and between the
        // shrubs and tussocks.
        for i in 0..thin(16.0) {
            let a = sh::rnd(s, i, 210) * sh::TAU;
            let r = sh::rnd(s, i, 211).sqrt() * 0.8;
            let (x, z) = (r * g.rx * a.cos(), r * g.rz * a.sin());
            herb(&mut b, &g, [x, z], sh::range(s, i, 212, 0.12, 0.22) * k, 3 + (sh::rnd(s, i, 213) * 3.0) as u32, s.wrapping_add(2500 + i * 53));
        }
        // And small ones out towards the rim, so the growth reaches the
        // edge of the mound as it does in a real bed.
        for i in 0..thin(12.0) {
            let a = (i as f32 + sh::rnd(s, i, 220)) / 12.0 * sh::TAU;
            let r = sh::range(s, i, 221, 0.72, 0.9) * g.edge(a);
            let (x, z) = (r * g.rx * a.cos(), r * g.rz * a.sin());
            herb(&mut b, &g, [x, z], sh::range(s, i, 222, 0.09, 0.15) * k, 3 + (sh::rnd(s, i, 223) * 2.0) as u32, s.wrapping_add(2800 + i * 41));
        }
        for (i, f) in DAISIES.iter().enumerate() {
            if sh::rnd(s, i as u32, 300) < under {
                flower(&mut b, &g, [f[0] * k, f[1] * k], f[2], true, s.wrapping_add(3000 + i as u32 * 13));
            }
        }
        for (i, f) in BUTTERCUPS.iter().enumerate() {
            if sh::rnd(s, i as u32, 301) < under {
                flower(&mut b, &g, [f[0] * k, f[1] * k], f[2], false, s.wrapping_add(3500 + i as u32 * 17));
            }
        }
        // Short tufts over the mound, thinner towards its front edge, where
        // the soil shows.
        let tufts = thin(46.0);
        for i in 0..tufts {
            let a = sh::rnd(s, i, 400) * sh::TAU;
            let r = sh::rnd(s, i, 401).sqrt() * 0.9;
            let (x, z) = (r * g.rx * a.cos(), r * g.rz * a.sin());
            if z > 0.55 * g.rz && sh::rnd(s, i, 402) < 0.6 {
                continue;
            }
            tussock(&mut b, &g, [x, z], sh::range(s, i, 403, 0.07, 0.2) * k, (8.0 * d).round().max(3.0) as u32, 0, 0.1, s.wrapping_add(5000 + i * 31));
        }
        let mut rocks = Mesh::default();
        for (i, st) in STONES.iter().enumerate() {
            if sh::rnd(s, i as u32, 500) < 0.4 + 0.6 * under {
                stone(&mut rocks, &g, [st[0] * k, st[1] * k], [st[2] * k, st[3] * k, st[4] * k], false, s.wrapping_add(6000 + i as u32 * 7));
            }
        }
        b.rocks = rocks;
        // Crumbs of stone along the rim and a few on the mound.
        let crumbs = thin(22.0);
        let mut cm = Mesh::default();
        for i in 0..crumbs {
            let a = sh::rnd(s, i, 600) * sh::TAU;
            let r = if i % 3 == 0 { sh::range(s, i, 601, 0.3, 0.85) } else { sh::range(s, i, 601, 0.86, 1.02) * g.edge(a) };
            let (x, z) = (r * g.rx * a.cos(), r * g.rz * a.sin());
            let sz = sh::range(s, i, 602, 0.025, 0.07) * k;
            stone(&mut cm, &g, [x, z], [sz, sz * 0.6, sz * 0.85], true, s.wrapping_add(7000 + i * 3));
        }
        b.crumbs = cm;
    }
    parts(b, v, s)
}

/// The leaf paint: the catalogue's oak leaf as single blades (variant 0, no
/// cut), back-lit, veined, in colour `c` with a lighter, yellower
/// back-light; `veins`, `gloss` and `dry` (the tip's brown) by part.
fn foliage(c: V3, veins: f32, gloss: f32, dry: f32, s: u32) -> Surface {
    sp::LEAF_OAK
        .set_colour(0, c)
        .set_colour(1, mul3(c, [1.3, 1.22, 0.85]))
        .set_colour(2, mul3(c, [1.7, 1.6, 0.7]))
        .variant(0)
        .extras(0b0011)
        .number(0, 0.7)
        .number(1, 0.72)
        .number(2, veins)
        .number(3, gloss)
        .number(4, dry)
        .number(5, 0.045)
        .number(6, 0.0)
        .number(7, 0.35)
        .number(8, 0.0)
        .seed(s)
        .scale(1.0)
}

fn parts(b: Build, v: &Values, s: u32) -> Output {
    let c = v.color("color");
    let leaf_tones = [mul3(c, [0.6, 0.68, 0.8]), c, mul3(c, [1.25, 1.2, 1.0]), mul3(c, [1.6, 1.42, 1.1])];
    let mut out: Vec<Part> = Vec::new();
    let mut push = |m: Mesh, uv: Option<Vec<[f32; 2]>>, sf: Surface| {
        if m.indices.is_empty() {
            return;
        }
        out.push(match uv {
            Some(uv) => Part::surfaced_uv(m, sf, uv),
            None => Part::surfaced(m, sf),
        });
    };
    // Dark loam with small stones (the dark loam column's soil), and over the
    // mound's middle a low mossy green cover.
    push(b.soil, None, sp::GROUND_SOIL_LOAM.set_colour(0, [0.066, 0.05, 0.03]).set_colour(1, [0.1, 0.092, 0.078]).set_colour(2, [0.14, 0.11, 0.07]).seed(s ^ 0x51).scale(0.6));
    push(
        b.moss,
        None,
        sp::GROUND_MOSS_CARPET.set_colour(0, [0.048, 0.062, 0.02]).set_colour(1, [0.08, 0.09, 0.028]).set_colour(2, [0.05, 0.04, 0.025]).seed(s ^ 0x55).scale(0.15),
    );
    push(b.rocks, None, sp::ROCK_MOSSY_BOULDER.tint([0.13, 0.122, 0.105]).seed(s ^ 0x52).scale(0.25));
    push(b.crumbs, None, sp::ROCK_GRANITE_GREY.tint([0.15, 0.135, 0.11]).seed(s ^ 0x53).scale(0.15));
    push(b.wood, None, sp::GROUND_SOIL_FOREST_FLOOR.tint(v.color("wood")).seed(s ^ 0x54).scale(0.25));
    for (i, (l, tc)) in b.leaves.into_iter().zip(leaf_tones).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.45, 0.42, 0.04, s ^ (0x60 + i as u32)));
    }
    for (i, (l, tc)) in b.herbs.into_iter().zip([[0.055, 0.1, 0.024], [0.034, 0.068, 0.026]]).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.5, 0.3, 0.03, s ^ (0x68 + i as u32)));
    }
    for (i, (l, tc)) in b.grass.into_iter().zip([[0.068, 0.118, 0.026], [0.098, 0.125, 0.03], [0.2, 0.16, 0.07]]).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.2, 0.18, 0.0, s ^ (0x70 + i as u32)).number(1, 0.85));
    }
    push(b.seeds.m, Some(b.seeds.uv), foliage([0.24, 0.19, 0.11], 0.1, 0.1, 0.15, s ^ 0x78));
    push(b.white.m, Some(b.white.uv), foliage([0.78, 0.78, 0.72], 0.05, 0.2, 0.0, s ^ 0x79));
    push(b.yellow.m, Some(b.yellow.uv), foliage([0.7, 0.48, 0.02], 0.05, 0.7, 0.0, s ^ 0x7a));
    if !b.eye.indices.is_empty() {
        out.push(Part::new(b.eye, [0.6, 0.38, 0.02]));
    }
    Output::Parts(out)
}

#[cfg(test)]
mod tests {
    use evani_procedural::{Output, Values};

    fn count(o: &Output) -> usize {
        match o {
            Output::Mesh(m) => m.indices.len() / 3,
            Output::Parts(p) => p.iter().map(|x| x.mesh.indices.len() / 3).sum(),
            Output::Module => 0,
        }
    }

    /// The group stays inside Evani.commons' object budget (100,000 at
    /// High), Low draws no more than High, every part's uvs match its
    /// vertices, and it stands on the ground.
    #[test]
    fn shrubs_stay_in_budget_and_on_the_ground() {
        let reg = crate::registry();
        let Some(a) = reg.get("vegetation-shrubs") else { return };
        let specs = evani_procedural::Registry::specs(a);
        let high = a.generate(&Values::defaults(&specs), 1, evani_procedural::REALISM);
        let low = a.generate(&Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier("low")), 1, evani_procedural::REALISM);
        let (th, tl) = (count(&high), count(&low));
        println!("vegetation-shrubs: {th} triangles at High, {tl} at Low");
        assert!(th > 20_000 && th < 100_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        let Output::Parts(parts) = high else { panic!("parts expected") };
        let mut lo = f32::MAX;
        for p in &parts {
            assert!(p.uvs.is_empty() || p.uvs.len() == p.mesh.vertices.len(), "uvs don't match vertices");
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            lo = p.mesh.vertices.iter().fold(lo, |l, v| l.min(v[1]));
        }
        assert!(lo > -0.4, "sunk to {lo}");
        // The bare shrub (a scatter): no mound, far fewer triangles.
        let mut bare = Values::defaults(&specs);
        bare.set("undergrowth", evani_procedural::Value::F32(0.0));
        let tb = count(&a.generate(&bare, 1, evani_procedural::REALISM));
        assert!(tb > 0 && tb < th, "bare shrub {tb}");
    }
}
