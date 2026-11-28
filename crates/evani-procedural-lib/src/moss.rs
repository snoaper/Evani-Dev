//! Moss patches, photoreal (vegetation-moss-patches; Evani.commons column
//! 111): a patch of woodland moss on its own thin slab of soil, as its
//! reference shows one: rounded, lumpy cushions of moss (each a dome of soft
//! sub-hummocks covered in thousands of tiny shoots, their tips catching the
//! light yellow-green, darker down in the creases and on the shaded side),
//! lower feathery carpet moss between them, fine spore stalks with their
//! capsules standing out of the back cushions, and what grows through a
//! patch on a forest floor: a tuft of thin grass, a wild strawberry with its
//! toothed three-part leaves and white flowers, sprigs with paired leaves,
//! small clover-like leaves, a few dead leaves fallen on the moss, and two
//! grey stones. The slab's crumbly rim of dark soil shows round the edge.
//! `plants` 0 leaves the moss alone (cushions and carpet, a scatter in a
//! landscape); 0..1 thins what grows through it.
//!
//! Every moss shoot is real geometry: a slender three-sided spike (three
//! triangles, seen from every side) standing out of its cushion's surface,
//! its light normal bent towards the cushion's outside so the cushion shades
//! as a soft mound, as the shrubs' leaves do (shrubs.rs, column 101, whose
//! leaf, ribbon, mound and stone helpers are copied and adapted here). The
//! shoots and leaves carry their own uvs (u across, 0.5 the midrib; v along,
//! 1 at the foot, 0 at the tip), so the foliage recipe's leaf (catalogue oak
//! leaf, variant 0) paints each one's own shade, gloss and back-light; the
//! cushions' skin and the carpet are the catalogue's moss carpet, the rim
//! its forest floor, the stones its granite.
//!
//! Written fresh for Evani.Dev.

use evani_procedural::geo::{Mesh, MeshBuilder, normalize, smooth_normals};
use evani_procedural::surface::{Surface, presets as sp};
use evani_procedural::{Output, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];

/// The moss colour's default (linear): the cushions' sunlit mid tone, a
/// strong yellow-green.
pub const MOSS: V3 = [0.088, 0.094, 0.009];
/// The patch's default half width (m): the layout below is drawn at it.
pub const SPREAD: f32 = 0.62;
/// Where the light comes from in the reference (upper left, a little in
/// front): the cushions' sunny side, for the shoots' tones.
const SUN: V3 = [-0.55, 0.72, 0.42];
const UP: V3 = [0.0, 1.0, 0.0];
/// Moss shoots per square metre of cushion, and of carpet, at full detail.
const CUSHION_SHOOTS: f32 = 23_000.0;
const CARPET_SHOOTS: f32 = 6_500.0;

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

/// One moss shoot: a slender three-sided spike from `base` along `d`, `len`
/// long and `w` across its foot, its tip bent a little to `lean`. Three
/// triangles round one apex, so it shows from every side; its light normals
/// lean towards `out` (the cushion's outside) so the cushion shades as one
/// soft mound. `cell` slides its uvs so every shoot takes its own shade.
#[allow(clippy::too_many_arguments)]
fn shoot(l: &mut Layer, base: V3, d: V3, lean: V3, len: f32, w: f32, out: V3, cell: f32, spin: f32) {
    let d = normalize(d);
    let p1 = perp(d);
    let p2 = cross(d, p1);
    let tip = add(add(base, mul(d, len)), mul(lean, len));
    let b0 = l.m.vertices.len() as u32;
    let mut rs = [[0.0f32; 3]; 3];
    for (k, r) in rs.iter_mut().enumerate() {
        let a = spin + k as f32 * sh::TAU / 3.0;
        *r = add(mul(p1, a.cos()), mul(p2, a.sin()));
        let n = normalize(add(add(mul(*r, 0.55), mul(out, 0.9)), mul(d, 0.15)));
        l.vert(add(base, mul(*r, w * 0.5)), n, [k as f32 * 0.5, 1.0 + cell]);
    }
    let apex = l.vert(tip, normalize(add(out, mul(d, 0.4))), [0.5, cell]);
    for k in 0..3u32 {
        let j = (k + 1) % 3;
        let want = add(rs[k as usize], rs[j as usize]);
        l.tri(b0 + k, b0 + j, apex, want);
    }
}

/// The outline of a small leaf: (along 0..1, across -0.5..0.5 of its
/// width), ovate, widest a third of the way up, and its four triangles.
const OUTLINE: [[f32; 2]; 6] = [[0.0, 0.0], [0.3, -0.5], [0.3, 0.5], [0.7, -0.36], [0.7, 0.36], [1.0, 0.0]];
const LEAF_TRIS: [[u32; 3]; 4] = [[0, 2, 1], [1, 2, 4], [1, 4, 3], [3, 4, 5]];

/// One small leaf blade from `base` along `d`, its upper face towards `f`:
/// `len` long, `w` wide, its halves cupped by `fold`, its tip curled down
/// by `curl`. Both sides drawn; each side's light normal bent by `bend`
/// towards `out`. (After shrubs.rs.)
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

/// A broad leaf with a midrib row, `n` steps from its stalk to its tip:
/// half width `w * shape(t)`, its edge toothed by `teeth` (0..1) from a
/// quarter of the way up, its halves lifted from the midrib by `fold` (a
/// V seen end on), its tip curled down by `curl`; both sides drawn, their
/// light normals bent by `bend` to the sky. A strawberry leaflet, a fallen
/// leaf.
#[allow(clippy::too_many_arguments)]
fn broad_leaf(l: &mut Layer, base: V3, d: V3, f: V3, len: f32, w: f32, shape: fn(f32) -> f32, n: u32, teeth: f32, fold: f32, curl: f32, bend: f32, cell: f32) {
    let d = normalize(d);
    let mut f = sub(f, mul(d, dot(f, d)));
    if length(f) < 1e-4 {
        f = perp(d);
    }
    let f = normalize(f);
    let side = normalize(cross(d, f));
    let n = n.max(2);
    let rows: Vec<(V3, V3, V3, f32)> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let tooth = if t > 0.25 && t < 0.97 { if i % 2 == 1 { 1.0 + 0.2 * teeth } else { 1.0 - 0.12 * teeth } } else { 1.0 };
            let hw = 0.5 * w * shape(t).max(0.0) * tooth;
            let mid = add(add(base, mul(d, t * len)), mul(f, -curl * len * t * t));
            let lift = mul(f, fold * hw);
            (add(sub(mid, mul(side, hw)), lift), mid, add(add(mid, mul(side, hw)), lift), hw / (0.5 * w).max(1e-5))
        })
        .collect();
    for sgn in [1.0f32, -1.0] {
        let face = mul(f, sgn);
        let b0 = l.m.vertices.len() as u32;
        for (i, (lft, mid, rgt, u)) in rows.iter().enumerate() {
            let t = i as f32 / n as f32;
            let v = 1.0 - t + cell;
            let nl = normalize(add(mul(add(face, mul(side, fold * 0.8 * sgn)), 1.0 - bend), mul(UP, bend)));
            let nr = normalize(add(mul(add(face, mul(side, -fold * 0.8 * sgn)), 1.0 - bend), mul(UP, bend)));
            let nm = normalize(add(mul(face, 1.0 - bend), mul(UP, bend)));
            l.vert(*lft, nl, [0.5 - 0.5 * u, v]);
            l.vert(*mid, nm, [0.5, v]);
            l.vert(*rgt, nr, [0.5 + 0.5 * u, v]);
        }
        for i in 0..n {
            let a = b0 + i * 3;
            let b = a + 3;
            let (hw0, hw1) = (rows[i as usize].3, rows[i as usize + 1].3);
            if hw0 > 1e-4 {
                l.tri(a, a + 1, b + 1, face);
                l.tri(a + 1, a + 2, b + 1, face);
            }
            if hw1 > 1e-4 {
                l.tri(a, b + 1, b, face);
                l.tri(a + 2, b + 2, b + 1, face);
            }
        }
    }
}

/// A strawberry leaflet: obovate, widest two thirds up, its tip round.
fn obovate(t: f32) -> f32 {
    (std::f32::consts::PI * t.powf(0.75)).sin().powf(0.6) * (1.0 - 0.15 * t)
}

/// A fallen beech or oak leaf: ovate, widest a third up, pointed.
fn ovate(t: f32) -> f32 {
    (std::f32::consts::PI * t.powf(1.25)).sin().powf(0.75)
}

/// A ribbon along `path` (a grass blade, a stalk), `width(t)` wide across
/// `across`, both sides, its light normals bent to the sky as grass shades.
/// (After shrubs.rs.)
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

/// A point and its direction `t` (0..1) along a path.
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

/// The thin slab of soil the moss grows on: an uneven oval, flat on top
/// and `h` thick, its rim a low crumbly bank sinking just under the floor.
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
        1.0 + 0.16 * (noise::value2(c * 1.3 + 3.0, s * 1.3 + 3.0, self.s) - 0.5) + 0.1 * (noise::value2(c * 4.5 + 9.0, s * 4.5 + 9.0, self.s ^ 7) - 0.5)
    }

    /// 0 at the middle, 1 on the rim.
    fn q(&self, x: f32, z: f32) -> f32 {
        ((x / self.rx).powi(2) + (z / self.rz).powi(2)).sqrt() / self.edge(z.atan2(x))
    }

    fn y(&self, x: f32, z: f32) -> f32 {
        let q = self.q(x, z);
        if q >= 1.0 {
            return -0.004;
        }
        let top = (1.0 - q.powi(8)).max(0.0).powf(0.5);
        let lumps = noise::fbm2(x * 7.0 + 11.0, z * 7.0 + 5.0, self.s ^ 0x31, 3, 2.0, 0.5);
        self.h * top * (1.0 + 0.5 * lumps) - 0.004 * q
    }

    fn at(&self, x: f32, z: f32) -> V3 {
        [x, self.y(x, z), z]
    }

    /// The slab's surface: rings out to the rim and a skirt under the floor.
    fn mesh(&self, d: f32) -> Mesh {
        let rings = (18.0 * d.sqrt()).round().max(8.0) as u32;
        let segs = (84.0 * d.sqrt()).round().max(24.0) as u32;
        let mut b = MeshBuilder::new();
        let c = b.vertex(self.at(0.0, 0.0), UP);
        for i in 1..=rings + 1 {
            // Finer towards the rim, where the bank's shape is.
            let q = if i > rings { 1.04 } else { 1.0 - (1.0 - i as f32 / rings as f32).powf(1.6) };
            for j in 0..segs {
                let a = j as f32 / segs as f32 * sh::TAU;
                let r = q * self.edge(a);
                let (x, z) = (r * self.rx * a.cos(), r * self.rz * a.sin());
                let y = if i > rings { -0.02 } else { self.y(x, z) };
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

    /// The slab split in two: the carpet moss over its middle (in uneven
    /// drifts), and the bare soil of its rim.
    fn cover(&self, m: &Mesh) -> (Mesh, Mesh) {
        let (mut moss, mut soil) = (Vec::new(), Vec::new());
        for t in m.indices.as_chunks::<3>().0 {
            let c = t.iter().fold([0.0f32; 3], |a, &i| m.vertices.get(i as usize).map_or(a, |v| [a[0] + v[0] / 3.0, a[1] + v[1] / 3.0, a[2] + v[2] / 3.0]));
            let drift = noise::fbm2(c[0] * 5.0 + 4.0, c[2] * 5.0 - 2.0, self.s ^ 0x77, 3, 2.0, 0.5);
            // More soil shows along the front and left of the rim.
            let q = self.q(c[0], c[2]) + 0.06 * (c[2] / self.rz).max(0.0) + 0.05 * (-c[0] / self.rx).max(0.0);
            if q + 0.12 * drift < 0.965 { moss.push(*t) } else { soil.push(*t) }
        }
        (compact(m, &moss), compact(m, &soil))
    }
}

/// One moss cushion: a lumpy dome `h` high over an uneven oval footprint
/// (`r` its half widths), standing on the slab.
#[derive(Debug, Clone, Copy)]
struct Cushion {
    c: [f32; 2],
    r: [f32; 2],
    h: f32,
    s: u32,
}

impl Cushion {
    fn edge(&self, a: f32) -> f32 {
        let (c, s) = (a.cos(), a.sin());
        1.0 + 0.22 * (noise::value2(c * 1.6 + 1.0, s * 1.6 + 2.0, self.s) - 0.5) + 0.1 * (noise::value2(c * 4.0 + 5.0, s * 4.0 + 7.0, self.s ^ 3) - 0.5)
    }

    fn q(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.c[0], z - self.c[1]);
        ((dx / self.r[0]).powi(2) + (dz / self.r[1]).powi(2)).sqrt() / self.edge(dz.atan2(dx))
    }

    /// Height over the slab at (x, z): a bun with steep flanks and a
    /// rounded top, made of soft sub-hummocks; 0 outside.
    fn rise(&self, x: f32, z: f32) -> f32 {
        let q = self.q(x, z);
        if q >= 1.0 {
            return 0.0;
        }
        let dome = (1.0 - q.powf(2.4)).max(0.0).powf(0.5);
        let k = 3.3 / self.r[0].max(self.r[1]).max(0.03);
        let lumps = noise::fbm2(x * k + 17.0, z * k - 3.0, self.s ^ 0x9e, 3, 2.1, 0.5);
        // Rounded sub-hummocks: the lumps' crests are capped so no peak
        // pokes up out of the bun.
        let l = lumps.clamp(-0.3, 0.6);
        let soft = l - 0.35 * (l - 0.25).max(0.0);
        self.h * dome * (0.82 + 0.55 * soft)
    }

    /// The cushion's skin: rings out to its foot and a skirt sunk into the
    /// slab.
    fn mesh(&self, g: &Ground, d: f32) -> Mesh {
        let size = self.r[0].max(self.r[1]);
        let rings = ((10.0 + 10.0 * size) * d.sqrt()).round().max(5.0) as u32;
        let segs = ((26.0 + 40.0 * size) * d.sqrt()).round().max(12.0) as u32;
        let mut b = MeshBuilder::new();
        let ctr = [self.c[0], 0.0, self.c[1]];
        let c = b.vertex([ctr[0], g.y(ctr[0], ctr[2]) + self.rise(ctr[0], ctr[2]), ctr[2]], UP);
        for i in 1..=rings + 1 {
            let q = if i > rings { 1.03 } else { 1.0 - (1.0 - i as f32 / rings as f32).powf(1.3) };
            for j in 0..segs {
                let a = j as f32 / segs as f32 * sh::TAU;
                let r = q * self.edge(a);
                let (x, z) = (self.c[0] + r * self.r[0] * a.cos(), self.c[1] + r * self.r[1] * a.sin());
                let y = g.y(x, z) + if i > rings { -0.006 } else { self.rise(x, z) };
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
}

/// The moss's top at (x, z): the highest cushion there, or the slab.
fn top(g: &Ground, cushions: &[Cushion], x: f32, z: f32) -> f32 {
    g.y(x, z) + cushions.iter().fold(0.0f32, |h, c| h.max(c.rise(x, z)))
}

/// Everything the patch is made of.
#[derive(Debug, Default)]
struct Build {
    /// Cushion shoots: shade, mid, light, sunlit tips.
    shoots: [Layer; 4],
    /// Carpet shoots: dark, mid.
    carpet: [Layer; 2],
    skins: Mesh,
    flat: Mesh,
    soil: Mesh,
    /// Spore stalks and capsules.
    setae: Layer,
    /// Grass blades: green, pale.
    grass: [Layer; 2],
    /// Strawberry leaves and stalks.
    straw: Layer,
    /// The sprigs' paired leaves and the clover-like leaflets.
    herbs: [Layer; 2],
    white: Layer,
    eye: Mesh,
    dead: Layer,
    rocks: Mesh,
    crumbs: Mesh,
    cells: u32,
}

impl Build {
    /// The next blade's slide along its uvs (0..0.6): its own shade.
    fn cell(&mut self) -> f32 {
        self.cells = self.cells.wrapping_add(1);
        sh::rnd(0x6055, self.cells, 3) * 0.6
    }
}

/// Barycentric weights of a point inside a triangle, from two seeded
/// numbers.
fn in_tri(u: f32, v: f32) -> (f32, f32, f32) {
    let (u, v) = if u + v > 1.0 { (1.0 - u, 1.0 - v) } else { (u, v) };
    (1.0 - u - v, u, v)
}

/// Cover the triangles of `m` with shoots, `per_m2` of them per square
/// metre of surface: `long` their length range, leaning by `lean`; `tone`
/// picks each one's layer from its place and normal.
#[allow(clippy::too_many_arguments)]
fn cover_with_shoots(layers: &mut [Layer], cells: &mut u32, m: &Mesh, per_m2: f32, long: [f32; 2], w: f32, lean: f32, keep: &dyn Fn(V3) -> bool, tone: &dyn Fn(V3, V3, f32) -> usize, s: u32) {
    let vtx = |i: u32| m.vertices.get(i as usize).map_or(([0.0; 3], UP), |v| ([v[0], v[1], v[2]], [v[3], v[4], v[5]]));
    // A slow swirl over the cushion: Dicranum-like shoots swept one way.
    let mut k = 0u32;
    for (ti, t) in m.indices.as_chunks::<3>().0.iter().enumerate() {
        let ((a, na), (b, nb), (c, nc)) = (vtx(t[0]), vtx(t[1]), vtx(t[2]));
        let area = 0.5 * length(cross(sub(b, a), sub(c, a)));
        let want = area * per_m2;
        let n = want.floor() as u32 + u32::from(sh::rnd(s, ti as u32, 1) < want.fract());
        for _ in 0..n {
            k = k.wrapping_add(1);
            let (wa, wb, wc) = in_tri(sh::rnd(s, k, 2), sh::rnd(s, k, 3));
            let p = add(add(mul(a, wa), mul(b, wb)), mul(c, wc));
            if !keep(p) {
                continue;
            }
            let nn = normalize(add(add(mul(na, wa), mul(nb, wb)), mul(nc, wc)));
            let sweep = [noise::value2(p[0] * 9.0, p[2] * 9.0, s ^ 0x51) - 0.5, 0.0, noise::value2(p[0] * 9.0 + 4.0, p[2] * 9.0, s ^ 0x52) - 0.5];
            let dir = normalize(add(nn, mul(jitter(s, k, 4), 0.38)));
            let lean_v = mul(add(sweep, mul(jitter(s, k, 7), 0.25)), lean);
            let ln = sh::range(s, k, 10, long[0], long[1]);
            let r = sh::rnd(s, k, 11);
            *cells = cells.wrapping_add(1);
            let cell = sh::rnd(0x6055, *cells, 3) * 0.6;
            let layer = tone(p, nn, r).min(layers.len().saturating_sub(1));
            if let Some(l) = layers.get_mut(layer) {
                shoot(l, add(p, mul(nn, -0.001)), dir, lean_v, ln, w * sh::range(s, k, 12, 0.75, 1.25), nn, cell, sh::rnd(s, k, 13) * sh::TAU);
            }
        }
    }
}

/// A shoot's tone on a cushion (0 shade .. 3 sunlit tips): lighter on top
/// and on the sunny side, darker low on the flanks.
fn cushion_tone(g: &Ground, p: V3, n: V3, r: f32) -> usize {
    let sun = dot(n, normalize(SUN)).max(0.0);
    let high = ((p[1] - g.y(p[0], p[2])) / 0.16).clamp(0.0, 1.0);
    // Patches of brighter and darker growth across each cushion.
    let patch = noise::value2(p[0] * 14.0 + 3.0, p[2] * 14.0 - 1.0, g.s ^ 0x7a) - 0.5;
    let x = 0.5 * sun + 0.26 * high + 0.14 * n[1].max(0.0) + 0.6 * patch + (r - 0.5) * 0.5;
    if x > 0.62 {
        3
    } else if x > 0.44 {
        2
    } else if x > 0.26 {
        1
    } else {
        0
    }
}

/// Spore stalks out of a cushion's top: `n` thin reddish setae, each with
/// its small capsule nodding at the tip.
fn setae(b: &mut Build, g: &Ground, cu: &Cushion, n: u32, s: u32) {
    for i in 0..n {
        let a = sh::rnd(s, i, 1) * sh::TAU;
        let r = sh::rnd(s, i, 2).sqrt() * 0.8;
        let (x, z) = (cu.c[0] + r * cu.r[0] * a.cos(), cu.c[1] + r * cu.r[1] * a.sin());
        let base = [x, g.y(x, z) + cu.rise(x, z) - 0.004, z];
        let h = sh::range(s, i, 3, 0.028, 0.055);
        let lean = mul(jitter(s, i, 4), 0.18);
        let dir = normalize(add(UP, [lean[0], 0.0, lean[2]]));
        let nod = sh::range(s, i, 7, 0.1, 0.35);
        let path: Vec<V3> = (0..=3)
            .map(|k| {
                let t = k as f32 / 3.0;
                add(add(base, mul(dir, t * h)), [lean[0] * nod * t * t * h, 0.0, lean[2] * nod * t * t * h])
            })
            .collect();
        let cell = b.cell();
        ribbon(&mut b.setae, &path, &|_| 0.0016, perp(dir), cell);
        let (tip, tg) = along(&path, 1.0);
        // The capsule: a small spindle, tilted over.
        let cap = normalize(add(tg, mul([lean[0], -0.2, lean[2]], 1.5)));
        let cell = b.cell();
        shoot(&mut b.setae, tip, cap, [0.0; 3], 0.006, 0.003, cap, cell, sh::rnd(s, i, 9) * sh::TAU);
        let cell = b.cell();
        shoot(&mut b.setae, add(tip, mul(cap, 0.0005)), mul(cap, -1.0), [0.0; 3], 0.0022, 0.003, cap, cell, sh::rnd(s, i, 10) * sh::TAU);
    }
}

/// A tuft of thin grass at `p`: `n` blades up to `h` tall, arching out.
fn tuft(b: &mut Build, base: V3, h: f32, n: u32, s: u32) {
    for i in 0..n {
        let a = sh::rnd(s, i, 1) * sh::TAU;
        let rr = 0.018 * sh::rnd(s, i, 2).sqrt();
        let foot = add(base, [rr * a.cos(), -0.01, rr * a.sin()]);
        let lean = sh::range(s, i, 3, 0.05, 0.6);
        let hh = h * sh::range(s, i, 5, 0.45, 1.0);
        let arch = hh * sh::range(s, i, 6, 0.12, 0.5) * (0.4 + lean);
        let out = [a.cos(), 0.0, a.sin()];
        let up = normalize(add(mul(UP, lean.cos()), mul(out, lean.sin())));
        let path: Vec<V3> = (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                add(add(foot, mul(up, t * hh)), add(mul(out, arch * t * t), [0.0, -arch * 0.5 * t * t * t, 0.0]))
            })
            .collect();
        let w = sh::range(s, i, 7, 0.003, 0.005);
        let across = normalize(add(cross(out, UP), mul(out, sh::range(s, i, 8, -0.5, 0.5))));
        let tn = usize::from(sh::rnd(s, i, 9) < 0.3);
        let cell = b.cell();
        ribbon(&mut b.grass[tn], &path, &|t| w * (1.0 - 0.9 * t), across, cell);
    }
}

/// A wild strawberry at `base`: `leaves` three-part toothed leaves on
/// arching stalks, and `flowers` white flowers on taller stalks.
fn strawberry(b: &mut Build, base: V3, size: f32, leaves: u32, flowers: u32, s: u32) {
    for i in 0..leaves {
        let a = i as f32 / leaves as f32 * sh::TAU + sh::range(s, i, 1, -0.4, 0.4);
        let out = [a.cos(), 0.0, a.sin()];
        let h = size * sh::range(s, i, 2, 0.55, 1.0);
        let reach = size * sh::range(s, i, 3, 0.15, 0.4);
        let path: Vec<V3> = (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                add(base, add(mul(out, reach * t * t), [0.0, h * (1.2 * t - 0.2 * t * t), 0.0]))
            })
            .collect();
        let cell = b.cell();
        ribbon(&mut b.straw, &path, &|_| 0.0022, cross(UP, out), cell);
        let (top, _) = along(&path, 1.0);
        // Three leaflets fanned out from the stalk's top, tipped down a
        // little and facing up and out.
        let ll = size * sh::range(s, i, 4, 0.36, 0.46);
        let face = normalize(add(UP, mul(out, 0.45)));
        let fwd = normalize(add(out, mul(UP, 0.12)));
        let side = cross(UP, out);
        for (k, turn) in [-1.05f32, 0.0, 1.05].iter().enumerate() {
            let d = normalize(add(mul(fwd, turn.cos()), mul(side, turn.sin())));
            let d = normalize(add(d, [0.0, -0.18, 0.0]));
            let cell = b.cell();
            let scale = if k == 1 { 1.0 } else { 0.86 };
            broad_leaf(&mut b.straw, add(top, mul(d, 0.002)), d, face, ll * scale, ll * scale * 0.66, obovate, 12, 1.0, 0.45, 0.16, 0.25, cell);
        }
    }
    for j in 0..flowers {
        let a = sh::rnd(s, j + 50, 1) * sh::TAU;
        let lean = [a.cos() * 0.25, 0.0, a.sin() * 0.25];
        let h = size * sh::range(s, j + 50, 2, 1.25, 1.7);
        let path: Vec<V3> = (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                add(base, add(mul(UP, t * h), mul(lean, t * t * h)))
            })
            .collect();
        let cell = b.cell();
        ribbon(&mut b.straw, &path, &|_| 0.0016, [1.0, 0.0, 0.0], cell);
        let top = path.last().copied().unwrap_or(base);
        // Five round white petals round a yellow eye, the face turned to
        // the light and a little out.
        let facing = normalize(add(UP, add(mul(lean, 1.5), [-0.25, 0.0, 0.35])));
        let p1 = perp(facing);
        let p2 = cross(facing, p1);
        for k in 0..5u32 {
            let az = k as f32 / 5.0 * sh::TAU + sh::rnd(s, j * 7 + k, 3) * 0.15;
            let o = add(mul(p1, az.cos()), mul(p2, az.sin()));
            let d = normalize(add(o, mul(facing, 0.12)));
            let cell = b.cell();
            leaf(&mut b.white, add(top, mul(o, 0.0015)), d, facing, 0.0105, 0.0105, 0.1, 0.02, facing, 0.5, cell);
        }
        let mut eye = sh::icosphere(1);
        let r = 0.0028;
        for v in &mut eye.vertices {
            *v = [top[0] + v[0] * r + facing[0] * 0.0015, top[1] + v[1] * r * 0.6 + facing[1] * 0.0015, top[2] + v[2] * r + facing[2] * 0.0015, v[3], v[4], v[5]];
        }
        evani_procedural::geo::merge(&mut b.eye, &eye);
    }
}

/// A sprig `h` tall from `base`: a thin stem leaning out with pairs of
/// small oval leaves along it.
fn sprig(b: &mut Build, base: V3, h: f32, s: u32) {
    let a = sh::rnd(s, 0, 1) * sh::TAU;
    let out = [a.cos(), 0.0, a.sin()];
    let lean = sh::range(s, 0, 2, 0.15, 0.5);
    let up = normalize(add(mul(UP, lean.cos()), mul(out, lean.sin())));
    let path: Vec<V3> = (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0;
            add(add(base, mul(up, t * h)), add(mul(out, 0.12 * h * t * t), mul(jitter(s, k, 3), 0.01 * h)))
        })
        .collect();
    let cell = b.cell();
    ribbon(&mut b.herbs[0], &path, &|_| 0.0018, cross(UP, out), cell);
    let pairs = (h / 0.018).round().clamp(3.0, 10.0) as u32;
    for j in 0..pairs {
        let t = 0.25 + 0.75 * (j as f32 + 0.5) / pairs as f32;
        let (p, tg) = along(&path, t);
        let az = j as f32 * 1.571 + sh::rnd(s, j, 5) * 0.3;
        let (p1, p2) = (perp(tg), cross(tg, perp(tg)));
        let radial = add(mul(p1, az.cos()), mul(p2, az.sin()));
        let ln = sh::range(s, j, 6, 0.014, 0.022) * (1.1 - 0.35 * t);
        for sg in [-1.0f32, 1.0] {
            let d = normalize(add(add(mul(radial, sg), mul(tg, 0.5)), [0.0, -0.1, 0.0]));
            let f = normalize(add(UP, mul(jitter(s, j * 2 + sg as u32, 7), 0.3)));
            let cell = b.cell();
            leaf(&mut b.herbs[0], p, d, f, ln, ln * 0.55, 0.2, 0.08, UP, 0.35, cell);
        }
    }
}

/// A small clover-like plant at `base`: `n` stalks, each with three heart
/// shaped leaflets spread flat.
fn clover(b: &mut Build, base: V3, size: f32, n: u32, s: u32) {
    for i in 0..n {
        let a = i as f32 / n as f32 * sh::TAU + sh::rnd(s, i, 1);
        let out = [a.cos(), 0.0, a.sin()];
        let h = size * sh::range(s, i, 2, 0.8, 1.4);
        let path: Vec<V3> = (0..=3)
            .map(|k| {
                let t = k as f32 / 3.0;
                add(base, add(mul(out, 0.3 * h * t * t), [0.0, h * t, 0.0]))
            })
            .collect();
        let cell = b.cell();
        ribbon(&mut b.herbs[1], &path, &|_| 0.0012, cross(UP, out), cell);
        let top = path.last().copied().unwrap_or(base);
        for k in 0..3u32 {
            let az = a + k as f32 * sh::TAU / 3.0 + 0.4;
            let d = normalize([az.cos(), -0.1, az.sin()]);
            let cell = b.cell();
            leaf(&mut b.herbs[1], top, d, UP, size * 0.55, size * 0.6, 0.15, 0.05, UP, 0.4, cell);
        }
    }
}

/// A stone `size` across, set into the slab at `p`.
fn stone(m: &mut Mesh, at: V3, size: V3, facets: bool, s: u32) {
    let r = sh::rock(size, s, if facets { 0.7 } else { 0.3 }, facets);
    let sink = if size[0] < 0.03 { 0.25 } else { 0.32 };
    let placed = sh::place(&r, 1.0, sh::rnd(s, 0, 1) * sh::TAU, 0.0, [at[0], at[1] - size[1] * sink, at[2]]);
    evani_procedural::geo::merge(m, &placed);
}

/// The patch's layout at the default spread (m; x right, z towards the
/// viewer): cushions (x, z, half width x, half width z, height), setae per
/// cushion, the grass tuft, the strawberry (x, z, size), sprigs (x, z,
/// height), clovers (x, z, size), dead leaves (x, z, length, turn) and
/// stones (x, z, size x, y, z).
const CUSHIONS: [[f32; 5]; 12] = [
    [-0.31, 0.07, 0.21, 0.17, 0.17],
    [0.24, -0.17, 0.22, 0.15, 0.16],
    [0.19, -0.33, 0.2, 0.11, 0.13],
    [0.08, 0.0, 0.15, 0.12, 0.11],
    [0.0, 0.25, 0.19, 0.13, 0.1],
    [-0.2, -0.21, 0.13, 0.1, 0.09],
    [-0.52, 0.04, 0.1, 0.11, 0.07],
    [0.42, -0.03, 0.11, 0.1, 0.1],
    [0.38, 0.23, 0.08, 0.07, 0.05],
    [0.54, -0.08, 0.07, 0.08, 0.05],
    [-0.43, -0.17, 0.08, 0.07, 0.06],
    [0.2, 0.31, 0.09, 0.07, 0.06],
];
const SETAE: [u32; 12] = [10, 30, 34, 5, 2, 14, 0, 12, 0, 0, 4, 0];
const GRASS: [f32; 2] = [-0.1, -0.11];
const STRAWBERRY: [f32; 3] = [0.31, 0.13, 0.105];
const SPRIGS: [[f32; 3]; 7] = [[-0.42, -0.05, 0.12], [-0.49, -0.11, 0.09], [0.46, -0.23, 0.16], [0.5, -0.13, 0.12], [0.58, 0.0, 0.1], [-0.57, 0.11, 0.07], [0.04, -0.31, 0.08]];
const CLOVERS: [[f32; 3]; 14] = [
    [-0.1, 0.05, 0.014], [-0.06, 0.13, 0.013], [0.09, 0.17, 0.012], [-0.12, 0.21, 0.013], [0.15, 0.13, 0.012], [-0.15, -0.06, 0.013], [0.02, -0.14, 0.012],
    [0.3, -0.05, 0.012], [0.17, 0.08, 0.011], [-0.46, 0.18, 0.011], [0.4, 0.33, 0.011], [-0.06, 0.36, 0.012], [-0.03, -0.08, 0.012], [0.45, 0.12, 0.011],
];
const DEAD: [[f32; 4]; 3] = [[0.18, -0.03, 0.07, 0.6], [0.24, 0.24, 0.075, -0.4], [-0.27, 0.27, 0.06, 1.9]];
const STONES: [[f32; 5]; 2] = [[-0.22, 0.35, 0.1, 0.055, 0.075], [0.63, 0.12, 0.055, 0.032, 0.045]];

/// The library asset.
pub fn make(v: &Values, s: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let spread = v.f("spread").max(0.1);
    let k = spread / SPREAD;
    let plants = v.f("plants").clamp(0.0, 1.0);
    let want = v.f("patches").round().clamp(1.0, 40.0) as usize;
    let mut b = Build::default();
    let g = Ground { rx: spread, rz: spread * 0.74, h: 0.04 * k.sqrt(), s };
    // The cushions: the layout's, biggest first; past its twelve, more by
    // seed over the slab's middle.
    let mut cushions: Vec<Cushion> = CUSHIONS
        .iter()
        .take(want)
        .enumerate()
        .map(|(i, c)| Cushion { c: [c[0] * k, c[1] * k], r: [c[2] * k, c[3] * k], h: c[4] * k, s: s.wrapping_add(100 + i as u32 * 37) })
        .collect();
    for i in CUSHIONS.len()..want {
        let i = i as u32;
        let a = sh::rnd(s, i, 20) * sh::TAU;
        let r = sh::rnd(s, i, 21).sqrt() * 0.7;
        let size = sh::range(s, i, 22, 0.06, 0.14) * k;
        cushions.push(Cushion { c: [r * g.rx * a.cos(), r * g.rz * a.sin()], r: [size, size * sh::range(s, i, 23, 0.75, 1.0)], h: size * sh::range(s, i, 24, 0.6, 0.9), s: s.wrapping_add(100 + i * 37) });
    }
    let (flat, soil) = g.cover(&g.mesh(d));
    // Carpet shoots over the slab's moss, low and swept flat, where no
    // cushion stands.
    let mut cells = 0u32;
    {
        let cu = cushions.clone();
        cover_with_shoots(
            &mut b.carpet,
            &mut cells,
            &flat,
            CARPET_SHOOTS * d,
            [0.006 * k.sqrt(), 0.012 * k.sqrt()],
            0.0026,
            1.6,
            &|p| cu.iter().all(|c| c.q(p[0], p[2]) > 0.97),
            &|_, _, r| usize::from(r > 0.55),
            s ^ 0xca,
        );
    }
    for (i, cu) in cushions.iter().enumerate() {
        let skin = cu.mesh(&g, d);
        let others: Vec<Cushion> = cushions.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, c)| *c).collect();
        // Shoots where this cushion's skin is the top (not inside a
        // neighbour's dome) and above the slab.
        let keep = |p: V3| p[1] > g.y(p[0], p[2]) + 0.003 && others.iter().all(|o| g.y(p[0], p[2]) + o.rise(p[0], p[2]) < p[1] + 0.002);
        let size = cu.r[0].max(cu.r[1]);
        let long = [0.005 + 0.02 * size, 0.008 + 0.032 * size];
        cover_with_shoots(&mut b.shoots, &mut cells, &skin, CUSHION_SHOOTS * d, long, 0.0024, 0.7, &keep, &|p, n, r| cushion_tone(&g, p, n, r), s.wrapping_add(0x500 + i as u32 * 131));
        evani_procedural::geo::merge(&mut b.skins, &skin);
        let n = SETAE.get(i).copied().unwrap_or(2);
        setae(&mut b, &g, cu, (n as f32 * d.sqrt()).round() as u32, s.wrapping_add(0x900 + i as u32 * 17));
    }
    b.cells = cells;
    b.flat = flat;
    b.soil = soil;
    if plants > 0.0 {
        let at = |x: f32, z: f32| [x * k, top(&g, &cushions, x * k, z * k), z * k];
        let thin = |n: u32| ((n as f32) * plants).round() as u32;
        tuft(&mut b, at(GRASS[0], GRASS[1]), 0.31 * k, thin((24.0 * d.sqrt()).round() as u32), s ^ 0x6a);
        strawberry(&mut b, at(STRAWBERRY[0], STRAWBERRY[1]), STRAWBERRY[2] * k, thin(5).max(1), thin(3), s ^ 0x5b);
        for (i, sp) in SPRIGS.iter().enumerate() {
            if sh::rnd(s, i as u32, 300) < plants {
                sprig(&mut b, at(sp[0], sp[1]), sp[2] * k, s.wrapping_add(3000 + i as u32 * 13));
            }
        }
        for (i, c) in CLOVERS.iter().enumerate() {
            if sh::rnd(s, i as u32, 310) < plants {
                let base = at(c[0], c[1]);
                clover(&mut b, add(base, [0.0, -0.006, 0.0]), c[2] * k, 2 + (sh::rnd(s, i as u32, 311) * 2.0) as u32, s.wrapping_add(3500 + i as u32 * 17));
            }
        }
        for (i, dl) in DEAD.iter().enumerate() {
            if sh::rnd(s, i as u32, 320) < plants {
                let base = at(dl[0], dl[1]);
                let d0 = [dl[3].cos(), 0.0, dl[3].sin()];
                // Lying on the moss: tipped to follow its slope a little.
                let ahead = at(dl[0] + d0[0] * dl[2] / k, dl[1] + d0[2] * dl[2] / k);
                let dir = normalize(sub(ahead, base));
                let cell = b.cell();
                broad_leaf(&mut b.dead, add(base, [0.0, 0.002, 0.0]), dir, UP, dl[2] * k, dl[2] * k * 0.55, ovate, 8, 0.0, 0.35, 0.1, 0.3, cell);
            }
        }
        let mut rocks = Mesh::default();
        for (i, st) in STONES.iter().enumerate() {
            if sh::rnd(s, i as u32, 330) < 0.5 + 0.5 * plants {
                let (x, z) = (st[0] * k, st[1] * k);
                stone(&mut rocks, [x, g.y(x, z).max(0.0), z], [st[2] * k, st[3] * k, st[4] * k], false, s.wrapping_add(6000 + i as u32 * 7));
            }
        }
        b.rocks = rocks;
    }
    // Crumbs of soil and grit round the rim, and a few small pebbles.
    let mut cm = Mesh::default();
    for i in 0..(30.0 * d).round() as u32 {
        let a = sh::rnd(s, i, 600) * sh::TAU;
        let r = sh::range(s, i, 601, 0.88, 1.04) * g.edge(a);
        let (x, z) = (r * g.rx * a.cos(), r * g.rz * a.sin());
        let sz = sh::range(s, i, 602, 0.006, 0.02) * k;
        stone(&mut cm, [x, g.y(x, z).max(0.0), z], [sz, sz * 0.6, sz * 0.85], true, s.wrapping_add(7000 + i * 3));
    }
    b.crumbs = cm;
    parts(b, v, s)
}

/// The leaf paint: the catalogue's oak leaf as single blades (variant 0, no
/// cut), back-lit, in colour `c` with a lighter, yellower back-light;
/// `veins`, `gloss` and `dry` (the tip's brown) by part. (After shrubs.rs.)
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
    // The rim's dark, crumbly loam with its grit (the dark loam column's
    // soil, darker and warmer).
    push(b.soil, None, sp::GROUND_SOIL_LOAM.set_colour(0, [0.05, 0.036, 0.019]).set_colour(1, [0.085, 0.07, 0.05]).set_colour(2, [0.11, 0.08, 0.045]).condition("wet", 0.0).seed(s ^ 0x51).scale(0.3));
    // The carpet between the cushions, and the cushions' skin down between
    // their shoots: the catalogue's moss carpet, deep and dark.
    push(b.flat, None, sp::GROUND_MOSS_CARPET.set_colour(0, mul3(c, [0.36, 0.45, 0.9])).set_colour(1, mul3(c, [0.55, 0.6, 1.1])).set_colour(2, [0.04, 0.03, 0.016]).seed(s ^ 0x55).scale(0.12));
    push(b.skins, None, sp::GROUND_MOSS_CARPET.set_colour(0, mul3(c, [0.24, 0.3, 0.45])).set_colour(1, mul3(c, [0.5, 0.55, 0.65])).set_colour(2, mul3(c, [0.14, 0.18, 0.35])).seed(s ^ 0x56).scale(0.05));
    push(b.rocks, None, sp::ROCK_LIMESTONE.tint([0.085, 0.084, 0.08]).seed(s ^ 0x52).scale(0.1));
    push(b.crumbs, None, sp::GROUND_SOIL_LOAM.set_colour(0, [0.045, 0.033, 0.018]).set_colour(1, [0.08, 0.066, 0.05]).set_colour(2, [0.1, 0.075, 0.045]).seed(s ^ 0x53).scale(0.1));
    // The cushion shoots: shade, mid, light and sunlit yellow tips.
    let tones = [mul3(c, [0.22, 0.27, 0.5]), mul3(c, [0.6, 0.66, 0.8]), mul3(c, [1.1, 1.12, 1.0]), mul3(c, [2.0, 1.85, 0.9])];
    for (i, (l, tc)) in b.shoots.into_iter().zip(tones).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.1, 0.3, 0.05, s ^ (0x60 + i as u32)));
    }
    let carpet = [mul3(c, [0.45, 0.62, 1.4]), mul3(c, [0.62, 0.8, 1.6])];
    for (i, (l, tc)) in b.carpet.into_iter().zip(carpet).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.1, 0.25, 0.02, s ^ (0x64 + i as u32)));
    }
    push(b.setae.m, Some(b.setae.uv), foliage([0.3, 0.12, 0.032], 0.05, 0.35, 0.0, s ^ 0x66));
    for (i, (l, tc)) in b.grass.into_iter().zip([[0.09, 0.17, 0.035], [0.15, 0.22, 0.055]]).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.2, 0.2, 0.02, s ^ (0x70 + i as u32)).number(1, 0.85));
    }
    push(b.straw.m, Some(b.straw.uv), foliage([0.045, 0.1, 0.022], 0.75, 0.45, 0.02, s ^ 0x72));
    for (i, (l, tc)) in b.herbs.into_iter().zip([[0.05, 0.095, 0.02], [0.06, 0.12, 0.03]]).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.45, 0.35, 0.03, s ^ (0x74 + i as u32)));
    }
    push(b.white.m, Some(b.white.uv), foliage([0.8, 0.8, 0.76], 0.05, 0.2, 0.0, s ^ 0x79));
    push(b.dead.m, Some(b.dead.uv), foliage([0.1, 0.056, 0.026], 0.55, 0.15, 0.1, s ^ 0x7b));
    if !b.eye.indices.is_empty() {
        out.push(Part::new(b.eye, [0.65, 0.48, 0.05]));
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

    /// The patch stays inside Evani.commons' object budget (100,000 at
    /// High), Low draws fewer than High, every part's uvs match its
    /// vertices, and it lies on the ground.
    #[test]
    fn moss_patches_stay_in_budget_and_on_the_ground() {
        let reg = crate::registry();
        let Some(a) = reg.get("vegetation-moss-patches") else { return };
        let specs = evani_procedural::Registry::specs(a);
        let high = a.generate(&Values::defaults(&specs), 1, evani_procedural::REALISM);
        let low = a.generate(&Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier("low")), 1, evani_procedural::REALISM);
        let (th, tl) = (count(&high), count(&low));
        println!("vegetation-moss-patches: {th} triangles at High, {tl} at Low");
        assert!(th > 20_000 && th < 100_000, "{th} triangles at High");
        assert!(tl < th, "Low {tl} not under High {th}");
        let Output::Parts(parts) = high else { panic!("parts expected") };
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in &parts {
            assert!(p.uvs.is_empty() || p.uvs.len() == p.mesh.vertices.len(), "uvs don't match vertices");
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            lo = p.mesh.vertices.iter().fold(lo, |l, v| l.min(v[1]));
            hi = p.mesh.vertices.iter().fold(hi, |h, v| h.max(v[1]));
        }
        assert!(lo > -0.1, "sunk to {lo}");
        assert!(hi > 0.12 && hi < 0.6, "top at {hi}");
        // The moss alone (a scatter): no plants, fewer triangles.
        let mut bare = Values::defaults(&specs);
        bare.set("plants", evani_procedural::Value::F32(0.0));
        let tb = count(&a.generate(&bare, 1, evani_procedural::REALISM));
        assert!(tb > 0 && tb < th, "moss alone {tb}");
    }
}
