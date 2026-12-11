// evani-block mod: feature = "trees-cypress-trees"
// The cypress trees in the Gothic Hand-Drawn style (Evani.commons column
// 195): the library's default; the plain cypress behind its `photoreal` param.

//! Cypress trees, Gothic Hand-Drawn (trees-cypress-trees; Evani.commons
//! column 195): a tall cypress drawn in ink and a cold grey wash, as its
//! reference draws one. The tree stands on the ground at the origin.
//!
//! The crown is a narrow flame: widest just above its foot, closing as
//! `1 - t^1.4` to a sharp tip (measured from the reference's outline). It is
//! built as the reference's hand builds it: a dark spindle inside, and on it
//! a few hundred flame-shaped clumps of foliage, each a thin, arched tongue
//! with serrated edges that springs from the spindle, leans out and curls up
//! towards its tip. The clumps sit on a golden-angle spiral up the crown and
//! all lean the same way round it, so the crown reads as one swirl; the dark
//! spindle shows through between them as the deep ink gaps.
//!
//! The style is in the shapes and the tones: every facet of a clump is laid
//! in one of four near tones of one cold blue-grey by how it faces the
//! studio's key light and how far out on the crown it sits (the deep, the
//! shade, the faces, the lit edges), and the pen's marks are real, thin
//! geometry: a dark vein down each clump and two side strokes towards its
//! teeth. The trunk is short and fluted, its foot spreading into root
//! buttresses; it stands in a low mound of earth with a few broken stones,
//! tufts of grass and short ink strokes round the foot (`ground` 0 drops
//! the mound). In a game without the recipe stage the painted parts draw
//! flat in their tones.
//!
//! Written fresh for Evani.Dev. The flame crown and the golden-angle spiral
//! are long-standing tree-making ideas (a crown envelope that sets the
//! branch length by height; phyllotaxis at 137.5 degrees); the wash helper
//! is this library's Gothic boulders' (column 194), copied so the module
//! stands alone.
//!
//! `photoreal` 1 gives the plain cypress (the asset before this column) at
//! its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, shapes as sh};

type V3 = [f32; 3];

/// The defaults: the tree's height and the crown's widest width (m), the
/// foliage's colour and the bark's (linear).
pub const HEIGHT: f32 = 12.0;
pub const WIDTH: f32 = 4.5;
pub const COLOR: V3 = [0.085, 0.09, 0.115];
pub const BARK: V3 = [0.06, 0.062, 0.075];

pub const PARAMS: [P; 9] = [
    P::num("height", HEIGHT, 4.0, 25.0)
        .unit("m")
        .describe("Tree height (m)"),
    P::num("width", WIDTH, 0.6, 6.0)
        .unit("m")
        .describe("Crown width at its widest, just above the foot (m)"),
    P::color("color", COLOR).describe("Foliage colour"),
    P::color("bark", BARK).describe("Bark colour"),
    P::num("clumps", 1.0, 0.3, 1.6)
        .describe("How many flame-shaped clumps of foliage, over the usual"),
    P::num("swirl", 1.0, 0.0, 2.0)
        .describe("How far the clumps lean round the crown (0: straight up)"),
    P::num("hatch", 1.0, 0.0, 2.0)
        .describe("The ink: veins and strokes drawn on the clumps (0: none)"),
    P::num("ground", 1.0, 0.0, 1.0)
        .step(1.0)
        .describe("The mound of earth, stones and grass at the foot (0: none)"),
    P::num("photoreal", 0.0, 0.0, 1.0)
        .step(1.0)
        .describe("1: the plain cypress (its own defaults) instead of the Gothic drawing"),
];

/// The plain cypress's own params (the asset before column 195).
const PLAIN: [P; 4] = [
    P::num("height", 12.0, 4.0, 25.0),
    P::num("width", 1.8, 0.6, 4.0),
    P::color("color", [0.05, 0.14, 0.05]),
    P::color("bark", [0.24, 0.16, 0.1]),
];

/// The ink (veins, strokes, the spindle), the earth, the stones and the
/// grass.
const INK: V3 = [0.006, 0.007, 0.011];
const DEEP: V3 = [0.022, 0.024, 0.032];
const EARTH: V3 = [0.085, 0.088, 0.105];
const STONE: V3 = [0.16, 0.165, 0.19];
const GRASS: V3 = [0.1, 0.105, 0.125];
/// The foliage's four tones over its colour (deep, shade, faces, lit
/// edges) and the bark's three.
pub const LEAVES: [f32; 4] = [0.55, 1.6, 3.3, 6.4];
const BARKS: [f32; 3] = [0.5, 1.0, 1.7];
/// The studio's key light (from above on the right, in front), for the
/// tones.
const KEY: V3 = [0.5, 0.72, 0.48];
const UP: V3 = [0.0, 1.0, 0.0];
/// The golden angle (radians).
const GOLDEN: f32 = 2.399_963;
/// The crown's foot over the tree's height.
const FOOT: f32 = 0.09;
/// The clumps at the usual amount and the most there may be.
const CLUMPS: f32 = 520.0;
const MOST: u32 = 640;
/// Stations along a clump.
const N: usize = 8;

/// The meshes the tree is laid into, by tone.
#[derive(Default)]
struct Kit {
    ink: MeshBuilder,
    deep: MeshBuilder,
    leaves: [MeshBuilder; 4],
    bark: [MeshBuilder; 3],
    earth: MeshBuilder,
    grass: MeshBuilder,
}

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
    [
        a[1] * c[2] - a[2] * c[1],
        a[2] * c[0] - a[0] * c[2],
        a[0] * c[1] - a[1] * c[0],
    ]
}

fn dot(a: V3, c: V3) -> f32 {
    a[0] * c[0] + a[1] * c[1] + a[2] * c[2]
}

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// One flat triangle facing `side` (its normal turned towards it), unless it
/// has no area; its normal.
fn tri(m: &mut MeshBuilder, a: V3, b: V3, c: V3, side: V3) -> Option<V3> {
    let n = cross(sub(b, a), sub(c, a));
    if dot(n, n) < 1e-14 {
        return None;
    }
    let mut n = normalize(n);
    if dot(n, side) < 0.0 {
        n = mul(n, -1.0);
    }
    let i = m.vertex(a, n);
    m.vertex(b, n);
    m.vertex(c, n);
    m.tri(i, i + 1, i + 2);
    Some(n)
}

/// The normal a triangle would have, turned towards `side`.
fn normal_of(a: V3, b: V3, c: V3, side: V3) -> Option<V3> {
    let n = cross(sub(b, a), sub(c, a));
    if dot(n, n) < 1e-14 {
        return None;
    }
    let n = normalize(n);
    Some(if dot(n, side) < 0.0 { mul(n, -1.0) } else { n })
}

/// The crown's radius at `t` (0 its foot, 1 its tip) over its widest:
/// rounded in under the foot, widest just above it, closing to the tip.
pub fn profile(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (1.0 - t.powf(1.4)) * (0.7 + 0.3 * smooth(t / 0.1))
}

/// The tree's shape, in metres.
#[derive(Clone, Copy)]
struct Crown {
    h: f32,
    r: f32,
    foot: f32,
}

impl Crown {
    /// Height `y` as a share of the crown (0 its foot, 1 the tip).
    fn t(&self, y: f32) -> f32 {
        (y - self.foot) / (self.h - self.foot)
    }

    fn y(&self, t: f32) -> f32 {
        self.foot + t * (self.h - self.foot)
    }

    /// The crown's radius at height `y`.
    fn radius(&self, y: f32) -> f32 {
        self.r * profile(self.t(y))
    }
}

/// One clump: where it springs from, the way it grows (`d`), its side
/// (`s`), its outer face (`o`), its length, width and how it bends.
struct Clump {
    base: V3,
    d: V3,
    s: V3,
    o: V3,
    len: f32,
    wid: f32,
    curl: f32,
    side: f32,
    id: u32,
}

/// A clump's width along it (0 at its foot .. 1 at its tip): a flame,
/// half wide at its foot, widest a third of the way, pointed at the tip.
fn width_at(t: f32) -> f32 {
    let x = 0.1 + 0.9 * t.clamp(0.0, 1.0);
    (std::f32::consts::PI * x.powf(0.75)).sin().max(0.0)
}

/// A tone (0 deep .. 3 lit) from a facet's value.
fn band(v: f32) -> usize {
    if v < 0.3 {
        0
    } else if v < 0.52 {
        1
    } else if v < 0.74 {
        2
    } else {
        3
    }
}

/// One vertex with its own normal.
fn vert(m: &mut MeshBuilder, p: V3, n: V3) -> u32 {
    m.vertex(p, n)
}

/// A triangle with a normal at each corner (soft shading across a clump),
/// unless it has no area.
fn tri_soft(m: &mut MeshBuilder, p: [V3; 3], n: [V3; 3]) {
    let c = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    if dot(c, c) < 1e-14 {
        return;
    }
    let i = vert(m, p[0], n[0]);
    vert(m, p[1], n[1]);
    vert(m, p[2], n[2]);
    m.tri(i, i + 1, i + 2);
}

/// One flame-shaped clump: an arched outer face of four strips and a flat
/// inner face of two, meeting at serrated edges; its vein and side strokes
/// as ink laid on it. The outer face is shaded soft and laid in bands of
/// tone: dark at its foot by the spindle, lighter up to its tip, lightest
/// where the clump faces the key light from the crown's outside.
fn clump(k: &mut Kit, cr: &Crown, f: &Clump, hatch: f32, seed: u32) {
    // The spine bends up (curl) and a little sideways along the clump.
    let lift = sub(UP, mul(f.d, dot(f.d, UP)));
    let lift = if dot(lift, lift) < 1e-6 {
        f.o
    } else {
        normalize(lift)
    };
    let seg = f.len / N as f32;
    let mut top: Vec<[V3; 5]> = Vec::with_capacity(N + 1);
    let mut under: Vec<[V3; 3]> = Vec::with_capacity(N + 1);
    let mut outs: Vec<V3> = Vec::with_capacity(N + 1);
    for i in 0..=N {
        let t = i as f32 / N as f32;
        let spine = add(
            f.base,
            add(
                mul(f.d, f.len * t),
                add(
                    mul(lift, f.len * f.curl * t * t),
                    mul(f.s, f.len * f.side * t * t),
                ),
            ),
        );
        let tangent = normalize(add(
            f.d,
            add(mul(lift, 2.0 * f.curl * t), mul(f.s, 2.0 * f.side * t)),
        ));
        let o = {
            let o = sub(f.o, mul(tangent, dot(f.o, tangent)));
            if dot(o, o) < 1e-6 { f.o } else { normalize(o) }
        };
        let w = f.wid * width_at(t);
        let th = f.wid * 0.13 * width_at(t);
        // Teeth: every other station one edge reaches out and forward, the
        // sides taking turns (a flicker, not an arrowhead).
        let tooth = i % 2 == 1 && i < N - 2;
        let left = (i as u32 / 2 + f.id).is_multiple_of(2);
        let big = (
            w * sh::range(seed, f.id * 16 + i as u32, 3, 1.3, 1.7),
            seg * 0.8,
        );
        let small = (w * 0.8, 0.0);
        let ((wl, fl), (wr, fr)) = match (tooth, left) {
            (true, true) => (big, (w * 0.92, seg * 0.2)),
            (true, false) => ((w * 0.92, seg * 0.2), big),
            _ => (small, small),
        };
        // The edges fall back towards the spindle: a gouge, arched outwards.
        let edge = |u: f32, we: f32, fwd: f32| {
            add(
                add(spine, mul(f.s, u * we)),
                add(mul(tangent, fwd), mul(o, -0.18 * we)),
            )
        };
        let (l, r) = (edge(-1.0, wl, fl), edge(1.0, wr, fr));
        let row = |u: f32, h: f32| {
            add(
                add(spine, mul(f.s, u * w)),
                mul(o, h * (1.0 - u * u) - 0.18 * w * u * u),
            )
        };
        top.push([l, row(-0.5, th), row(0.0, th), row(0.5, th), r]);
        under.push([l, row(0.0, -th * 0.5), r]);
        outs.push(o);
    }
    let key = normalize(KEY);
    // Half-Lambert: the shade side still has a little light.
    let lit = 0.5 + 0.5 * dot(f.o, key);
    // How far out on the crown the clump's middle is.
    let mid = top[N / 2][2];
    let out =
        ((mid[0] * mid[0] + mid[2] * mid[2]).sqrt() / cr.radius(mid[1]).max(0.05) - 0.6) / 0.5;
    let base_v =
        0.06 + 0.42 * lit + 0.3 * out.clamp(0.0, 1.0) + sh::range(seed, f.id, 30, -0.08, 0.08);
    const U: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];
    let soft = |i: usize, j: usize| normalize(add(outs[i], mul(f.s, U[j] * 0.75)));
    for i in 0..N {
        let t = (i as f32 + 0.5) / N as f32;
        for j in 0..4 {
            let uj = (U[j] + U[j + 1]) * 0.5;
            let v = base_v + 0.5 * (t - 0.3) - 0.1 * uj.abs() + 0.08 * uj * dot(f.s, key).signum();
            let tone = band(v);
            let (a, b, c, e) = ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1));
            for (p, q, r) in [(a, b, c), (a, c, e)] {
                tri_soft(
                    &mut k.leaves[tone],
                    [top[p.0][p.1], top[q.0][q.1], top[r.0][r.1]],
                    [soft(p.0, p.1), soft(q.0, q.1), soft(r.0, r.1)],
                );
            }
        }
        // The inner face, in the deep tone.
        let back = mul(outs[i], -1.0);
        for j in 0..2 {
            let (a, b, c, e) = (
                under[i][j],
                under[i + 1][j],
                under[i + 1][j + 1],
                under[i][j + 1],
            );
            tri(&mut k.leaves[0], a, b, c, back);
            tri(&mut k.leaves[0], a, c, e, back);
        }
    }
    if hatch <= 0.0 {
        return;
    }
    // The vein: a dark stroke down the clump's middle, laid on it.
    let off = f.wid * 0.012;
    let mut last: Option<(V3, V3)> = None;
    for i in 1..N - 2 {
        let t = i as f32 / N as f32;
        let (m, o) = (top[i][2], outs[i]);
        let w = f.wid * (0.015 + 0.025 * hatch.min(1.5)) * (1.0 - t);
        let c = add(m, mul(o, off));
        let (l, r) = (add(c, mul(f.s, -w)), add(c, mul(f.s, w)));
        if let Some((pl, pr)) = last {
            tri(&mut k.ink, pl, pr, r, o);
            tri(&mut k.ink, pl, r, l, o);
        }
        last = Some((l, r));
    }
    // Two side strokes from the vein out towards a tooth.
    for (from, to, col) in [(2usize, 3usize, 1usize), (4, 5, 3)] {
        if sh::range(seed, f.id, 40 + from as u32, 0.0, 1.0) > 0.45 * hatch + 0.2 {
            continue;
        }
        let a = add(top[from][2], mul(outs[from], off));
        let b = add(top[to][col], mul(outs[to], off * 1.5));
        let w = f.wid * 0.025;
        tri(
            &mut k.ink,
            add(a, mul(f.s, -w)),
            add(a, mul(f.s, w)),
            b,
            outs[to],
        );
    }
}

/// The dark spindle the clumps spring from, a surface of revolution in the
/// deep ink.
fn spindle(k: &mut Kit, cr: &Crown, trunk: f32) {
    const RINGS: usize = 28;
    const SEGS: usize = 14;
    let ring = |j: usize| {
        let t = -0.04 + 1.04 * j as f32 / RINGS as f32;
        let full = ((0.58 - 0.2 * t) * cr.r * profile(t)).max(trunk * (1.0 - t));
        let r = if j == RINGS {
            0.0
        } else {
            trunk + (full - trunk) * smooth((t + 0.04) / 0.16)
        };
        (cr.y(t), r)
    };
    for j in 0..RINGS {
        let ((y0, r0), (y1, r1)) = (ring(j), ring(j + 1));
        for s in 0..SEGS {
            let (a0, a1) = (
                s as f32 / SEGS as f32 * sh::TAU,
                (s + 1) as f32 / SEGS as f32 * sh::TAU,
            );
            let p = |y: f32, r: f32, a: f32| [r * a.cos(), y, r * a.sin()];
            let out = [((a0 + a1) * 0.5).cos(), 0.2, ((a0 + a1) * 0.5).sin()];
            tri(
                &mut k.deep,
                p(y0, r0, a0),
                p(y1, r1, a0),
                p(y1, r1, a1),
                out,
            );
            tri(
                &mut k.deep,
                p(y0, r0, a0),
                p(y1, r1, a1),
                p(y0, r0, a1),
                out,
            );
        }
    }
}

/// The short fluted trunk, its foot spreading into root buttresses, run up
/// into the crown; toned by how each facet faces the key light.
fn trunk(k: &mut Kit, cr: &Crown, r0: f32, seed: u32) {
    const RINGS: usize = 22;
    const SEGS: usize = 22;
    let top = cr.foot + 0.2 * (cr.h - cr.foot);
    let phase = sh::range(seed, 1, 90, 0.0, sh::TAU);
    let at = |j: usize, s: usize| {
        let q = j as f32 / RINGS as f32;
        let y = top * q.powf(1.7);
        let a = s as f32 / SEGS as f32 * sh::TAU;
        let foot = (1.0 - y / (0.1 * cr.h)).max(0.0).powf(2.4);
        let lobe = (5.0 * (a + phase)).cos().max(0.0).powf(1.5);
        let ridge = (9.0 * a + y * 0.9 / r0.max(0.05) * 0.1).cos();
        let r = r0 * (1.0 - 0.55 * q) * (1.0 + 0.1 * ridge) + r0 * foot * (0.35 + 2.4 * lobe);
        [r * a.cos(), y, r * a.sin()]
    };
    let key = normalize(KEY);
    for j in 0..RINGS {
        for s in 0..SEGS {
            let (a, b, c, e) = (at(j, s), at(j + 1, s), at(j + 1, s + 1), at(j, s + 1));
            let mid = mul(add(a, c), 0.5);
            let out = [mid[0], 0.0, mid[2]];
            for (p, q, r) in [(a, b, c), (a, c, e)] {
                if let Some(n) = normal_of(p, q, r, out) {
                    let v = dot(n, key);
                    let t = if v < 0.05 {
                        0
                    } else if v < 0.45 {
                        1
                    } else {
                        2
                    };
                    tri(&mut k.bark[t], p, q, r, out);
                }
            }
        }
    }
}

/// The ground's height on the mound at distance `d` from the trunk.
fn mound(d: f32, rm: f32, mh: f32) -> f32 {
    mh * (1.0 - (d / rm).powi(2)).max(0.0)
}

/// The low mound of earth round the foot, with short ink strokes on it and
/// tufts of grass.
fn ground(k: &mut Kit, cr: &Crown, seed: u32) -> (f32, f32) {
    const RINGS: usize = 5;
    const SEGS: usize = 30;
    let (rm, mh) = (cr.h * 0.13, cr.h * 0.008);
    let edge =
        |s: usize| rm * (0.85 + 0.15 * sh::range(seed, s as u32 % SEGS as u32, 60, 0.0, 1.0));
    let at = |j: usize, s: usize| {
        let a = (s % SEGS) as f32 / SEGS as f32 * sh::TAU;
        let d = edge(s % SEGS) * j as f32 / RINGS as f32;
        [
            d * a.cos(),
            mound(d, edge(s % SEGS), mh) + 0.002,
            d * a.sin(),
        ]
    };
    for j in 0..RINGS {
        for s in 0..SEGS {
            let (a, b, c, e) = (at(j, s), at(j + 1, s), at(j + 1, s + 1), at(j, s + 1));
            tri(&mut k.earth, a, b, c, UP);
            tri(&mut k.earth, a, c, e, UP);
        }
    }
    // Short strokes of ink on the earth, radiating from the foot.
    for i in 0..26u32 {
        let a = sh::range(seed, i, 61, 0.0, sh::TAU);
        let d = sh::range(seed, i, 62, 0.35, 0.95) * rm;
        let l = sh::range(seed, i, 63, 0.12, 0.3) * rm;
        let w = rm * 0.012;
        let (u, s) = ([a.cos(), 0.0, a.sin()], [-a.sin(), 0.0, a.cos()]);
        let p = |dd: f32, ww: f32| {
            let q = add(mul(u, dd), mul(s, ww));
            [q[0], mound(dd, rm, mh) + 0.008, q[2]]
        };
        tri(&mut k.ink, p(d, -w), p(d, w), p(d + l, 0.0), UP);
    }
    // Tufts of grass: thin bent blades, drawn both ways round.
    for i in 0..8u32 {
        let a = sh::range(seed, i, 70, 0.0, sh::TAU);
        let d = sh::range(seed, i, 71, 0.3, 0.8) * rm;
        let c = [d * a.cos(), 0.0, d * a.sin()];
        let gy = mound(d, rm, mh);
        for b in 0..7u32 {
            let ba = sh::range(seed, i * 8 + b, 72, 0.0, sh::TAU);
            let lean = sh::range(seed, i * 8 + b, 73, 0.1, 0.6);
            let hgt = cr.h * sh::range(seed, i * 8 + b, 74, 0.012, 0.03);
            let w = hgt * 0.08;
            let dir = [ba.cos(), 0.0, ba.sin()];
            let side = [-ba.sin(), 0.0, ba.cos()];
            let base = add(c, mul(dir, sh::range(seed, i * 8 + b, 75, 0.0, 0.08)));
            let p = |f: f32, s: f32| {
                let q = add(base, add(mul(dir, lean * hgt * f * f), mul(side, s)));
                [q[0], gy + hgt * f, q[2]]
            };
            let (b0, b1, m0, m1, tip) = (
                p(0.0, -w),
                p(0.0, w),
                p(0.55, -w * 0.6),
                p(0.55, w * 0.6),
                p(1.0, 0.0),
            );
            for n in [dir, mul(dir, -1.0)] {
                tri(&mut k.grass, b0, b1, m1, n);
                tri(&mut k.grass, b0, m1, m0, n);
                tri(&mut k.grass, m0, m1, tip, n);
            }
        }
    }
    (rm, mh)
}

/// A few broken stones half sunk in the mound.
fn stones(rm: f32, mh: f32, seed: u32) -> Mesh {
    let mut m = Mesh::default();
    for i in 0..6u32 {
        let a = sh::range(seed, i, 80, 0.0, sh::TAU);
        let d = sh::range(seed, i, 81, 0.35, 0.9) * rm;
        let s = rm * sh::range(seed, i, 82, 0.07, 0.15);
        let r = sh::rock(
            [s * 1.3, s * 0.7, s],
            seed.wrapping_add(i * 7 + 3),
            0.8,
            true,
        );
        geo::merge(
            &mut m,
            &sh::place(
                &r,
                1.0,
                a * 1.7,
                0.0,
                [d * a.cos(), mound(d, rm, mh) + s * 0.12, d * a.sin()],
            ),
        );
    }
    for v in &mut m.vertices {
        v[1] = v[1].max(0.0);
    }
    m
}

/// A painted tone `rgb`: the catalogue's layered concrete surface, aged
/// and tinted, so it draws as a matt wash with a soft mottle and a fine
/// grain (the Gothic boulders', column 194).
fn wash(rgb: V3, rough: f32, seed: u32) -> Surface {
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
        .number(8, rough)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.6)
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// The plain cypress (the asset before column 195): a short trunk under a
/// narrow spire of seeded lumps.
fn plain(v: &Values, s: u32) -> Output {
    let (h, w) = (v.f("height"), v.f("width") * 0.5);
    let wood = sh::frustum(h * 0.018 + 0.05, h * 0.01 + 0.03, h * 0.2, 8);
    let mut leaves = Mesh::default();
    const LUMPS: u32 = 9;
    for i in 0..LUMPS {
        let t = (i as f32 + 0.5) / LUMPS as f32;
        let r = w
            * (0.55 + 0.45 * (t / 0.33).min(1.0))
            * (1.0 - ((t - 0.33) / 0.67).max(0.0).powf(1.4));
        let r = r.max(w * 0.12);
        geo::merge(
            &mut leaves,
            &sh::blob(
                [r, h * 0.075, r],
                [0.0, h * (0.12 + 0.86 * t), 0.0],
                0.5,
                s.wrapping_add(i * 13),
                1,
            ),
        );
    }
    Output::Parts(vec![
        Part::new(wood, v.color("bark")).material("ground"),
        Part::new(leaves, v.color("color")),
    ])
}

/// Where clump `i` of `n` springs from up the crown (0 foot .. 1 tip): an
/// even share of the crown's side area each.
fn heights(n: u32) -> Vec<f32> {
    const STEPS: usize = 256;
    let mut cum = vec![0.0f32; STEPS + 1];
    for i in 0..STEPS {
        let t = (i as f32 + 0.5) / STEPS as f32;
        cum[i + 1] = cum[i] + profile(t).max(0.04);
    }
    let total = cum[STEPS].max(1e-6);
    (0..n)
        .map(|i| {
            let want = (i as f32 + 0.5) / n as f32 * total;
            let j = cum.partition_point(|c| *c < want).clamp(1, STEPS);
            let (lo, hi) = (cum[j - 1], cum[j]);
            ((j - 1) as f32 + (want - lo) / (hi - lo).max(1e-9)) / STEPS as f32
        })
        .collect()
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let d = v.density().clamp(0.25, 1.0);
    let h = v.f("height").clamp(2.0, 40.0);
    let r = (v.f("width") * 0.5).clamp(0.2, 5.0);
    let (color, bark) = (v.color("color"), v.color("bark"));
    let swirl = v.f("swirl").clamp(0.0, 2.0);
    let hatch = v.f("hatch").clamp(0.0, 2.0);
    let cr = Crown {
        h,
        r,
        foot: h * FOOT,
    };
    let mut k = Kit::default();
    let r0 = h * 0.019;
    spindle(&mut k, &cr, r0 * 0.6);
    trunk(&mut k, &cr, r0, seed);
    let n = ((CLUMPS * v.f("clumps").clamp(0.3, 1.6) * d).round() as u32).clamp(24, MOST);
    let phase = sh::range(seed, 0, 1, 0.0, sh::TAU);
    for (i, t) in heights(n).into_iter().enumerate() {
        let i = i as u32;
        let t = (t + sh::range(seed, i, 2, -0.3, 0.3) / n as f32 * 6.0).clamp(0.0, 0.985);
        let y = cr.y(t);
        let rr = cr.r * profile(t);
        let a = phase + i as f32 * GOLDEN + sh::range(seed, i, 4, -0.12, 0.12);
        let (out, round) = ([a.cos(), 0.0, a.sin()], [-a.sin(), 0.0, a.cos()]);
        // Leaning out at the foot, more upright towards the tip; the foot's
        // clumps tuck in, shorter.
        let e = 0.62 + 0.5 * t + sh::range(seed, i, 5, -0.12, 0.12);
        let lean = swirl * (0.6 + sh::range(seed, i, 6, -0.1, 0.1));
        let d0 = add(mul(out, e.cos()), mul(UP, e.sin()));
        let dir = normalize(add(d0, mul(round, lean.tan())));
        let s = normalize(sub(round, mul(dir, dot(round, dir))));
        let mut o = normalize(cross(s, dir));
        if dot(o, out) < 0.0 {
            o = mul(o, -1.0);
        }
        // Long enough to reach just past the crown's outline.
        let reach = (rr * 1.04 - rr * 0.55).max(0.0);
        let mut len = (reach / (e.cos().max(0.25) * 0.85)).max(0.05 * h * (1.0 - t) + 0.025 * h)
            * sh::range(seed, i, 7, 0.85, 1.15)
            * (0.7 + 0.3 * smooth(t / 0.08));
        len = len.min(0.13 * h);
        // Near the tip no clump climbs past the top.
        let climb = dir[1].max(0.2) + 0.3;
        len = len.min(((h - y) / climb).max(0.02 * h));
        let inset = 0.55 - 0.15 * t;
        let base = [rr * inset * a.cos(), y, rr * inset * a.sin()];
        let f = Clump {
            base,
            d: dir,
            s,
            o,
            len,
            wid: len * sh::range(seed, i, 8, 0.22, 0.3),
            curl: sh::range(seed, i, 9, 0.35, 0.7),
            side: 0.22 * swirl + sh::range(seed, i, 10, -0.2, 0.2),
            id: i,
        };
        clump(&mut k, &cr, &f, hatch, seed);
    }
    // The spire: slim clumps standing straight up round the very top, a
    // thin, solid spike.
    for j in 0..4u32 {
        let a = j as f32 * sh::TAU / 4.0 + phase;
        let round = [-a.sin(), 0.0, a.cos()];
        let len = h * 0.07;
        let dir = UP;
        let s = round;
        let o = normalize(cross(s, dir));
        let f = Clump {
            base: [0.0, h - len, 0.0],
            d: dir,
            s,
            o,
            len,
            wid: len * 0.16,
            curl: 0.0,
            side: 0.04,
            id: MOST + j,
        };
        clump(&mut k, &cr, &f, hatch * 0.5, seed);
    }
    let stones_mesh = if v.f("ground") >= 0.5 {
        let (rm, mh) = ground(&mut k, &cr, seed);
        Some(stones(rm, mh, seed))
    } else {
        None
    };
    let Kit {
        ink,
        deep,
        leaves,
        bark: barks,
        earth,
        grass,
    } = k;
    let [l0, l1, l2, l3] = leaves.map(done);
    let [b0, b1, b2] = barks.map(done);
    let mut parts = vec![
        Part::new(done(ink), INK).material("stone"),
        Part::new(done(deep), DEEP).material("stone"),
        Part::surfaced(l0, wash(tint(color, LEAVES[0]), 0.3, seed ^ 0x11)),
        Part::surfaced(l1, wash(tint(color, LEAVES[1]), 0.3, seed ^ 0x12)),
        Part::surfaced(l2, wash(tint(color, LEAVES[2]), 0.3, seed ^ 0x13)),
        Part::surfaced(l3, wash(tint(color, LEAVES[3]), 0.3, seed ^ 0x14)),
        Part::surfaced(b0, wash(tint(bark, BARKS[0]), 0.5, seed ^ 0x21)),
        Part::surfaced(b1, wash(tint(bark, BARKS[1]), 0.5, seed ^ 0x22)),
        Part::surfaced(b2, wash(tint(bark, BARKS[2]), 0.5, seed ^ 0x23)),
        Part::surfaced(done(earth), wash(EARTH, 0.6, seed ^ 0x31)),
        Part::new(done(grass), GRASS).material("stone"),
    ];
    if let Some(m) = stones_mesh {
        parts.push(Part::surfaced(m, wash(STONE, 0.6, seed ^ 0x41)));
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
        let Some(a) = reg.get("trees-cypress-trees") else {
            panic!("the asset is not in this build")
        };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        match a.generate(&v, u64::from(seed), evani_procedural::REALISM) {
            Output::Parts(p) => p,
            Output::Mesh(m) => vec![Part::new(m, [0.5; 3])],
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

    /// The tree stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws fewer, it stands on the ground
    /// as tall as its height and about as wide as its width, every part is
    /// sound and the foliage's four tones are painted.
    #[test]
    fn the_cypress_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("trees-cypress-trees: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!(
                "  part {i}: {} triangles, colour {:?}, painted {}",
                p.mesh.indices.len() / 3,
                p.color,
                p.surface.is_some()
            );
        }
        assert!(th > 20_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), 12, "a part is empty");
        for p in &high {
            assert!(
                p.mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < p.mesh.vertices.len()),
                "bad index"
            );
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| v.iter().all(|x| x.is_finite())),
                "not finite"
            );
            assert!(
                p.mesh.vertices.iter().all(|v| v[1] >= -1e-4),
                "under the ground"
            );
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2),
                "a normal is not a unit"
            );
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1].abs() < 1e-3, "the foot at {}", lo[1]);
        assert!(
            hi[1] > HEIGHT * 0.95 && hi[1] < HEIGHT * 1.03,
            "{} high",
            hi[1]
        );
        // The crown alone (the leaves) about as wide as its width.
        let (llo, lhi) = bounds(&high[2..6]);
        let w = (lhi[0] - llo[0]).max(lhi[2] - llo[2]);
        assert!(w > WIDTH * 0.85 && w < WIDTH * 1.35, "the crown {w} wide");
    }

    /// The crown is widest low down and narrows to its tip.
    #[test]
    fn the_crown_is_a_flame() {
        assert!(profile(0.12) > profile(0.0) && profile(0.12) > 0.9);
        let mut last = profile(0.15);
        for i in 4..=20 {
            let p = profile(i as f32 / 20.0);
            assert!(p <= last + 1e-6, "wider again at {i}");
            last = p;
        }
        assert!(profile(1.0) < 1e-6);
        let hs = heights(100);
        assert!(hs.windows(2).all(|w| w[0] <= w[1]) && hs[0] >= 0.0 && hs[99] <= 1.0);
        // More clumps low down, where the crown is wide.
        assert!(hs.iter().filter(|t| **t < 0.5).count() > 60);
    }

    /// The same seed makes the same tree; another seed changes it; height
    /// scales it; hatch 0 leaves no veins; ground 0 drops the mound; the
    /// plain cypress is still there.
    #[test]
    fn the_seed_the_size_and_the_marks() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        assert_ne!(a, other, "the seed changes nothing");
        let (_, big) = bounds(&made(&[("height", HEIGHT * 1.5)], 7, 1.0));
        assert!(big[1] > HEIGHT * 1.4, "height does not scale the tree");
        let bare = made(&[("hatch", 0.0)], 7, 1.0);
        let ink = |p: &[Part]| {
            p.iter()
                .find(|x| x.color[..3] == INK[..])
                .map_or(0, |x| x.mesh.indices.len())
        };
        assert!(ink(&bare) < ink(&a) / 3, "the veins are left");
        assert!(
            made(&[("ground", 0.0)], 7, 1.0).len() < a.len(),
            "the mound is left"
        );
        let plain = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(plain.len(), 2, "the plain cypress is trunk and leaves");
    }
}
