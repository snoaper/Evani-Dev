// evani-block mod: feature = "trees-pine-trees"
//! Pine trees, Gothic Hand-Drawn (Evani.commons column 211, round 1,
//! 2026-12-04): the library's pine trees (`trees-pine-trees`) in art style
//! WK16, as their reference draws them: three tall, spire-topped pines side
//! by side, the middle one the tallest, each on a gnarled, twisting trunk
//! that flares into a spread of snaking roots, with dark knot holes and a
//! few bare dead twigs low down, and a narrow cone of drooping, layered
//! boughs whose foliage is drawn as long serrated fronds: pale where their
//! tops catch the key light, slate in the body, near black beneath, a dark
//! midrib down each.
//!
//! Built from its two blocks, never drawing them itself: the trunk, roots
//! and twigs wear the Gothic pine bark block's own paints
//! (`material:bark.pine`, [`crate::pine_bark::gothic`]: its near-black
//! furrow, slate side, pale plate and palest lit plate) and the fronds the
//! Gothic pine needles block's own (`material:needle.pine`,
//! [`crate::pine_needles::gothic`]: its pale band, lit, body and shade
//! needles and its ink). The paints are read from the blocks' own pieces and
//! picked by colour, so the trees change when the blocks do; a block that is
//! not compiled in leaves its parts flat in their tones.
//!
//! Everything is real geometry. A trunk is fluted into rope-like ridges that
//! wind round it (one flank pale, one slate, the turned-away side the
//! furrow's dark), so it reads as the reference's twisted, fibrous wood; its
//! knots are raised rims round a dark pit. From a third of the height up,
//! whorls of boughs leave the trunk, turned on from whorl to whorl; each
//! bough's bare inner part is wood, and out along it lie a main frond and
//! (lower down) two side fronds splaying from it. A frond is a long blade,
//! widest a fifth of the way along and closing to a sharp tip, its two edges
//! cut into forward-pointing teeth and folded down from the midrib like a
//! low gable, so the half that faces the key light reads pale and the other
//! slate; its underside is a second skin in the shade tone. The boughs droop
//! low on the crown and rise near the top, where the spire ends in a thin
//! leader.
//!
//! The photoreal pines ([`crate::pine`]) are untouched: they are the asset in
//! every other style ([`Styled`]). The Gothic pines read the asset's
//! `height` (the middle pine's), `spread` and `grove` (3, the default: the
//! reference's three; 1 or 2: fewer).
//!
//! Learned from (ideas only, written fresh): dgreenheck/ez-tree (a tree as
//! levels of tapered sections, children from a start fraction on, a few
//! levels with many children for a conifer), GoodPie/modular_tree (a conical
//! crown shape sets the branch length by height; a golden-angle turn between
//! whorls) and a devlog on procedural pines (separate boughs in tiers, each
//! its own drooping piece).

use std::f32::consts::TAU;
use std::sync::OnceLock;

use evani_procedural::geo::Mesh;
use evani_procedural::noise::{hash, value3};
use evani_procedural::surface::{Surface, srgb_to_linear};
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, REALISM, Values};

type V3 = [f32; 3];

/// The art style this is the pine trees' version in (Gothic Hand-Drawn).
pub const GOTHIC: &str = "WK16";
const UP: V3 = [0.0, 1.0, 0.0];
/// The way to the studio's key light (from above, front right): fronds and
/// ridges facing it are the lighter tones.
const KEY: V3 = [0.42, 0.72, 0.55];
/// Metres of bark one unit of the bark paint's pattern covers.
const PATTERN: f32 = 3.0;
const GOLDEN: f32 = 2.399_963;

/// The pine trees in both their styles: Gothic Hand-Drawn here, every other
/// style the photoreal pines the asset was registered with.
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
        if style == GOTHIC {
            FnAsset { make, ..self.0 }.generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

// The paints, by part.
const FURROW: usize = 0;
const SIDE: usize = 1;
const PLATE: usize = 2;
const LIT: usize = 3;
const N_PALE: usize = 4;
const N_LIT: usize = 5;
const N_MID: usize = 6;
const N_SHADE: usize = 7;
const N_INK: usize = 8;
const TONES: usize = 9;

/// Colour A (sRGB bytes) of the block paint each tone wears: the bark
/// block's furrow, slate side, pale plate and palest lit plate; the needles
/// block's pale band, lit needles, body needles, shade needles and ink.
/// Picked by colour, so a block's own part order never matters.
const WEARS: [[u8; 3]; TONES] = [
    [53, 54, 65],
    [75, 76, 86],
    [105, 107, 118],
    [137, 138, 148],
    [173, 180, 193],
    [112, 121, 134],
    [68, 77, 91],
    [38, 44, 56],
    [18, 22, 32],
];

/// The paint of `list` whose colour A is nearest `srgb`.
fn nearest(list: &[Surface], srgb: [u8; 3]) -> Option<Surface> {
    let want = srgb.map(srgb_to_linear);
    let gap = |s: &Surface| {
        let a = s.base_rgb();
        (0..3).map(|k| (a[k] - want[k]).powi(2)).sum::<f32>()
    };
    list.iter()
        .copied()
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

/// Every paint of the Gothic pine bark block's piece (its folded version at
/// its own seed); empty when the block isn't compiled in.
fn bark_paints() -> Vec<Surface> {
    #[cfg(feature = "material-bark-pine")]
    {
        crate::pine_bark::gothic::piece(crate::pine_bark::gothic::SEED)
            .into_iter()
            .filter_map(|p| p.surface)
            .collect()
    }
    #[cfg(not(feature = "material-bark-pine"))]
    {
        Vec::new()
    }
}

/// Every paint of the Gothic pine needles block's shoot (its folded version
/// at its own seed); empty when the block isn't compiled in.
fn needle_paints() -> Vec<Surface> {
    #[cfg(feature = "material-needles-pine")]
    {
        crate::pine_needles::gothic::twig(crate::pine_needles::gothic::SEED, 0.2)
            .into_iter()
            .filter_map(|p| p.surface)
            .collect()
    }
    #[cfg(not(feature = "material-needles-pine"))]
    {
        Vec::new()
    }
}

/// The blocks' paints by tone, read once (`None`: its block is missing).
fn worn() -> &'static [Option<Surface>; TONES] {
    static WORN: OnceLock<[Option<Surface>; TONES]> = OnceLock::new();
    WORN.get_or_init(|| {
        let (bark, needles) = (bark_paints(), needle_paints());
        std::array::from_fn(|i| {
            if i < N_PALE {
                nearest(&bark, WEARS[i])
            } else {
                nearest(&needles, WEARS[i])
            }
        })
    })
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
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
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
    if dot(n, n) > 1e-8 {
        norm(n)
    } else {
        norm(cross(t, [t[1], t[2], t[0]]))
    }
}

/// `v` turned `a` radians round the unit axis `k`.
fn turn(v: V3, k: V3, a: f32) -> V3 {
    let (s, c) = a.sin_cos();
    add(
        add(mul(v, c), mul(cross(k, v), s)),
        mul(k, dot(k, v) * (1.0 - c)),
    )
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
        let f = cross(
            sub([vb[0], vb[1], vb[2]], [va[0], va[1], va[2]]),
            sub([vc[0], vc[1], vc[2]], [va[0], va[1], va[2]]),
        );
        if dot(f, f) < 1e-18 {
            return;
        }
        let n = [
            va[3] + vb[3] + vc[3],
            va[4] + vb[4] + vc[4],
            va[5] + vb[5] + vc[5],
        ];
        self.m.indices.extend_from_slice(&if dot(f, n) < 0.0 {
            [a, c, b]
        } else {
            [a, b, c]
        });
    }

    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// A flat triangle of three points facing `n`.
    fn flat(&mut self, p: [V3; 3], n: V3, uv: [[f32; 2]; 3]) {
        let v: [u32; 3] = std::array::from_fn(|i| self.vert(p[i], n, uv[i]));
        self.tri(v[0], v[1], v[2]);
    }

    /// A flat quad of four points facing `n`.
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
        let steps = steps.max(1);
        let last = c.len().saturating_sub(1).max(1);
        let at = |i: isize| c[(i.max(0) as usize).min(c.len() - 1)];
        let (mut p, mut r) = (Vec::with_capacity(steps + 1), Vec::with_capacity(steps + 1));
        for i in 0..=steps {
            let s = i as f32 / steps as f32 * last as f32;
            let k = (s.floor() as isize).min(last as isize - 1);
            let f = s - k as f32;
            let (a, b, cc, d) = (at(k - 1), at(k), at(k + 1), at(k + 2));
            let q: [f32; 4] = std::array::from_fn(|j| {
                0.5 * ((2.0 * b[j])
                    + (cc[j] - a[j]) * f
                    + (2.0 * a[j] - 5.0 * b[j] + 4.0 * cc[j] - d[j]) * f * f
                    + (3.0 * b[j] - a[j] - 3.0 * cc[j] + d[j]) * f * f * f)
            });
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
        let i = self
            .arc
            .partition_point(|&x| x <= s)
            .saturating_sub(1)
            .min(self.p.len().saturating_sub(2));
        let k = ((s - self.arc[i]) / (self.arc[i + 1] - self.arc[i]).max(1e-9)).clamp(0.0, 1.0);
        (
            lerp3(self.p[i], self.p[i + 1], k),
            self.r[i] + (self.r[i + 1] - self.r[i]) * k,
            norm(lerp3(self.n[i], self.n[i + 1], k)),
            norm(lerp3(self.b[i], self.b[i + 1], k)),
        )
    }

    /// The arc length at which the line first reaches height `y`.
    fn at_height(&self, y: f32) -> f32 {
        let i = self
            .p
            .iter()
            .position(|p| p[1] >= y)
            .unwrap_or(self.p.len() - 1);
        if i == 0 {
            return 0.0;
        }
        let (a, b) = (self.p[i - 1][1], self.p[i][1]);
        self.arc[i - 1]
            + (self.arc[i] - self.arc[i - 1]) * ((y - a) / (b - a).max(1e-9)).clamp(0.0, 1.0)
    }
}

/// The limb's wood: a tube in one paint, `sides` corners round, a little
/// lumpy.
fn tube(bin: &mut Bin, l: &Limb, sides: usize, lump: f32, seed: u32) {
    let girth = TAU * l.r.first().copied().unwrap_or(0.1);
    let base = bin.m.vertices.len() as u32;
    for i in 0..l.p.len() {
        for j in 0..=sides {
            let a = j as f32 / sides as f32 * TAU;
            let out = norm(add(mul(l.n[i], a.cos()), mul(l.b[i], a.sin())));
            let k = 1.0
                + lump
                    * (value3(
                        [
                            a.cos() * 1.4,
                            a.sin() * 1.4,
                            l.arc[i] / girth.max(0.01) * 2.0,
                        ],
                        seed,
                    ) - 0.5);
            bin.vert(
                add(l.p[i], mul(out, l.r[i] * k)),
                out,
                [a / TAU * girth / PATTERN, l.arc[i] / PATTERN],
            );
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

/// A limb in twisted, fibrous bark: its wood fluted into `ridges` ridges
/// that wind `twist` radians round it over its length, `depth` of its radius
/// high. Each ridge's flanks are ribbons in the bark block's paints: its
/// pale plate (now and then its palest) where it faces the light, its slate
/// across, the furrow's dark where turned away; the grooves between them
/// are the reference's ink lines winding up the trunk.
fn ridged(
    bins: &mut Bins,
    l: &Limb,
    ridges: usize,
    twist: f32,
    depth: f32,
    pale: f32,
    rng: &mut Rng,
) {
    let cols = ridges * 2;
    let rings = l.p.len();
    if rings < 2 {
        return;
    }
    let len = l.len().max(1e-6);
    let key = norm(KEY);
    let girth = TAU * l.r[0];
    // Each ridge wanders a little round its course, as twisted wood does.
    let wob: Vec<f32> = (0..cols).map(|_| rng.range(0.0, TAU)).collect();
    let angle = |i: usize, j: usize| {
        j as f32 / cols as f32 * TAU
            + twist * l.arc[i] / len
            + 0.12 * (l.arc[i] / (l.r[0] * 6.0) + wob[(j / 2 * 2) % cols]).sin()
    };
    let at = |i: usize, j: usize| {
        let a = angle(i, j);
        let out = norm(add(mul(l.n[i], a.cos()), mul(l.b[i], a.sin())));
        add(
            l.p[i],
            mul(
                out,
                l.r[i]
                    * if j.is_multiple_of(2) {
                        1.0 + depth
                    } else {
                        1.0 - depth
                    },
            ),
        )
    };
    let flank = |i: usize, j: usize| {
        let (a, b) = (at(i, j), at(i, j + 1));
        let along = norm(sub(l.p[(i + 1).min(rings - 1)], l.p[i.saturating_sub(1)]));
        let n = norm(cross(sub(b, a), along));
        let n = if dot(n, sub(lerp3(a, b, 0.5), l.p[i])) < 0.0 {
            mul(n, -1.0)
        } else {
            n
        };
        (a, b, n)
    };
    for j in 0..cols {
        let mut i = 0;
        while i + 1 < rings {
            let end = (i + 4 + (rng.unit() * 6.0) as usize).min(rings - 1);
            let lit = dot(flank((i + end) / 2, j).2, key);
            let pick = rng.unit();
            let tone = if lit < -0.45 || (lit < -0.1 && pick < 0.35) {
                FURROW
            } else if (j.is_multiple_of(2) || lit > 0.55) && lit > 0.0 && pick < pale {
                if lit > 0.65 && pick < pale * 0.3 {
                    LIT
                } else {
                    PLATE
                }
            } else {
                SIDE
            };
            let mut prev: Option<[u32; 2]> = None;
            for (q, &arc) in l.arc[..=end].iter().enumerate().skip(i) {
                let (a, b, n) = flank(q, j);
                let v = arc / PATTERN;
                let row = [
                    bins[tone].vert(a, n, [angle(q, j) / TAU * girth / PATTERN, v]),
                    bins[tone].vert(b, n, [angle(q, j + 1) / TAU * girth / PATTERN, v]),
                ];
                if let Some(p) = prev {
                    bins[tone].quad(p[0], p[1], row[1], row[0]);
                }
                prev = Some(row);
            }
            i = end;
        }
    }
}

/// A knot on the trunk at `s` m along, `a` radians round, `size` m across:
/// a raised rim of pale and slate bark round a dark pit sunk into the wood,
/// taller than wide.
fn knot(bins: &mut Bins, l: &Limb, s: f32, a: f32, size: f32) {
    let (c, r, n, b) = l.frame(s);
    let out = norm(add(mul(n, a.cos()), mul(b, a.sin())));
    let along = norm(sub(l.frame(s + 0.05).0, l.frame(s - 0.05).0));
    let across = cross(along, out);
    let centre = add(c, mul(out, r * 1.08));
    let key = norm(KEY);
    const K: usize = 10;
    let ring = |k: usize, w: f32, lift: f32| {
        let t = k as f32 / K as f32 * TAU;
        add(
            add(
                centre,
                add(mul(across, t.cos() * w), mul(along, t.sin() * w * 1.5)),
            ),
            mul(out, lift),
        )
    };
    let pit = add(centre, mul(out, -size * 0.5));
    for k in 0..K {
        let (o0, o1) = (ring(k, size, -size * 0.1), ring(k + 1, size, -size * 0.1));
        let (m0, m1) = (
            ring(k, size * 0.62, size * 0.28),
            ring(k + 1, size * 0.62, size * 0.28),
        );
        let (i0, i1) = (ring(k, size * 0.38, 0.0), ring(k + 1, size * 0.38, 0.0));
        let rim = norm(add(out, mul(sub(m0, centre), 1.0 / size)));
        let tone = if dot(rim, key) > 0.35 { PLATE } else { SIDE };
        bins[tone].face(
            [o0, o1, m1, m0],
            rim,
            [[0.0, 0.0], [0.1, 0.0], [0.1, 0.1], [0.0, 0.1]],
        );
        bins[FURROW].face(
            [m0, m1, i1, i0],
            norm(sub(out, mul(sub(m0, centre), 1.0 / size))),
            [[0.0, 0.0], [0.1, 0.0], [0.1, 0.1], [0.0, 0.1]],
        );
        bins[N_INK].flat([i0, i1, pit], out, [[0.0, 0.0], [0.1, 0.0], [0.05, 0.1]]);
    }
}

/// A frond: a long blade of foliage from `base` along `dir`, `len` m long,
/// lying square to `face` and sagging `droop` of its length by its tip. Its
/// half width peaks at `width` of its length a fifth of the way along and
/// closes to a sharp tip; each edge is cut into `teeth` forward-pointing
/// teeth, and the two halves fold down from the midrib by `fold`, so the
/// half facing the key light reads paler. `light` (0 deep in the crown .. 1
/// out on its lit side) and each half's own facing pick the tones; the
/// underside is a second skin in the shade tone and the midrib is inked.
#[allow(clippy::too_many_arguments)]
fn frond(
    bins: &mut Bins,
    base: V3,
    dir: V3,
    face: V3,
    len: f32,
    width: f32,
    droop: f32,
    teeth: usize,
    light: f32,
    veins: bool,
    rng: &mut Rng,
) {
    let dir = norm(dir);
    let face = square_to(face, dir);
    let across = cross(dir, face);
    let key = norm(KEY);
    let curl = rng.range(-0.08, 0.08);
    let fold = rng.range(0.35, 0.55);
    let spine = |s: f32| {
        add(
            base,
            mul(
                add(
                    add(mul(dir, s), mul(face, -droop * s.powf(1.7))),
                    mul(across, curl * s * s),
                ),
                len,
            ),
        )
    };
    let tangent = |s: f32| norm(sub(spine((s + 0.02).min(1.0)), spine((s - 0.02).max(0.0))));
    let half =
        |s: f32| width * len * (s / 0.2).min(1.0).powf(0.6) * ((1.0 - s) / 0.8).min(1.0).powf(0.85);
    // The frame across the blade at `s`: the way up off it and the way across.
    let frame = |s: f32| {
        let t = tangent(s);
        let f = square_to(face, t);
        (f, cross(t, f))
    };
    let edge = |s: f32, side: f32, k: f32| {
        let (f, a) = frame(s);
        let w = half(s) * k;
        add(spine(s), add(mul(a, side * w), mul(f, -fold * w)))
    };
    let thick = 0.012 * len;
    let end = 0.985;
    for side in [-1.0f32, 1.0] {
        let (f, a) = frame(0.3);
        let n = norm(add(f, mul(a, side * fold)));
        let lit = 0.5 * light + 0.38 * dot(n, key) + 0.12 * n[1] + rng.range(-0.06, 0.06);
        let tone = if lit > 0.86 {
            N_PALE
        } else if lit > 0.6 {
            N_LIT
        } else if lit > 0.36 {
            N_MID
        } else {
            N_SHADE
        };
        let under = if light < 0.25 { N_INK } else { N_SHADE };
        for k in 0..teeth {
            let s0 = k as f32 / teeth as f32 * end;
            let s1 = (k + 1) as f32 / teeth as f32 * end;
            let st = s0 + (s1 - s0) * 1.05;
            let (p0, p1) = (spine(s0), spine(s1));
            let notch0 = edge(s0, side, if k == 0 { 0.2 } else { 0.5 });
            let tip = edge(st.min(end), side, 1.0);
            let notch1 = edge(s1, side, 0.5);
            let uv = |s: f32, w: f32| [0.5 + side * w * 0.5, s];
            for (tri, uvs) in [
                ([p0, notch0, tip], [uv(s0, 0.0), uv(s0, 0.5), uv(st, 1.0)]),
                ([p0, tip, p1], [uv(s0, 0.0), uv(st, 1.0), uv(s1, 0.0)]),
                ([p1, tip, notch1], [uv(s1, 0.0), uv(st, 1.0), uv(s1, 0.5)]),
            ] {
                bins[tone].flat(tri, n, uvs);
                let down = mul(f, -thick);
                bins[under].flat(tri.map(|p| add(p, down)), mul(n, -1.0), uvs);
            }
            // The pen's stroke from the midrib out to each tooth of a lit frond.
            if veins && tone != N_SHADE && k + 1 < teeth {
                let (q0, q1) = (lerp3(p0, p1, 0.4), lerp3(spine(st.min(end)), tip, 0.72));
                let w = 0.006 * len;
                let lift = mul(f, 0.004 * len);
                let side_way = mul(norm(cross(sub(q1, q0), f)), w);
                bins[N_INK].face(
                    [
                        add(sub(q0, side_way), lift),
                        add(add(q0, side_way), lift),
                        add(q1, lift),
                        add(add(q1, mul(side_way, 0.2)), lift),
                    ],
                    n,
                    [[0.5, 0.5]; 4],
                );
            }
        }
        // The very tip: the last span closes to a point.
        let (p0, tipv) = (spine(end), spine(1.0));
        let notch = edge(end, side, 0.5);
        bins[tone].flat(
            [p0, notch, tipv],
            n,
            [[0.5, end], [0.5 + side * 0.25, end], [0.5, 1.0]],
        );
    }
    // The midrib, inked, standing just proud of the fold.
    let (f, _) = frame(0.4);
    let lift = mul(f, 0.006 * len);
    for (s0, s1, w0, w1) in [
        (0.0f32, 0.35f32, 0.016f32, 0.012f32),
        (0.35, 0.7, 0.012, 0.007),
        (0.7, 0.95, 0.007, 0.002),
    ] {
        let (p, q) = (spine(s0), spine(s1));
        let side = norm(cross(sub(q, p), f));
        let (a, c) = (mul(side, w0 * len), mul(side, w1 * len));
        bins[N_INK].face(
            [
                add(sub(p, a), lift),
                add(add(p, a), lift),
                add(add(q, c), lift),
                add(sub(q, c), lift),
            ],
            f,
            [[0.5, 0.5]; 4],
        );
    }
}

/// What one pine is built with.
struct Tree {
    /// Its foot, its height (m) and its turn round y.
    at: V3,
    h: f32,
    yaw: f32,
    /// The crown's width over the usual.
    spread: f32,
    /// The mesh density (1 High).
    density: f32,
    /// The middle pine: more whorls, fronds with the pen's strokes, more
    /// roots and knots.
    hero: bool,
}

/// One pine: its trunk, knots, roots, dead twigs, the whorls of boughs with
/// their fronds, and the spire.
fn pine(bins: &mut Bins, t: &Tree, seed: u32) {
    let mut rng = Rng(hash(seed ^ 0x7069_6e47));
    let d = t.density;
    let h = t.h;
    let (sy, cy) = t.yaw.sin_cos();
    let place = |p: [f32; 4]| {
        [
            t.at[0] + (p[0] * cy + p[2] * sy) * h,
            t.at[1] + p[1] * h,
            t.at[2] + (-p[0] * sy + p[2] * cy) * h,
            p[3] * h,
        ]
    };
    // The trunk: flaring at the foot, swaying a little as it climbs, closing
    // to a thin leader at the spire's tip.
    let sway = [
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    ];
    let trunk_pts: Vec<[f32; 4]> = [
        [0.0, -0.01, 0.0, 0.07],
        [0.0, 0.035, 0.0, 0.047],
        [0.012 * sway[0], 0.12, 0.006 * sway[1], 0.034],
        [-0.016 * sway[0], 0.27, 0.01 * sway[2], 0.029],
        [0.012 * sway[1], 0.45, -0.008 * sway[0], 0.023],
        [-0.008 * sway[2], 0.62, 0.006 * sway[1], 0.016],
        [0.005 * sway[0], 0.78, 0.0, 0.01],
        [0.0, 0.9, 0.0, 0.0055],
        [0.0, 1.0, 0.0, 0.0012],
    ]
    .into_iter()
    .map(place)
    .collect();
    let trunk = Limb::through(&trunk_pts, (36.0 * d) as usize + 10);
    ridged(
        bins,
        &trunk,
        ((if t.hero { 30.0 } else { 22.0 }) * d.sqrt())
            .round()
            .max(6.0) as usize,
        if t.hero { 3.4 } else { 2.8 },
        0.16,
        0.85,
        &mut rng,
    );
    // Knots: dark eyes in the lower trunk.
    for k in 0..if t.hero { 3 } else { 2 } {
        let s = trunk.at_height(t.at[1] + h * rng.range(0.1, 0.42));
        let a = (k as f32 + rng.range(0.0, 0.6)) * TAU / 3.0 + 0.6;
        let size = trunk.frame(s).1 * rng.range(0.32, 0.45);
        knot(bins, &trunk, s, a, size);
    }
    // The roots: buttresses out of the foot that snake over the floor and
    // dive into it, each forking on its way.
    let roots = if t.hero { 9 } else { 7 };
    for i in 0..roots {
        let a = (i as f32 + rng.range(-0.3, 0.3)) / roots as f32 * TAU;
        let (x, z) = (a.cos(), a.sin());
        let reach = rng.range(0.13, 0.22);
        let bend = rng.range(0.6, 1.4) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let side = [-z * bend, 0.0, x * bend];
        let r0 = rng.range(0.012, 0.018);
        let on = |f: f32, wig: f32, y: f32, r: f32| {
            [
                x * (0.035 + (reach - 0.035) * f) + side[0] * wig * reach,
                y,
                z * (0.035 + (reach - 0.035) * f) + side[2] * wig * reach,
                r,
            ]
        };
        let (w1, w2) = (rng.range(0.4, 1.3), rng.range(0.4, 1.3));
        let pts = [
            on(0.0, 0.0, 0.06, r0 * 1.3),
            on(0.2, 0.08 * w1, 0.028, r0 * 1.05),
            on(0.42, 0.05 * w1, 0.014, r0 * 0.82),
            on(0.62, -0.07 * w2, 0.008, r0 * 0.6),
            on(0.82, -0.03 * w2, 0.004, r0 * 0.4),
            on(1.0, 0.05, -0.004, r0 * 0.18),
        ];
        let root = Limb::through(&pts.map(place), (12.0 * d) as usize + 4);
        ridged(
            bins,
            &root,
            ((8.0 * d.sqrt()).round() as usize).max(3),
            1.1,
            0.2,
            0.85,
            &mut rng,
        );
        let tw = if rng.unit() < 0.5 { 0.8 } else { -0.8 };
        let (fx, fz) = ((a + tw).cos(), (a + tw).sin());
        let p = pts[3];
        let long = reach * rng.range(0.3, 0.45);
        let fork = [
            p,
            [
                p[0] + fx * long * 0.5,
                0.004,
                p[2] + fz * long * 0.5,
                p[3] * 0.6,
            ],
            [p[0] + fx * long, -0.004, p[2] + fz * long, p[3] * 0.2],
        ];
        tube(
            &mut bins[SIDE],
            &Limb::through(&fork.map(place), (4.0 * d) as usize + 2),
            5,
            0.3,
            seed ^ (i as u32 + 77),
        );
    }
    // Dead twigs: bare, crooked little branches low on the trunk, below
    // the crown, forking once.
    let base_y = if t.hero { 0.37 } else { 0.32 };
    for k in 0..if t.hero { 7 } else { 5 } {
        let y = t.at[1] + h * rng.range(0.14, base_y + 0.06);
        let s = trunk.at_height(y);
        let (c, r, _, _) = trunk.frame(s);
        let a = rng.range(0.0, TAU) + k as f32 * GOLDEN;
        let out = [a.cos(), rng.range(0.05, 0.4), a.sin()];
        let out = norm(out);
        let long = h * rng.range(0.05, 0.1);
        let kink = mul(
            square_to(
                [
                    rng.range(-1.0, 1.0),
                    rng.range(-0.5, 0.5),
                    rng.range(-1.0, 1.0),
                ],
                out,
            ),
            long * 0.18,
        );
        let p0 = add(c, mul(out, r * 0.8));
        let p1 = add(add(p0, mul(out, long * 0.5)), kink);
        let p2 = add(p0, mul(add(out, [0.0, 0.12, 0.0]), long));
        let w = (r * 0.18).max(0.002 * h);
        tube(
            &mut bins[SIDE],
            &Limb::through(
                &[
                    [p0[0], p0[1], p0[2], w],
                    [p1[0], p1[1], p1[2], w * 0.6],
                    [p2[0], p2[1], p2[2], w * 0.15],
                ],
                5,
            ),
            4,
            0.2,
            seed ^ (k + 31),
        );
        for f in 0..2 {
            let q = lerp3(p0, p2, if f == 0 { 0.45 } else { 0.72 });
            let way = norm(add(
                turn(out, UP, if f == 0 { 0.7 } else { -0.6 }),
                [0.0, rng.range(-0.1, 0.4), 0.0],
            ));
            let q2 = add(q, mul(way, long * rng.range(0.25, 0.4)));
            tube(
                &mut bins[FURROW],
                &Limb::through(
                    &[
                        [q[0], q[1], q[2], w * 0.45],
                        [q2[0], q2[1], q2[2], w * 0.08],
                    ],
                    2,
                ),
                3,
                0.0,
                seed,
            );
        }
    }
    // The crown: whorls of boughs from its base to the spire, each turned
    // on from the last. The bough's length follows the cone's outline; low
    // boughs droop, high ones rise.
    let tiers = ((if t.hero { 19.0 } else { 15.0 }) * (0.65 + 0.35 * d)).round() as usize;
    let reach = 0.205 * t.spread;
    let mut spin = rng.range(0.0, TAU);
    for i in 0..tiers {
        let u = i as f32 / (tiers - 1).max(1) as f32;
        let y = base_y + (0.975 - base_y) * u.powf(0.8);
        let cone =
            reach * ((1.0 - y) / (1.0 - base_y)).powf(0.8) * (1.0 - 0.12 * (1.0 - u).powi(6))
                + 0.026;
        let s = trunk.at_height(t.at[1] + y * h);
        let (c, r, _, _) = trunk.frame(s);
        let n = if u < 0.7 {
            6
        } else if u < 0.9 {
            5
        } else {
            4
        };
        spin += GOLDEN;
        for b in 0..n {
            let az = spin + b as f32 / n as f32 * TAU + rng.range(-0.25, 0.25);
            let out = [az.cos(), 0.0, az.sin()];
            // Low boughs leave level and hang; high ones lift.
            let rise = -0.3 + 0.12 * u + rng.range(-0.08, 0.08);
            let dir = norm(add(out, [0.0, rise, 0.0]));
            let long = cone * h * rng.range(0.88, 1.12);
            let droop = (0.4 - 0.1 * u + rng.range(-0.06, 0.06)).max(0.1);
            let start = add(c, mul(out, r * 0.7));
            // How the bough sits toward the key light, out on the crown.
            let side_lit = dot(norm([out[0], 0.0, out[2]]), norm([KEY[0], 0.0, KEY[2]]));
            let light = (0.36 + 0.3 * side_lit + 0.15 * u + rng.range(-0.1, 0.1)).clamp(0.05, 1.0);
            // The bare inner part of the bough.
            let w = (r * 0.3).clamp(0.0015 * h, 0.008 * h);
            let mid = add(start, mul(add(dir, [0.0, -0.08 * droop, 0.0]), long * 0.2));
            let bare = 0.14 + 0.41 * (1.0 - u).powi(2);
            let reach_to = add(
                start,
                mul(add(dir, [0.0, -0.18 * droop, 0.0]), long * (bare + 0.1)),
            );
            tube(
                &mut bins[SIDE],
                &Limb::through(
                    &[
                        [start[0], start[1], start[2], w],
                        [mid[0], mid[1], mid[2], w * 0.75],
                        [reach_to[0], reach_to[1], reach_to[2], w * 0.45],
                    ],
                    3,
                ),
                4,
                0.0,
                seed,
            );
            let face = norm(add(UP, mul(out, -0.15)));
            let teeth = ((if t.hero { 11.0 } else { 8.0 }) * (0.55 + 0.45 * d))
                .round()
                .max(4.0) as usize;
            let veins = t.hero && d > 0.6;
            let fbase = add(
                start,
                mul(
                    add(dir, [0.0, -0.15 * droop, 0.0]),
                    long * (bare - 0.12).max(0.0),
                ),
            );
            frond(
                bins,
                fbase,
                dir,
                face,
                long * (1.08 - bare),
                0.3,
                droop,
                teeth,
                light,
                veins,
                &mut rng,
            );
            // Two side fronds splay out from the bough on the lower crown.
            if u < 0.9 {
                for sgn in [-1.0f32, 1.0] {
                    let way = norm(add(
                        turn(dir, face, sgn * rng.range(0.4, 0.65)),
                        [0.0, -0.05, 0.0],
                    ));
                    let from = add(
                        start,
                        mul(
                            add(dir, [0.0, -0.2 * droop, 0.0]),
                            long * (bare + rng.range(0.02, 0.12)),
                        ),
                    );
                    let sub_teeth = (teeth * 2 / 3).max(3);
                    frond(
                        bins,
                        add(from, [0.0, -0.01 * h, 0.0]),
                        way,
                        face,
                        long * rng.range(0.5, 0.62),
                        0.28,
                        droop * 0.9,
                        sub_teeth,
                        light - 0.08,
                        false,
                        &mut rng,
                    );
                }
            }
        }
        // A short bough or two between whorls on the lower crown, darker:
        // the layered depth between the tiers.
        if t.hero && u < 0.7 && d > 0.5 {
            let az = spin + rng.range(0.0, TAU);
            let out = [az.cos(), 0.0, az.sin()];
            let dir = norm(add(out, [0.0, -0.2, 0.0]));
            let start = add(c, mul(dir, r * 0.7 + cone * h * 0.3));
            let long = cone * h * 0.5;
            let teeth = if t.hero { 6 } else { 5 };
            frond(
                bins,
                add(start, [0.0, -0.02 * h, 0.0]),
                dir,
                UP,
                long,
                0.19,
                0.45,
                teeth,
                0.2,
                false,
                &mut rng,
            );
        }
    }
}

/// Where the pines stand: x and z in the middle pine's heights, their
/// height over its own and their turn. The middle pine first, then the
/// one on the left and the one on the right, a little behind it.
const GROVE: [[f32; 4]; 3] = [
    [0.0, 0.0, 1.0, 0.0],
    [-0.345, -0.06, 0.815, 1.9],
    [0.35, -0.1, 0.77, 4.1],
];

/// The library asset in the Gothic Hand-Drawn style: the pines standing in
/// a row at the origin, the tallest in the middle (seen from +z).
fn make(v: &Values, seed: u32) -> Output {
    let h = v.f("height").clamp(2.0, 50.0);
    let d = v.density().clamp(0.25, 1.0);
    let spread = v.f("spread").clamp(0.5, 1.6);
    let grove = (v.f("grove").round().max(1.0) as usize).min(GROVE.len());
    let mut bins: Bins = Default::default();
    for (i, g) in GROVE.iter().take(grove).enumerate() {
        let t = Tree {
            at: [g[0] * h, 0.0, g[1] * h],
            h: h * g[2],
            yaw: g[3],
            spread,
            density: if i == 0 { d } else { d * 0.85 },
            hero: i == 0,
        };
        pine(
            &mut bins,
            &t,
            seed.wrapping_add((i as u32).wrapping_mul(104_729)),
        );
    }
    let worn = worn();
    // What a part draws flat in when its block is missing (never a stand-in paint).
    let flat = |i: usize| WEARS[i].map(srgb_to_linear);
    let parts = bins
        .into_iter()
        .enumerate()
        .filter(|(_, b)| !b.m.indices.is_empty())
        .map(|(i, b)| match worn[i] {
            Some(s) => Part::surfaced_uv(b.m, s, b.uv),
            None => Part::new(b.m, flat(i)),
        });
    Output::Parts(parts.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(density: f32) -> Output {
        let lib = crate::registry();
        let specs = evani_procedural::Registry::specs(lib.get("trees-pine-trees").unwrap());
        make(&Values::defaults(&specs).with_density(density), 1)
    }

    /// The server's limit for an object at the High tier, with room to spare.
    #[test]
    fn the_group_is_within_the_triangle_budget() {
        let o = group(1.0);
        assert!(o.is_valid());
        let t = o.triangles();
        assert!((40_000..=97_000).contains(&t), "{t} triangles");
        let low = group(0.25).triangles();
        assert!(low < t * 3 / 4, "a lower tier is lighter: {low} of {t}");
        eprintln!("gothic pines: {t} triangles at High, {low} at Low");
    }

    /// It stands on the floor (its roots dive a little way into it), the
    /// middle pine its height tall, the group wider than half its height.
    #[test]
    fn the_pines_stand_at_their_height() {
        let (lo, hi) = group(1.0).bounds().unwrap();
        assert!(
            lo[1] > -0.5 && (13.0..=14.6).contains(&hi[1]),
            "{lo:?} {hi:?}"
        );
        assert!(
            hi[0] - lo[0] > 7.0,
            "three pines side by side: {lo:?} {hi:?}"
        );
    }

    /// Both blocks are linked: every part wears a block paint.
    #[test]
    fn every_part_wears_a_block_paint() {
        let Output::Parts(parts) = group(1.0) else {
            panic!("parts")
        };
        assert!(parts.iter().all(|p| p.surface.is_some()));
        assert!(worn().iter().all(Option::is_some));
    }

    /// The same seed gives the same trees; another seed, others.
    #[test]
    fn it_is_deterministic_and_seeded() {
        let lib = crate::registry();
        let specs = evani_procedural::Registry::specs(lib.get("trees-pine-trees").unwrap());
        let v = Values::defaults(&specs);
        assert_eq!(make(&v, 5), make(&v, 5));
        assert_ne!(make(&v, 5), make(&v, 6));
    }

    /// Every other style is still the photoreal pines; Gothic is native.
    #[test]
    fn the_photoreal_pines_are_untouched() {
        let lib = crate::registry();
        let reg = evani_core::params::ParamRegistry::new();
        let real = lib.generate(&reg, "trees-pine-trees", REALISM).unwrap();
        let goth = lib.generate(&reg, "trees-pine-trees", GOTHIC).unwrap();
        assert!(!goth.fallback && goth.style == GOTHIC && real.style == REALISM);
        assert_ne!(real.output, goth.output);
    }
}
