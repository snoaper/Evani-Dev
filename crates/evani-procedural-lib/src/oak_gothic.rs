// evani-block mod: feature = "trees-oak-trees"
//! Oak trees, Gothic Hand-Drawn (Evani.commons column 169, round 1,
//! 2026-12-04): the library's oak trees (`trees-oak-trees`) in art style
//! WK16, as their reference draws them: one great, ancient oak, its massive
//! trunk leaning and twisting out of a spread of snaking roots, forking
//! into long crooked limbs that carry a broad crown of big lobed leaves,
//! strands of moss hanging under the low limbs, seedlings and stones at its
//! foot, and two smaller oaks standing behind it.
//!
//! Built from its two blocks, never drawing them itself: the trunk, limbs
//! and roots wear the Gothic oak bark block's own paints
//! (`material:bark.oak`, [`crate::oak_bark_gothic`]: near-black furrows,
//! slate plate sides, pale plate tops) and the leaves the Gothic oak leaves
//! block's own (`material:leaf.oak`, [`crate::oak_leaves_gothic`]: its leaf
//! greys, its pale vein and its ink). The paints are read from the blocks'
//! own pieces, so the trees change when the blocks do; a block that is not
//! compiled in leaves its parts flat (the composition reports it missing).
//!
//! Everything is real geometry. The great oak's trunk is short pointed
//! flakes of bark standing proud of dark wood, in strips that wind round it
//! with its twist (the reference's ink furrows are the gaps between them);
//! roots and limbs are fluted into rope-like ridges, one flank pale and one
//! slate. A leaf is a lobed blade with its midrib and side veins standing
//! on it. The crown is laid out outline first: seven lobes, a clump of
//! leaves over every part of each and at every branch's end, each on a
//! twig from the nearest wood; a clump's leaves lie over a small dome like
//! shingles, their normals leaning to its axis, so it shades as one soft
//! mass (lit on top, dark below). The tones are the blocks' paints, picked
//! part by part by how the part faces the key light: this style's paints
//! hardly answer the scene's light, as a wash drawing's don't.
//!
//! The photoreal oak ([`crate::oak`]) is untouched: it is the asset in
//! every other style ([`Styled`]). The Gothic oak reads the asset's
//! `height`, `spread`, `leaves`, `gnarl` and `grove` (1, the default: the
//! reference's group, the great oak and two smaller ones behind; more: that
//! many oaks in all).
//!
//! Learned from (ideas only, written fresh): dgreenheck/ez-tree (a tree as
//! levels of tapered, gnarled, twisted sections with children from a start
//! fraction on), 80.lv's stylized vegetation article (leaf groups whose
//! normals point out of the group, so a crown shades in soft masses) and a
//! space-colonization write-up (branches grow toward where the crown's
//! volume still is empty: the crown's lobes are laid first and a twig
//! grows to each clump from the nearest wood).

use std::f32::consts::TAU;
use std::sync::OnceLock;

use evani_procedural::geo::Mesh;
use evani_procedural::noise::{hash, value3};
use evani_procedural::surface::{self, Surface, presets, srgb_to_linear};
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, REALISM, Values, shapes as sh};

type V3 = [f32; 3];

/// The art style this is the oak trees' version in (Gothic Hand-Drawn).
pub const GOTHIC: &str = "WK16";
const UP: V3 = [0.0, 1.0, 0.0];
/// The way to the studio's key light: plates and pads facing it are the
/// lighter tone.
const KEY: V3 = [0.37, 0.78, 0.5];
/// How many metres of bark one unit of the bark paint's pattern covers,
/// over the bark block's own piece: the tree is drawn at a larger scale
/// than the block's sample, so its pattern is laid larger.
const PATTERN: f32 = 6.0;
const GOLDEN: f32 = 2.399_963;

/// The oak trees in both their styles: Gothic Hand-Drawn here, every other
/// style the photoreal oak the asset was registered with.
pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[REALISM, GOTHIC]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC { FnAsset { make, ..self.0 }.generate(values, seed, style) } else { self.0.generate(values, seed, style) }
    }
}

// The paints, by part.
const FURROW: usize = 0;
const SIDE: usize = 1;
const PLATE: usize = 2;
const LIT: usize = 3;
const LICHEN: usize = 4;
const LEAF_PALE: usize = 5;
const LEAF_MID: usize = 6;
const LEAF_DIM: usize = 7;
const LEAF_DEEP: usize = 8;
const LEAF_INK: usize = 9;
const SOIL: usize = 10;
const ROCK: usize = 11;
const TONES: usize = 12;

/// Colour A (sRGB bytes) of the block paint each tone wears: the bark
/// block's furrow floor, plate side, plate top, stacked plate top and
/// lichen; the leaves block's pale vein, fleck, lit leaf, shaded leaf and
/// ink. Picked by colour, so a block's own part order never matters.
const WEARS: [[u8; 3]; 10] = [[46, 47, 52], [70, 72, 80], [140, 144, 156], [160, 164, 176], [168, 174, 188], [142, 144, 154], [112, 114, 124], [78, 79, 87], [44, 45, 53], [10, 10, 14]];

/// The paint of `list` whose colour A is nearest `srgb`.
fn nearest(list: &[Surface], srgb: [u8; 3]) -> Option<Surface> {
    let want = srgb.map(srgb_to_linear);
    let gap = |s: &Surface| {
        let a = s.base_rgb();
        (0..3).map(|k| (a[k] - want[k]).powi(2)).sum::<f32>()
    };
    list.iter().copied().min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

/// Every paint of the Gothic oak bark block's piece (its folded version at
/// its own seed); empty when the block isn't compiled in.
fn bark_paints() -> Vec<Surface> {
    #[cfg(feature = "material-bark-oak")]
    {
        crate::oak_bark_gothic::piece(crate::oak_bark_gothic::SEED, 0.25).into_iter().filter_map(|p| p.surface).collect()
    }
    #[cfg(not(feature = "material-bark-oak"))]
    {
        Vec::new()
    }
}

/// Every leaf paint of the Gothic oak leaves block's sprig (the blades and
/// their pen work, not its twig); empty when the block isn't compiled in.
fn leaf_paints() -> Vec<Surface> {
    #[cfg(feature = "material-leaves-oak")]
    {
        let row = crate::oak_leaves_gothic::LEAF_ROW.block[0];
        crate::oak_leaves_gothic::sprig(crate::oak_leaves_gothic::SEED, 0.2).into_iter().filter_map(|p| p.surface).filter(|s| s.block[0] == row).collect()
    }
    #[cfg(not(feature = "material-leaves-oak"))]
    {
        Vec::new()
    }
}

/// The blocks' paints by tone, read once (`None`: its block is missing).
fn worn() -> &'static [Option<Surface>; 10] {
    static WORN: OnceLock<[Option<Surface>; 10]> = OnceLock::new();
    WORN.get_or_init(|| {
        let (bark, leaf) = (bark_paints(), leaf_paints());
        std::array::from_fn(|i| if i < LEAF_PALE { nearest(&bark, WEARS[i]) } else { nearest(&leaf, WEARS[i]) })
    })
}

/// The Gothic oak bark block's paint for a trunk (its plates' tops): what
/// a `surface` link to `material:bark.oak` dresses in this style.
pub fn bark_surface() -> Option<Surface> {
    worn()[PLATE]
}

/// The Gothic oak leaves block's paint for a leaf: what a `surface` link
/// to `material:leaf.oak` dresses in this style.
pub fn leaf_surface() -> Option<Surface> {
    worn()[LEAF_DIM]
}

/// A matt wash in `rgb` for the earth and the stones (the Gothic boulders'
/// wash, column 194, copied so the module stands alone).
fn wash(rgb: V3, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.7, rgb[1] * 0.71, rgb[2] * 0.76])
        .set_colour(2, [rgb[0] * 1.4, rgb[1] * 1.42, rgb[2] * 1.45])
        .number(0, 0.9)
        .number(1, 0.45)
        .number(2, 0.35)
        .number(5, 0.3)
        .number(6, 0.45)
        .number(7, 0.1)
        .number(8, 0.6)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.6)
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(v: V3) -> V3 {
    let l = dot(v, v).sqrt();
    if l > 1e-9 { mul(v, 1.0 / l) } else { UP }
}

fn lerp3(a: V3, b: V3, k: f32) -> V3 {
    add(a, mul(sub(b, a), k))
}

/// `v` square to `t` (a unit vector), or any square to it.
fn square_to(v: V3, t: V3) -> V3 {
    let n = sub(v, mul(t, dot(v, t)));
    if dot(n, n) > 1e-8 { norm(n) } else { norm(cross(t, [t[1], t[2], t[0]])) }
}

/// Seeded numbers in [0, 1), one after another.
struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 = hash(self.0.wrapping_add(0x9e37_79b9));
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// One paint's triangles and the uv of each corner.
#[derive(Default)]
struct Bin {
    m: Mesh,
    uv: Vec<[f32; 2]>,
}

impl Bin {
    fn vert(&mut self, p: V3, n: V3, uv: [f32; 2]) -> u32 {
        self.m.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        self.uv.push(uv);
        (self.m.vertices.len() - 1) as u32
    }

    /// A triangle of these corners, wound to face the way their normals do.
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        let v = |i: u32| self.m.vertices.get(i as usize).copied().unwrap_or_default();
        let (va, vb, vc) = (v(a), v(b), v(c));
        let f = cross(sub([vb[0], vb[1], vb[2]], [va[0], va[1], va[2]]), sub([vc[0], vc[1], vc[2]], [va[0], va[1], va[2]]));
        if dot(f, f) < 1e-18 {
            return;
        }
        let n = [va[3] + vb[3] + vc[3], va[4] + vb[4] + vc[4], va[5] + vb[5] + vc[5]];
        self.m.indices.extend_from_slice(&if dot(f, n) < 0.0 { [a, c, b] } else { [a, b, c] });
    }

    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// A flat quad of four points facing `n`, its uv the points' own.
    fn face(&mut self, p: [V3; 4], n: V3, uv: [[f32; 2]; 4]) {
        let v: [u32; 4] = std::array::from_fn(|i| self.vert(p[i], n, uv[i]));
        self.quad(v[0], v[1], v[2], v[3]);
    }
}

type Bins = [Bin; TONES];

/// A limb's centre line: points with their radius, their frames (`n`, `b`
/// square to the way along) and how far along each is.
struct Limb {
    p: Vec<V3>,
    r: Vec<f32>,
    n: Vec<V3>,
    b: Vec<V3>,
    arc: Vec<f32>,
}

impl Limb {
    /// The smooth curve through `c` (x, y, z, radius), `steps` spans long.
    fn through(c: &[[f32; 4]], steps: usize) -> Limb {
        let last = c.len().saturating_sub(1).max(1);
        let at = |i: isize| c[(i.max(0) as usize).min(c.len() - 1)];
        let (mut p, mut r) = (Vec::with_capacity(steps + 1), Vec::with_capacity(steps + 1));
        for i in 0..=steps {
            let s = i as f32 / steps as f32 * last as f32;
            let k = (s.floor() as isize).min(last as isize - 1);
            let f = s - k as f32;
            let (a, b, cc, d) = (at(k - 1), at(k), at(k + 1), at(k + 2));
            let q: [f32; 4] = std::array::from_fn(|j| 0.5 * ((2.0 * b[j]) + (cc[j] - a[j]) * f + (2.0 * a[j] - 5.0 * b[j] + 4.0 * cc[j] - d[j]) * f * f + (3.0 * b[j] - a[j] - 3.0 * cc[j] + d[j]) * f * f * f));
            p.push([q[0], q[1], q[2]]);
            r.push(q[3].max(0.0005));
        }
        let mut arc = vec![0.0; p.len()];
        for i in 1..p.len() {
            let d = sub(p[i], p[i - 1]);
            arc[i] = arc[i - 1] + dot(d, d).sqrt();
        }
        let tan = |i: usize| norm(sub(p[(i + 1).min(p.len() - 1)], p[i.saturating_sub(1)]));
        let mut cur = square_to([0.0, 0.0, 1.0], tan(0));
        let (mut n, mut b) = (Vec::with_capacity(p.len()), Vec::with_capacity(p.len()));
        for i in 0..p.len() {
            let t = tan(i);
            cur = square_to(cur, t);
            n.push(cur);
            b.push(cross(t, cur));
        }
        Limb { p, r, n, b, arc }
    }

    fn len(&self) -> f32 {
        self.arc.last().copied().unwrap_or(0.0)
    }

    /// Centre, radius and the two ways across at `s` m along.
    fn frame(&self, s: f32) -> (V3, f32, V3, V3) {
        let s = s.clamp(0.0, self.len());
        let i = self.arc.partition_point(|&x| x <= s).saturating_sub(1).min(self.p.len().saturating_sub(2));
        let k = ((s - self.arc[i]) / (self.arc[i + 1] - self.arc[i]).max(1e-9)).clamp(0.0, 1.0);
        (lerp3(self.p[i], self.p[i + 1], k), self.r[i] + (self.r[i + 1] - self.r[i]) * k, norm(lerp3(self.n[i], self.n[i + 1], k)), norm(lerp3(self.b[i], self.b[i + 1], k)))
    }

    /// The way out at `s` m along, `a` radians round, and the point `h` m
    /// proud of the wood there.
    fn point(&self, s: f32, a: f32, h: f32) -> (V3, V3) {
        let (c, r, n, b) = self.frame(s);
        let out = norm(add(mul(n, a.cos()), mul(b, a.sin())));
        (add(c, mul(out, r + h)), out)
    }

    /// The way along at `s`.
    fn along(&self, s: f32) -> V3 {
        norm(sub(self.frame(s + 0.05).0, self.frame(s - 0.05).0))
    }
}

/// The limb's wood: a tube in `tone`, `sides` corners round, a little lumpy.
fn tube(bin: &mut Bin, l: &Limb, sides: usize, lump: f32, seed: u32) {
    let girth = TAU * l.r.first().copied().unwrap_or(0.1);
    let base = bin.m.vertices.len() as u32;
    for i in 0..l.p.len() {
        for j in 0..=sides {
            let a = j as f32 / sides as f32 * TAU;
            let out = norm(add(mul(l.n[i], a.cos()), mul(l.b[i], a.sin())));
            let k = 1.0 + lump * (value3([a.cos() * 1.4, a.sin() * 1.4, l.arc[i] / girth.max(0.01) * 2.0], seed) - 0.5);
            bin.vert(add(l.p[i], mul(out, l.r[i] * k)), out, [a / TAU * girth / PATTERN, l.arc[i] / PATTERN]);
        }
    }
    let row = sides as u32 + 1;
    for i in 0..l.p.len().saturating_sub(1) as u32 {
        for j in 0..sides as u32 {
            let a = base + i * row + j;
            bin.quad(a, a + 1, a + row + 1, a + row);
        }
    }
}

/// A limb in ropey bark: its wood fluted into `ridges` ridges that wind
/// `twist` radians round it over its length, `depth` of its radius high.
/// Each ridge's two flanks are ribbons in the bark block's paints: one its
/// pale plate tone where it faces the light (`pale` of its stretches), the
/// other its slate, so the ridges read as a rope's strands, and both the
/// furrow's dark where they are turned away. The grooves between the
/// ridges are the reference's ink lines along a root or a limb.
fn ridged(bins: &mut Bins, l: &Limb, ridges: usize, twist: f32, depth: f32, pale: f32, rng: &mut Rng) {
    let cols = ridges * 2;
    let rings = l.p.len();
    if rings < 2 {
        return;
    }
    let len = l.len().max(1e-6);
    let key = norm(KEY);
    let girth = TAU * l.r[0];
    let angle = |i: usize, j: usize| j as f32 / cols as f32 * TAU + twist * l.arc[i] / len;
    let at = |i: usize, j: usize| {
        let a = angle(i, j);
        let out = norm(add(mul(l.n[i], a.cos()), mul(l.b[i], a.sin())));
        add(l.p[i], mul(out, l.r[i] * if j.is_multiple_of(2) { 1.0 + depth } else { 1.0 - depth }))
    };
    // The flank between columns `j` and `j + 1` at ring `i`: its two points and the way it faces.
    let flank = |i: usize, j: usize| {
        let (a, b) = (at(i, j), at(i, j + 1));
        let along = norm(sub(l.p[(i + 1).min(rings - 1)], l.p[i.saturating_sub(1)]));
        let n = norm(cross(sub(b, a), along));
        let n = if dot(n, sub(lerp3(a, b, 0.5), l.p[i])) < 0.0 { mul(n, -1.0) } else { n };
        (a, b, n)
    };
    for j in 0..cols {
        let mut i = 0;
        while i + 1 < rings {
            let end = (i + 2 + (rng.unit() * 2.0) as usize).min(rings - 1);
            let lit = dot(flank((i + end) / 2, j).2, key);
            let tone = if lit < -0.4 {
                FURROW
            } else if j.is_multiple_of(2) && lit > 0.2 && rng.unit() < pale {
                PLATE
            } else {
                SIDE
            };
            let mut prev: Option<[u32; 2]> = None;
            for (q, &arc) in l.arc[..=end].iter().enumerate().skip(i) {
                let (a, b, n) = flank(q, j);
                let v = arc / PATTERN;
                let row = [bins[tone].vert(a, n, [angle(q, j) / TAU * girth / PATTERN, v]), bins[tone].vert(b, n, [angle(q, j + 1) / TAU * girth / PATTERN, v])];
                if let Some(p) = prev {
                    bins[tone].quad(p[0], p[1], row[1], row[0]);
                }
                prev = Some(row);
            }
            i = end;
        }
    }
}

/// The limb's bark: `strips` strips of long ridges winding round it `twist`
/// radians over its length, from `from` m along while it is thicker than
/// `least` m. Each ridge is a short flake standing proud of the wood,
/// pointed at both ends, its top the block's pale plate tone or its slate
/// (mostly pale toward the key light, a few there its palest; mostly
/// slate turned away from it), its chamfered sides the furrow's dark; the dark wood
/// shows in the narrow gaps (the reference's ink furrows). `fine` ridges
/// follow the limb's curve in four spans, the others in two.
#[allow(clippy::too_many_arguments)]
fn plates(bins: &mut Bins, l: &Limb, strips: usize, twist: f32, from: f32, least: f32, fine: bool, rng: &mut Rng) {
    let len = l.len();
    let r0 = l.r[0];
    let pitch = TAU / strips as f32;
    let key = norm(KEY);
    let spans: &[(f32, f32)] = if fine { &[(0.0, 0.5), (0.2, 1.0), (0.5, 1.0), (0.8, 1.0), (1.0, 0.5)] } else { &[(0.0, 0.5), (0.5, 1.0), (1.0, 0.5)] };
    for k in 0..strips {
        let mut s = from + rng.range(0.0, 1.5) * r0;
        let phase = rng.range(0.0, TAU);
        while s < len {
            let r = l.frame(s).1;
            if r < least {
                break;
            }
            let wide = pitch * r;
            let s1 = (s + wide * rng.range(2.0, 5.5)).min(len);
            if s1 - s < wide {
                break;
            }
            let angle = |x: f32| (k as f32 + 0.5) * pitch + twist * x / len + 0.45 * pitch * (x / r0 * 0.9 + phase).sin();
            let half = pitch * rng.range(0.4, 0.47);
            let h = wide * rng.range(0.16, 0.3);
            let mut top = Vec::with_capacity(spans.len() * 2);
            let mut foot = Vec::with_capacity(spans.len() * 2);
            for &(f, w) in spans {
                let x = s + (s1 - s) * f;
                for side in [-1.0f32, 1.0] {
                    let a = angle(x) + side * half * w;
                    let uv = [a * r0 / PATTERN, x / PATTERN];
                    top.push((l.point(x, a, h * (0.55 + 0.45 * w)), uv));
                    foot.push(l.point(x, angle(x) + side * (half * w + pitch * 0.08), -0.03 * r).0);
                }
            }
            let mid = (s + s1) * 0.5;
            let lit = dot(l.point(mid, angle(mid), 0.0).1, key);
            let pick = rng.unit();
            let slate = if lit > 0.2 {
                0.17
            } else if lit > -0.15 {
                0.42
            } else {
                0.68
            };
            let tone = if pick < slate {
                SIDE
            } else if pick > 0.92 && lit > 0.2 {
                LIT
            } else {
                PLATE
            };
            let t: Vec<u32> = top.iter().map(|((p, n), uv)| bins[tone].vert(*p, *n, *uv)).collect();
            let rows = spans.len();
            for i in 0..rows - 1 {
                bins[tone].quad(t[i * 2], t[i * 2 + 1], t[i * 2 + 3], t[i * 2 + 2]);
            }
            // The sides: down from each edge of the top to the foot, and the two ends.
            let mut wall = |a: usize, b: usize| {
                let (pa, pb) = (top[a].0.0, top[b].0.0);
                let out = norm(add(top[a].0.1, top[b].0.1));
                let face = norm(add(norm(sub(add(foot[a], foot[b]), add(pa, pb))), mul(out, 0.9)));
                bins[FURROW].face([pa, pb, foot[b], foot[a]], face, [top[a].1, top[b].1, top[b].1, top[a].1]);
            };
            for i in 0..rows - 1 {
                wall(i * 2, i * 2 + 2);
                wall(i * 2 + 1, i * 2 + 3);
            }
            wall(0, 1);
            wall(rows * 2 - 2, rows * 2 - 1);
            s = s1 + wide * rng.range(0.08, 0.3);
        }
    }
}

/// An oak leaf's rows from stalk to tip: how far along and its half width
/// there (three round lobes a side and the end lobe, the sinuses between
/// them cut deep), and the plain leaf of the smaller oaks and seedlings.
const BLADE: [[f32; 2]; 11] = [[0.0, 0.025], [0.15, 0.15], [0.24, 0.07], [0.35, 0.27], [0.46, 0.3], [0.53, 0.11], [0.63, 0.3], [0.73, 0.26], [0.8, 0.11], [0.9, 0.15], [1.0, 0.02]];
const BLADE_PLAIN: [[f32; 2]; 6] = [[0.0, 0.03], [0.3, 0.27], [0.45, 0.12], [0.66, 0.3], [0.83, 0.12], [1.0, 0.03]];

/// A lobed oak leaf from `base` along `dir`, `len` m long, lying in the
/// plane square to `face`: a ribbon of [`BLADE`]'s rows (its two sides'
/// lobes a little out of step, as an oak's are), drooping to its tip, its
/// normals leaning to `soft` (its clump's own axis).
/// With `veins` (their paint; whether the side veins too), its midrib and a
/// pair of side veins are drawn on it, standing just proud of the blade.
#[allow(clippy::too_many_arguments)]
fn leaf(bins: &mut Bins, base: V3, dir: V3, face: V3, soft: V3, len: f32, tone: usize, veins: Option<(usize, bool)>, plain: bool, rng: &mut Rng) {
    let rows: &[[f32; 2]] = if plain { &BLADE_PLAIN } else { &BLADE };
    let dir = norm(dir);
    let face = square_to(face, dir);
    let across = cross(dir, face);
    let (droop, skew, shift) = (rng.range(0.08, 0.26), rng.range(-0.06, 0.06), rng.range(-0.04, 0.04));
    let at = |t: f32, w: f32| add(base, mul(add(add(mul(dir, t), mul(across, w + skew * t * (1.0 - t))), mul(face, -droop * t * t)), len));
    let n = norm(add(face, mul(soft, 0.9)));
    let wide = [rng.range(0.85, 1.12), rng.range(0.85, 1.12)];
    let b = &mut bins[tone];
    let mut prev: Option<[u32; 2]> = None;
    let last = rows.len() - 1;
    for (i, &[t, w]) in rows.iter().enumerate() {
        let tr = if i == 0 || i == last { t } else { (t + shift).clamp(0.02, 0.98) };
        let row = [b.vert(at(t, -w * wide[0]), n, [0.5 - w, 1.0 - t]), b.vert(at(tr, w * wide[1]), n, [0.5 + w, 1.0 - tr])];
        if let Some(p) = prev {
            b.quad(p[0], p[1], row[1], row[0]);
        }
        prev = Some(row);
    }
    let Some((ink, sides)) = veins else { return };
    let lift = mul(face, 0.03 * len);
    let b = &mut bins[ink];
    let mut line = |p: V3, q: V3, w0: f32, w1: f32| {
        let side = norm(cross(sub(q, p), face));
        let (a, c) = (mul(side, w0 * len), mul(side, w1 * len));
        b.face([add(sub(p, a), lift), add(add(p, a), lift), add(add(q, c), lift), add(sub(q, c), lift)], n, [[0.5, 0.5]; 4]);
    };
    line(at(0.0, 0.0), at(0.5, 0.0), 0.02, 0.014);
    line(at(0.5, 0.0), at(0.96, 0.0), 0.014, 0.005);
    if sides {
        // A lit leaf's side veins are inked, as the reference's pen draws them.
        let b = &mut bins[LEAF_INK];
        for (t, w) in [(0.34, -0.25 * wide[0]), (0.34 + shift, 0.25 * wide[1])] {
            let (p, q) = (at(t, 0.0), at(t + 0.11, w));
            let side = norm(cross(sub(q, p), face));
            let (a, c) = (mul(side, 0.006 * len), mul(side, 0.003 * len));
            b.face([add(sub(p, a), lift), add(add(p, a), lift), add(add(q, c), lift), add(sub(q, c), lift)], n, [[0.5, 0.5]; 4]);
        }
    }
}

/// A clump of `count` leaves about `at`: the leaves lie over a small dome
/// round `axis` like shingles, each facing out of the clump and hanging
/// down its side, so the clump shades as one soft mass from every side
/// (lit on top and toward the key light, dark below). `light` (0 deep in
/// the crown .. 1 on top of it) and each leaf's own facing pick the tones.
#[allow(clippy::too_many_arguments)]
fn clump(bins: &mut Bins, at: V3, axis: V3, size: f32, count: usize, light: f32, hero: bool, rng: &mut Rng) {
    let axis = norm(axis);
    let x = square_to([1.0, 0.0, 0.0], axis);
    let z = cross(axis, x);
    let turn = rng.range(0.0, TAU);
    let key = norm(KEY);
    for i in 0..count {
        let f = (i as f32 + 0.5) / count as f32;
        let phi = (1.0 - 1.36 * f).clamp(-1.0, 1.0).acos();
        let a = turn + i as f32 * GOLDEN;
        let out = add(mul(x, a.cos()), mul(z, a.sin()));
        let u = add(mul(axis, phi.cos()), mul(out, phi.sin()));
        let down = sub(mul(out, phi.cos()), mul(axis, phi.sin()));
        let jit = [rng.range(-0.18, 0.18), rng.range(-0.18, 0.18), rng.range(-0.18, 0.18)];
        let dir = norm(add(add(down, mul(u, 0.35)), jit));
        let lit = 0.55 * light + 0.2 * dot(u, key).max(0.0) + 0.3 * u[1] + rng.range(-0.05, 0.05);
        let tone = if lit > 0.88 {
            LEAF_PALE
        } else if lit > 0.7 {
            LEAF_MID
        } else if lit > 0.5 {
            LEAF_DIM
        } else {
            LEAF_DEEP
        };
        // A lit leaf's veins are drawn darker than it, a shaded leaf's a tone paler.
        let veins = hero.then_some(match tone {
            LEAF_PALE => (LEAF_DIM, true),
            LEAF_MID => (LEAF_DIM, true),
            LEAF_DIM => (LEAF_MID, false),
            _ => (LEAF_DIM, false),
        });
        leaf(bins, add(at, mul(u, size * rng.range(0.4, 0.7))), dir, u, axis, size * rng.range(0.8, 1.15), tone, veins, !hero, rng);
    }
}

/// A seedling or a low plant: `count` plain leaves rising from the ground
/// at `at` and splaying out round it, in the leaf tones `light` picks.
fn sprig(bins: &mut Bins, at: V3, size: f32, count: usize, light: f32, rng: &mut Rng) {
    let turn = rng.range(0.0, TAU);
    for i in 0..count {
        let a = turn + i as f32 * GOLDEN + rng.range(-0.3, 0.3);
        let out = [a.cos(), 0.0, a.sin()];
        let rise = rng.range(0.5, 1.1);
        let dir = norm(add(out, mul(UP, rise)));
        let face = norm(sub(UP, mul(out, rise)));
        let lit = light + rng.range(-0.25, 0.25);
        let tone = if lit > 0.85 {
            LEAF_PALE
        } else if lit > 0.6 {
            LEAF_MID
        } else {
            LEAF_DIM
        };
        leaf(bins, add(at, mul(out, size * 0.1)), dir, face, UP, size * rng.range(0.8, 1.2), tone, None, true, rng);
    }
}

/// The great oak's trunk and limbs (x, y, z, radius), in heights: the trunk
/// leaning and bowing to the right, then the big right limb sweeping out
/// level, two leaders up, the long left limb arching out and down, a limb
/// up to the left, one back and one forward.
const TRUNK: [[f32; 4]; 5] = [[0.0, -0.01, 0.0, 0.19], [0.012, 0.2, 0.01, 0.14], [0.055, 0.36, 0.0, 0.122], [0.1, 0.48, 0.0, 0.11], [0.13, 0.57, 0.0, 0.09]];
const LIMBS: [[[f32; 4]; 5]; 7] = [
    [[0.12, 0.52, 0.02, 0.066], [0.27, 0.62, 0.06, 0.052], [0.42, 0.645, 0.1, 0.04], [0.58, 0.6, 0.06, 0.026], [0.74, 0.545, 0.0, 0.01]],
    [[0.15, 0.55, -0.02, 0.055], [0.21, 0.7, -0.06, 0.04], [0.24, 0.79, -0.1, 0.03], [0.31, 0.83, -0.12, 0.02], [0.4, 0.86, -0.15, 0.008]],
    [[0.1, 0.55, 0.02, 0.055], [0.065, 0.68, 0.07, 0.04], [0.085, 0.78, 0.1, 0.028], [0.13, 0.84, 0.1, 0.018], [0.125, 0.88, 0.08, 0.007]],
    [[0.02, 0.47, 0.03, 0.058], [-0.09, 0.52, 0.09, 0.046], [-0.2, 0.5, 0.13, 0.036], [-0.32, 0.47, 0.14, 0.024], [-0.47, 0.54, 0.09, 0.009]],
    [[0.06, 0.54, -0.03, 0.05], [-0.05, 0.64, -0.08, 0.036], [-0.14, 0.71, -0.12, 0.026], [-0.24, 0.76, -0.12, 0.016], [-0.34, 0.77, -0.1, 0.007]],
    [[0.11, 0.55, -0.04, 0.045], [0.13, 0.67, -0.14, 0.032], [0.18, 0.76, -0.24, 0.022], [0.2, 0.82, -0.3, 0.014], [0.24, 0.86, -0.36, 0.006]],
    [[0.06, 0.5, 0.05, 0.042], [-0.02, 0.6, 0.18, 0.03], [-0.08, 0.67, 0.27, 0.02], [-0.13, 0.72, 0.33, 0.012], [-0.17, 0.75, 0.38, 0.006]],
];

/// The crown's lobes, the outline the reference draws first and the wood
/// then reaches for: each an ellipsoid (its centre x, y, z and its radii,
/// in heights) and how many leaf clumps sit over its top and sides. The
/// top dome, the left and the right lobes (a smaller oak has these three),
/// the low left and low right ends, the back and the front.
const LOBES: [[f32; 7]; 7] = [
    [0.17, 0.76, 0.0, 0.36, 0.16, 0.3, 32.0],
    [-0.25, 0.69, 0.04, 0.27, 0.15, 0.26, 22.0],
    [0.55, 0.71, 0.0, 0.27, 0.14, 0.24, 22.0],
    [-0.47, 0.5, 0.06, 0.15, 0.1, 0.16, 9.0],
    [0.75, 0.54, 0.0, 0.11, 0.08, 0.13, 7.0],
    [0.15, 0.68, -0.3, 0.3, 0.16, 0.2, 12.0],
    [-0.08, 0.66, 0.3, 0.24, 0.13, 0.18, 12.0],
];

/// What one tree is built with.
struct Tree {
    /// Its foot, its height (m) and its turn round y.
    at: V3,
    h: f32,
    yaw: f32,
    /// The crown's width over the great oak's own.
    spread: f32,
    gnarl: f32,
    /// Leaves per clump over the usual, and the mesh density (1 High).
    leaves: f32,
    density: f32,
    /// The great oak: fine bark on every limb, every leaf lobed and veined,
    /// the whole crown, moss.
    hero: bool,
}

/// A point of the tree's own frame (in heights) in the world.
fn place(t: &Tree, p: [f32; 4]) -> [f32; 4] {
    let (s, c) = t.yaw.sin_cos();
    let (x, z) = (p[0] * t.spread, p[2] * t.spread);
    [t.at[0] + (x * c + z * s) * t.h, t.at[1] + p[1] * t.h, t.at[2] + (-x * s + z * c) * t.h, p[3] * t.h]
}

fn xyz(p: [f32; 4]) -> V3 {
    [p[0], p[1], p[2]]
}

/// One oak: trunk, roots, limbs, their branches, the crown's leaf clumps on
/// their twigs and (the great oak) the moss under its two low limbs.
fn oak(bins: &mut Bins, t: &Tree, seed: u32) {
    let mut rng = Rng(hash(seed ^ 0x6f61_6b47));
    let d = t.density;
    let h = t.h;
    let sides = |n: f32| ((n * d.sqrt()).round() as usize).max(4);
    // How many ridges a limb's bark has, for this tier.
    let ridges = |n: f32| ((n * d.sqrt()).round() as usize).max(3);
    let crown = xyz(place(t, [0.1, 0.6, 0.0, 0.0]));
    let trunk = Limb::through(&TRUNK.map(|p| place(t, p)), (22.0 * d) as usize + 6);
    if t.hero {
        tube(&mut bins[FURROW], &trunk, sides(22.0), 0.06, seed);
        plates(bins, &trunk, 46, 2.6, 0.02 * h, 0.0, false, &mut rng);
    } else {
        ridged(bins, &trunk, 9, 2.6, 0.1, 0.45, &mut rng);
    }
    // The roots: buttresses out of the trunk's foot that snake over the
    // mound and dive into the ground, each forking on its way.
    let roots = if t.hero { 16 } else { 6 };
    for i in 0..roots {
        let a = (i as f32 + rng.range(-0.3, 0.3)) / roots as f32 * TAU;
        let (x, z) = (a.cos(), a.sin());
        // Wider to the sides than to the front and back, as the reference's mound is.
        let reach = rng.range(0.4, 0.58) * (1.0 + 0.3 * x.abs()) * if z > 0.0 { 1.0 } else { 0.88 };
        let bend = rng.range(0.7, 1.6) * t.gnarl * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let side = [-z * bend, 0.0, x * bend];
        let r0 = rng.range(0.028, 0.044);
        let on = |f: f32, wig: f32, y: f32, r: f32| [x * (0.09 + (reach - 0.09) * f) + side[0] * wig * reach, y, z * (0.09 + (reach - 0.09) * f) + side[2] * wig * reach, r];
        let (w1, w2, w3) = (rng.range(0.4, 1.3), rng.range(0.4, 1.3), rng.range(0.3, 1.2));
        let pts = [
            on(0.0, 0.0, 0.2, r0 * 1.25),
            on(0.17, 0.07 * w1, 0.13, r0 * 1.1),
            on(0.34, 0.05 * w1, 0.085, r0 * 0.98),
            on(0.5, -0.06 * w2, 0.055, r0 * 0.8),
            on(0.67, -0.04 * w2, 0.035, r0 * 0.62),
            on(0.84, 0.06 * w3, 0.015, r0 * 0.44),
            on(1.0, 0.0, -0.02, r0 * 0.24),
        ];
        let root = Limb::through(&pts.map(|p| place(t, p)), (if t.hero { 16.0 } else { 8.0 } * d) as usize + 4);
        ridged(bins, &root, ridges(if t.hero { 9.0 } else { 4.0 }), 1.2, 0.12, 0.75, &mut rng);
        // Its forks: one from half way, and (the great oak) one further out the other way.
        let turn = if rng.unit() < 0.5 { 0.7 } else { -0.7 };
        for (k, (from, turn, long)) in [(3usize, turn, 0.42f32), (5, -turn, 0.26)].into_iter().take(if t.hero { 2 } else { 1 }).enumerate() {
            let (fx, fz) = ((a + turn).cos(), (a + turn).sin());
            let p = pts[from];
            let fork = [p, [p[0] + fx * reach * long * 0.5 - fz * reach * 0.05, p[1] * 0.55, p[2] + fz * reach * long * 0.5 + fx * reach * 0.05, p[3] * 0.6], [p[0] + fx * reach * long, -0.018, p[2] + fz * reach * long, p[3] * 0.25]];
            let fork = Limb::through(&fork.map(|p| place(t, p)), (5.0 * d) as usize + 2);
            tube(&mut bins[SIDE], &fork, sides(5.0), 0.3, seed ^ (i * 2 + k + 77) as u32);
        }
    }
    // The limbs and their branches; where the wood is, for the crown's twigs.
    let mut wood: Vec<(V3, f32)> = Vec::new();
    let mut ends: Vec<(V3, V3)> = Vec::new();
    let limbs = if t.hero { LIMBS.len() } else { 4 };
    for (li, spec) in LIMBS.iter().take(limbs).enumerate() {
        let limb = Limb::through(&spec.map(|p| place(t, p)), (if t.hero { 16.0 } else { 10.0 } * d) as usize + 5);
        ridged(bins, &limb, ridges(if t.hero { 9.0 } else { 5.0 }), 1.8, 0.11, 0.7, &mut rng);
        let len = limb.len();
        for i in 0..=8 {
            let (c, r, _, _) = limb.frame(len * (0.3 + 0.7 * i as f32 / 8.0));
            wood.push((c, r));
        }
        ends.push((limb.frame(len).0, limb.along(len)));
        let kids = if t.hero { 4 } else { 2 };
        for k in 0..kids {
            let s = len * (0.34 + 0.6 * (k as f32 + rng.range(0.1, 0.9)) / kids as f32);
            let (c, r, n, b) = limb.frame(s);
            let a = rng.range(0.0, TAU);
            let outward = norm(sub(c, crown));
            let lift = (1.0 - ((c[1] - t.at[1]) / h - 0.55) / 0.3).clamp(0.1, 1.0);
            let way = norm(add(add(mul(UP, rng.range(0.7, 1.2) * lift), mul(add(mul(n, a.cos()), mul(b, a.sin())), 0.8)), mul(outward, 0.5)));
            let long = h * rng.range(0.1, 0.19);
            let kink = mul(square_to([rng.range(-1.0, 1.0), rng.range(-0.3, 0.6), rng.range(-1.0, 1.0)], way), long * 0.3 * t.gnarl);
            let (p1, p2) = (add(add(c, mul(way, long * 0.5)), kink), add(c, mul(add(way, mul(UP, 0.25 * lift)), long)));
            let rr = (r * 0.55).min(0.022 * h);
            let kid = Limb::through(&[[c[0], c[1], c[2], rr], [p1[0], p1[1], p1[2], rr * 0.6], [p2[0], p2[1], p2[2], rr * 0.22]], (5.0 * d) as usize + 3);
            tube(&mut bins[SIDE], &kid, sides(6.0), 0.2, seed ^ (li * 9 + k) as u32);
            wood.push((p1, rr * 0.6));
            wood.push((p2, rr * 0.3));
            ends.push((p2, kid.along(kid.len())));
        }
        // Moss hanging under the two low limbs: tapering strands.
        if t.hero && (li == 0 || li == 3) {
            for _ in 0..(22.0 * d) as usize {
                let s = len * rng.range(0.15, 0.85);
                let (c, r, _, _) = limb.frame(s);
                let top = add(c, [rng.range(-0.5, 0.5) * r, -r * 0.8, rng.range(-0.5, 0.5) * r]);
                let long = h * rng.range(0.03, 0.1);
                let w = h * rng.range(0.002, 0.0045);
                let strand = Limb::through(&[[top[0], top[1], top[2], w], [top[0] + w, top[1] - long * 0.5, top[2], w * 0.7], [top[0], top[1] - long, top[2], w * 0.08]], 4);
                tube(&mut bins[if rng.unit() < 0.3 { LICHEN } else { SIDE }], &strand, 4, 0.3, seed);
            }
        }
    }
    // The crown: a clump of leaves at every branch's end, then the clumps
    // over each lobe of its outline, each on a twig from the nearest wood.
    let size = h * if t.hero { 0.08 } else { 0.12 };
    let count = ((if t.hero { 12.0 } else { 7.0 }) * t.leaves * (0.6 + 0.4 * d)).round().max(3.0) as usize;
    // On top of the crown and out at its sides the clumps catch the light; under and inside they are dark.
    let light = |p: V3| {
        let outward = norm(sub(p, crown));
        (0.35 + 0.55 * outward[1] + 0.25 * dot(outward, norm(KEY))).clamp(0.05, 1.0)
    };
    for (tip, way) in ends {
        let axis = norm(add(add(mul(UP, 0.7), mul(norm(sub(tip, crown)), 0.8)), mul(way, 0.3)));
        clump(bins, tip, axis, size, count, light(tip) + rng.range(-0.2, 0.2), t.hero, &mut rng);
    }
    for (li, lobe) in LOBES.iter().take(if t.hero { LOBES.len() } else { 3 }).enumerate() {
        let n = (lobe[6] * if t.hero { 1.0 } else { 0.4 } * (0.55 + 0.45 * d)).round() as usize;
        let centre = xyz(place(t, [lobe[0], lobe[1], lobe[2], 0.0]));
        let turn = rng.range(0.0, TAU);
        for i in 0..n {
            // Over the lobe's top and sides and a little way under its rim.
            let y = 1.0 - (i as f32 + 0.5) / n as f32 * 1.25;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let a = turn + i as f32 * GOLDEN;
            let k = rng.range(0.88, 1.05);
            let p = xyz(place(t, [lobe[0] + lobe[3] * r * a.cos() * k, lobe[1] + lobe[4] * y * k, lobe[2] + lobe[5] * r * a.sin() * k, 0.0]));
            let from = wood.iter().copied().min_by(|a, b| dot(sub(a.0, p), sub(a.0, p)).total_cmp(&dot(sub(b.0, p), sub(b.0, p))));
            if let Some((w, wr)) = from {
                let rr = (wr * 0.6).min(0.011 * h).max(0.004 * h);
                let gap = sub(p, w);
                let kink = mul(square_to([rng.range(-1.0, 1.0), rng.range(-1.0, 0.2), rng.range(-1.0, 1.0)], norm(gap)), dot(gap, gap).sqrt() * 0.16 * t.gnarl);
                let m = add(lerp3(w, p, 0.5), kink);
                let twig = Limb::through(&[[w[0], w[1], w[2], rr], [m[0], m[1], m[2], rr * 0.7], [p[0], p[1], p[2], rr * 0.35]], 3);
                tube(&mut bins[SIDE], &twig, 4, 0.0, seed ^ (li * 131 + i) as u32);
            }
            let axis = norm(add(norm(sub(p, centre)), mul(UP, 0.5)));
            clump(bins, p, axis, size, count, light(p) + rng.range(-0.22, 0.25), t.hero, &mut rng);
        }
    }
}

/// The mound the great oak stands on: a low heap of earth, wider than
/// deep, a few stones in front on the left and little oak seedlings and
/// low leaves between the roots.
fn mound(bins: &mut Bins, h: f32, d: f32, seed: u32) {
    let mut rng = Rng(hash(seed ^ 0x6d6f_756e));
    let (rings, spokes) = ((9.0 * d) as usize + 4, (40.0 * d) as usize + 12);
    let radius = |a: f32| h * 0.42 * (0.85 + 0.3 * value3([a.cos() * 1.3, a.sin() * 1.3, 0.0], seed));
    let high = |x: f32, z: f32, k: f32| h * 0.07 * (1.0 - k * k) * (0.7 + 0.6 * value3([x / h * 9.0, 0.0, z / h * 9.0], seed ^ 3)) - 0.004 * h * k;
    let base = bins[SOIL].m.vertices.len() as u32;
    for i in 0..=rings {
        let k = i as f32 / rings as f32;
        for j in 0..=spokes {
            let a = j as f32 / spokes as f32 * TAU;
            let (x, z) = (a.cos() * radius(a) * k * 1.15, a.sin() * radius(a) * k * 0.8);
            bins[SOIL].vert([x, high(x, z, k), z], UP, [x, z]);
        }
    }
    let row = spokes as u32 + 1;
    for i in 0..rings as u32 {
        for j in 0..spokes as u32 {
            let a = base + i * row + j;
            bins[SOIL].quad(a, a + 1, a + row + 1, a + row);
        }
    }
    evani_procedural::geo::smooth_normals(&mut bins[SOIL].m);
    for (i, [x, z, s]) in [[-0.3, 0.33, 0.08], [-0.19, 0.38, 0.06], [-0.42, 0.27, 0.04], [0.38, 0.32, 0.04]].into_iter().enumerate() {
        let mut m = sh::rock([s * h * 1.5, s * h, s * h * 1.1], seed ^ (i as u32 * 7 + 1), 0.5, true);
        evani_procedural::geo::transform(&mut m, [1.0; 3], [x * h, 0.004 * h, z * h]);
        let n = m.vertices.len();
        evani_procedural::geo::merge(&mut bins[ROCK].m, &m);
        bins[ROCK].uv.extend(m.vertices.iter().take(n).map(|v| [v[0] + v[2], v[1]]));
    }
    for _ in 0..(110.0 * d) as usize {
        let (a, k) = (rng.range(0.0, TAU), rng.range(0.35, 1.06));
        let (x, z) = (a.cos() * radius(a) * k * 1.15, a.sin() * radius(a) * k * 0.8);
        let at = [x, high(x, z, k) + 0.012 * h, z];
        sprig(bins, at, h * rng.range(0.042, 0.068), 4, rng.range(0.4, 1.0), &mut rng);
    }
}

/// Where the smaller oaks stand behind the great one (x and z in its
/// heights), their height over its own and their turn.
const BEHIND: [[f32; 4]; 4] = [[-0.5, -0.55, 0.47, 2.4], [0.42, -0.4, 0.38, 4.1], [0.05, -1.3, 0.46, 1.1], [-0.8, -1.1, 0.4, 5.3]];

/// The library asset in the Gothic Hand-Drawn style: the great oak on its
/// mound at the origin and the smaller oaks behind it (seen from +z).
fn make(v: &Values, seed: u32) -> Output {
    // The limbs' branches and pads rise above the skeleton's own top: the
    // skeleton is built to 0.88 of the height, so the crown's top is at it.
    let h = v.f("height").clamp(2.0, 40.0) * 0.88;
    let d = v.density().clamp(0.25, 1.0);
    let spread = v.f("spread") / 1.25;
    let (gnarl, leaves) = (v.f("gnarl") / 0.6, v.f("leaves"));
    let grove = v.f("grove").round().max(1.0) as usize;
    let behind = if grove <= 1 { 2 } else { (grove - 1).min(BEHIND.len()) };
    let mut bins: Bins = Default::default();
    oak(&mut bins, &Tree { at: [0.0; 3], h, yaw: 0.0, spread, gnarl, leaves, density: d, hero: true }, seed);
    mound(&mut bins, h, d, seed);
    for (i, b) in BEHIND.iter().take(behind).enumerate() {
        let t = Tree { at: [b[0] * h, 0.0, b[1] * h], h: h * b[2], yaw: b[3], spread: spread * 1.15, gnarl, leaves, density: d * 0.75, hero: false };
        oak(&mut bins, &t, seed.wrapping_add((i as u32 + 1).wrapping_mul(104_729)));
    }
    let worn = worn();
    // What a part draws flat in when its block is missing (never a stand-in paint).
    let flat = |i: usize| WEARS[i].map(srgb_to_linear);
    let parts = bins.into_iter().enumerate().filter(|(_, b)| !b.m.indices.is_empty()).map(|(i, b)| match i {
        SOIL => Part::surfaced_uv(b.m, wash([0.05, 0.052, 0.065], seed), b.uv),
        ROCK => Part::surfaced_uv(b.m, wash([0.12, 0.125, 0.15], seed ^ 9), b.uv),
        _ => match worn[i] {
            Some(s) if i >= LEAF_PALE => Part::surfaced_uv(b.m, s.cards(), b.uv),
            Some(s) => Part::surfaced_uv(b.m, s, b.uv),
            None => Part::new(b.m, flat(i)),
        },
    });
    Output::Parts(parts.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(density: f32) -> Output {
        let lib = crate::registry();
        let specs = evani_procedural::Registry::specs(lib.get("trees-oak-trees").unwrap());
        make(&Values::defaults(&specs).with_density(density), 1)
    }

    /// The server's limit for an object at the High tier, with room to spare.
    #[test]
    fn the_group_is_within_the_triangle_budget() {
        let o = group(1.0);
        assert!(o.is_valid());
        let t = o.triangles();
        assert!((40_000..=96_000).contains(&t), "{t} triangles");
        let low = group(0.25).triangles();
        assert!(low < t * 3 / 4, "a lower tier is lighter: {low} of {t}");
        eprintln!("gothic oaks: {t} triangles at High, {low} at Low");
    }

    /// It stands on the ground (its roots dive a little way into it), about
    /// its height tall and wider than tall.
    #[test]
    fn the_great_oak_stands_at_its_height() {
        let (lo, hi) = group(1.0).bounds().unwrap();
        assert!(lo[1] > -0.8 && (11.5..=14.5).contains(&hi[1]), "{lo:?} {hi:?}");
        assert!(hi[0] - lo[0] > 13.0, "the crown is wider than the tree is tall");
    }

    /// The same seed gives the same trees; another seed, others.
    #[test]
    fn it_is_deterministic_and_seeded() {
        let lib = crate::registry();
        let specs = evani_procedural::Registry::specs(lib.get("trees-oak-trees").unwrap());
        let v = Values::defaults(&specs);
        assert_eq!(make(&v, 5), make(&v, 5));
        assert_ne!(make(&v, 5), make(&v, 6));
    }

    /// Every other style is still the photoreal oak; Gothic is native.
    #[test]
    fn the_photoreal_oak_is_untouched() {
        let lib = crate::registry();
        let reg = evani_core::params::ParamRegistry::new();
        let real = lib.generate(&reg, "trees-oak-trees", REALISM).unwrap();
        let goth = lib.generate(&reg, "trees-oak-trees", GOTHIC).unwrap();
        assert!(!goth.fallback && goth.style == GOTHIC && real.style == REALISM);
        assert_ne!(real.output, goth.output);
    }
}
