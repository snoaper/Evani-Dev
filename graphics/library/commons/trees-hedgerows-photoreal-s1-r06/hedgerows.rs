//! Hedgerows, photoreal (trees-hedgerows; Evani.commons column 148): a
//! field hedge as its reference shows one, a long row of broadleaf shrubs
//! grown into one another on a strip of bare soil. Each shrub is several
//! grey-brown woody stems from one root, leaning out along the row and
//! branching into side branches and twigs that fill an oval crown; the
//! crowns overlap into one leafy wall with a gently rolling top, the first
//! shrub taller and more open, and young upright shoots stand out of the
//! open top line, their simple leaves alternate. The crowns are rounded
//! boxes reaching down to the foot, their skin layered leafy clumps with
//! dark, recessed pockets between them, thinner low down at the front so
//! stems show (the first shrub an upright vase, open over its lower half,
//! its stems carrying leafy sprays that fan up and out). Its skin is broad
//! leaves (some 15 cm): 3D sprays and blades outside, each leaf shaded
//! lighter towards its tip, their tone by the light on the mass (sunlit
//! yellow-green only on the outer, sunny top, deeper green inside), and under them
//! leaf-spray cards (the foliage paint's cut-out in uv row 2: broad, pointed,
//! smooth-edged leaves with a dark midrib and faint veins, about fourteen to
//! a card) through the crowns' depth, darker inside, so the backdrop never
//! shows through. Along its foot on a thin line of soil and leaf litter:
//! long grass in arching tussocks, broad-leaved herbs (nettle, dock), cow
//! parsley in lacy white heads, low pinnate herbs, a few small yellow
//! flowers, short tufts, and pale stones and pebbles along the edge.
//! `undergrowth` 0 leaves the shrubs alone (a scatter in a landscape).
//!
//! The leaves are cards (drawn from both sides, one-sided in the mesh, so
//! a hedge holds twice the leaves for its triangles); each one's light
//! normal is its face bent towards its crown's outside, so the hedge
//! shades as a leafy mass and a leaf seen from behind reads as its darker
//! underside. Leaves and cards are spread over the crowns' outside (skin
//! inside a neighbouring crown is skipped) to a fixed count (the budget),
//! so the hedge stays inside Evani.commons' object budget at any length.
//!
//! Written fresh for Evani.Dev; inspired by three.js TubeGeometry (MIT),
//! threejs-trees' idea of stems that branch into leafy tips, and the
//! double-sided, darker-inside foliage of GPU Gems 3 chapter 16.

use evani_procedural::geo::{Mesh, MeshBuilder, merge, normalize, smooth_normals};
use evani_procedural::surface::{Surface, presets as sp};
use evani_procedural::{Output, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];

/// The leaf colour's default (linear): a summer hedge's mid green, a little
/// yellow (little blue in it).
pub const LEAF: V3 = [0.066, 0.088, 0.041];
/// The stems' default (linear): grey-brown young bark.
pub const WOOD: V3 = [0.13, 0.112, 0.092];
/// The hedge's default length, height and thickness (m).
pub const LENGTH: f32 = 8.0;
pub const HEIGHT: f32 = 2.0;
pub const WIDTH: f32 = 1.1;
/// Leaves at the default size and High: along the shoots (four triangles
/// each) and in clusters over the crowns' shells (two each).
const LEAVES: f32 = 520.0;
/// Leaf sprays over the crowns' shells (five to seven leaves each).
const SPRAYS: f32 = 1_300.0;
/// Leaf-spray cards (two triangles, some twenty leaves each) just under the
/// crowns' skin, and through their depth.
const CARDS: f32 = 1_400.0;
const INNER: f32 = 1_300.0;
/// Where the light comes from in the reference (high, in front and to the
/// right of the row's near end): the crowns' sunny side, for the tones.
const SUN: V3 = [0.42, 0.75, 0.5];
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

/// The hedge's clumping at `p` (0..1, features some 45 cm across): leaves
/// gather in sprays and clumps that stand out and catch the light, with
/// deep, dark pockets between them.
fn clump(p: V3) -> f32 {
    noise::smoothstep(-0.25, 0.3, noise::fbm3([p[0] * 2.2, p[1] * 2.2, p[2] * 2.2], 0x51ed, 2))
}

/// The skin's leafy clumps at `p` (0 in a gap .. 1 in a clump): a little of
/// the broad clumping ([`clump`]) and mostly fine pockets some 10 cm across,
/// so the hedge's face is one finely layered texture of sprays with small
/// dark gaps between them, neither one closed convex wall (round 4) nor big
/// lumpy clumps with dark seams (round 5).
fn mass(p: V3) -> f32 {
    let fine = noise::smoothstep(-0.2, 0.14, noise::fbm3([p[0] * 7.0 + 11.0, p[1] * 7.0, p[2] * 7.0], 0x9a7, 2));
    noise::smoothstep(0.28, 0.7, 0.3 * clump(p) + 0.7 * fine)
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
/// broad ovate (hazel, hornbeam): a short, blunt base widening at once, its
/// sides nearly straight to past the middle, then a long point; and its four
/// triangles. (Round 3's widest-at-a-third outline read as a diamond.)
const OUTLINE: [[f32; 2]; 6] = [[0.0, 0.0], [0.14, -0.42], [0.14, 0.42], [0.56, -0.47], [0.56, 0.47], [1.0, 0.0]];
const LEAF_TRIS: [[u32; 3]; 4] = [[0, 2, 1], [1, 2, 4], [1, 4, 3], [3, 4, 5]];

/// How a blade is laid: its length and width (m), how far its halves cup
/// up from the midrib (`fold`) and its tip curls down (`curl`, a share of
/// its length), the direction its light normal bends to (`out`) and how far
/// (`bend`), its slide along the paint's uvs (`cell`, its own shade) and
/// whether both sides are in the mesh (`both`; a card's other side is
/// drawn by the GPU).
#[derive(Debug, Clone, Copy)]
struct Blade {
    len: f32,
    w: f32,
    fold: f32,
    curl: f32,
    out: V3,
    bend: f32,
    cell: f32,
    both: bool,
}

/// One leaf blade from `base` along `d`, its upper face towards `f` (made
/// square to `d`), laid as `bl` says.
fn leaf(l: &mut Layer, base: V3, d: V3, f: V3, bl: Blade) {
    let d = normalize(d);
    let mut f = sub(f, mul(d, dot(f, d)));
    if length(f) < 1e-4 {
        f = perp(d);
    }
    let f = normalize(f);
    let side = normalize(cross(d, f));
    let at = |t: f32, u: f32| -> V3 { add(add(add(base, mul(d, t * bl.len)), mul(side, u * bl.w)), mul(f, -bl.curl * bl.len * t * t)) };
    let signs: &[f32] = if bl.both { &[1.0, -1.0] } else { &[1.0] };
    for &sgn in signs {
        let face = mul(f, sgn);
        let b0 = l.m.vertices.len() as u32;
        for p in OUTLINE {
            let cup = mul(side, -p[1] * bl.fold * 2.0 * sgn);
            // Shaded along the blade: its base turned in and down under the
            // leaves above it, its tip (and its curl) out to the light, so
            // each leaf is lighter towards its tip, not one flat tone.
            let bend = (bl.bend * (0.6 + 0.8 * p[0])).min(0.95);
            let n = normalize(add(add(mul(add(face, cup), 1.0 - bend), mul(bl.out, bend)), mul(UP, -0.3 * (1.0 - p[0]))));
            l.vert(at(p[0], p[1]), n, [p[1] + 0.5, 1.0 - p[0] + bl.cell]);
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
    ribbon_to(l, path, width, across, cell, None);
}

/// [`ribbon`], one side only when `toward` is given (a card's other side is
/// drawn by the GPU): the side whose face turns towards it.
fn ribbon_to(l: &mut Layer, path: &[V3], width: &dyn Fn(f32) -> f32, across: V3, cell: f32, toward: Option<V3>) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let tangent = |i: usize| normalize(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
    let signs: Vec<f32> = match toward {
        None => vec![1.0, -1.0],
        Some(t) => {
            let tg = tangent(0);
            let mut ac = sub(across, mul(tg, dot(across, tg)));
            if length(ac) < 1e-4 {
                ac = perp(tg);
            }
            vec![if dot(cross(normalize(ac), tg), t) >= 0.0 { 1.0 } else { -1.0 }]
        }
    };
    for sgn in signs {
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

/// The strip of soil the hedge grows from: a long low bank along x, `rx`
/// out to its rounded ends and `rz` to each side, its edges uneven, `h` high
/// along its middle, its rim sunk just under the floor.
#[derive(Debug, Clone, Copy)]
struct Strip {
    rx: f32,
    rz: f32,
    h: f32,
    s: u32,
}

impl Strip {
    /// The half width at `x` on side `side` (front +1, back -1): bays and
    /// tongues of soil along the edge, rounded in at the ends.
    fn half(&self, x: f32, side: f32) -> f32 {
        let u = (x / self.rx).clamp(-1.0, 1.0);
        let k = if side > 0.0 { 0 } else { 0x9e37 };
        let wav = 0.22 * (noise::value2(x * 0.7 + 3.0, 1.0, self.s ^ k) - 0.5) + 0.12 * (noise::value2(x * 2.6 + 7.0, 2.0, self.s ^ k ^ 0x51) - 0.5);
        self.rz * (1.0 - u.abs().powi(6)).max(0.0).sqrt() * (1.0 + wav)
    }

    /// 0 along the middle, 1 at the edge (either side).
    fn q(&self, x: f32, z: f32) -> f32 {
        let hw = self.half(x, z.signum()).max(1e-3);
        (z / hw).abs()
    }

    fn y(&self, x: f32, z: f32) -> f32 {
        if x.abs() >= self.rx {
            return -0.006;
        }
        let q = self.q(x, z);
        if q >= 1.0 {
            return -0.006;
        }
        let dome = (1.0 - q * q).max(0.0).powf(0.6);
        let lumps = noise::fbm2(x * 2.2 + 11.0, z * 2.2 + 5.0, self.s ^ 0x31, 3, 2.0, 0.5);
        self.h * dome * (1.0 + 0.5 * lumps) - 0.006 * q
    }

    fn at(&self, x: f32, z: f32) -> V3 {
        [x, self.y(x, z), z]
    }

    /// The bank's surface: rows along x, columns across, the outer ones a
    /// skirt sunk under the floor.
    fn mesh(&self, d: f32) -> Mesh {
        let nx = ((self.rx * 2.0 * 9.0) * d.sqrt()).round().max(16.0) as u32;
        let nz = (12.0 * d.sqrt()).round().max(6.0) as u32;
        let mut b = MeshBuilder::new();
        for i in 0..=nx {
            let x = -self.rx + 2.0 * self.rx * i as f32 / nx as f32;
            for j in 0..=nz + 2 {
                // Columns from the back skirt (j 0) to the front skirt.
                let (z, y) = if j == 0 {
                    (-self.half(x, -1.0) * 1.04 - 0.01, -0.03)
                } else if j == nz + 2 {
                    (self.half(x, 1.0) * 1.04 + 0.01, -0.03)
                } else {
                    let v = -1.0 + 2.0 * (j - 1) as f32 / nz as f32;
                    // Finer towards the edges, where the shape is.
                    let v = v.signum() * (1.0 - (1.0 - v.abs()).powf(1.3));
                    let z = v * self.half(x, v);
                    (z, self.y(x, z))
                };
                b.vertex([x, y, z], UP);
            }
        }
        let row = nz + 3;
        for i in 0..nx {
            for j in 0..row - 1 {
                let a = i * row + j;
                b.quad(a, a + row, a + row + 1, a + 1);
            }
        }
        let mut m = b.finish();
        sh::fix_winding(&mut m);
        smooth_normals(&mut m);
        m
    }

    /// The bank split in two: leaf litter under the hedge, bare dark soil
    /// along its edges and in the gaps.
    fn cover(&self, m: &Mesh) -> (Mesh, Mesh) {
        let (mut litter, mut soil) = (Vec::new(), Vec::new());
        for t in m.indices.as_chunks::<3>().0 {
            let c = t.iter().fold([0.0f32; 3], |a, &i| m.vertices.get(i as usize).map_or(a, |v| [a[0] + v[0] / 3.0, a[1] + v[1] / 3.0, a[2] + v[2] / 3.0]));
            let drift = noise::fbm2(c[0] * 1.5 + 4.0, c[2] * 1.5 - 2.0, self.s ^ 0x77, 3, 2.0, 0.5);
            if self.q(c[0], c[2]) + 0.4 * drift < 0.82 { litter.push(*t) } else { soil.push(*t) }
        }
        (compact(m, &litter), compact(m, &soil))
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

/// The ellipsoid a shrub's branches fill; its leafy skin is a rounded box
/// over it ([`Crown::boxq`]), drawn in towards its foot by `vase` (0: not
/// at all, 1: to some 60% of its width), as the near shrub's upright stems.
#[derive(Debug, Clone, Copy)]
struct Crown {
    c: V3,
    e: V3,
    vase: f32,
}

/// The skin's squareness (a p-norm): the crowns' sides stand up and their
/// tops are broad, so neighbours meet in one wall.
const BOXY: f32 = 3.0;

impl Crown {
    fn local(&self, p: V3) -> V3 {
        [(p[0] - self.c[0]) / self.e[0], (p[1] - self.c[1]) / self.e[1], (p[2] - self.c[2]) / self.e[2]]
    }

    /// How far along the row the skin reaches at local height `ly` (a share
    /// of `e.x`): narrower towards the foot of a vase-shaped shrub.
    fn waist(&self, ly: f32) -> f32 {
        1.0 - self.vase * 0.72 * (1.0 - noise::smoothstep(-1.0, 0.4, ly))
    }

    /// 0 at the middle, 1 on the leafy skin (the rounded box).
    fn boxq(&self, p: V3) -> f32 {
        let q = self.local(p);
        let x = q[0] / self.waist(q[1]).max(0.2);
        (x.abs().powf(BOXY) + q[1].abs().powf(BOXY) + q[2].abs().powf(BOXY)).powf(1.0 / BOXY)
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

    /// The leaves' light normal outward at `p`: the shell's, turned at most a
    /// little down and lifted towards the sky, so the hedge's lower sides
    /// and its shaded end face out into the field's light as a real hedge's
    /// do (round 5: the shaded end was one near-black blob).
    fn lit(&self, p: V3) -> V3 {
        let o = self.out(p);
        normalize([o[0], o[1].max(-0.05) + 0.3, o[2]])
    }
}

/// Where a leaf may grow: on a shoot at `p` (its direction `tg`), how
/// likely (`w`: thick on the shell, thin inside), how big (`size`, over the
/// shrub's leaf), its turn round the shoot (`az`), how far it points along
/// the shoot (`fwd`), and its shrub.
#[derive(Debug, Clone, Copy)]
struct Site {
    p: V3,
    tg: V3,
    w: f32,
    size: f32,
    az: f32,
    fwd: f32,
    bush: usize,
}

/// One shrub being grown.
#[derive(Debug, Clone, Copy)]
struct Bush {
    crown: Crown,
    /// The root's height.
    foot: f32,
    h: f32,
    leaf: f32,
    d: f32,
    s: u32,
}

/// Everything the hedge is made of.
#[derive(Debug, Default)]
struct Build {
    wood: Mesh,
    /// Hedge leaves: dark, mid, light, young.
    leaves: [Layer; 4],
    sites: Vec<Site>,
    shell: Vec<Site>,
    bushes: Vec<Bush>,
    /// Leaf-spray cards over and through the crowns: dark, mid, light, young.
    cards: [Layer; 4],
    card_n: u32,
    /// Herb leaflets and stalks: green, dark blue-green.
    herbs: [Layer; 2],
    /// Grass blades: green, olive, straw.
    grass: [Layer; 3],
    seeds: Layer,
    white: Layer,
    yellow: Layer,
    eye: Mesh,
    litter: Mesh,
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

/// A leaf's tone (0 dark .. 3 young) by where it hangs: lighter on the
/// crown's shell, its top and its sunny side, darker deep inside.
fn tone(cr: &Crown, p: V3, s: u32, i: u32) -> usize {
    // Tone follows the light on the mass, not chance (round 4's patchwork
    // of lemon and sage leaves read as noise): the outer shell, its top and
    // the side facing the sun light, the inside and the shaded side deeper
    // green; the clumps' own light and a little chance only shade within
    // that. Young yellow-green leaves only on the lit outer top.
    let shell = noise::smoothstep(0.72, 1.0, cr.boxq(p).min(1.2));
    let sun = noise::smoothstep(-0.15, 0.75, dot(cr.out(p), normalize(SUN)));
    let top = ((p[1] - cr.c[1]) / cr.e[1]).clamp(-1.0, 1.0) * 0.5 + 0.5;
    let up = noise::smoothstep(0.45, 0.95, top);
    // The lower sides keep a mid green (the field's light reaches them).
    let lower = 1.0 - noise::smoothstep(0.1, 0.4, top);
    let lit = shell * (0.55 * sun + 0.45 * up);
    // The outer shell's shaded side and its lower sides take the lighter
    // green: the crown's own shadow already darkens them, and the studio's
    // fill alone left them near-black (round 5); in shade they read as the
    // reference's deep green. Only the inside is the dark tone, and the
    // yellow-green young tone stays on the sunlit top.
    let shade = shell * (1.0 - noise::smoothstep(0.0, 0.35, sun)) * (1.0 - up);
    let x = 0.2 + 0.42 * shell + 0.52 * lit + 0.36 * lower * shell + 0.36 * shade + 0.26 * (mass(p) - 0.5) + 0.2 * (clump(p) - 0.5) + (sh::rnd(s, i, 77) - 0.5) * 0.14;
    if x > 1.02 && lit > 0.62 && up > 0.35 {
        3
    } else if x > 0.98 {
        2
    } else if x > 0.46 {
        1
    } else {
        0
    }
}

/// Grow a branch of shrub `bi` from `from` along `dir`, `len` long, `r`
/// thick at its foot, and what grows off it: side branches off the stems,
/// twigs off those; along the outer part of each, leaf sites.
#[allow(clippy::too_many_arguments)]
fn branch(b: &mut Build, bi: usize, from: V3, dir: V3, len: f32, r: f32, level: u32, id: u32) {
    let Some(&bush) = b.bushes.get(bi) else { return };
    let s = bush.s.wrapping_add(id.wrapping_mul(7919));
    let cr = bush.crown;
    let lv = level.min(2) as usize;
    let pts = [6u32, 4, 3][lv];
    // Stems curve out from the root; shoots turn up towards their tips.
    let outward = normalize([from[0] - cr.c[0] + 1e-3, 0.0, from[2] - cr.c[2]]);
    let curve = if level == 0 { add(mul(outward, 0.1), [0.0, -0.04, 0.0]) } else { [0.0, 0.2, 0.0] };
    let path = sh::path(from, dir, len, pts, curve, len * [0.05, 0.08, 0.06][lv], s);
    // Twigs are drawn only now and then: most hide inside the leaves.
    let drawn = level < 2 || sh::rnd(s, 0, 90) < 0.15;
    if drawn {
        let sides = [5u32, 3, 3][lv];
        let tip = [0.3f32, 0.35, 0.5][lv];
        let mut wood = sh::tube(&path, |t| r * (1.0 - (1.0 - tip) * t), sides);
        if level == 0 {
            // The stem's foot runs into the ground.
            for v in &mut wood.vertices {
                v[1] = v[1].max(from[1] - 0.02);
            }
        }
        merge(&mut b.wood, &wood);
    }
    // Side branches off the stems, twigs off the side branches.
    if level < 2 {
        let (n, t0, t1) = if level == 0 {
            (((len / 0.26) * bush.d.sqrt()).round().max(3.0) as u32, 0.24, 0.96)
        } else {
            ((sh::range(s, 0, 3, 2.0, 3.99) * bush.d.sqrt()).floor().max(1.0) as u32, 0.2, 0.85)
        };
        for j in 0..n {
            let t = t0 + (t1 - t0) * (j as f32 + sh::range(s, j, 4, 0.1, 0.9)) / n as f32;
            let (p, tg) = along(&path, t);
            let az = id as f32 * 1.7 + j as f32 * 2.399_963 + sh::range(s, j, 5, -0.3, 0.3);
            let (p1, p2) = (perp(tg), cross(tg, perp(tg)));
            let radial = add(mul(p1, az.cos()), mul(p2, az.sin()));
            let cd = normalize(add(add(add(mul(tg, 0.55), mul(radial, 0.9)), mul(cr.out(p), 0.4)), add(mul(UP, 0.12), mul(jitter(s, j, 6), 0.15))));
            let room = cr.reach(p, cd);
            let cl = if level == 0 { (room * sh::range(s, j, 9, 0.7, 1.02)).clamp(bush.h * 0.08, bush.h * 0.6) } else { (len * sh::range(s, j, 9, 0.3, 0.5)).min(room.max(len * 0.2)) };
            let cr_r = if level == 0 { r * (1.0 - 0.7 * t) * 0.5 } else { r * 0.5 };
            branch(b, bi, p, cd, cl, cr_r.max(0.0012), level + 1, id.wrapping_mul(31).wrapping_add(j + 1));
        }
    }
    // The vase-shaped shrub's stems carry short leafy side shoots from
    // about 30 cm up (four or five a stem), so its open lower half is stems with some
    // leaves on them (an upright vase, neither a ball on bare legs nor a
    // ball leafy to the grass).
    if level == 0 && cr.vase > 0.0 {
        let ns = 4 + (sh::rnd(s, 0, 40) * 1.99) as u32;
        for j in 0..ns {
            let t = 0.14 + 0.5 * (j as f32 + sh::range(s, j, 41, 0.2, 0.8)) / ns as f32;
            let (p, tg) = along(&path, t);
            if p[1] - bush.foot < 0.3 {
                continue;
            }
            let o = normalize([p[0] - cr.c[0] + 1e-3, 0.0, (p[2] - cr.c[2]) * 1.6]);
            let az = j as f32 * 2.3 + id as f32;
            let side = mul(perp(tg), az.cos() * 0.5);
            // Fanning up and out from the stems, as the reference's near
            // shrub's leafy sprays do along its vase.
            let sd = normalize(add(add(add(mul(o, 1.05), mul(UP, 0.6)), mul(tg, 0.3)), add(side, mul(jitter(s, j, 42), 0.25))));
            let sl = sh::range(s, j, 43, 0.24, 0.42) * (bush.h / HEIGHT);
            sprig(b, bi, p, sd, sl, 1, 0.35, s.wrapping_add(j * 977 + 5));
        }
    }
    // Leaf sites along the outer part, closer than leaves ever grow (the
    // budget below picks from them), and a cluster at the tip.
    let t0 = [0.62f32, 0.35, 0.12][lv];
    let step = 0.03;
    let vopen = |p: V3| if cr.vase > 0.0 { 0.25 + 0.75 * noise::smoothstep(0.16, 0.52, (p[1] - bush.foot) / bush.h) } else { 1.0 };
    let count = ((1.0 - t0) * len / step).round().max(1.0) as u32;
    let size = [1.05f32, 1.0, 0.92][lv];
    for j in 0..count {
        let t = t0 + (1.0 - t0) * (j as f32 + 0.5) / count as f32;
        let (p, tg) = along(&path, t);
        let w = (0.1 + 0.9 * noise::smoothstep(0.45, 0.9, cr.q(p))) * low(&bush, p) * vopen(p);
        b.sites.push(Site { p, tg, w, size: size * (1.0 - 0.15 * t), az: j as f32 * 2.6 + id as f32, fwd: 0.55, bush: bi });
    }
    let (p, tg) = along(&path, 1.0);
    let w = (0.1 + 0.9 * noise::smoothstep(0.45, 0.9, cr.q(p))) * 1.4 * low(&bush, p) * vopen(p);
    for j in 0..4u32 {
        b.sites.push(Site { p, tg, w, size: size * 0.8, az: j as f32 * sh::TAU / 4.0 + sh::rnd(s, j, 52), fwd: 1.0, bush: bi });
    }
}

/// A young leafy shoot at `base`, `len` long: its simple leaves alternate
/// along it (each turned some 140 degrees round the shoot from the last, at
/// its own angle off the shoot and its own tilt), one at its tip, smaller
/// towards the tip; drawn in tone `lo` (and `lo + 1` for a share `young`
/// of them, more towards the tip).
#[allow(clippy::too_many_arguments)]
fn sprig(b: &mut Build, bi: usize, base: V3, dir: V3, len: f32, lo: usize, young: f32, s: u32) {
    let Some(&bush) = b.bushes.get(bi) else { return };
    let path = sh::path(base, dir, len, 5, [0.0, 0.06, 0.0], len * 0.08, s);
    merge(&mut b.wood, &sh::tube(&path, |t| 0.0045 * (1.0 - 0.6 * t), 3));
    let nl = 5 + (sh::rnd(s, 0, 2) * 3.0) as u32;
    for k in 0..nl {
        let tip = k + 1 == nl;
        let t = if tip { 1.0 } else { 0.18 + 0.74 * k as f32 / (nl - 1) as f32 };
        let (p, tg) = along(&path, t);
        let turn = k as f32 * 2.44 + sh::rnd(s, k, 3) * 0.7;
        let (p1, p2) = (perp(tg), cross(tg, perp(tg)));
        let radial = add(mul(p1, turn.cos()), mul(p2, turn.sin()));
        let size = bush.leaf * (1.08 - 0.42 * t) * sh::range(s, k, 4, 0.85, 1.15);
        let spread = sh::range(s, k, 6, 0.5, 1.3);
        let d = if tip { normalize(add(tg, mul(jitter(s, k, 5), 0.2))) } else { normalize(add(add(mul(tg, 0.5), mul(radial, spread)), mul(jitter(s, k, 5), 0.25))) };
        let f = normalize(add(add(mul(UP, 0.9), mul(radial, 0.45)), mul(jitter(s, k, 7), 0.4)));
        let cell = b.cell();
        let tn = (lo + usize::from(sh::rnd(s, k, 8) < young * (0.4 + 0.6 * t))).min(3);
        let bl = Blade { len: size, w: size * sh::range(s, k, 9, 0.52, 0.62), fold: 0.25, curl: sh::range(s, k, 10, 0.05, 0.2), out: normalize(add(radial, UP)), bend: 0.45, cell, both: false };
        leaf(&mut b.leaves[tn], add(p, mul(radial, 0.004)), d, f, bl);
    }
}

/// A shrub `h` tall, `wide` along the row and `deep` across it, its root
/// at `at`, with `stems` woody stems, its leaves `leaf_len` long.
#[allow(clippy::too_many_arguments)]
fn shrub(b: &mut Build, at: V3, h: f32, wide: f32, deep: f32, stems: u32, leaf_len: f32, vase: f32, d: f32, s: u32) {
    // The crown reaches the ground: a hedge is leafy to its foot.
    let crown = Crown { c: add(at, [0.0, h * 0.5, 0.0]), e: [wide * 0.5, h * 0.5, deep * 0.5], vase };
    let bi = b.bushes.len();
    let bush = Bush { crown, foot: at[1], h, leaf: leaf_len, d, s };
    b.bushes.push(bush);
    let n = stems.max(1);
    for i in 0..n {
        // Leaning out along the row more than across it, as a cut and
        // regrown hedge's stems do.
        let a = i as f32 / n as f32 * sh::TAU + sh::rnd(s, i, 1) * 0.9;
        let lean = sh::range(s, i, 2, 0.1, 0.5) + 0.18 * vase;
        let horiz = normalize([a.cos(), 0.0, a.sin() * 0.55]);
        let dir = normalize([horiz[0] * lean.sin(), lean.cos(), horiz[2] * lean.sin()]);
        let from = add(at, [sh::range(s, i, 7, -0.14, 0.14), -0.02, sh::range(s, i, 8, -0.07, 0.07)]);
        let room = crown.reach(from, dir);
        let len = if room > 0.0 { (room * sh::range(s, i, 3, 0.8, 0.95)).clamp(h * 0.45, h * 1.05) } else { h * 0.75 };
        branch(b, bi, from, dir, len, h * (0.0105 + 0.003 * vase) * sh::range(s, i, 4, 0.8, 1.2), 0, i + 1);
    }
    // Young shoots standing out of the top line, ragged against the sky:
    // upright, leaning every way, their alternate leaves in the light.
    let ns = 21 + (sh::rnd(s, 0, 30) * 6.0) as u32;
    for k in 0..ns {
        let x = sh::range(s, k, 31, -0.85, 0.85);
        let z = sh::range(s, k, 32, -0.65, 0.65);
        let y = (1.0 - x.abs().powf(BOXY) - z.abs().powf(BOXY)).max(0.0).powf(1.0 / BOXY) * 0.84;
        let base = add(crown.c, mul3([x * crown.waist(y), y, z], crown.e));
        let dir = normalize(add(add(UP, mul([x, 0.0, z], 0.35)), mul(jitter(s, k, 33), 0.35)));
        sprig(b, bi, base, dir, sh::range(s, k, 36, 0.3, 0.55) * (h / HEIGHT), 2, 0.55, s.wrapping_add(k * 211 + 9));
    }
    // Leaf sprays over the crown's skin, so the hedge is a closed leafy
    // wall: a lumpy rounded box (bulges some 40 cm across; upright sides, a
    // broad top) reaching down to the hedge's foot, a share of the sprays on
    // its top standing out (the ragged top line), each site a shoot's tip.
    // Sites that fall inside a neighbouring crown are dropped later
    // ([`grow_sprays`]), so every spray is on the hedge's outside.
    let n = (2400.0 * (wide * h / (1.6 * 1.6 * HEIGHT)).max(0.2)) as u32;
    for k in 0..n {
        // A sunflower spiral over the sphere, jittered.
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let a = k as f32 * 2.399_963 + sh::rnd(s, k, 70) * 0.5;
        let u0 = normalize(add([r * a.cos(), y, r * a.sin()], mul(jitter(s, k, 71), 0.08)));
        let pn = (u0[0].abs().powf(BOXY) + u0[1].abs().powf(BOXY) + u0[2].abs().powf(BOXY)).powf(1.0 / BOXY).max(1e-3);
        let u = mul(u0, 1.0 / pn);
        let u = [u[0] * crown.waist(u[1]), u[1], u[2]];
        let lump = noise::fbm2(u0[0] * 2.6 + u0[1] * 1.3 + 7.0, u0[2] * 2.6 - u0[1] * 1.1 + 2.0, s ^ 0x6b, 3, 2.0, 0.5);
        let proud = if u0[1] > 0.3 && sh::rnd(s, k, 79) < 0.4 {
            sh::range(s, k, 80, 0.06, 0.26)
        } else if sh::rnd(s, k, 81) < 0.22 {
            sh::range(s, k, 82, 0.05, 0.2)
        } else {
            0.0
        };
        // Clumps stand out, the pockets between them sink in and thin out.
        let ck = mass(add(crown.c, mul3(u, crown.e)));
        let depth = sh::range(s, k, 74, 0.88, 1.0) + 0.2 * lump + proud + 0.14 * (ck - 0.5);
        let p = add(crown.c, mul3(mul(u, depth), crown.e));
        if p[1] < at[1] + h * 0.07 {
            continue;
        }
        let out = crown.out(p);
        let tg = normalize(add(add(mul(out, 0.6), mul(UP, 0.45)), mul(jitter(s, k, 75), 0.4)));
        // The vase-shaped shrub is open over its lower half, its grey-brown
        // stems showing between a few leafy shoots; every shrub's front is
        // thinner over its lowest third, so stems and dark gaps show along
        // the row, while its back half stays leafy low down, so what shows
        // between the stems is dark leaves, not the backdrop.
        let rel = (p[1] - at[1]) / h;
        let back = u[2] < -0.15;
        let open = match (vase > 0.0, back) {
            (true, false) => 0.08 + 0.92 * noise::smoothstep(0.18, 0.55, rel),
            (true, true) => 0.4 + 0.6 * noise::smoothstep(0.08, 0.4, rel),
            (false, false) => 0.3 + 0.7 * noise::smoothstep(0.1, 0.36, rel),
            (false, true) => 1.0,
        };
        // The broad top carries fewer sprays than the sides (its proud
        // ones stay), so the top line is open shoots with the backdrop
        // between them rather than a closed lid of leaves.
        let lid = if u0[1] > 0.72 && proud <= 0.0 { 0.32 } else { 1.0 };
        let w = low(&bush, p) * open * lid * (0.12 + 0.88 * ck) * if u0[1] < -0.6 { 0.3 } else { 1.0 };
        b.shell.push(Site { p, tg, w, size: 1.0, az: sh::rnd(s, k, 78) * sh::TAU, fwd: 0.45, bush: bi });
    }
}

/// The skin sites on the hedge's outside: a site well inside a neighbouring
/// crown's skin would be hidden by that crown's own leaves, so its share
/// goes to the sites that show (where the crowns meet, the wall closes).
fn outside(b: &Build, sites: Vec<Site>) -> Vec<Site> {
    let crowns: Vec<Crown> = b.bushes.iter().map(|x| x.crown).collect();
    sites.into_iter().filter(|st| crowns.iter().enumerate().all(|(i, c)| i == st.bush || c.boxq(st.p) > 0.9)).collect()
}

/// One leaf-spray card at `at` facing `nf` (the foliage paint's cut-out:
/// four short shoots of broad toothed leaves, uv row 2), `sz` across, its
/// light normal `ln` bent out at its corners so it shades as a small mound.
#[allow(clippy::too_many_arguments)]
fn card(l: &mut Layer, at: V3, nf: V3, sz: f32, ln: V3, cell: f32, s: u32, k: u32) {
    let g = add(mul(UP, 0.6), mul(jitter(s, k, 30), 0.8));
    let mut vup = sub(g, mul(nf, dot(g, nf)));
    if length(vup) < 1e-3 {
        vup = perp(nf);
    }
    let vup = normalize(vup);
    let right = cross(vup, nf);
    let half = mul(right, sz * 0.5);
    let top = mul(vup, sz);
    let base = sub(at, mul(vup, sz * 0.5));
    let corners = [sub(base, half), add(base, half), add(add(base, half), top), add(sub(base, half), top)];
    let uvs = [[cell, 3.0], [cell + 1.0, 3.0], [cell + 1.0, 2.0], [cell, 2.0]];
    let b0 = l.m.vertices.len() as u32;
    for (p, uv) in corners.iter().zip(uvs) {
        let cn = normalize(add(ln, mul(normalize(sub(*p, at)), 0.45)));
        l.vert(*p, cn, uv);
    }
    l.tri(b0, b0 + 1, b0 + 2, nf);
    l.tri(b0, b0 + 2, b0 + 3, nf);
}

/// The hedge's leafy mass: `total` spray cards over the skin sites (just
/// under the 3D sprays, facing out of the crown, each its own way) and
/// `inner` more through each crown's depth, darker, so the hedge is leaves
/// all the way in and the backdrop never shows through it. Each card is a
/// spray of some twenty leaves about as long as the shrub's own.
fn grow_cards(b: &mut Build, sites: &[Site], total: f32, inner: f32) {
    let sum: f32 = sites.iter().map(|x| x.w).sum();
    if sum <= 0.0 {
        return;
    }
    for (layer, amount) in [(0u32, total), (1, inner)] {
        let k = amount / sum;
        for (i, st) in sites.iter().enumerate() {
            let Some(&bush) = b.bushes.get(st.bush) else { continue };
            let s = bush.s ^ (0x6c + layer);
            let i = i as u32;
            let want = st.w * k;
            let n = want.floor() as u32 + u32::from(sh::rnd(s, i, 1) < want.fract());
            let cr = bush.crown;
            for m in 0..n {
                let kk = i.wrapping_mul(7).wrapping_add(m);
                // Skin cards just under the skin, sunk deeper in the gaps
                // between clumps (so the gaps are recessed and shaded);
                // inner ones part way to the crown's middle, above the open
                // lower part where the stems show (never below it).
                let gap = 1.0 - mass(st.p);
                let sink = if layer == 0 { sh::range(s, kk, 2, 0.0, 0.12) + 0.1 * gap } else { sh::range(s, kk, 2, 0.25, 0.55) };
                let mut at = add(cr.c, mul(sub(st.p, cr.c), 1.0 - sink));
                at = add(at, mul(jitter(s, kk, 3), bush.leaf * 0.9));
                // (Behind the vase's stems, on its far half, inner leaves
                // reach lower, so the stems stand against dark leaves
                // rather than the backdrop.)
                let floor = if layer == 0 { 0.08 } else if cr.vase > 0.0 { if at[2] < cr.c[2] { 0.2 } else { 0.45 } } else { 0.18 };
                at[1] = at[1].max(bush.foot + bush.h * floor);
                let out = cr.out(at);
                let nf = normalize(add(mul(out, 0.6), mul(jitter(s, kk, 6), 0.75)));
                let sz = bush.leaf * 4.1 * sh::range(s, kk, 9, 0.8, 1.15);
                // The cards stop short of the crown's top, so the top line is
                // the open 3D sprays and upright shoots standing over them,
                // ragged with the backdrop between them, not a solid dome.
                at[1] = at[1].min(cr.c[1] + cr.e[1] * 0.8 - sz * 0.3);
                // Light normal: the crown's outside; deep cards turn theirs
                // down, so the hedge is lit on its outside and darker inside.
                let deep = if layer == 0 { 0.12 * gap } else { 0.16 };
                let ln = normalize(add(mul(add(mul(cr.lit(at), 0.8), mul(nf, 0.2)), 1.0 - deep), mul(UP, -deep)));
                b.card_n = b.card_n.wrapping_add(1);
                let cell = (b.card_n % 211) as f32;
                // Inside and in the pockets the cards see only the shade's
                // light (and a sun fleck now and then), so they take the
                // lighter greens: in shade they read as deep green you can
                // still see leaves in, not near-black (round 5).
                let tn = if layer == 1 { 1 + usize::from(sh::rnd(s, kk, 12) < 0.5) } else if gap > 0.6 { 2 } else { tone(&cr, at, s, kk) };
                card(&mut b.cards[tn], at, nf, sz, ln, cell, s, kk);
            }
        }
    }
}

/// Spread `total` leaf sprays over the shell sites, each site taking its
/// share by weight: each a shoot out of the crown with five to seven leaves
/// alternate along it and one at its tip, laid flat to face out and up, so
/// the hedge's skin is layered sprays of broad leaves.
fn grow_sprays(b: &mut Build, sites: Vec<Site>, total: f32) {
    let sum: f32 = sites.iter().map(|x| x.w).sum();
    if sum <= 0.0 {
        return;
    }
    let k = total / sum;
    for (i, st) in sites.iter().enumerate() {
        let Some(&bush) = b.bushes.get(st.bush) else { continue };
        let i = i as u32;
        if sh::rnd(bush.s ^ 0x5b, i, 1) >= st.w * k {
            continue;
        }
        let s = bush.s ^ 0x5c;
        let cr = bush.crown;
        let out = cr.out(st.p);
        let len = sh::range(s, i, 2, 0.14, 0.24) * (bush.leaf / 0.11);
        let sd = st.tg;
        let base = sub(st.p, mul(sd, len * 0.45));
        // The spray's face: out of the crown and up, turned a little.
        let f = normalize(add(add(mul(out, 0.75), mul(UP, 0.65)), mul(jitter(s, i, 3), 0.45)));
        let mut side = cross(f, sd);
        if length(side) < 1e-3 {
            side = perp(sd);
        }
        let side = normalize(side);
        // Three or four simple leaves alternate along the shoot and one at
        // its tip, each at its own angle off the shoot and its own tilt, so
        // a spray never reads as one compound (ash or rose) leaf.
        let nl = 3 + (sh::rnd(s, i, 6) * 1.99) as u32;
        for j in 0..=nl {
            let tip = j == nl;
            let t = if tip { 1.0 } else { 0.16 + 0.8 * (j as f32 + sh::range(s, i * 8 + j, 18, -0.2, 0.2)) / nl as f32 };
            let p = add(base, mul(sd, len * t));
            let sg = if (j + i).is_multiple_of(2) { 1.0 } else { -1.0 };
            let spread = sh::range(s, i * 8 + j, 19, 0.45, 1.35);
            let d = if tip { normalize(add(sd, mul(jitter(s, i * 8 + j, 7), 0.3))) } else { normalize(add(add(mul(sd, 0.5), mul(side, spread * sg)), mul(jitter(s, i * 8 + j, 7), 0.35))) };
            let ff = normalize(add(f, mul(jitter(s, i * 8 + j, 11), 0.45)));
            let ln = bush.leaf * st.size * sh::range(s, i * 8 + j, 14, 0.85, 1.15) * (1.08 - 0.35 * t);
            let cell = b.cell();
            let tn = tone(&cr, p, s, i * 8 + j);
            let bl = Blade {
                len: ln,
                w: ln * sh::range(s, i * 8 + j, 15, 0.52, 0.64),
                fold: sh::range(s, i * 8 + j, 16, 0.1, 0.35),
                curl: sh::range(s, i * 8 + j, 17, 0.02, 0.22),
                out: cr.lit(p),
                bend: 0.5,
                cell,
                both: false,
            };
            leaf(&mut b.leaves[tn], p, d, ff, bl);
        }
    }
}

/// How much leaf a shrub carries at `p`: none right at its foot, full from
/// about a quarter of a metre up (a field hedge is leafy to the ground).
fn low(bush: &Bush, p: V3) -> f32 {
    noise::smoothstep(0.03, 0.11, (p[1] - bush.foot) / bush.h.max(0.1))
}

/// Spread the hedge's leaves over its sites: `total` in all, each site
/// taking its share by weight (a site may hold two or three).
fn grow_leaves(b: &mut Build, sites: Vec<Site>, total: f32) {
    let sum: f32 = sites.iter().map(|x| x.w).sum();
    if sum <= 0.0 {
        return;
    }
    let k = total / sum;
    for (i, st) in sites.iter().enumerate() {
        let Some(&bush) = b.bushes.get(st.bush) else { continue };
        let i = i as u32;
        let want = st.w * k;
        let n = want.floor() as u32 + u32::from(sh::rnd(bush.s, i, 60) < want.fract());
        let cr = bush.crown;
        for m in 0..n {
            let s = bush.s ^ 0x4c;
            let kk = i.wrapping_mul(5).wrapping_add(m);
            let az = st.az + m as f32 * 2.1;
            let (p1, p2) = (perp(st.tg), cross(st.tg, perp(st.tg)));
            let radial = add(mul(p1, az.cos()), mul(p2, az.sin()));
            let out = cr.out(st.p);
            let d = normalize(add(add(mul(st.tg, st.fwd), mul(radial, 0.8)), add(mul(out, 0.25), mul(jitter(s, kk, 41), 0.3))));
            let f = normalize(add(add(mul(UP, 0.9), mul(out, 0.6)), mul(jitter(s, kk, 44), 0.55)));
            let ln = bush.leaf * st.size * sh::range(s, kk, 47, 0.75, 1.2);
            let base = add(st.p, mul(radial, 0.006));
            let cell = b.cell();
            let t = tone(&cr, st.p, s, kk);
            let bl = Blade {
                len: ln,
                w: ln * sh::range(s, kk, 48, 0.48, 0.6),
                fold: sh::range(s, kk, 49, 0.1, 0.4),
                curl: sh::range(s, kk, 50, 0.0, 0.25),
                out: cr.lit(st.p),
                bend: 0.55,
                cell,
                both: false,
            };
            leaf(&mut b.leaves[t], base, d, f, bl);
        }
    }
}

/// A tussock of long grass at `p` (x, z): `n` blades up to `h` tall,
/// arching out, `heads` of them nodding seed heads; `dry` the share of
/// straw-coloured blades.
#[allow(clippy::too_many_arguments)]
fn tussock(b: &mut Build, g: &Strip, p: [f32; 2], h: f32, n: u32, heads: u32, dry: f32, s: u32) {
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
        let segs = if h < 0.3 { 2 } else { 3 };
        let path: Vec<V3> = (0..=segs)
            .map(|k| {
                let t = k as f32 / segs as f32;
                add(add(foot, mul(up, t * hh)), add(mul(out, arch * t * t), [0.0, -arch * 0.55 * t * t * t, 0.0]))
            })
            .collect();
        let w = sh::range(s, i, 7, 0.006, 0.012);
        let across = cross(out, UP);
        let twist = normalize(add(across, mul(out, sh::range(s, i, 8, -0.6, 0.6))));
        let tn = if sh::rnd(s, i, 9) < dry { 2 } else if sh::rnd(s, i, 10) < 0.35 { 1 } else { 0 };
        let cell = b.cell();
        // One side, turned out from the hedge's middle line (the side it is
        // seen from: the hedge hides the rest); the GPU draws the other.
        let toward = normalize([out[0] * 0.3, 0.25, if p[1] >= 0.0 { 1.0 } else { -1.0 }]);
        ribbon_to(&mut b.grass[tn], &path, &|t| w * (1.0 - 0.92 * t), twist, cell, Some(toward));
    }
    for j in 0..heads {
        seed_head(b, base, h * sh::range(s, j + 100, 1, 1.05, 1.35), s.wrapping_add(j * 131 + 7));
    }
}

/// A grass stalk `h` tall from `base` with a nodding, feathery seed head.
fn seed_head(b: &mut Build, base: V3, h: f32, s: u32) {
    let a = sh::rnd(s, 0, 1) * sh::TAU;
    let out = [a.cos(), 0.0, a.sin()];
    let lean = sh::range(s, 0, 2, 0.08, 0.35);
    let up = normalize(add(mul(UP, lean.cos()), mul(out, lean.sin())));
    let nod = h * sh::range(s, 0, 3, 0.06, 0.18);
    let path: Vec<V3> = (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0;
            add(add(base, mul(up, t * h)), add(mul(out, nod * t * t * t), [0.0, -nod * 0.6 * t.powi(4), 0.0]))
        })
        .collect();
    let cell = b.cell();
    ribbon(&mut b.seeds, &path, &|_| 0.003, cross(out, UP), cell);
    // Spikelets along the top fifth, on short branches turned up and out.
    let n = 14;
    for k in 0..n {
        let t = 0.8 + 0.2 * k as f32 / n as f32;
        let (p, tg) = along(&path, t);
        let az = k as f32 * 2.399_963 + sh::rnd(s, k, 4);
        let (p1, p2) = (perp(tg), cross(tg, perp(tg)));
        let radial = add(mul(p1, az.cos()), mul(p2, az.sin()));
        let d = normalize(add(mul(tg, 0.85), mul(radial, 0.55 * (1.0 - 0.5 * (t - 0.8) / 0.2))));
        let ln = h * 0.035 * sh::range(s, k, 5, 0.7, 1.2) * (1.15 - 0.6 * (t - 0.8) / 0.2);
        let cell = b.cell();
        let bl = Blade { len: ln, w: ln * 0.28, fold: 0.0, curl: 0.0, out: UP, bend: 0.5, cell, both: false };
        leaf(&mut b.seeds, add(p, mul(radial, 0.004)), d, radial, bl);
    }
}

/// A low pinnate herb at `p`: `n` leaves, each a stalk arching out with two
/// or three pairs of leaflets and one at its end.
fn herb(b: &mut Build, g: &Strip, p: [f32; 2], size: f32, n: u32, s: u32) {
    let base = g.at(p[0], p[1]);
    let t = if sh::rnd(s, 0, 1) < 0.35 { 1 } else { 0 };
    for i in 0..n {
        let a = i as f32 / n as f32 * sh::TAU + sh::range(s, i, 2, -0.5, 0.5);
        let out = [a.cos(), 0.0, a.sin()];
        let side = cross(UP, out);
        let ln = size * sh::range(s, i, 3, 0.7, 1.1);
        let rise = sh::range(s, i, 4, 0.45, 0.95);
        let path: Vec<V3> = (0..=3)
            .map(|k| {
                let u = k as f32 / 3.0;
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
                let bl = Blade { len: ll * (1.0 - 0.2 * u), w: ll * 0.5, fold: 0.25, curl: 0.12, out: UP, bend: 0.35, cell, both: false };
                leaf(&mut b.herbs[t], q, d, f, bl);
            }
        }
        let (q, tg) = along(&path, 1.0);
        let cell = b.cell();
        let bl = Blade { len: ll * 1.15, w: ll * 0.55, fold: 0.25, curl: 0.12, out: UP, bend: 0.35, cell, both: false };
        leaf(&mut b.herbs[t], q, tg, normalize(add(UP, mul(jitter(s, i, 13), 0.3))), bl);
    }
}

/// A small kite (two triangles) from `base` along `d`, its face towards `f`:
/// a floret of a flower head, too small for a leaf's outline to show.
fn kite(l: &mut Layer, base: V3, d: V3, f: V3, len: f32, w: f32, cell: f32) {
    let d = normalize(d);
    let mut f = sub(f, mul(d, dot(f, d)));
    if length(f) < 1e-4 {
        f = perp(d);
    }
    let f = normalize(f);
    let side = normalize(cross(d, f));
    let n = normalize(add(f, mul(UP, 0.6)));
    let b0 = l.m.vertices.len() as u32;
    l.vert(base, n, [0.5, 1.0 + cell]);
    l.vert(add(add(base, mul(d, len * 0.45)), mul(side, -w * 0.5)), n, [0.0, 0.55 + cell]);
    l.vert(add(add(base, mul(d, len * 0.45)), mul(side, w * 0.5)), n, [1.0, 0.55 + cell]);
    l.vert(add(base, mul(d, len)), n, [0.5, cell]);
    l.tri(b0, b0 + 2, b0 + 1, f);
    l.tri(b0 + 1, b0 + 2, b0 + 3, f);
}

/// Cow parsley at `p`: a stalk `h` tall, a few leaves at its foot, a lacy
/// white head (8 to 10 cm across, as the reference's big heads) at its top
/// and one or two smaller heads on side branches below it.
fn umbel(b: &mut Build, g: &Strip, p: [f32; 2], h: f32, s: u32) {
    let base = g.at(p[0], p[1]);
    let a = sh::rnd(s, 0, 1) * sh::TAU;
    let lean = [a.cos() * 0.12, 0.0, a.sin() * 0.12];
    let path: Vec<V3> = (0..=4).map(|k| { let t = k as f32 / 4.0; add(base, add(mul(UP, t * h), mul(lean, t * t * h))) }).collect();
    let cell = b.cell();
    ribbon(&mut b.herbs[0], &path, &|t| 0.005 * (1.0 - 0.4 * t), [a.sin(), 0.0, -a.cos()], cell);
    herb(b, g, p, h * 0.32, 2 + (sh::rnd(s, 0, 2) * 2.0) as u32, s ^ 0x77);
    let top = path.last().copied().unwrap_or(base);
    umbel_head(b, top, sh::range(s, 0, 4, 0.04, 0.05), s);
    // Side branches from the upper stalk, each with a smaller head a little
    // lower than the main one, leaning out.
    let sides = 1 + u32::from(sh::rnd(s, 0, 5) < 0.45);
    for j in 0..sides {
        let (q, _) = along(&path, sh::range(s, j, 6, 0.55, 0.75));
        let az = a + sh::TAU * (0.3 + 0.4 * j as f32) + sh::range(s, j, 7, -0.4, 0.4);
        let dir = normalize([az.cos() * 0.55, 1.0, az.sin() * 0.55]);
        let ln = h * sh::range(s, j, 8, 0.2, 0.32);
        let end = add(q, mul(dir, ln));
        let cell = b.cell();
        ribbon(&mut b.herbs[0], &[q, add(q, mul(dir, ln * 0.5)), end], &|_| 0.0028, perp(dir), cell);
        umbel_head(b, end, sh::range(s, j, 9, 0.028, 0.036), s.wrapping_add(j * 313 + 11));
    }
}

/// A cow parsley head at `top`, `wide` its radius: umbellets on rays
/// filling a gently domed disc (the inner ones higher), each umbellet a
/// round tuft (some 2 cm) of eight or nine tiny florets facing out of it, so the
/// head reads as a lacy white cushion from the side (round 4's florets on a
/// ring of rays drew a flat white line).
fn umbel_head(b: &mut Build, top: V3, wide: f32, s: u32) {
    // Fewer rays and florets on the small side heads (the triangle budget).
    let big = wide > 0.038;
    let rays = if big { 10 + (sh::rnd(s, 0, 3) * 5.0) as u32 } else { 7 + (sh::rnd(s, 0, 3) * 3.0) as u32 };
    let tuft = (wide / 0.045).sqrt();
    for k in 0..rays {
        let az = k as f32 / rays as f32 * sh::TAU + sh::rnd(s, k, 5) * 0.5;
        let out = [az.cos(), 0.0, az.sin()];
        let f = sh::range(s, k, 6, 0.3, 1.0).sqrt();
        let r = wide * f;
        let rise = wide * (0.55 + 0.45 * (1.0 - f * f)) * sh::range(s, k, 7, 0.85, 1.1);
        let end = add(top, [out[0] * r, rise, out[2] * r]);
        let mid = add(top, [out[0] * r * 0.4, rise * 0.7, out[2] * r * 0.4]);
        let cell = b.cell();
        ribbon(&mut b.herbs[0], &[top, mid, end], &|_| 0.0015, cross(out, UP), cell);
        let nf = if big { 9u32 } else { 8 };
        for j in 0..nf {
            let fa = j as f32 / nf as f32 * sh::TAU + sh::rnd(s, k * 16 + j, 8);
            let el = sh::range(s, k * 16 + j, 10, -0.45, 1.3);
            let d = [fa.cos() * el.cos(), el.sin(), fa.sin() * el.cos()];
            let ln = 0.0145 * tuft * sh::range(s, k * 16 + j, 9, 0.8, 1.25);
            let cell = b.cell();
            kite(&mut b.white, add(end, mul(d, 0.009 * tuft)), perp(d), d, ln, ln * 0.95, cell);
        }
    }
}

/// A broad-leaved herb at `p` (nettle, dock and the like at the hedge's
/// foot): a stalk `h` tall with pairs of broad, drooping, pointed leaves,
/// each pair turned a quarter from the last, larger towards the ground.
fn nettle(b: &mut Build, g: &Strip, p: [f32; 2], h: f32, s: u32) {
    let base = g.at(p[0], p[1]);
    let a = sh::rnd(s, 0, 1) * sh::TAU;
    let lean = [a.cos() * 0.18, 0.0, a.sin() * 0.18];
    let path: Vec<V3> = (0..=3).map(|k| { let t = k as f32 / 3.0; add(base, add(mul(UP, t * h), mul(lean, t * t * h))) }).collect();
    let t = if sh::rnd(s, 0, 2) < 0.5 { 1 } else { 0 };
    let cell = b.cell();
    ribbon(&mut b.herbs[t], &path, &|_| 0.004, [a.sin(), 0.0, -a.cos()], cell);
    let pairs = 3 + (sh::rnd(s, 0, 3) * 1.99) as u32;
    for k in 0..pairs {
        let u = 0.2 + 0.75 * k as f32 / pairs as f32;
        let (q, tg) = along(&path, u);
        let turn = a + k as f32 * sh::PI * 0.5 + sh::rnd(s, k, 4) * 0.4;
        let size = sh::range(s, k, 5, 0.12, 0.19) * (1.15 - 0.5 * u);
        for sg in [1.0f32, -1.0] {
            let radial = [turn.cos() * sg, 0.0, turn.sin() * sg];
            let d = normalize(add(add(mul(radial, 0.9), mul(tg, 0.25)), [0.0, -0.15, 0.0]));
            let f = normalize(add(mul(UP, 0.85), mul(radial, 0.25)));
            let cell = b.cell();
            let bl = Blade { len: size, w: size * 0.62, fold: 0.2, curl: 0.22, out: UP, bend: 0.35, cell, both: false };
            leaf(&mut b.herbs[t], add(q, mul(radial, 0.004)), d, f, bl);
        }
    }
    let (q, tg) = along(&path, 1.0);
    let cell = b.cell();
    let bl = Blade { len: 0.05, w: 0.028, fold: 0.25, curl: 0.1, out: UP, bend: 0.35, cell, both: false };
    leaf(&mut b.herbs[t], q, tg, normalize(add(UP, mul(jitter(s, 9, 6), 0.3))), bl);
}

/// A buttercup at `p` on a stalk `h` tall: five yellow cupped petals.
fn buttercup(b: &mut Build, g: &Strip, p: [f32; 2], h: f32, s: u32) {
    let base = g.at(p[0], p[1]);
    let a = sh::rnd(s, 0, 1) * sh::TAU;
    let lean = [a.cos() * 0.12, 0.0, a.sin() * 0.12];
    let path: Vec<V3> = (0..=3).map(|k| { let t = k as f32 / 3.0; add(base, add(mul(UP, t * h), mul(lean, t * t * h))) }).collect();
    let cell = b.cell();
    ribbon(&mut b.herbs[0], &path, &|_| 0.0025, [1.0, 0.0, 0.0], cell);
    let top = path.last().copied().unwrap_or(base);
    for k in 0..5u32 {
        let az = k as f32 / 5.0 * sh::TAU + sh::rnd(s, k, 2) * 0.2;
        let out = [az.cos(), 0.0, az.sin()];
        let d = normalize(add(mul(out, 0.55f32.cos()), mul(UP, 0.55f32.sin() + sh::range(s, k, 3, -0.1, 0.1))));
        let f = normalize(sub(UP, mul(d, dot(UP, d))));
        let cell = b.cell();
        let bl = Blade { len: 0.018 * sh::range(s, k, 4, 0.85, 1.1), w: 0.016, fold: 0.15, curl: 0.05, out: UP, bend: 0.5, cell, both: false };
        leaf(&mut b.yellow, add(top, mul(out, 0.003)), d, f, bl);
    }
    let mut eye = sh::icosphere(0);
    for v in &mut eye.vertices {
        *v = [top[0] + v[0] * 0.0045, top[1] + 0.002 + v[1] * 0.0025, top[2] + v[2] * 0.0045, v[3], v[4], v[5]];
    }
    merge(&mut b.eye, &eye);
}

/// A stone `size` across, half sunk in the bank at `p`.
fn stone(m: &mut Mesh, g: &Strip, p: [f32; 2], size: V3, facets: bool, s: u32) {
    let r = sh::rock(size, s, if facets { 0.7 } else { 0.55 }, facets);
    let at = g.at(p[0], p[1]);
    let sink = if size[0] < 0.2 { 0.2 } else { 0.38 };
    let placed = sh::place(&r, 1.0, sh::rnd(s, 0, 1) * sh::TAU, 0.0, [at[0], at[1] - size[1] * sink, at[2]]);
    merge(m, &placed);
}

/// The library asset.
pub fn make(v: &Values, s: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let l = v.f("length").max(1.0);
    let h = v.f("height").max(0.4);
    let w = v.f("width").max(0.3);
    let under = v.f("undergrowth").clamp(0.0, 1.0);
    let mut b = Build::default();
    // A thin line of soil, barely above the floor and mostly hidden.
    let g = Strip { rx: l * 0.5 + 0.08, rz: w * 0.5 + 0.04, h: if under > 0.0 { 0.012 } else { 0.0 }, s };
    // Broad leaves (hazel, hornbeam, wild cherry: some 12 to 16 cm).
    let leaf_len = 0.15 * (h / HEIGHT).sqrt();
    // The shrubs along the row, about 1.6 m apart, the first (at -x, the
    // reference's near end) taller, upright and vase-shaped: narrow over its
    // stems, broad at its top; their crowns overlap into one wall.
    let n = (l / 1.6).round().max(1.0) as u32;
    let gap = l / n as f32;
    for i in 0..n {
        let si = s.wrapping_add(i.wrapping_mul(104_729));
        let x = -l * 0.5 + (i as f32 + 0.5) * gap + sh::range(si, 0, 1, -0.12, 0.12) * gap - if i == 0 && n > 2 { 0.06 * gap } else { 0.0 };
        let z = sh::range(si, 0, 2, -0.06, 0.06) * w;
        let first = i == 0 && n > 2;
        let hi = h * if first { 1.08 } else { sh::range(si, 0, 3, 0.9, 1.0) };
        let wide = gap * if first { 1.22 } else { sh::range(si, 0, 4, 1.65, 1.85) };
        let stems = if first { 5 } else { 5 + (sh::rnd(si, 0, 5) * 3.0) as u32 };
        let vase = if first { 1.0 } else { 0.0 };
        shrub(&mut b, g.at(x, z), hi, wide, w * sh::range(si, 0, 6, 0.95, 1.08), stems, leaf_len * if first { 1.12 } else { 1.0 }, vase, d, si);
    }
    let scale = d * (l * h / (LENGTH * HEIGHT)).max(0.05);
    let sites = std::mem::take(&mut b.sites);
    grow_leaves(&mut b, sites, LEAVES * scale);
    let shell = std::mem::take(&mut b.shell);
    let shell = outside(&b, shell);
    grow_cards(&mut b, &shell, CARDS * scale, INNER * scale);
    grow_sprays(&mut b, shell, SPRAYS * scale);
    if under > 0.0 {
        (b.litter, b.soil) = g.cover(&g.mesh(d));
        let thin = |x: f32| (x * under * d).round().max(0.0) as u32;
        let per = l / LENGTH;
        // Tussocks round the stems' feet and along both sides.
        let nt = 60.0 * per;
        for i in 0..thin(nt) {
            let x = (-0.5 + (i as f32 + sh::rnd(s, i, 100)) / nt.max(1.0)) * l;
            let z = if sh::rnd(s, i, 105) < 0.62 { sh::range(s, i, 101, 0.12, 0.52) } else { sh::range(s, i, 101, -0.48, 0.1) } * w;
            let hh = sh::range(s, i, 102, 0.35, 0.85) * (h / HEIGHT).sqrt();
            tussock(&mut b, &g, [x, z], hh, (sh::range(s, i, 103, 22.0, 34.0) * d).round() as u32, (sh::rnd(s, i, 104) * 1.6 * under) as u32, 0.12, s.wrapping_add(1000 + i * 97));
        }
        // Broad-leaved herbs (nettle, dock) along the foot, hiding the soil,
        // and under the hedge's middle and back, so what shows under its
        // lowest leaves is dark herbage, not the backdrop.
        let nn = 84.0 * per;
        for i in 0..thin(nn) {
            let x = (-0.5 + (i as f32 + sh::range(s, i, 170, 0.1, 0.9)) / nn.max(1.0)) * l;
            let z = if sh::rnd(s, i, 171) < 0.58 { sh::range(s, i, 172, 0.3, 0.6) } else { sh::range(s, i, 172, -0.46, 0.18) } * w;
            nettle(&mut b, &g, [x, z], sh::range(s, i, 173, 0.24, 0.52), s.wrapping_add(8000 + i * 43));
        }
        // Around the near shrub's open foot: tall grass and nettles, so
        // under its vase the eye meets herbage, not the backdrop.
        if let Some(first) = b.bushes.first().map(|x| x.crown).filter(|c| c.vase > 0.0) {
            for i in 0..thin(14.0) {
                let x = first.c[0] + sh::range(s, i, 180, -0.75, 0.75) * first.e[0];
                let z = sh::range(s, i, 181, -0.45, 0.4) * w;
                if i % 2 == 0 {
                    tussock(&mut b, &g, [x, z], sh::range(s, i, 182, 0.45, 0.85) * (h / HEIGHT).sqrt(), (sh::range(s, i, 183, 24.0, 34.0) * d).round() as u32, 1, 0.12, s.wrapping_add(9000 + i * 37));
                } else {
                    nettle(&mut b, &g, [x, z], sh::range(s, i, 184, 0.35, 0.6), s.wrapping_add(9500 + i * 41));
                }
            }
        }
        // Cow parsley along the front (23 to 8 m), a few at the back, its
        // heads standing in front of the hedge's open lower part.
        let nu = 27.0 * per;
        for i in 0..thin(nu) {
            let x = (-0.5 + (i as f32 + sh::range(s, i, 110, 0.1, 0.9)) / nu.max(1.0)) * l;
            let z = if sh::rnd(s, i, 111) < 0.86 { sh::range(s, i, 112, 0.46, 0.62) } else { sh::range(s, i, 112, -0.5, -0.2) } * w;
            umbel(&mut b, &g, [x, z], sh::range(s, i, 113, 0.4, 0.8), s.wrapping_add(1500 + i * 71));
        }
        // Low herbs over the bank.
        for i in 0..thin(28.0 * per) {
            let x = sh::range(s, i, 120, -0.5, 0.5) * l;
            let z = sh::range(s, i, 121, -0.3, 0.56) * w;
            herb(&mut b, &g, [x, z], sh::range(s, i, 122, 0.18, 0.36), 3 + (sh::rnd(s, i, 123) * 3.0) as u32, s.wrapping_add(2000 + i * 61));
        }
        // A few small yellow flowers in front.
        for i in 0..thin(40.0 * per) {
            let x = sh::range(s, i, 130, -0.5, 0.5) * l;
            let z = sh::range(s, i, 131, 0.32, 0.58) * w;
            buttercup(&mut b, &g, [x, z], sh::range(s, i, 132, 0.14, 0.32), s.wrapping_add(3500 + i * 17));
        }
        // Short tufts over the bank, thinner along its front edge.
        for i in 0..thin(30.0 * per) {
            let x = sh::range(s, i, 140, -0.5, 0.5) * l;
            let z = sh::range(s, i, 141, -0.5, 0.55) * w;
            if g.q(x, z) > 0.85 && sh::rnd(s, i, 142) < 0.6 {
                continue;
            }
            tussock(&mut b, &g, [x, z], sh::range(s, i, 143, 0.08, 0.22), (8.0 * d).round().max(3.0) as u32, 0, 0.1, s.wrapping_add(5000 + i * 31));
        }
        // Pale stones and pebbles along the front edge, a few on the bank.
        let mut rocks = Mesh::default();
        for i in 0..thin(2.0 * per) {
            let x = sh::range(s, i, 150, -0.45, 0.45) * l;
            let z = g.half(x, 1.0) * sh::range(s, i, 151, 0.55, 0.85);
            let sz = sh::range(s, i, 152, 0.07, 0.12);
            stone(&mut rocks, &g, [x, z], [sz, sz * 0.6, sz * 0.85], false, s.wrapping_add(6000 + i * 7));
        }
        b.rocks = rocks;
        let mut cm = Mesh::default();
        for i in 0..thin(26.0 * per) {
            let x = sh::range(s, i, 160, -0.5, 0.5) * l;
            let side = if i % 4 == 0 { -1.0 } else { 1.0 };
            let z = side * g.half(x, side) * sh::range(s, i, 161, 0.72, 1.02);
            let sz = sh::range(s, i, 162, 0.015, 0.045);
            stone(&mut cm, &g, [x, z], [sz, sz * 0.6, sz * 0.85], true, s.wrapping_add(7000 + i * 3));
        }
        b.crumbs = cm;
    }
    parts(b, v, s)
}

/// The leaf paint: the catalogue's oak leaf as single blades (variant 0, no
/// cut), back-lit, veined, in colour `c` with a lighter, yellower
/// back-light; `veins`, `gloss` and `dry` (the tip's brown) by part. The
/// veins are a soft, slightly lighter midrib and faint side veins, the gloss
/// low enough that no leaf flashes white.
fn foliage(c: V3, veins: f32, gloss: f32, dry: f32, s: u32) -> Surface {
    sp::LEAF_OAK
        .set_colour(0, c)
        .set_colour(1, mul3(c, [1.25, 1.2, 0.95]))
        .set_colour(2, mul3(c, [1.6, 1.55, 1.1]))
        .variant(0)
        .extras(0b0011)
        .number(0, 0.7)
        .number(1, 0.45)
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
    // Dark inside, mid, sunlit and young: a deep emerald body (little red)
    // and fresh yellow-green lit leaves, not khaki (round 5's lit tones
    // carried too much red); the inside as green as the body, since only
    // the shade's light and the light through the leaves reach it.
    let leaf_tones = [mul3(c, [0.86, 0.84, 0.98]), mul3(c, [0.74, 0.7, 0.84]), mul3(c, [1.72, 1.5, 1.07]), mul3(c, [2.05, 1.78, 1.02])];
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
    // Along the strip's edges: dark soil showing between fallen leaves (the
    // foliage paint's litter with bare patches), matte, no sheen.
    push(
        b.soil,
        None,
        sp::LEAF_OAK
            .variant(6)
            .extras(0b100)
            .set_colour(0, [0.06, 0.043, 0.026])
            .set_colour(1, [0.085, 0.062, 0.036])
            .set_colour(2, [0.032, 0.025, 0.018])
            .number(0, 0.8)
            .number(1, 0.45)
            .number(3, 0.0)
            .number(5, 0.12)
            .number(6, 0.5)
            .number(7, 0.0)
            .seed(s ^ 0x51)
            .scale(1.0),
    );
    // The litter: the foliage paint's fallen leaves (variant 6, some 4 cm
    // across) in browns over dark soil, matte.
    push(
        b.litter,
        None,
        sp::LEAF_OAK
            .variant(6)
            .extras(0)
            .set_colour(0, [0.075, 0.052, 0.03])
            .set_colour(1, [0.11, 0.08, 0.045])
            .set_colour(2, [0.04, 0.03, 0.02])
            .number(0, 0.8)
            .number(1, 0.45)
            .number(3, 0.0)
            .number(5, 0.12)
            .number(6, 0.0)
            .number(7, 0.0)
            .seed(s ^ 0x56)
            .scale(1.0),
    );
    push(b.rocks, None, sp::ROCK_MOSSY_BOULDER.tint([0.24, 0.22, 0.19]).seed(s ^ 0x52).scale(0.25));
    push(b.crumbs, None, sp::ROCK_GRANITE_GREY.tint([0.34, 0.31, 0.26]).seed(s ^ 0x53).scale(0.15));
    // The stems' paint a little lighter than the raw colour (the soil
    // paint under it is dark), so the near shrub's grey-brown stems read
    // through its open lower half, not as black lines.
    push(b.wood, None, sp::GROUND_SOIL_FOREST_FLOOR.tint(mul(v.color("wood"), 1.45)).seed(s ^ 0x54).scale(0.25));
    // The leafy mass: spray cards of broad toothed leaves (the foliage
    // paint's cut-out, extras bit 3, uv row 2), back-lit, no painted veins
    // (each leaf is a few pixels across), by tone as the 3D leaves.
    // The hedge's leaves let more light through than the paint's default
    // (number 1: 0.25, was 0.45) in a deep green, so leaves turned from the
    // sun inside the mass read as deep green, not near-black (round 5).
    let through = |tc: V3| mul3(tc, [1.5, 1.6, 0.95]);
    for (i, (l, tc)) in b.cards.into_iter().zip(leaf_tones).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.0, 0.03, 0.0, s ^ (0x80 + i as u32)).extras(0b1001).number(1, 0.25).set_colour(2, through(tc)).cards());
    }
    for (i, (l, tc)) in b.leaves.into_iter().zip(leaf_tones).enumerate() {
        // Matte (round 5's waxy 0.38 laid a grey-blue sheen over the lit
        // faces); each leaf's light comes from its own shading along the
        // blade.
        push(l.m, Some(l.uv), foliage(tc, 0.22, 0.05, 0.04, s ^ (0x60 + i as u32)).number(1, 0.25).set_colour(2, through(tc)).cards());
    }
    for (i, (l, tc)) in b.herbs.into_iter().zip([[0.085, 0.135, 0.042], [0.06, 0.104, 0.042]]).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.3, 0.2, 0.03, s ^ (0x68 + i as u32)).cards());
    }
    for (i, (l, tc)) in b.grass.into_iter().zip([[0.056, 0.088, 0.032], [0.078, 0.094, 0.034], [0.13, 0.11, 0.058]]).enumerate() {
        push(l.m, Some(l.uv), foliage(tc, 0.2, 0.18, 0.0, s ^ (0x70 + i as u32)).number(1, 0.85).cards());
    }
    push(b.seeds.m, Some(b.seeds.uv), foliage([0.24, 0.19, 0.11], 0.1, 0.1, 0.15, s ^ 0x78).cards());
    push(b.white.m, Some(b.white.uv), foliage([0.78, 0.78, 0.72], 0.0, 0.1, 0.0, s ^ 0x79).cards());
    push(b.yellow.m, Some(b.yellow.uv), foliage([0.7, 0.48, 0.02], 0.05, 0.25, 0.0, s ^ 0x7a).cards());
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

    /// The hedge stays inside Evani.commons' object budget (100,000 at
    /// High) with room to spare, Low draws no more than High, every part's
    /// uvs match its vertices, it stands on the ground and reaches its
    /// height, and the bare hedge (a scatter) draws less.
    #[test]
    fn hedgerow_stays_in_budget_and_on_the_ground() {
        let reg = crate::registry();
        let Some(a) = reg.get("trees-hedgerows") else { return };
        let specs = evani_procedural::Registry::specs(a);
        let high = a.generate(&Values::defaults(&specs), 1, evani_procedural::REALISM);
        let low = a.generate(&Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier("low")), 1, evani_procedural::REALISM);
        let (th, tl) = (count(&high), count(&low));
        println!("trees-hedgerows: {th} triangles at High, {tl} at Low");
        assert!(th > 40_000 && th < 96_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        let Output::Parts(parts) = high else { panic!("parts expected") };
        // The leaf-spray cards (the foliage leaf with the cut-out bit) all
        // sit in uv row 2, where the cut draws broad toothed leaves (rows 0
        // and 1 are the oak's lobed sprays), and they carry the hedge.
        let sprays: Vec<_> = parts.iter().filter(|p| p.surface.as_ref().is_some_and(|s| s.block[0] == 20 && s.block[1] == 0 && s.block[2] & 0b1000 != 0)).collect();
        assert!(sprays.iter().map(|p| p.mesh.indices.len() / 3).sum::<usize>() > 4_000, "too few spray cards");
        assert!(sprays.iter().all(|p| p.uvs.iter().all(|uv| (2.0..=3.0).contains(&uv[1]))), "a spray card outside uv row 2");
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in &parts {
            assert!(p.uvs.is_empty() || p.uvs.len() == p.mesh.vertices.len(), "uvs don't match vertices");
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            for v in &p.mesh.vertices {
                lo = lo.min(v[1]);
                hi = hi.max(v[1]);
            }
        }
        assert!(lo > -0.4, "sunk to {lo}");
        assert!(hi > 1.8 && hi < 3.6, "top at {hi}");
        let mut bare = Values::defaults(&specs);
        bare.set("undergrowth", evani_procedural::Value::F32(0.0));
        let tb = count(&a.generate(&bare, 1, evani_procedural::REALISM));
        assert!(tb > 0 && tb < th, "bare hedge {tb}");
    }
}
