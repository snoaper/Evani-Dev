// evani-block mod: feature = "vegetation-wildflowers"
// The wildflowers in the Gothic Hand-Drawn style (Evani.commons column 192).
//! Wildflowers, Gothic Hand-Drawn (vegetation-wildflowers; Evani.commons
//! column 192): one wild clump as its reference draws it. A square mound
//! of dark crumbly soil, turned corner-on, with clods and pebbles over it
//! and spilling off its edges and two angular rocks at its front right;
//! out of it a tall clump: long grass blades and strap leaves, blades whose
//! tips roll into tight curls, broad pale lobed leaves in the middle, thin
//! stems of buds, crooked stems that hang glowing bell flowers (each with a
//! bright drop under its lip), small leafy sprigs and a few pale blue ones
//! at its foot, and tufts of grass round the edge.
//!
//! The style is in the shapes and the tones: soil, rock and leaves are laid
//! in a few near tones of one cold grey (dark, mid and pale silver for the
//! leaves), with the hand's marks as real, thin geometry: dark veins on the
//! pale leaves, pale midribs and edge lights on the dark ones. The engine's
//! ink outline finds every leaf's edge and every fold. The bells glow a
//! pale ice blue (their skirts pale, their shoulders deeper, their insides
//! white). In a game without the recipe stage the painted parts draw flat
//! in their tones.
//!
//! Written fresh for Evani.Dev. The leaves, the bells, the crooked stems,
//! the bud spikes, the tufts and the rocks' facets are the Gothic flower
//! bed's (crate::flower_beds on its column's branch, column 172), copied and
//! adapted here; the mound, the curling blades, the drops and the sprigs are
//! new. How the plants are put together follows the usual procedural-plant
//! way (a stem as a bent line of points with organs set along it, buds and
//! leaves round it by the golden angle; the curl is a blade whose bend
//! tightens towards its tip).

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the mound's half size (m, from its middle to the middle of
/// a side) and the plants' size (1: as the reference).
pub const SPREAD: f32 = 0.6;
pub const GROWTH: f32 = 1.0;
/// The bells' light, the pale leaves' silver, the rock and the soil
/// (linear).
pub const LIGHT: V3 = [0.42, 0.7, 0.98];
pub const LEAF: V3 = [0.22, 0.235, 0.275];
pub const STONE: V3 = [0.075, 0.078, 0.09];
pub const SOIL: V3 = [0.022, 0.022, 0.027];
/// The ink of veins and joints, the dark stems, the bells' pale stems and
/// the pale blue sprigs.
const INK: V3 = [0.008, 0.009, 0.014];
const STEM: V3 = [0.03, 0.034, 0.044];
const STEEL: V3 = [0.12, 0.14, 0.18];
const SPRIG: V3 = [0.2, 0.36, 0.6];
/// The rock's four tones over its colour (under faces, sides, tops, the
/// lit tops), the lichen over it, the leaves' three over theirs (dark,
/// mid, pale), the pale lights (midribs, edges, bright blades) and the buds.
const STONES: [f32; 4] = [0.45, 0.8, 1.2, 1.65];
const LICHEN: f32 = 3.2;
const LEAVES: [f32; 3] = [0.13, 0.4, 1.0];
const RIM: f32 = 1.7;
const BUD: f32 = 0.55;
/// How far a stroke or a patch stands off its face (m).
const LIFT: f32 = 0.0018;
/// The mound's turn in plan (radians): a corner faces the front.
const ROT: f32 = 0.72;
const UP: V3 = [0.0, 1.0, 0.0];
/// The golden angle (radians).
const GOLDEN: f32 = 2.399_963;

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

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn mean(pts: &[V3]) -> V3 {
    let n = pts.len().max(1) as f32;
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n)
}

/// The level direction at angle `a` (from +x towards +z).
fn dir(a: f32) -> V3 {
    [a.cos(), 0.0, a.sin()]
}

/// A unit vector square to `a`, as near `like` as can be.
fn square_to(a: V3, like: V3) -> V3 {
    let v = sub(like, mul(a, dot(like, a)));
    if dot(v, v) > 1e-8 {
        return normalize(v);
    }
    let other = if a[1].abs() < 0.9 { UP } else { [1.0, 0.0, 0.0] };
    normalize(sub(other, mul(a, dot(other, a))))
}

/// A curve's steps at mesh density `d`.
fn steps(n: u32, d: f32) -> u32 {
    ((n as f32 * d).round() as u32).max(2)
}

/// A seeded number in [a, c) for item `id`, channel `ch`.
fn rn(seed: u32, id: u32, ch: u32, a: f32, c: f32) -> f32 {
    sh::range(seed, id, ch, a, c)
}


/// The meshes the clump is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: veins and the rocks' cracks.
    ink: MeshBuilder,
    /// The rock in its four tones: under faces, sides, tops, lit tops.
    stone: [MeshBuilder; 4],
    /// Pale lichen on the rocks.
    lichen: MeshBuilder,
    /// The soil and the clods on it.
    soil: MeshBuilder,
    clod: MeshBuilder,
    /// The leaves: dark, mid, pale silver.
    leaf: [MeshBuilder; 3],
    /// Pale lights: midribs, lit edges, bright blades.
    rim: MeshBuilder,
    /// Dark stems, stalks and calyxes; the bells' grey stems.
    stem: MeshBuilder,
    steel: MeshBuilder,
    /// The buds.
    bud: MeshBuilder,
    /// The bells: their pale skirts, their deeper shoulders, their white
    /// insides and drops.
    glass: MeshBuilder,
    deep: MeshBuilder,
    heart: MeshBuilder,
    /// The pale blue sprigs' leaves.
    sprig: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes the clump is laid into.
const PARTS: usize = 19;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        let [l0, l1, l2] = self.leaf;
        [self.ink, s0, s1, s2, s3, self.lichen, self.soil, self.clod, l0, l1, l2, self.rim, self.stem, self.steel, self.bud, self.glass, self.deep, self.heart, self.sprig]
    }
}

/// A triangle, unless it has no area.
fn tri(m: &mut MeshBuilder, a: u32, b: u32, c: u32) {
    let n = {
        let p = |i: u32| m.mesh.vertices.get(i as usize).map_or([0.0; 3], |v| [v[0], v[1], v[2]]);
        cross(sub(p(b), p(a)), sub(p(c), p(a)))
    };
    if dot(n, n) > 1e-18 {
        m.tri(a, b, c);
    }
}

/// A flat polygon (a fan from its first point), its normal away from
/// `inside`.
fn face(m: &mut MeshBuilder, pts: &[V3], inside: V3) {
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
    if dot(n, sub(mean(pts), inside)) < 0.0 {
        n = mul(n, -1.0);
    }
    let base = m.vertex(pts[0], n);
    for p in &pts[1..] {
        m.vertex(*p, n);
    }
    for i in 1..pts.len() as u32 - 1 {
        tri(m, base, base + i, base + i + 1);
    }
}

/// A ribbon along `mid`: `half[i]` to either side of each point, facing
/// `nrm[i]`; `both` shows its back too.
fn ribbon(m: &mut MeshBuilder, mid: &[V3], half: &[V3], nrm: &[V3], both: bool) {
    let n = mid.len().min(half.len()).min(nrm.len());
    if n < 2 {
        return;
    }
    for way in [1.0f32, -1.0] {
        if way < 0.0 && !both {
            break;
        }
        let base = m.mesh.vertices.len() as u32;
        for ((p, h), nn) in mid.iter().zip(half).zip(nrm).take(n) {
            m.vertex(sub(*p, *h), mul(*nn, way));
            m.vertex(add(*p, *h), mul(*nn, way));
        }
        for i in 0..n as u32 - 1 {
            let a = base + i * 2;
            tri(m, a, a + 1, a + 3);
            tri(m, a, a + 3, a + 2);
        }
    }
}

/// A surface through rows of points (as many in every row), smooth.
struct Skin {
    cols: usize,
    pts: Vec<V3>,
    nrm: Vec<V3>,
}

impl Skin {
    /// `wrap`: the last column is the first again (a closed round).
    fn new(rows: &[Vec<V3>], wrap: bool) -> Self {
        let cols = rows.iter().map(Vec::len).min().unwrap_or(0);
        let pts: Vec<V3> = rows.iter().flat_map(|r| r.iter().copied().take(cols)).collect();
        let mut nrm = vec![[0.0f32; 3]; pts.len()];
        let count = rows.len();
        for r in 0..count.saturating_sub(1) {
            for c in 0..cols.saturating_sub(1) {
                let at = [r * cols + c, r * cols + c + 1, (r + 1) * cols + c + 1, (r + 1) * cols + c];
                let n = cross(sub(pts[at[2]], pts[at[0]]), sub(pts[at[3]], pts[at[1]]));
                for i in at {
                    nrm[i] = add(nrm[i], n);
                }
            }
        }
        if wrap && cols > 1 {
            for r in 0..count {
                let (a, b) = (r * cols, r * cols + cols - 1);
                let s = add(nrm[a], nrm[b]);
                nrm[a] = s;
                nrm[b] = s;
            }
        }
        for n in &mut nrm {
            *n = if dot(*n, *n) > 1e-20 { normalize(*n) } else { UP };
        }
        Self { cols, pts, nrm }
    }

    fn rows(&self) -> usize {
        self.pts.len() / self.cols.max(1)
    }

    /// Lay rows `from` to `to` into `m`, facing its normals' way (`way` 1)
    /// or the other (-1).
    fn lay(&self, m: &mut MeshBuilder, from: usize, to: usize, way: f32) {
        if self.cols < 2 || to <= from || self.pts.is_empty() {
            return;
        }
        let base = m.mesh.vertices.len() as u32;
        let cols = self.cols as u32;
        let rows = (to.min(self.rows() - 1) - from + 1) as u32;
        for (p, n) in self.pts.iter().zip(&self.nrm).skip(from * self.cols).take((rows * cols) as usize) {
            m.vertex(*p, mul(*n, way));
        }
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                let a = base + r * cols + c;
                tri(m, a, a + 1, a + cols + 1);
                tri(m, a, a + cols + 1, a + cols);
            }
        }
    }

    /// Lay all of it into `m`, shown from both sides.
    fn both(&self, m: &mut MeshBuilder) {
        let last = self.rows().saturating_sub(1);
        self.lay(m, 0, last, 1.0);
        self.lay(m, 0, last, -1.0);
    }
}

/// A small faceted gem: a ring of `sides` round `c`, `r` out, between two
/// points `len` apart along `axis`.
fn gem(m: &mut MeshBuilder, c: V3, axis: V3, len: f32, r: f32, sides: u32) {
    let a = normalize(axis);
    let e1 = square_to(a, UP);
    let e2 = cross(a, e1);
    let (lo, hi) = (sub(c, mul(a, len * 0.5)), add(c, mul(a, len * 0.5)));
    let ring: Vec<V3> = (0..sides)
        .map(|i| {
            let t = i as f32 / sides as f32 * sh::TAU;
            add(c, add(mul(e1, t.cos() * r), mul(e2, t.sin() * r)))
        })
        .collect();
    for i in 0..ring.len() {
        let j = (i + 1) % ring.len();
        face(m, &[ring[i], ring[j], hi], c);
        face(m, &[ring[j], ring[i], lo], c);
    }
}


/// The mound's plan and its ground: a squared-off oval of soil, turned
/// corner-on, its edge crumbling.
struct Ground {
    /// Its half size (m) and its seed.
    half: f32,
    seed: u32,
}

impl Ground {
    /// How far the edge lies from the middle at heading `a` (m).
    fn edge(&self, a: f32) -> f32 {
        let (s, c) = (a - ROT).sin_cos();
        let square = (c.abs().powi(4) + s.abs().powi(4)).powf(-0.25);
        // A crumbling edge: a slow wander and a quick ragged one.
        let (x, z) = (a.cos() * 3.0, a.sin() * 3.0);
        let wander = noise::fbm2(x, z, self.seed ^ 0xe1, 2, 2.0, 0.5) * 0.09;
        let rag = noise::fbm2(x * 4.0, z * 4.0, self.seed ^ 0xe2, 2, 2.0, 0.5) * 0.035;
        self.half * square * 0.94 * (1.0 + wander + rag)
    }

    /// How far out `p` is, as a share of the edge's reach that way.
    fn reach(&self, p: P2) -> f32 {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        r / self.edge(p[1].atan2(p[0])).max(1e-4)
    }

    /// The soil's height at `p` (m): a low mound, its sides steep and
    /// lumpy; nothing past its edge.
    fn height(&self, p: P2) -> f32 {
        let s = self.reach(p);
        if s >= 1.0 {
            return 0.0;
        }
        let k = self.half / SPREAD;
        let dome = 0.07 * (1.0 - (s / 0.86).min(1.0).powi(2));
        let side = 1.0 - noise::smoothstep(0.8, 1.0, s);
        let lump = noise::fbm2(p[0] * 11.0, p[1] * 11.0, self.seed ^ 0x51, 3, 2.0, 0.5) * 0.016;
        ((0.075 + dome + lump) * side * k.clamp(0.4, 2.0)).max(0.0)
    }

    /// The way the soil faces at `p`.
    fn facing(&self, p: P2) -> V3 {
        let e = 0.012;
        let dx = self.height([p[0] + e, p[1]]) - self.height([p[0] - e, p[1]]);
        let dz = self.height([p[0], p[1] + e]) - self.height([p[0], p[1] - e]);
        normalize([-dx, 2.0 * e, -dz])
    }

    /// The point on the soil over `p`.
    fn on(&self, p: P2) -> V3 {
        [p[0], self.height(p), p[1]]
    }
}

/// The soil: rings out from the middle to the crumbling edge, clods and
/// pale pebbles on it, more of them at its edge and a few fallen off it.
fn soil(k: &mut Kit, g: &Ground) {
    let (rings, around) = (steps(24, k.d).max(8), steps(120, k.d).max(32));
    let base = k.soil.mesh.vertices.len() as u32;
    let mid = [0.0, 0.0];
    k.soil.vertex(g.on(mid), g.facing(mid));
    for r in 1..=rings {
        // Closer rings near the edge, where the side falls.
        let s = 1.0 - (1.0 - r as f32 / rings as f32).powf(1.6);
        for c in 0..around {
            let a = c as f32 / around as f32 * sh::TAU;
            let e = g.edge(a) * s.min(0.999_5);
            let p = [a.cos() * e, a.sin() * e];
            let mut q = g.on(p);
            if r == rings {
                q[1] = 0.0;
            }
            k.soil.vertex(q, g.facing(p));
        }
    }
    for c in 0..around {
        tri(&mut k.soil, base, base + 1 + (c + 1) % around, base + 1 + c);
    }
    for r in 0..rings - 1 {
        for c in 0..around {
            let (a, b) = (base + 1 + r * around + c, base + 1 + r * around + (c + 1) % around);
            tri(&mut k.soil, a, b, b + around);
            tri(&mut k.soil, a, b + around, a + around);
        }
    }
    let count = steps(((g.half * g.half) * 900.0) as u32, k.d).min(1400);
    for i in 0..count {
        let a = rn(g.seed, i, 50, 0.0, sh::TAU);
        // Most lie towards the edge, a few have rolled off it.
        let s = rn(g.seed, i, 51, 0.0, 1.0).powf(0.45) * 1.07;
        let e = g.edge(a) * s;
        let p = [a.cos() * e, a.sin() * e];
        let size = rn(g.seed, i, 52, 0.008, 0.026) * if s > 0.85 { 1.35 } else { 1.0 };
        let at = g.on(p);
        let mut m = sh::blob([size, size * 0.66, size * rn(g.seed, i, 53, 0.7, 1.25)], [at[0], at[1] + size * 0.2, at[2]], 0.55, g.seed.wrapping_add(i), 0);
        for v in &mut m.vertices {
            v[1] = v[1].max(0.0);
        }
        sh::flat_shade(&mut m);
        let pebble = rn(g.seed, i, 54, 0.0, 1.0) < 0.2;
        geo::merge(if pebble { &mut k.stone[1].mesh } else { &mut k.clod.mesh }, &m);
    }
}

/// An angular rock half sunk at `at`: `size` its half sizes along, up and
/// across, turned to heading `yaw`; its facets toned by the way they face,
/// the topmost lit, a little lichen on its back.
fn rock(k: &mut Kit, at: V3, size: V3, yaw: f32, seed: u32) {
    let mut m = sh::icosphere(if k.d > 0.6 && size[0] > 0.08 { 2 } else { 1 });
    let (sy, cy) = yaw.sin_cos();
    let lean = rn(seed, 0, 1, -0.25, 0.25);
    for v in &mut m.vertices {
        let p = [v[0], v[1], v[2]];
        // Broad flat planes: the noise is stepped, so faces run flat.
        let bump = noise::fbm3(mul(p, 1.3), seed ^ 0xb0, 2);
        let s = 0.86 + 0.3 * (bump * 3.0).round() / 3.0;
        let q = [p[0] * size[0] * s, (p[1] + lean * p[0]) * size[1] * s, p[2] * size[2] * s];
        let w = [q[0] * cy - q[2] * sy, q[1], q[0] * sy + q[2] * cy];
        *v = [at[0] + w[0], (at[1] + w[1] - size[1] * 0.12).max(0.0), at[2] + w[2], 0.0, 1.0, 0.0];
    }
    let centre = [at[0], at[1] + size[1] * 0.3, at[2]];
    for t in m.indices.as_chunks::<3>().0 {
        let p = |i: u32| m.vertices.get(i as usize).map_or(at, |v| [v[0], v[1], v[2]]);
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let mut n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-18 || a[1] + b[1] + c[1] < 1e-5 {
            continue;
        }
        n = normalize(n);
        if dot(n, sub(a, centre)) < 0.0 {
            n = mul(n, -1.0);
        }
        let mid = mean(&[a, b, c]);
        let mossy = n[1] > 0.4 && n[2] < -0.2 && noise::value3(mul(mid, 19.0), seed ^ 0xb1) > 0.6;
        let to = if mossy {
            &mut k.lichen
        } else if n[1] < -0.05 {
            &mut k.stone[0]
        } else if n[1] < 0.42 {
            // The faces turned to the key light (from the right) are lighter.
            if n[0] > 0.35 { &mut k.stone[2] } else { &mut k.stone[1] }
        } else if n[1] > 0.8 && n[0] > -0.1 {
            &mut k.stone[3]
        } else {
            &mut k.stone[2]
        };
        face(to, &[a, b, c], centre);
    }
}

/// A blade from `base` that rises towards heading `yaw` at `rise` degrees,
/// arches over by `arch` degrees along its length (m), then rolls its tip
/// into a tight curl of radius `r0` (m) for `turns` turns. `size`: its
/// length and its width at the foot (m). A pale light runs along one edge.
fn curl(k: &mut Kit, tone: usize, base: V3, yaw: f32, size: P2, bend: [f32; 2], roll: [f32; 2]) {
    let ([len, width], [rise, arch], [r0, turns]) = (size, bend, roll);
    let (out, n0, n1) = (dir(yaw), steps(12, k.d), steps(22, k.d));
    let side = [-out[2], 0.0, out[0]];
    let mut a = rise.to_radians();
    let mut p = base;
    let total = n0 + n1;
    let (mut mid, mut half, mut nrm) = (Vec::new(), Vec::new(), Vec::new());
    let (mut lit, mut lit_half) = (Vec::new(), Vec::new());
    for i in 0..=total {
        let t = i as f32 / total as f32;
        let tan = add(mul(out, a.cos()), mul(UP, a.sin()));
        let n = sub(mul(UP, a.cos()), mul(out, a.sin()));
        // Broad at the foot, narrowing into the curl.
        let w = width * 0.5 * (1.0 - 0.72 * t.powf(0.8)) * (0.45 + 0.55 * (t * 6.0).min(1.0));
        let q = [p[0], p[1].max(0.004), p[2]];
        mid.push(q);
        half.push(mul(side, w));
        nrm.push(n);
        lit.push(add(add(q, mul(side, w * 0.8)), mul(n, LIFT)));
        lit_half.push(mul(side, w * 0.14));
        // The next step: the stem's even arch, then the tightening curl.
        let (ds, da) = if i < n0 {
            (len / n0 as f32, -arch.to_radians() / n0 as f32)
        } else {
            let u = (i - n0) as f32 / n1 as f32;
            let r = r0 * (1.0 - 0.68 * u);
            let da = -turns * sh::TAU / n1 as f32;
            (r * da.abs(), da)
        };
        p = add(p, mul(tan, ds));
        a += da;
    }
    ribbon(&mut k.leaf[tone.min(2)], &mid, &half, &nrm, true);
    ribbon(&mut k.rim, &lit, &lit_half, &nrm, false);
}

/// A bell hung from `base` on a crooked stem `h` high bending towards
/// heading `yaw`, `len` long, with a bright drop under its lip.
fn hang(k: &mut Kit, base: V3, h: f32, yaw: f32, len: f32, ids: [u32; 2]) {
    let [seed, q] = ids;
    let hook = 0.05 + 0.07 * h / 0.86;
    let (end, way) = crook(k, base, yaw, [h, hook], [seed, q]);
    // It hangs: mostly straight down, a little the way the stem ends.
    let axis = normalize(add(mul(way, 0.45), [0.0, -1.0, 0.0]));
    bell(k, end, axis, len, rn(seed, q, 88, 0.0, 1.0));
    // The pistil and its drop.
    gem(&mut k.heart, add(end, mul(axis, len * 0.95)), axis, len * 0.42, len * 0.022, 4);
    gem(&mut k.heart, add(end, mul(axis, len * 1.2)), axis, len * 0.16, len * 0.055, 6);
}

/// A small sprig from `base`, `h` high, leaning towards heading `yaw`: a
/// thin stem with small pale blue leaves up it by the golden angle.
fn sprig(k: &mut Kit, base: V3, h: f32, yaw: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let out = dir(yaw);
    let n = 6u32;
    let at = |t: f32| add(base, add(mul(UP, h * t), mul(out, h * 0.25 * t * t)));
    let pts: Vec<V3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect();
    geo::merge(&mut k.stem.mesh, &sh::tube(&pts, |t| 0.004 - 0.0028 * t, 3));
    for i in 1..=n {
        let (q, t) = (id * 16 + i, i as f32 / n as f32);
        let o = dir(i as f32 * GOLDEN + yaw);
        let size = (0.06 - 0.03 * t) * h / 0.2;
        let axis = add(o, mul(UP, 0.5));
        lobed(k, 3, pts[i as usize], [axis, add(UP, mul(o, 0.3))], size, [seed, q]);
    }
}

/// The clump, laid out as its reference (x right, z towards the viewer, in
/// shares of the mound's half size; heights in m). The curls: place,
/// heading (degrees), length (m), rise and arch (degrees), the curl's
/// radius (m) and its turns, width (m), tone.
const CURLS: [[f32; 10]; 8] = [
    [-0.12, -0.08, 178.0, 0.62, 66.0, 78.0, 0.12, 1.3, 0.05, 1.0],
    [0.0, -0.14, 8.0, 1.0, 88.0, 26.0, 0.095, 1.35, 0.048, 1.0],
    [0.14, -0.06, 4.0, 0.6, 80.0, 66.0, 0.1, 1.25, 0.046, 1.0],
    [-0.2, 0.0, 195.0, 0.44, 52.0, 66.0, 0.08, 1.25, 0.04, 0.0],
    [0.42, -0.02, 352.0, 0.42, 66.0, 74.0, 0.07, 1.2, 0.036, 1.0],
    [-0.1, -0.2, 150.0, 0.7, 78.0, 58.0, 0.085, 1.15, 0.04, 0.0],
    [0.3, -0.25, 30.0, 0.5, 74.0, 72.0, 0.065, 1.15, 0.034, 0.0],
    [-0.3, 0.06, 200.0, 0.3, 40.0, 70.0, 0.06, 1.2, 0.032, 1.0],
];
/// The bells: place, height (m), heading of the hook (degrees), length (m).
const BELLS: [[f32; 5]; 5] = [
    [0.02, -0.12, 1.0, 0.0, 0.15],
    [-0.22, -0.06, 0.74, 186.0, 0.115],
    [0.1, -0.06, 0.66, 28.0, 0.105],
    [0.16, 0.0, 0.48, 352.0, 0.06],
    [0.42, -0.12, 0.5, 14.0, 0.09],
];
/// The pale lobed leaves on their own stems: place, height (m), size (m),
/// heading of the tip (degrees), tone.
const LOBED: [[f32; 6]; 8] = [
    [-0.12, 0.02, 0.5, 0.19, 75.0, 2.0],
    [-0.36, 0.06, 0.38, 0.17, 155.0, 2.0],
    [-0.16, 0.2, 0.28, 0.18, 105.0, 2.0],
    [-0.5, 0.1, 0.26, 0.15, 200.0, 1.0],
    [0.04, 0.12, 0.34, 0.15, 40.0, 1.0],
    [-0.3, -0.12, 0.6, 0.15, 130.0, 1.0],
    [0.22, 0.12, 0.2, 0.12, 60.0, 2.0],
    [-0.02, 0.3, 0.16, 0.13, 95.0, 2.0],
];
/// The tall blades: place, how many, how long (m).
const BLADES: [[f32; 4]; 5] = [[-0.04, -0.08, 16.0, 0.8], [-0.3, -0.04, 10.0, 0.62], [0.3, -0.12, 10.0, 0.6], [0.5, 0.0, 6.0, 0.4], [-0.55, -0.1, 7.0, 0.45]];
/// The low strap leaves: place, how many, how long (m).
const STRAPS: [[f32; 4]; 4] = [[-0.08, 0.04, 9.0, 0.42], [-0.45, 0.0, 6.0, 0.36], [0.4, -0.05, 5.0, 0.32], [-0.6, 0.18, 5.0, 0.28]];
/// The bud spikes: place, height (m), 1: hung.
const SPIKES: [[f32; 4]; 7] = [
    [-0.25, -0.1, 0.62, 1.0],
    [-0.36, -0.02, 0.48, 1.0],
    [-0.06, -0.18, 0.82, 0.0],
    [0.2, -0.16, 0.74, 0.0],
    [0.3, -0.06, 0.58, 1.0],
    [0.52, -0.2, 0.48, 0.0],
    [-0.5, -0.12, 0.4, 0.0],
];
/// The small leafy sprigs at the foot: place, height (m), heading (degrees).
const LEAFY: [[f32; 4]; 6] = [
    [-0.38, 0.4, 0.17, 120.0],
    [0.02, 0.5, 0.14, 80.0],
    [-0.62, 0.34, 0.15, 200.0],
    [0.62, 0.12, 0.16, 10.0],
    [-0.2, 0.62, 0.1, 100.0],
    [-0.78, 0.0, 0.16, 190.0],
];
/// The pale blue sprigs: place, height (m), heading (degrees).
const SPRIGS: [[f32; 4]; 4] = [[-0.06, 0.34, 0.2, 90.0], [0.24, 0.3, 0.14, 50.0], [-0.44, 0.2, 0.12, 150.0], [0.4, -0.02, 0.22, 20.0]];
/// The tufts of grass: place, blades, height (m).
const TUFTS: [[f32; 4]; 10] = [
    [-0.7, 0.3, 12.0, 0.2],
    [0.66, 0.1, 12.0, 0.22],
    [-0.3, 0.62, 10.0, 0.14],
    [0.38, 0.6, 10.0, 0.13],
    [0.74, -0.3, 12.0, 0.3],
    [-0.74, -0.3, 12.0, 0.26],
    [0.1, 0.24, 12.0, 0.2],
    [-0.5, -0.4, 10.0, 0.28],
    [0.5, -0.5, 10.0, 0.3],
    [0.0, -0.6, 10.0, 0.26],
];
/// The rocks: place, half sizes along, up, across (m), heading (degrees).
const ROCKS: [[f32; 6]; 3] = [[0.32, 0.34, 0.24, 0.21, 0.15, -28.0], [0.62, 0.3, 0.11, 0.085, 0.08, 20.0], [-0.42, 0.5, 0.08, 0.06, 0.06, 40.0]];

/// Everything that grows in the clump.
fn plants(k: &mut Kit, g: &Ground, grow: f32) {
    let s = g.seed;
    let w = g.half;
    let spot = |x: f32, z: f32| g.on([x * w, z * w]);
    for (i, c) in ROCKS.iter().enumerate() {
        let at = spot(c[0], c[1]);
        let kk = w / SPREAD;
        rock(k, [at[0], at[1] * 0.6, at[2]], [c[2] * kk, c[3] * kk, c[4] * kk], c[5].to_radians(), s ^ (0x70 + i as u32));
    }
    // Small stones round the edge and in the soil.
    for i in 0..16u32 {
        let a = rn(s, i, 140, 0.0, sh::TAU);
        let e = g.edge(a) * rn(s, i, 141, 0.55, 0.98);
        let p = [a.cos() * e, a.sin() * e];
        let r = rn(s, i, 142, 0.025, 0.06) * w / SPREAD;
        let at = g.on(p);
        rock(k, [at[0], at[1] * 0.7, at[2]], [r * 1.2, r * 0.75, r], a, s ^ (0x90 + i));
    }
    for (i, c) in STRAPS.iter().enumerate() {
        rosette(k, spot(c[0], c[1]), c[2] as u32, c[3] * grow, [s ^ 0x11, i as u32]);
    }
    for (i, c) in BLADES.iter().enumerate() {
        let base = spot(c[0], c[1]);
        for j in 0..c[2] as u32 {
            let q = i as u32 * 32 + j;
            let yaw = j as f32 * GOLDEN + rn(s, q, 150, -0.3, 0.3);
            let l = c[3] * grow * rn(s, q, 151, 0.55, 1.08);
            let bend = [rn(s, q, 152, 70.0, 88.0), rn(s, q, 153, 25.0, 115.0), rn(s, q, 154, 0.15, 0.35)];
            let tone = usize::from(rn(s, q, 155, 0.0, 1.0) > 0.55);
            let edge = if j % 2 == 0 { 1.0 } else { -1.0 };
            strap(k, tone, add(base, mul(dir(yaw), 0.015)), yaw, [l, l * rn(s, q, 156, 0.06, 0.09)], bend, edge);
        }
    }
    for c in &CURLS {
        curl(k, c[9] as usize, spot(c[0], c[1]), c[2].to_radians(), [c[3] * grow, c[8] * grow], [c[4], c[5]], [c[6] * grow, c[7]]);
    }
    for (i, c) in SPIKES.iter().enumerate() {
        let yaw = rn(s, i as u32, 130, 0.0, sh::TAU);
        spike(k, spot(c[0], c[1]), c[2] * grow, yaw, c[3] > 0.5, [s ^ 0x14, i as u32]);
    }
    for (i, c) in LOBED.iter().enumerate() {
        let q = i as u32;
        let base = spot(c[0], c[1]);
        let o = dir(c[4].to_radians());
        let j = add(base, add(mul(UP, c[2] * grow), mul(o, 0.04)));
        // A stem up to it, bowed a little.
        let bow = add(mul(add(base, j), 0.5), mul(o, -0.03));
        geo::merge(&mut k.stem.mesh, &sh::tube(&[base, bow, j], |t| 0.007 - 0.004 * t, 4));
        // Its face turned up and to the viewer, its tip out and a little down.
        let axis = add(o, mul(UP, rn(s, q, 160, -0.35, 0.05)));
        lobed(k, c[5] as usize, j, [axis, [0.0, 0.8, 0.55]], c[3] * grow, [s ^ 0x18, q]);
    }
    for (i, c) in BELLS.iter().enumerate() {
        let q = i as u32;
        hang(k, spot(c[0], c[1]), c[2] * grow * rn(s, q, 86, 0.96, 1.04), c[3].to_radians() + rn(s, q, 85, -0.12, 0.12), c[4] * grow, [s ^ 0x12, q]);
    }
    for (i, c) in LEAFY.iter().enumerate() {
        leafy(k, spot(c[0], c[1]), c[2] * grow, c[3].to_radians(), grow, [s ^ 0x13, i as u32]);
    }
    for (i, c) in SPRIGS.iter().enumerate() {
        sprig(k, spot(c[0], c[1]), c[2] * grow, c[3].to_radians(), [s ^ 0x17, i as u32]);
    }
    for (i, c) in TUFTS.iter().enumerate() {
        tuft(k, spot(c[0], c[1]), c[2] as u32, c[3] * grow, [s ^ 0x15, i as u32]);
    }
}

/// The lobed leaf's outline on one side of its midrib, from its tip round
/// to its stalk: degrees off the midrib and the reach from the stalk's end
/// as a share of the leaf's length. Its three points are entries 0, 4, 8.
const LOBES: [P2; 12] = [[0.0, 1.0], [11.0, 0.72], [26.0, 0.4], [38.0, 0.68], [52.0, 0.86], [66.0, 0.58], [84.0, 0.34], [100.0, 0.5], [118.0, 0.6], [140.0, 0.36], [163.0, 0.22], [180.0, 0.07]];

/// A lobed leaf (five points, toothed): its stalk's end at `j`, its tip
/// along `axis`, its face towards `up`, `size` long; folded along its
/// midrib, its lobes drooping. `tone`: 0 dark, 1 mid, 2 pale. Veins run to
/// its five points.
fn lobed(k: &mut Kit, tone: usize, j: V3, set: [V3; 2], size: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let axis = normalize(set[0]);
    let nrm = square_to(axis, set[1]);
    let side = cross(nrm, axis);
    let (fold, droop) = (rn(seed, id, 60, 0.06, 0.3), rn(seed, id, 61, 0.15, 0.55));
    // Where it reaches the floor it lies on it.
    let floor = 0.002 + 0.004 * rn(seed, id, 59, 0.0, 1.0);
    // A point of the leaf and the way its face looks there.
    let at = |u: f32, v: f32, sgn: f32| -> (V3, V3) {
        let h = fold * v.abs() - droop * (u * u + v * v);
        let p = add(j, mul(add(add(mul(axis, u), mul(side, v)), mul(nrm, h)), size));
        let p = [p[0], p[1].max(floor), p[2]];
        let n = normalize(sub(sub(nrm, mul(axis, -2.0 * droop * u)), mul(side, fold * sgn - 2.0 * droop * v)));
        (p, n)
    };
    let mut tips: Vec<V3> = Vec::with_capacity(5);
    for sgn in [1.0f32, -1.0] {
        let half = u32::from(sgn < 0.0);
        let rim: Vec<(V3, V3)> = LOBES
            .iter()
            .enumerate()
            .map(|(i, l)| {
                // The midrib's two ends are the same on both halves.
                let r = l[1] * if i == 0 || i == 11 { 1.0 } else { rn(seed, id, 62 + i as u32 + half * 12, 0.86, 1.12) };
                let a = l[0].to_radians();
                at(r * a.cos(), sgn * r * a.sin(), sgn)
            })
            .collect();
        let hub = at(0.0, 0.0, sgn);
        for way in [1.0f32, -1.0] {
            // Tone 3: the pale blue sprigs.
            let m = if tone == 3 { &mut k.sprig } else { &mut k.leaf[tone.min(2)] };
            let base = m.vertex(hub.0, mul(hub.1, way));
            for (p, n) in &rim {
                m.vertex(*p, mul(*n, way));
            }
            for i in 1..rim.len() as u32 {
                tri(m, base, base + i, base + i + 1);
            }
        }
        for i in [0usize, 4, 8] {
            if i > 0 || sgn > 0.0 {
                tips.push(rim[i].0);
            }
        }
    }
    // The veins: dark on a pale or mid leaf, pale on a dark one.
    let m = if tone == 0 { &mut k.rim } else { &mut k.ink };
    let hub = add(j, mul(nrm, LIFT * 1.4));
    for tip in tips {
        let ray = sub(tip, j);
        let across = mul(square_to(normalize(ray), side), size * 0.026);
        let end = add(add(j, mul(ray, 0.93)), mul(nrm, LIFT * 1.4));
        let end = [end[0], end[1].max(floor * 0.5), end[2]];
        let base = m.vertex(sub(hub, across), nrm);
        m.vertex(add(hub, across), nrm);
        m.vertex(end, nrm);
        tri(m, base, base + 1, base + 2);
    }
}

/// A leaf's stalk from `a` to `b`: a thin dark ribbon.
fn stalk(k: &mut Kit, a: V3, b: V3, w: f32) {
    let along = sub(b, a);
    if dot(along, along) < 1e-10 {
        return;
    }
    let t = normalize(along);
    let nrm = square_to(t, UP);
    let half = mul(cross(nrm, t), w * 0.5);
    ribbon(&mut k.stem, &[a, b], &[half, half], &[nrm, nrm], true);
}

/// A strap leaf from `base`, arching out towards heading `yaw`: `size` is
/// its length and its width (m); `bend` its rise at the foot and how far it
/// arches over (degrees) and its fold along the midrib (radians). A pale
/// midrib, and a pale light along the edge `edge` (1 or -1).
fn strap(k: &mut Kit, tone: usize, base: V3, yaw: f32, size: P2, bend: [f32; 3], edge: f32) {
    let n = steps(9, k.d);
    let (out, [len, width], [rise, arch, fold]) = (dir(yaw), size, bend);
    let side = [-out[2], 0.0, out[0]];
    let (sf, cf) = fold.sin_cos();
    let mut p = base;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let (mut mids, mut ribs, mut faces) = (Vec::new(), Vec::new(), Vec::new());
    let (mut lit, mut lit_half, mut lit_face) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = (rise - arch * t.powf(1.4)).to_radians();
        let (tan, nrm) = (add(mul(out, a.cos()), mul(UP, a.sin())), sub(mul(UP, a.cos()), mul(out, a.sin())));
        // Lance-shaped: broadest under its middle, a point at its tip.
        let w = width * 0.5 * (sh::PI * t.powf(0.65)).sin().max(0.0).powf(0.8).max(0.3 * (1.0 - 3.0 * t));
        // Where it reaches the floor it lies on it.
        let keep = |q: V3| [q[0], q[1].max(0.004), q[2]];
        let reach = |sgn: f32| keep(add(p, add(mul(side, sgn * w * cf), mul(nrm, w * sf))));
        let (l, r) = (reach(-1.0), reach(1.0));
        left.push(vec![keep(p), l]);
        right.push(vec![keep(p), r]);
        mids.push(keep(add(keep(p), mul(nrm, LIFT * 1.6))));
        ribs.push(mul(side, width * 0.036 * (1.0 - 0.8 * t)));
        faces.push(nrm);
        // The lit edge: the outer sixth of one half, a hair over it.
        let (e, half_n) = (reach(edge), normalize(sub(mul(nrm, cf), mul(side, edge * sf))));
        let inward = mul(sub(p, e), 0.09);
        lit.push(keep(add(add(e, inward), mul(half_n, LIFT))));
        lit_half.push(inward);
        lit_face.push(half_n);
        p = add(p, mul(tan, len / n as f32));
    }
    Skin::new(&left, false).both(&mut k.leaf[tone.min(2)]);
    Skin::new(&right, false).both(&mut k.leaf[tone.min(2)]);
    let pale = if tone == 2 { &mut k.ink } else { &mut k.rim };
    ribbon(pale, &mids, &ribs, &faces, false);
    if tone < 2 {
        ribbon(&mut k.rim, &lit, &lit_half, &lit_face, false);
    }
}

/// A clump of `count` strap leaves round `base`, each about `len` long.
fn rosette(k: &mut Kit, base: V3, count: u32, len: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    for j in 0..count {
        let q = id * 32 + j;
        let yaw = (j as f32 + rn(seed, q, 70, -0.3, 0.3)) / count.max(1) as f32 * sh::TAU + rn(seed, id, 71, 0.0, sh::TAU);
        let l = len * rn(seed, q, 72, 0.62, 1.1);
        let tone = usize::from(rn(seed, q, 73, 0.0, 1.0) > 0.72);
        let bend = [rn(seed, q, 74, 56.0, 82.0), rn(seed, q, 75, 70.0, 140.0), rn(seed, q, 76, 0.2, 0.42)];
        let edge = if rn(seed, q, 77, 0.0, 1.0) > 0.5 { 1.0 } else { -1.0 };
        strap(k, tone, add(base, mul(dir(yaw), 0.012)), yaw, [l, l * rn(seed, q, 78, 0.23, 0.32)], bend, edge);
    }
}

/// A bell's stem from `base`: up `h` (m) to the top of its crook, which
/// bends over towards heading `yaw` in a hook of radius `hook`. Where it
/// ends and the way it points there.
fn crook(k: &mut Kit, base: V3, yaw: f32, size: P2, ids: [u32; 2]) -> (V3, V3) {
    let ([h, hook], [seed, id]) = (size, ids);
    let out = dir(yaw);
    let (n1, n2) = (steps(7, k.d), steps(10, k.d));
    // It leans back from its hook at the foot, then comes upright.
    let (a0, a1) = (sh::PI * 0.5 + rn(seed, id, 80, 0.04, 0.16), sh::PI * 0.5 - rn(seed, id, 81, 0.02, 0.12));
    let turn = rn(seed, id, 82, 2.75, 3.3);
    let tan = |a: f32| add(mul(out, a.cos()), mul(UP, a.sin()));
    let mut pts = vec![base];
    let mut p = base;
    let straight = (h - hook).max(h * 0.4);
    for i in 1..=n1 {
        p = add(p, mul(tan(a0 + (a1 - a0) * i as f32 / n1 as f32), straight / n1 as f32));
        pts.push(p);
    }
    let mut a = a1;
    for _ in 0..n2 {
        a -= turn / n2 as f32;
        p = add(p, mul(tan(a), hook * turn / n2 as f32));
        pts.push(p);
    }
    let thick = (h / 0.8).clamp(0.45, 1.1);
    geo::merge(&mut k.steel.mesh, &sh::tube(&pts, |t| (0.0095 - 0.0055 * t) * thick, steps(6, k.d).max(4)));
    (p, tan(a))
}

/// The bell's radius down its length (0 its top, 1 its lip), as a share of
/// its widest: a shoulder, a waist, a flaring skirt.
const BELL: [P2; 6] = [[0.0, 0.14], [0.12, 0.52], [0.32, 0.8], [0.56, 0.88], [0.76, 1.0], [1.0, 1.34]];

/// A bell flower hanging from `at` along `axis`, `len` long: six petals
/// joined into a skirt, their points flaring out, under a dark calyx.
fn bell(k: &mut Kit, at: V3, axis: V3, len: f32, turn: f32) {
    let a = normalize(axis);
    let e1 = square_to(a, [turn.cos(), 0.0, turn.sin()]);
    let e2 = cross(a, e1);
    let cols = 12u32;
    let wide = len * 0.4;
    let round = |s: f32, r: f32, c: u32| {
        let t = c as f32 / cols as f32 * sh::TAU;
        add(add(at, mul(a, s * len)), add(mul(e1, t.cos() * r), mul(e2, t.sin() * r)))
    };
    let rows: Vec<Vec<V3>> = BELL
        .iter()
        .enumerate()
        .map(|(i, pr)| {
            (0..=cols)
                .map(|c| {
                    // The lip: a point on every petal, a notch between two.
                    let (s, r) = if i + 1 == BELL.len() && c % 2 == 1 { (0.82, 1.04) } else { (pr[0], pr[1]) };
                    round(s, r * wide, c)
                })
                .collect()
        })
        .collect();
    let skin = Skin::new(&rows, true);
    // Which way its normals look: out of the bell, or in.
    let probe = 2 * skin.cols;
    let way = if dot(skin.nrm[probe], sub(skin.pts[probe], add(at, mul(a, BELL[2][0] * len)))) >= 0.0 { 1.0 } else { -1.0 };
    skin.lay(&mut k.deep, 0, 2, way);
    skin.lay(&mut k.glass, 2, BELL.len() - 1, way);
    skin.lay(&mut k.heart, 0, BELL.len() - 1, -way);
    // The calyx: a dark cap with six points down the shoulder.
    let cap: Vec<Vec<V3>> = [[-0.07f32, 0.12], [0.03, 0.34], [0.15, 0.6]]
        .iter()
        .enumerate()
        .map(|(i, pr)| (0..=cols).map(|c| if i == 2 && c % 2 == 1 { round(0.27, 0.74 * wide + 0.003, c) } else { round(pr[0], pr[1] * wide + 0.003, c) }).collect())
        .collect();
    let cap = Skin::new(&cap, true);
    let way = if dot(cap.nrm[cap.cols], sub(cap.pts[cap.cols], add(at, mul(a, 0.03 * len)))) >= 0.0 { 1.0 } else { -1.0 };
    cap.lay(&mut k.stem, 0, 2, way);
}


/// A spike of buds from `base`, `h` high, leaning towards heading `yaw`.
/// `hung`: its buds hang to one side on a bowed stem (else they stand up
/// it by the golden angle).
fn spike(k: &mut Kit, base: V3, h: f32, yaw: f32, hung: bool, ids: [u32; 2]) {
    let [seed, id] = ids;
    let out = dir(yaw);
    let n = steps(7, k.d);
    let bow = if hung { 0.34 } else { 0.14 };
    let at = |t: f32| add(base, add(mul(UP, h * t * (1.0 - 0.1 * t * bow / 0.14)), mul(out, h * bow * t * t)));
    let pts: Vec<V3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect();
    geo::merge(&mut k.stem.mesh, &sh::tube(&pts, |t| 0.0046 - 0.003 * t, 4));
    let buds = ((h * rn(seed, id, 90, 26.0, 34.0)) as u32).clamp(5, 16);
    for b in 0..buds {
        let f = b as f32 / buds as f32;
        let node = at(0.4 + 0.6 * f);
        let size = (0.038 - 0.02 * f) * (h / 0.4).clamp(0.6, 1.3);
        if hung {
            let o = dir(yaw + rn(seed, id * 32 + b, 91, -0.5, 0.5));
            let c = add(node, add(mul(o, size * 0.8), mul(UP, -size * 0.55)));
            stalk(k, node, add(c, mul(UP, size * 0.4)), 0.003);
            gem(&mut k.bud, c, UP, size * 0.9, size * 0.42, 5);
        } else {
            let o = dir(b as f32 * GOLDEN + rn(seed, id, 92, 0.0, sh::TAU));
            let axis = normalize(add(mul(o, 0.75), mul(UP, 0.7)));
            gem(&mut k.bud, add(node, mul(axis, size * 0.55)), axis, size, size * 0.3, 4);
        }
    }
    // A few narrow leaves at its foot.
    for j in 0..3u32 {
        let q = id * 32 + j;
        let l = h * rn(seed, q, 93, 0.35, 0.6);
        strap(k, usize::from(j == 1), base, rn(seed, q, 94, 0.0, sh::TAU), [l, l * 0.11], [rn(seed, q, 95, 68.0, 84.0), rn(seed, q, 96, 40.0, 95.0), 0.35], 1.0);
    }
}

/// A tuft of `blades` grass blades at `base`, about `h` high.
fn tuft(k: &mut Kit, base: V3, blades: u32, h: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let n = steps(3, k.d);
    for b in 0..steps(blades, k.d) {
        let q = id * 64 + b;
        let yaw = rn(seed, q, 100, 0.0, sh::TAU);
        let (out, hh) = (dir(yaw), h * rn(seed, q, 101, 0.45, 1.1));
        let (bend, w) = (hh * rn(seed, q, 102, 0.15, 0.75), rn(seed, q, 103, 0.006, 0.011));
        let side = [-out[2], 0.0, out[0]];
        let root = add(base, mul(out, rn(seed, q, 104, 0.0, 0.03)));
        let (mut mid, mut half, mut nrm) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=n {
            let t = i as f32 / n as f32;
            mid.push(add(root, add(mul(UP, hh * t * (1.0 - 0.2 * t)), mul(out, bend * t * t))));
            half.push(mul(side, w * 0.5 * (1.0 - t)));
            nrm.push(normalize(sub(mul(out, hh * (1.0 - 0.4 * t)), mul(UP, 2.0 * bend * t))));
        }
        let r = rn(seed, q, 105, 0.0, 1.0);
        let to = if r < 0.55 {
            &mut k.leaf[0]
        } else if r < 0.88 {
            &mut k.leaf[1]
        } else {
            &mut k.rim
        };
        ribbon(to, &mid, &half, &nrm, true);
    }
}

/// A leafy stem from `base`, `h` high, leaning towards heading `yaw`:
/// lobed leaves on stalks up it by the golden angle, smaller to its top.
fn leafy(k: &mut Kit, base: V3, h: f32, yaw: f32, grow: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let out = dir(yaw);
    let n = ((h / 0.06) as u32).clamp(5, 18);
    let lean = rn(seed, id, 110, 0.08, 0.22);
    let at = |t: f32| add(base, add(mul(UP, h * t), mul(out, h * lean * t * t)));
    let pts: Vec<V3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect();
    geo::merge(&mut k.stem.mesh, &sh::tube(&pts, |t| 0.008 - 0.006 * t, steps(5, k.d).max(3)));
    for i in 2..=n {
        let (q, t) = (id * 32 + i, i as f32 / n as f32);
        let o = dir(i as f32 * GOLDEN + rn(seed, id, 111, 0.0, sh::TAU));
        let node = pts[i as usize];
        let reach = rn(seed, q, 112, 0.045, 0.1) * (1.0 - 0.5 * t) * grow * (h / 0.5).clamp(0.55, 1.0);
        let j = add(node, add(mul(o, reach * 0.85), mul(UP, reach * 0.45)));
        stalk(k, node, j, 0.0045);
        let size = (0.2 - 0.09 * t) * grow * rn(seed, q, 113, 0.85, 1.15) * (h / 0.5).clamp(0.55, 1.0);
        // The low leaves in the shade, the high ones pale.
        let r = rn(seed, q, 114, 0.0, 1.0) + 0.5 * t;
        let tone = if r < 0.3 {
            0
        } else if r < 0.72 {
            1
        } else {
            2
        };
        let axis = add(o, mul(UP, rn(seed, q, 115, -0.5, -0.1)));
        lobed(k, tone, j, [axis, add(UP, mul(o, 0.45))], size, [seed, q]);
    }
    // The tip: a small leaf looking up.
    let top = at(1.0);
    lobed(k, 2, top, [add(UP, mul(out, 0.5)), sub(mul(out, -1.0), mul(UP, -0.3))], 0.08 * grow * (h / 0.5).clamp(0.55, 1.0), [seed, id * 32 + 31]);
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// A painted tone `rgb`: the catalogue's layered concrete surface, aged
/// and tinted, so it draws as a matt wash with a soft mottle and a fine
/// grain (the Gothic bollards' wash, column 166; `rough` is how far the
/// cast shows).
fn wash(rgb: V3, rough: f32, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.7, rgb[1] * 0.71, rgb[2] * 0.74])
        .set_colour(2, [rgb[0] * 1.45, rgb[1] * 1.45, rgb[2] * 1.43])
        .number(0, 0.9)
        .number(1, 0.35)
        .number(2, 0.3)
        .number(5, 0.3)
        .number(6, 0.45)
        .number(7, 0.1)
        .number(8, rough)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.6)
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let half = v.f("spread").clamp(0.15, 3.0);
    let grow = v.f("growth").clamp(0.2, 2.0);
    let (light, leaf, rock, earth) = (v.color("color"), v.color("leaf"), v.color("stone"), v.color("soil"));
    let g = Ground { half, seed };
    let mut k = Kit { d, ..Kit::default() };
    soil(&mut k, &g);
    plants(&mut k, &g, grow);
    let [ink, s0, s1, s2, s3, lichen, soil, clod, l0, l1, l2, rim, stem, steel, bud, glass, deep, heart, blue] = k.parts().map(done);
    let glow = |rgb: V3, power: f32, sd: u32| presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, rgb).number(0, power / 8.0).seed(seed ^ sd);
    let mut parts = vec![
        Part::new(ink, INK).material("stone"),
        Part::surfaced(s0, wash(tint(rock, STONES[0]), 0.6, seed ^ 0x1)),
        Part::surfaced(s1, wash(tint(rock, STONES[1]), 0.6, seed ^ 0x2)),
        Part::surfaced(s2, wash(tint(rock, STONES[2]), 0.6, seed ^ 0x3)),
        Part::surfaced(s3, wash(tint(rock, STONES[3]), 0.6, seed ^ 0x4)),
        Part::surfaced(lichen, wash(tint(rock, LICHEN), 0.9, seed ^ 0x5)),
        Part::surfaced(soil, wash(earth, 1.0, seed ^ 0x6)),
        Part::surfaced(clod, wash(tint(earth, 2.2), 1.0, seed ^ 0x7)),
        Part::surfaced(l0, wash(tint(leaf, LEAVES[0]), 0.3, seed ^ 0x8)),
        Part::surfaced(l1, wash(tint(leaf, LEAVES[1]), 0.3, seed ^ 0x9)),
        Part::surfaced(l2, wash(tint(leaf, LEAVES[2]), 0.3, seed ^ 0xa)),
        Part::new(rim, tint(leaf, RIM)).material("stone"),
        Part::surfaced(stem, wash(STEM, 0.3, seed ^ 0xb)),
        Part::surfaced(steel, wash(STEEL, 0.3, seed ^ 0xc)),
        Part::new(bud, tint(leaf, BUD)).material("stone"),
        // The skirts pale, half way from the light's colour to white.
        Part::surfaced(glass, glow([0.35 + light[0] * 0.65, 0.35 + light[1] * 0.65, 0.35 + light[2] * 0.65], 1.9, 0xd)),
        Part::surfaced(deep, glow(light, 1.3, 0xe)),
        Part::surfaced(heart, glow([0.92, 0.97, 1.0], 4.0, 0xf)),
        Part::surfaced(blue, wash(SPRIG, 0.3, seed ^ 0x10)),
    ];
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
        let Some(a) = reg.get("vegetation-wildflowers") else { panic!("the asset is not in this build") };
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

    /// The clump stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground, every part is sound and the painted parts carry their
    /// materials.
    #[test]
    fn the_clump_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("vegetation-wildflowers: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 10_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 16, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
            for t in p.mesh.indices.as_chunks::<3>().0 {
                let q = |i: u32| [p.mesh.vertices[i as usize][0], p.mesh.vertices[i as usize][1], p.mesh.vertices[i as usize][2]];
                let n = cross(sub(q(t[1]), q(t[0])), sub(q(t[2]), q(t[0])));
                assert!(dot(n, n) > 0.0, "a triangle has no area");
            }
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1].abs() < 1e-4, "it stands at {}", lo[1]);
        // The tallest bell and curl stand about a metre up; the mound and
        // its spill are about its size across.
        assert!(hi[1] > 0.85 && hi[1] < 1.4, "{} high", hi[1]);
        assert!(hi[0] < 1.0 && lo[0] > -1.0 && hi[2] < 1.0 && lo[2] > -1.0, "it spreads {lo:?} to {hi:?}");
    }

    /// The same seed makes the same clump; another seed makes another.
    #[test]
    fn the_seed_makes_the_clump() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        assert_ne!(a[6].mesh, other[6].mesh, "the soil did not move");
        assert_ne!(a[10].mesh, other[10].mesh, "the leaves did not move");
        // As many bells either way: the planting is the clump's, not the seed's.
        assert_eq!(a[15].mesh.indices.len(), other[15].mesh.indices.len(), "the bells changed with the seed");
    }

    /// The bells glow and hang well over the soil, five of them.
    #[test]
    fn the_bells_glow_over_the_soil() {
        let parts = made(&[], 1, 1.0);
        for i in [15usize, 16, 17] {
            assert!(parts[i].surface.is_some(), "part {i} of the bells is not painted");
        }
        // A skirt: three rows of twelve quads; a shoulder: two.
        assert_eq!(parts[15].mesh.indices.len() / 3, BELLS.len() * 3 * 12 * 2, "the skirts");
        assert_eq!(parts[16].mesh.indices.len() / 3, BELLS.len() * 2 * 12 * 2, "the shoulders");
        let (lo, hi) = bounds(&parts[15..17]);
        assert!(lo[1] > 0.2 && hi[1] > 0.75, "the bells hang {} to {} up", lo[1], hi[1]);
    }

    /// The size lays the clump out: a wider mound reaches further, a
    /// smaller growth stands lower, the edge of the mound meets the floor.
    #[test]
    fn the_clump_is_laid_out_as_asked() {
        let one = made(&[], 1, 1.0);
        let wide = made(&[("spread", 1.2)], 1, 1.0);
        let (lo1, hi1) = bounds(&one[6..7]);
        let (lo2, hi2) = bounds(&wide[6..7]);
        assert!(hi2[0] - lo2[0] > 1.6 * (hi1[0] - lo1[0]), "the soil spreads {} then {}", hi1[0] - lo1[0], hi2[0] - lo2[0]);
        let short = made(&[("growth", 0.5)], 1, 1.0);
        let (_, hs) = bounds(&short);
        let (_, h1) = bounds(&one);
        assert!(hs[1] < h1[1] * 0.7, "half growth stands {} against {}", hs[1], h1[1]);
        let g = Ground { half: SPREAD, seed: 3 };
        assert!(g.height([0.0, 0.0]) > 0.1 && g.height([2.0, 0.0]) == 0.0);
        for i in 0..64 {
            let a = i as f32 / 64.0 * sh::TAU;
            let e = g.edge(a);
            assert!(e > SPREAD * 0.75 && e < SPREAD * 1.4, "the edge strays to {e} at {a}");
        }
        let small = made(&[("spread", 0.15), ("growth", 0.2)], 1, 1.0);
        assert!(small.iter().all(|p| p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite()) && v[1] >= 0.0)), "a small clump is not sound");
    }
}
