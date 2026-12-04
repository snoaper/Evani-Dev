//! Townhouses in the Gothic Hand-Drawn style (`buildings-townhouses`, art
//! style `WK16`; Evani.commons column 159, 2026-12-01): a short row of
//! narrow medieval town houses as an ink-and-wash drawing in cold
//! blue-greys. Timber-gabled houses and stone houses alternate (three by
//! default: timber, stone, timber).
//!
//! A timber house: a rubble-stone ground floor on a plinth of big blocks,
//! a pointed two-light window and a pointed plank door with strap hinges
//! up three stone steps between sloped cheek walls; stone corbels carry a
//! jettied timber-framed storey (bressummer, posts, rails, braces over
//! pale plaster) with a traceried window and a steep front gable behind
//! barge boards, an iron finial on its point. A stone house: buttress
//! piers with pinnacles either side of a grand pointed double door under
//! a crocketed hood between two lanterns, a blind arcade, a tall
//! two-light window with a foiled circle in its head and a steep coped
//! gable. One slate roof ties the row together: a long ridge behind, each
//! house's own gabled roof crossing it, slates laid one by one in three
//! tones, ridge crestings, stone stacks with pots, gutters and downpipes.
//! Ivy climbs the corners and the piers; the windows glow pale blue.
//!
//! The drawing is real geometry: every stone, slate, timber and leaf is
//! its own piece in a flat tone, standing a few centimetres proud of an
//! ink-dark backing, so the joints read as pen lines from any side and the
//! engine's ink outline (evani-fx `outline`) finds every edge; pen marks
//! and pale edge highlights are thin strips on the pieces. No textures.
//!
//! The shared params keep their meaning at the drawing's scale: the row
//! is three fifths as many houses as `count` (five give three), each
//! 0.52 of `width` and 0.4 of `depth` (narrow fronts on a shallow plot, as
//! the reference draws them); `floors` is the stone ground floor and the
//! timber storeys over it; the roofs are steeper than `pitch` (the long
//! roof by 14 degrees, the timber gables by 26 and 28.5 by turns, the
//! stone gables by 24). `color` is the photoreal brick's and is not used
//! here.
//!
//! The front faces +z, the first house is at -x.

use evani_procedural::geo::{self, MeshBuilder, normalize};
use evani_procedural::surface::presets as sp;
use evani_procedural::{
    AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, Values, build as b, shapes as sh,
};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The Gothic Hand-Drawn art style.
pub const GOTHIC: &str = "WK16";
/// The styles the townhouses build natively.
pub const STYLES: &[&str] = &[evani_procedural::REALISM, GOTHIC];

/// The townhouses in every style they build: Cinematic Realism is the
/// photoreal terrace (crate::townhouse), Gothic Hand-Drawn is [`generate`].
pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        STYLES
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            FnAsset {
                info: self.0.info,
                params: self.0.params,
                make: generate,
            }
            .generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

// ---- the tones (linear), one mesh each ---------------------------------

const INK: usize = 0;
/// Wall stone: three tones from `ST`.
const ST: usize = 1;
/// Dressed pale stone: two tones from `DR`.
const DR: usize = 4;
/// Plinth and paving: two tones from `PV`.
const PV: usize = 6;
/// Timber: two tones from `TI`.
const TI: usize = 8;
/// Plaster: two tones from `PL`.
const PL: usize = 10;
/// Slate: three tones from `SL`.
const SL: usize = 12;
const IRON: usize = 15;
const DOOR: usize = 16;
/// Ivy: pale and shaded.
const IVY: usize = 17;
/// Pale edge highlights.
const HI: usize = 19;
/// The darker wash laid on a stone's or a slate's lower part.
const WASH: usize = 20;
/// Glowing glass: bright panes, then the deeper ground.
const GLASS: usize = 21;
const GLASS_DEEP: usize = 22;
const LAMP: usize = 23;
const BINS: usize = 24;

const TONES: [V3; 21] = [
    [0.008, 0.009, 0.014],
    [0.105, 0.110, 0.140],
    [0.128, 0.134, 0.168],
    [0.152, 0.158, 0.196],
    [0.175, 0.181, 0.220],
    [0.205, 0.212, 0.255],
    [0.118, 0.124, 0.158],
    [0.145, 0.151, 0.190],
    [0.046, 0.049, 0.064],
    [0.066, 0.070, 0.091],
    [0.172, 0.177, 0.220],
    [0.205, 0.210, 0.260],
    [0.046, 0.053, 0.078],
    [0.058, 0.067, 0.098],
    [0.074, 0.085, 0.122],
    [0.020, 0.022, 0.030],
    [0.046, 0.047, 0.060],
    [0.225, 0.245, 0.305],
    [0.105, 0.116, 0.150],
    [0.270, 0.285, 0.340],
    [0.088, 0.093, 0.120],
];
/// The windows' glow (bright panes, the deeper ground) and the lanterns'.
const GLOW: [V3; 3] = [[0.30, 0.60, 0.775], [0.17, 0.36, 0.50], [0.62, 0.58, 0.55]];

// ---- the sizes (m) -------------------------------------------------------

/// The front jetty and the end houses' side jetty.
const JF: f32 = 0.35;
const JS: f32 = 0.28;
/// The plinth's top, the paving's top and the doors' thresholds.
const PLN: f32 = 0.95;
const PAVE: f32 = 0.14;
const FLOOR: f32 = 0.74;
/// The jetty's underside (the timber storey's foot).
const JET: f32 = 3.25;
/// A stone house's piers: their width and how far they stand out.
const PW: f32 = 0.5;
const PD: f32 = 0.22;
/// The roofs' overhang at the eaves and at a timber gable's verge.
const OV: f32 = 0.2;
const OVF: f32 = 0.32;
const UP: V3 = [0.0, 1.0, 0.0];
const DOWN: V3 = [0.0, -1.0, 0.0];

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

fn lerp(a: f32, c: f32, t: f32) -> f32 {
    a + (c - a) * t
}

fn lerp2(a: P2, c: P2, t: f32) -> P2 {
    [lerp(a[0], c[0], t), lerp(a[1], c[1], t)]
}

/// A flat convex face through `pts` with the normal `n`.
fn face_n(m: &mut MeshBuilder, pts: &[V3], n: V3) {
    if pts.len() < 3 {
        return;
    }
    let base = m.vertex(pts[0], n);
    for p in &pts[1..] {
        m.vertex(*p, n);
    }
    for i in 1..pts.len() as u32 - 1 {
        m.tri(base, base + i, base + i + 1);
    }
}

/// The meshes, one per tone, and how fine the drawing is.
struct Kit {
    m: Vec<MeshBuilder>,
    /// Pen marks, highlights and wash patches (the High tier and up).
    fine: bool,
    dens: f32,
}

impl Kit {
    fn b(&mut self, i: usize) -> &mut MeshBuilder {
        &mut self.m[i]
    }
}

/// A wall's frame: a point on the ground at its start, the level direction
/// along it (to the right, seen from outside) and its outward normal.
#[derive(Clone, Copy)]
struct Fr {
    o: V3,
    u: V3,
    n: V3,
}

impl Fr {
    fn new(o: V3, u: V3) -> Self {
        Self {
            o,
            u,
            n: [-u[2], 0.0, u[0]],
        }
    }

    /// The point `u` along, `y` up and `d` out.
    fn at(&self, u: f32, y: f32, d: f32) -> V3 {
        [
            self.o[0] + self.u[0] * u + self.n[0] * d,
            self.o[1] + y,
            self.o[2] + self.u[2] * u + self.n[2] * d,
        ]
    }

    /// A direction in the wall's plane.
    fn dir(&self, du: f32, dy: f32) -> V3 {
        [self.u[0] * du, dy, self.u[2] * du]
    }
}

/// A box over `u`, `y` and `d` of the frame: every face but its back.
fn fbox(m: &mut MeshBuilder, f: &Fr, u: P2, y: P2, d: P2) {
    let c = |i: usize, j: usize, k: usize| f.at(u[i], y[j], d[k]);
    face_n(m, &[c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)], f.n);
    face_n(
        m,
        &[c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
        mul(f.u, -1.0),
    );
    face_n(m, &[c(1, 0, 0), c(1, 0, 1), c(1, 1, 1), c(1, 1, 0)], f.u);
    face_n(m, &[c(0, 1, 0), c(1, 1, 0), c(1, 1, 1), c(0, 1, 1)], UP);
    face_n(m, &[c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)], DOWN);
}

/// A box in the world's axes, all six faces.
fn wbox(m: &mut MeshBuilder, x: P2, y: P2, z: P2) {
    let f = Fr::new([x[0], 0.0, z[0]], [1.0, 0.0, 0.0]);
    let (w, dz) = (x[1] - x[0], z[1] - z[0]);
    fbox(m, &f, [0.0, w], y, [0.0, dz]);
    face_n(
        m,
        &[
            f.at(0.0, y[0], 0.0),
            f.at(w, y[0], 0.0),
            f.at(w, y[1], 0.0),
            f.at(0.0, y[1], 0.0),
        ],
        [0.0, 0.0, -1.0],
    );
}

/// A flat convex polygon (u, y) in the wall's plane, `d` out.
fn fface(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: f32) {
    let pts: Vec<V3> = poly.iter().map(|p| f.at(p[0], p[1], d)).collect();
    face_n(m, &pts, f.n);
}

fn centre(poly: &[P2]) -> P2 {
    let n = poly.len().max(1) as f32;
    [
        poly.iter().map(|p| p[0]).sum::<f32>() / n,
        poly.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

/// The level normal of the edge `p`..`q` of a convex polygon round `c`.
fn edge_out(p: P2, q: P2, c: P2) -> P2 {
    let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
    let l = ex.hypot(ey).max(1e-6);
    let (nx, ny) = (ey / l, -ex / l);
    if nx * ((p[0] + q[0]) * 0.5 - c[0]) + ny * ((p[1] + q[1]) * 0.5 - c[1]) < 0.0 {
        [-nx, -ny]
    } else {
        [nx, ny]
    }
}

/// A convex polygon (u, y) in the wall's plane from `d[0]` out to `d[1]`:
/// its front and its edges.
fn fprism(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: P2) {
    fface(m, f, poly, d[1]);
    let c = centre(poly);
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let e = edge_out(p, q, c);
        face_n(
            m,
            &[
                f.at(p[0], p[1], d[0]),
                f.at(q[0], q[1], d[0]),
                f.at(q[0], q[1], d[1]),
                f.at(p[0], p[1], d[1]),
            ],
            f.dir(e[0], e[1]),
        );
    }
}

/// A convex outline (d, y) seen from the wall's end, carried from `u[0]` to
/// `u[1]`: both ends and its edges.
fn dprism(m: &mut MeshBuilder, f: &Fr, prof: &[P2], u: P2) {
    for (uu, n) in [(u[0], mul(f.u, -1.0)), (u[1], f.u)] {
        let pts: Vec<V3> = prof.iter().map(|p| f.at(uu, p[1], p[0])).collect();
        face_n(m, &pts, n);
    }
    let c = centre(prof);
    for i in 0..prof.len() {
        let (p, q) = (prof[i], prof[(i + 1) % prof.len()]);
        let e = edge_out(p, q, c);
        let n = [f.n[0] * e[0], e[1], f.n[2] * e[0]];
        face_n(
            m,
            &[
                f.at(u[0], p[1], p[0]),
                f.at(u[1], p[1], p[0]),
                f.at(u[1], q[1], q[0]),
                f.at(u[0], q[1], q[0]),
            ],
            n,
        );
    }
}

/// A drawn line from `p` to `q` (u, y), `w` wide, `d` out.
fn stroke(m: &mut MeshBuilder, f: &Fr, p: P2, q: P2, w: f32, d: f32) {
    let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
    let l = ex.hypot(ey);
    if l < 1e-4 {
        return;
    }
    let (px, py) = (-ey / l * w * 0.5, ex / l * w * 0.5);
    fface(
        m,
        f,
        &[
            [p[0] - px, p[1] - py],
            [q[0] - px, q[1] - py],
            [q[0] + px, q[1] + py],
            [p[0] + px, p[1] + py],
        ],
        d,
    );
}

/// A bar from `p` to `q` (u, y), `w` wide, from `d[0]` out to `d[1]`.
fn diag(m: &mut MeshBuilder, f: &Fr, p: P2, q: P2, w: f32, d: P2) {
    let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
    let l = ex.hypot(ey);
    if l < 1e-3 {
        return;
    }
    let (px, py) = (-ey / l * w * 0.5, ex / l * w * 0.5);
    fprism(
        m,
        f,
        &[
            [p[0] - px, p[1] - py],
            [q[0] - px, q[1] - py],
            [q[0] + px, q[1] + py],
            [p[0] + px, p[1] + py],
        ],
        d,
    );
}

/// A four-sided spire on the level square of half-size `half` round `c`.
fn pyramid(m: &mut MeshBuilder, c: V3, half: f32, h: f32) {
    let base = [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .map(|s| [c[0] + s[0] * half, c[1], c[2] + s[1] * half]);
    let tip = [c[0], c[1] + h, c[2]];
    for i in 0..4 {
        let (p, q) = (base[i], base[(i + 1) % 4]);
        let mut n = normalize(cross(sub(q, p), sub(tip, p)));
        if dot(n, sub(p, c)) < 0.0 {
            n = mul(n, -1.0);
        }
        face_n(m, &[p, q, tip], n);
    }
}

// ---- stonework -------------------------------------------------------------

/// How a wall's stones are laid: their three tones, the course height and
/// the stones' mean length, how far they stand out of their ink backing,
/// and whether they carry pen marks and highlights.
#[derive(Clone, Copy)]
struct Stone {
    tones: [usize; 3],
    h: f32,
    len: f32,
    proud: f32,
    marks: bool,
}

const RUBBLE: Stone = Stone {
    tones: [ST, ST + 1, ST + 2],
    h: 0.25,
    len: 0.42,
    proud: 0.05,
    marks: true,
};
const ASHLAR: Stone = Stone {
    tones: [ST + 1, ST + 2, DR],
    h: 0.32,
    len: 0.5,
    proud: 0.05,
    marks: true,
};
const BLOCKS: Stone = Stone {
    tones: [ST + 1, ST + 2, DR],
    h: 0.3,
    len: 0.62,
    proud: 0.06,
    marks: true,
};
const BACK: Stone = Stone {
    tones: [ST, ST + 1, ST + 1],
    h: 0.36,
    len: 0.7,
    proud: 0.05,
    marks: false,
};

/// What is left of the length `s` once `h` is cut out of it.
fn cut(s: P2, h: P2) -> Vec<P2> {
    let mut out = Vec::new();
    if h[1] <= s[0] || h[0] >= s[1] {
        out.push(s);
    } else {
        if h[0] > s[0] {
            out.push([s[0], h[0]]);
        }
        if h[1] < s[1] {
            out.push([h[1], s[1]]);
        }
    }
    out
}

/// One stone over `u` by `y`, its face about `d` out.
#[allow(clippy::too_many_arguments)]
fn stone(k: &mut Kit, f: &Fr, u: P2, y: P2, d: f32, st: &Stone, seed: u32, id: u32) {
    const G: f32 = 0.011;
    let (ua, ub, ya, yb) = (u[0] + G, u[1] - G, y[0] + G, y[1] - G);
    if ub - ua < 0.012 || yb - ya < 0.012 {
        return;
    }
    let j = sh::range(seed, id, 3, 0.0, 0.024);
    let r = sh::rnd(seed, id, 4);
    let tone = st.tones[if r < 0.3 {
        0
    } else if r < 0.75 {
        1
    } else {
        2
    }];
    fbox(k.b(tone), f, [ua, ub], [ya, yb], [d - st.proud, d + j]);
    if !(st.marks && k.fine) {
        return;
    }
    let (w, h) = (ub - ua, yb - ya);
    let face = d + j;
    // The wash: its lower part a tone darker, under an uneven edge.
    if w > 0.12 && h > 0.1 && sh::rnd(seed, id, 12) < 0.45 {
        let (l, r) = (
            ya + h * sh::range(seed, id, 13, 0.1, 0.36),
            ya + h * sh::range(seed, id, 14, 0.1, 0.36),
        );
        let m = ua + w * sh::range(seed, id, 15, 0.3, 0.7);
        let mid = (l + r) * 0.5 + h * sh::range(seed, id, 16, -0.1, 0.1);
        fface(
            k.b(WASH),
            f,
            &[[ua, ya], [m, ya], [m, mid], [ua, l]],
            face + 0.004,
        );
        fface(
            k.b(WASH),
            f,
            &[[m, ya], [ub, ya], [ub, r], [m, mid]],
            face + 0.004,
        );
    }
    // A pale catch of light along its top edge and down its left one.
    if w > 0.2 && sh::rnd(seed, id, 5) < 0.7 {
        let e = ua + 0.015 + (w - 0.04) * sh::range(seed, id, 6, 0.35, 0.95);
        fface(
            k.b(HI),
            f,
            &[
                [ua + 0.015, yb - 0.022],
                [e, yb - 0.022],
                [e, yb - 0.007],
                [ua + 0.015, yb - 0.007],
            ],
            face + 0.008,
        );
    }
    if h > 0.16 && sh::rnd(seed, id, 17) < 0.35 {
        let e = yb - 0.02 - (h - 0.06) * sh::range(seed, id, 18, 0.3, 0.9);
        fface(
            k.b(HI),
            f,
            &[
                [ua + 0.007, e],
                [ua + 0.02, e],
                [ua + 0.02, yb - 0.02],
                [ua + 0.007, yb - 0.02],
            ],
            face + 0.008,
        );
    }
    // Pen marks: a crack that turns once, a scratch, a pit or two.
    if sh::rnd(seed, id, 7) < 0.5 {
        let p = [
            ua + w * sh::range(seed, id, 8, 0.12, 0.7),
            ya + h * sh::range(seed, id, 9, 0.15, 0.7),
        ];
        let (l, a) = (
            sh::range(seed, id, 10, 0.05, 0.15).min(w * 0.4),
            sh::range(seed, id, 11, -0.5, 1.2),
        );
        let q = [p[0] + l * a.cos(), (p[1] + l * a.sin()).min(yb - 0.01)];
        stroke(k.b(INK), f, p, q, 0.008, face + 0.008);
        if sh::rnd(seed, id, 19) < 0.5 {
            let a2 = a + sh::range(seed, id, 20, 0.5, 1.1)
                * if sh::rnd(seed, id, 21) < 0.5 {
                    -1.0
                } else {
                    1.0
                };
            let l2 = l * sh::range(seed, id, 22, 0.4, 0.8);
            stroke(
                k.b(INK),
                f,
                q,
                [
                    (q[0] + l2 * a2.cos()).clamp(ua, ub),
                    (q[1] + l2 * a2.sin()).clamp(ya + 0.01, yb - 0.01),
                ],
                0.007,
                face + 0.008,
            );
        }
    }
    for n in 0..2 {
        if w > 0.1 && h > 0.1 && sh::rnd(seed, id, 23 + n) < 0.3 {
            let c = [
                ua + w * sh::range(seed, id, 25 + n, 0.1, 0.9),
                ya + h * sh::range(seed, id, 27 + n, 0.1, 0.9),
            ];
            let r = sh::range(seed, id, 29 + n, 0.008, 0.02);
            fface(
                k.b(INK),
                f,
                &[
                    [c[0] - r, c[1] - r * 0.5],
                    [c[0] + r, c[1] - r * 0.3],
                    [c[0] + r * 0.2, c[1] + r],
                ],
                face + 0.008,
            );
        }
    }
}

/// Coursed stones over `u` by `y` on the wall, their faces `d` out, laid
/// round the `holes` (u0, u1, y0, y1) and, with `gable` (its middle, its
/// point's height, its slope), kept under a gable's rakes. Each stone
/// stands out of an ink backing, so the joints are drawn lines.
#[allow(clippy::too_many_arguments)]
fn stonework(
    k: &mut Kit,
    f: &Fr,
    u: P2,
    y: P2,
    d: f32,
    holes: &[[f32; 4]],
    gable: Option<[f32; 3]>,
    st: &Stone,
    seed: u32,
) {
    let grow = (1.0 / k.dens.max(0.3)).sqrt();
    let (ch, cl) = (st.h * grow, st.len * grow);
    let (mut y0, mut row) = (y[0], 0u32);
    while y0 < y[1] - 0.02 && row < 400 {
        let mut h = ch * sh::range(seed, row, 1, 0.82, 1.22);
        if y[1] - (y0 + h) < ch * 0.5 {
            h = y[1] - y0;
        }
        let y1 = y0 + h;
        let (mut lo, mut hi) = (u[0], u[1]);
        if let Some([uc, ya, t]) = gable {
            let half = ((ya - y1) / t).max(0.0);
            lo = lo.max(uc - half);
            hi = hi.min(uc + half);
        }
        let mut spans = if hi - lo > 0.04 {
            vec![[lo, hi]]
        } else {
            Vec::new()
        };
        for hl in holes {
            if hl[2] < y1 - 0.01 && hl[3] > y0 + 0.01 {
                spans = spans
                    .into_iter()
                    .flat_map(|s| cut(s, [hl[0], hl[1]]))
                    .collect();
            }
        }
        for (si, s) in spans.iter().enumerate() {
            if s[1] - s[0] < 0.04 {
                continue;
            }
            fface(
                k.b(INK),
                f,
                &[[s[0], y0], [s[1], y0], [s[1], y1], [s[0], y1]],
                d - st.proud + 0.002,
            );
            let (mut a, mut i) = (s[0], 0u32);
            while a < s[1] - 1e-3 && i < 400 {
                let id = row * 131 + si as u32 * 17 + i;
                let mut l = cl * sh::range(seed, id, 2, 0.6, 1.45);
                if s[1] - (a + l) < cl * 0.45 {
                    l = s[1] - a;
                }
                stone(k, f, [a, a + l], [y0, y1], d, st, seed, id);
                a += l;
                i += 1;
            }
        }
        y0 = y1;
        row += 1;
    }
}

// ---- pointed arches --------------------------------------------------------

/// A pointed opening: its middle, its sill, its half width, how far over
/// the sill it springs and how sharp it is (the arcs' radius over the half
/// width: 2 is the equilateral arch, struck from the opposite springing).
#[derive(Clone, Copy)]
struct Win {
    cu: f32,
    y0: f32,
    hw: f32,
    hs: f32,
    rho: f32,
    lights: u32,
    foil: bool,
    /// An unlit slit (ink) instead of glowing glass.
    dark: bool,
}

impl Win {
    fn ys(&self) -> f32 {
        self.y0 + self.hs
    }

    fn rise(&self) -> f32 {
        let (r, c) = (self.rho * self.hw, (self.rho - 1.0) * self.hw);
        (r * r - c * c).max(0.0).sqrt()
    }

    fn top(&self) -> f32 {
        self.ys() + self.rise()
    }

    /// Half the opening's width at the height `y`.
    fn half_at(&self, y: f32) -> f32 {
        if y <= self.ys() {
            return self.hw;
        }
        let (r, c, dy) = (
            self.rho * self.hw,
            (self.rho - 1.0) * self.hw,
            y - self.ys(),
        );
        ((r * r - dy * dy).max(0.0).sqrt() - c).max(0.0)
    }

    /// The opening's height over `u`.
    fn top_at(&self, u: f32) -> f32 {
        let (r, c, x) = (
            self.rho * self.hw,
            (self.rho - 1.0) * self.hw,
            (u - self.cu).abs(),
        );
        self.ys() + (r * r - (x + c) * (x + c)).max(0.0).sqrt()
    }

    /// The arch grown by `g`: from its right springing over its point to
    /// its left springing, each half in `n` lengths.
    fn arch(&self, g: f32, n: u32) -> Vec<P2> {
        let (r, c) = (self.rho * self.hw + g, (self.rho - 1.0) * self.hw);
        let alpha = (c / r).clamp(-1.0, 1.0).acos();
        let pt = |i: u32, side: f32| {
            let t = alpha * i as f32 / n as f32;
            [self.cu + side * (r * t.cos() - c), self.ys() + r * t.sin()]
        };
        let mut pts: Vec<P2> = (0..=n).map(|i| pt(i, 1.0)).collect();
        pts.extend((0..n).rev().map(|i| pt(i, -1.0)));
        pts
    }

    /// The whole opening grown by `g`, from its right foot round to its
    /// left foot (a convex outline).
    fn outline(&self, g: f32, n: u32) -> Vec<P2> {
        let mut pts = vec![[self.cu + self.hw + g, self.y0]];
        pts.extend(self.arch(g, n));
        pts.push([self.cu - self.hw - g, self.y0]);
        pts
    }

    /// The lengths of wall it takes out of the courses (its sill `sill`
    /// deep under it): its jambs' rectangle and its head in three steps.
    fn holes(&self, sill: f32) -> Vec<[f32; 4]> {
        let (ys, rise) = (self.ys(), self.rise());
        let mut v = vec![[self.cu - self.hw, self.cu + self.hw, self.y0 - sill, ys]];
        for i in 0..3 {
            let (a, c) = (ys + rise * i as f32 / 3.0, ys + rise * (i + 1) as f32 / 3.0);
            let h = self.half_at((a + c) * 0.5);
            v.push([self.cu - h, self.cu + h, a, c]);
        }
        v
    }
}

/// A band of blocks between two outlines of as many points, from `d[0]`
/// out to `d[1]`, its blocks in two tones by turns; with `joints` each
/// block is a little short of its neighbours over ink.
fn band(k: &mut Kit, f: &Fr, inner: &[P2], outer: &[P2], d: P2, tones: [usize; 2], joints: bool) {
    for (i, (a, c)) in inner.windows(2).zip(outer.windows(2)).enumerate() {
        let mut q = [a[0], c[0], c[1], a[1]];
        if joints {
            fface(k.b(INK), f, &q, d[1] - 0.03);
            q = [
                lerp2(a[0], a[1], 0.05),
                lerp2(c[0], c[1], 0.05),
                lerp2(c[1], c[0], 0.05),
                lerp2(a[1], a[0], 0.05),
            ];
        }
        fprism(k.b(tones[i % 2]), f, &q, d);
    }
}

/// A thin flat band between two outlines, `d` out.
fn ring(m: &mut MeshBuilder, f: &Fr, inner: &[P2], outer: &[P2], d: f32) {
    for (a, c) in inner.windows(2).zip(outer.windows(2)) {
        fface(m, f, &[a[0], c[0], c[1], a[1]], d);
    }
}

/// A pointed window on the wall face `d` out. `deep`: set in a stone
/// wall's reveal, its glass behind the face; else on a timber wall, its
/// glass just proud of the plaster. Glowing glass in two blues behind
/// leaded bars, a mullion with two pointed lights and (with `foil`) a
/// cusped circle in the head, a stone surround of separate blocks, a sill.
fn window(k: &mut Kit, f: &Fr, w: &Win, d: f32, deep: bool, seed: u32) {
    let (dg, df, bw) = if deep {
        (d - 0.14, d + 0.05, 0.11 + w.hw * 0.07)
    } else {
        (d + 0.012, d + 0.085, 0.085)
    };
    let n = if w.hw > 0.5 {
        6
    } else if w.hw > 0.18 {
        4
    } else {
        3
    };
    let (inner, outer) = (w.outline(0.0, n), w.outline(bw, n));
    if deep {
        let (a, c, t) = (w.cu - w.hw - 0.03, w.cu + w.hw + 0.03, w.top() + 0.03);
        fface(
            k.b(INK),
            f,
            &[[a, w.y0 - 0.14], [c, w.y0 - 0.14], [c, t], [a, t]],
            d - 0.22,
        );
    }
    fface(k.b(if w.dark { INK } else { GLASS_DEEP }), f, &inner, dg);
    band(
        k,
        f,
        &inner,
        &outer,
        [if deep { dg } else { d }, df],
        [DR, DR + 1],
        true,
    );
    let (sa, sc) = (w.cu - w.hw - bw - 0.05, w.cu + w.hw + bw + 0.05);
    if deep {
        fbox(
            k.b(DR + 1),
            f,
            [sa, sc],
            [w.y0 - 0.13, w.y0],
            [d - 0.03, d + 0.13],
        );
    } else {
        fbox(k.b(TI + 1), f, [sa, sc], [w.y0 - 0.12, w.y0], [d, d + 0.15]);
    }
    stroke(
        k.b(HI),
        f,
        [sa + 0.02, w.y0 - 0.012],
        [sc - 0.02, w.y0 - 0.012],
        0.014,
        if deep { d + 0.135 } else { d + 0.155 },
    );
    if w.dark {
        return;
    }
    // The panes: some brighter than the glass's ground, below the springing.
    let (ys, top) = (w.ys(), w.top());
    let cols = 2 * w.lights;
    let cw = 2.0 * w.hw / cols as f32;
    let rows = ((top - w.y0) / 0.27).ceil().max(1.0) as u32;
    let rh = (top - w.y0) / rows as f32;
    for r in 0..rows {
        let (ya, yb) = (w.y0 + r as f32 * rh, w.y0 + (r + 1) as f32 * rh);
        for c in 0..cols {
            if yb <= ys + 1e-3 && sh::rnd(seed, r * 8 + c, 21) < 0.5 {
                let (a, e) = (
                    w.cu - w.hw + c as f32 * cw + 0.012,
                    w.cu - w.hw + (c + 1) as f32 * cw - 0.012,
                );
                fface(
                    k.b(GLASS),
                    f,
                    &[
                        [a, ya + 0.01],
                        [e, ya + 0.01],
                        [e, yb - 0.01],
                        [a, yb - 0.01],
                    ],
                    dg + 0.004,
                );
            }
        }
        // The leading across.
        if r > 0 {
            let h = w.half_at(ya) - 0.004;
            if h > 0.03 {
                stroke(
                    k.b(INK),
                    f,
                    [w.cu - h, ya],
                    [w.cu + h, ya],
                    0.013,
                    dg + 0.008,
                );
            }
        }
    }
    // The leading up each light.
    for c in 1..cols {
        if w.lights == 2 && c == cols / 2 {
            continue;
        }
        let u = w.cu - w.hw + c as f32 * cw;
        stroke(
            k.b(INK),
            f,
            [u, w.y0],
            [u, w.top_at(u) - 0.01],
            0.013,
            dg + 0.008,
        );
    }
    if w.lights < 2 {
        return;
    }
    // The tracery: a mullion, a pointed head to each light, a cusped circle.
    let dt = if deep { dg + 0.075 } else { df - 0.02 };
    let (yc, rc) = (ys + 1.02 * w.hw, 0.4 * w.hw);
    let mt = if w.foil { yc - rc } else { ys + 0.86 * w.hw };
    fbox(
        k.b(DR + 1),
        f,
        [w.cu - 0.032, w.cu + 0.032],
        [w.y0, mt],
        [dg, dt],
    );
    for s in [-1.0f32, 1.0] {
        let l = Win {
            cu: w.cu + s * w.hw * 0.5,
            y0: ys,
            hw: w.hw * 0.5 - 0.008,
            hs: 0.0,
            rho: 2.0,
            lights: 1,
            foil: false,
            dark: false,
        };
        ring(k.b(DR + 1), f, &l.arch(-0.045, 4), &l.arch(0.0, 4), dt);
    }
    if w.foil {
        let circle = |r: f32| -> Vec<P2> {
            (0..=14)
                .map(|i| {
                    [
                        w.cu + r * (i as f32 / 14.0 * sh::TAU).cos(),
                        yc + r * (i as f32 / 14.0 * sh::TAU).sin(),
                    ]
                })
                .collect()
        };
        ring(k.b(DR + 1), f, &circle(rc - 0.045), &circle(rc), dt);
        for q in 0..4 {
            let a = (q as f32 + 0.5) * sh::PI * 0.5;
            let p = |r: f32, o: f32| [w.cu + r * (a + o).cos(), yc + r * (a + o).sin()];
            fface(
                k.b(DR + 1),
                f,
                &[p(rc - 0.03, -0.42), p(rc - 0.03, 0.42), p(rc * 0.34, 0.0)],
                dt,
            );
        }
    }
}

/// A pointed plank door on the wall face `d` out: its threshold at
/// [`FLOOR`], strap hinges and a ring; `grand`: two leaves under a second
/// order of moulding, with scrolled ironwork in the head.
#[allow(clippy::too_many_arguments)]
fn door(k: &mut Kit, f: &Fr, cu: f32, hw: f32, hs: f32, d: f32, grand: bool, seed: u32) -> Win {
    let w = Win {
        cu,
        y0: FLOOR,
        hw,
        hs,
        rho: 2.0,
        lights: 1,
        foil: false,
        dark: true,
    };
    let n = if grand { 6 } else { 5 };
    let dl = d - 0.16;
    fface(
        k.b(INK),
        f,
        &[
            [cu - hw - 0.03, 0.0],
            [cu + hw + 0.03, 0.0],
            [cu + hw + 0.03, w.top() + 0.03],
            [cu - hw - 0.03, w.top() + 0.03],
        ],
        d - 0.24,
    );
    fface(k.b(DOOR), f, &w.outline(0.0, n), dl);
    // The planks.
    let planks = (2.0 * hw / 0.17).round().max(2.0) as u32;
    for i in 1..planks {
        let u = cu - hw + 2.0 * hw * i as f32 / planks as f32;
        let wide = if grand && i == planks / 2 {
            0.022
        } else {
            0.011
        };
        stroke(
            k.b(INK),
            f,
            [u, FLOOR],
            [u, w.top_at(u) - 0.01],
            wide,
            dl + 0.005,
        );
        if k.fine && sh::rnd(seed, i, 31) < 0.6 {
            let y = FLOOR + hs * sh::range(seed, i, 32, 0.1, 0.8);
            stroke(
                k.b(INK),
                f,
                [u + 0.05, y],
                [u + 0.05, y + sh::range(seed, i, 33, 0.12, 0.35)],
                0.006,
                dl + 0.005,
            );
        }
    }
    // The surround: blocks round the opening, a second order on a grand door.
    let b1 = if grand { 0.13 } else { 0.16 };
    band(
        k,
        f,
        &w.outline(0.0, n),
        &w.outline(b1, n),
        [dl, d + if grand { 0.03 } else { 0.06 }],
        [DR, DR + 1],
        true,
    );
    if grand {
        band(
            k,
            f,
            &w.outline(b1, n),
            &w.outline(b1 + 0.15, n),
            [d, d + 0.1],
            [DR + 1, DR],
            true,
        );
    }
    // The ironwork: strap hinges with a scrolled end, rings on bosses.
    let leaves: &[f32] = if grand { &[-1.0, 1.0] } else { &[-1.0] };
    for &s in leaves {
        for y in [FLOOR + 0.3, FLOOR + hs * 0.86] {
            let (a, e) = (
                cu + s * (hw - 0.02),
                cu + s * if grand { 0.1 } else { -hw * 0.45 },
            );
            fbox(
                k.b(IRON),
                f,
                [a.min(e), a.max(e)],
                [y - 0.028, y + 0.028],
                [dl, dl + 0.025],
            );
            fbox(
                k.b(IRON),
                f,
                [e - 0.05, e + 0.05],
                [y - 0.06, y + 0.06],
                [dl, dl + 0.02],
            );
        }
        let (ru, ry) = (
            cu - s * if grand { 0.17 } else { hw * 0.48 },
            FLOOR + hs * 0.52,
        );
        let pt = |r: f32, i: u32| {
            [
                ru + r * (i as f32 / 8.0 * sh::TAU).cos(),
                ry - 0.07 + r * (i as f32 / 8.0 * sh::TAU).sin(),
            ]
        };
        let (ri, ro): (Vec<P2>, Vec<P2>) = (
            (0..=8).map(|i| pt(0.052, i)).collect(),
            (0..=8).map(|i| pt(0.075, i)).collect(),
        );
        ring(k.b(IRON), f, &ri, &ro, dl + 0.03);
        fbox(
            k.b(IRON),
            f,
            [ru - 0.03, ru + 0.03],
            [ry - 0.03, ry + 0.03],
            [dl, dl + 0.035],
        );
        if grand {
            // Scrolled straps in the head.
            let y = FLOOR + hs + 0.08;
            diag(
                k.b(IRON),
                f,
                [cu + s * 0.06, y],
                [cu + s * hw * 0.62, y + 0.3],
                0.03,
                [dl, dl + 0.02],
            );
            diag(
                k.b(IRON),
                f,
                [cu + s * 0.06, y + 0.34],
                [cu + s * hw * 0.55, y + 0.06],
                0.03,
                [dl, dl + 0.02],
            );
        }
    }
    fbox(
        k.b(PV + 1),
        f,
        [cu - hw - 0.04, cu + hw + 0.04],
        [FLOOR - 0.07, FLOOR],
        [d - 0.22, d + 0.03],
    );
    w
}

/// The steps up to a door at `cu`: `half` the flight's width, three stone
/// steps down to the paving between two cheek walls under sloped copings.
fn steps(k: &mut Kit, f: &Fr, cu: f32, half: f32, d: f32, seed: u32) {
    let rise = (FLOOR - PAVE) / 3.0;
    for i in 0..3u32 {
        let (yt, front) = (FLOOR - i as f32 * rise, d + 0.36 + i as f32 * 0.27);
        fbox(
            k.b(PV + (i as usize + 1) % 2),
            f,
            [cu - half, cu + half],
            [PAVE - 0.02, yt],
            [d, front],
        );
        stroke(
            k.b(INK),
            f,
            [cu - half, yt - rise + 0.008],
            [cu + half, yt - rise + 0.008],
            0.014,
            front + 0.004,
        );
        if k.fine {
            stroke(
                k.b(HI),
                f,
                [cu - half + 0.03, yt - 0.014],
                [cu + half * sh::range(seed, i, 41, 0.1, 0.9), yt - 0.014],
                0.014,
                front + 0.004,
            );
            let u = cu + half * sh::range(seed, i, 42, -0.6, 0.6);
            stroke(
                k.b(INK),
                f,
                [u, yt - rise + 0.02],
                [u, yt - 0.02],
                0.01,
                front + 0.004,
            );
        }
    }
    for s in [-1.0f32, 1.0] {
        let uc = cu + s * (half + 0.17);
        dprism(
            k.b(PV),
            f,
            &[
                [d, PAVE - 0.02],
                [d + 1.06, PAVE - 0.02],
                [d + 1.06, PAVE + 0.42],
                [d, FLOOR + 0.42],
            ],
            [uc - 0.15, uc + 0.15],
        );
        dprism(
            k.b(DR),
            f,
            &[
                [d, FLOOR + 0.42],
                [d + 1.11, PAVE + 0.4],
                [d + 1.11, PAVE + 0.53],
                [d, FLOOR + 0.55],
            ],
            [uc - 0.19, uc + 0.19],
        );
        // The newel at its foot: a block under a cap.
        fbox(
            k.b(PV + 1),
            f,
            [uc - 0.19, uc + 0.19],
            [PAVE - 0.02, PAVE + 0.62],
            [d + 0.88, d + 1.2],
        );
        fbox(
            k.b(DR + 1),
            f,
            [uc - 0.23, uc + 0.23],
            [PAVE + 0.62, PAVE + 0.71],
            [d + 0.84, d + 1.24],
        );
        stroke(
            k.b(HI),
            f,
            [uc - 0.2, PAVE + 0.697],
            [uc + 0.12, PAVE + 0.697],
            0.013,
            d + 1.245,
        );
        // The cheek wall's joints.
        for (a, y) in [(0.36f32, FLOOR + 0.2), (0.72, FLOOR - 0.02)] {
            dprism(
                k.b(INK),
                f,
                &[
                    [d + a, PAVE],
                    [d + a + 0.014, PAVE],
                    [d + a + 0.014, y],
                    [d + a, y],
                ],
                [uc - 0.153, uc + 0.153],
            );
        }
    }
}

/// A stone bracket under a jetty at `uc`, standing `proj` out of the face.
fn corbel(k: &mut Kit, f: &Fr, uc: f32, d: f32, proj: f32, i: usize) {
    let p = proj - 0.03;
    dprism(
        k.b(DR + i % 2),
        f,
        &[
            [d, JET - 0.56],
            [d + 0.1, JET - 0.5],
            [d + p, JET - 0.14],
            [d + p, JET],
            [d, JET],
        ],
        [uc - 0.1, uc + 0.1],
    );
    dprism(
        k.b(INK),
        f,
        &[
            [d + 0.02, JET - 0.3],
            [d + 0.2, JET - 0.3],
            [d + 0.2, JET - 0.286],
            [d + 0.02, JET - 0.286],
        ],
        [uc - 0.103, uc + 0.103],
    );
}

// ---- timber framing ----------------------------------------------------------

/// One timber over `u` by `y`, from `d[0]` out to `d[1]`, with the pen's
/// grain along it.
fn beam(k: &mut Kit, f: &Fr, u: P2, y: P2, d: P2, seed: u32, id: u32) {
    if u[1] - u[0] < 0.02 || y[1] - y[0] < 0.02 {
        return;
    }
    fbox(k.b(TI + usize::from(id % 3 == 1)), f, u, y, d);
    if !k.fine {
        return;
    }
    let (w, h) = (u[1] - u[0], y[1] - y[0]);
    for n in 0..2u32 {
        let t = sh::range(seed, id, 51 + n * 7, 0.2, 0.45) + 0.4 * n as f32;
        let (a, e) = (
            sh::range(seed, id, 52 + n * 7, 0.05, 0.3),
            sh::range(seed, id, 53 + n * 7, 0.55, 0.95),
        );
        if w > h {
            stroke(
                k.b(INK),
                f,
                [u[0] + w * a, y[0] + h * t],
                [u[0] + w * e, y[0] + h * t],
                0.008,
                d[1] + 0.005,
            );
        } else {
            stroke(
                k.b(INK),
                f,
                [u[0] + w * t, y[0] + h * a],
                [u[0] + w * t, y[0] + h * e],
                0.008,
                d[1] + 0.005,
            );
        }
    }
    // The light caught along its upper (or left) edge.
    let e = sh::range(seed, id, 54, 0.4, 0.97);
    if w > h && w > 0.5 {
        stroke(
            k.b(HI),
            f,
            [u[0] + 0.03, y[1] - 0.014],
            [u[0] + w * e, y[1] - 0.014],
            0.013,
            d[1] + 0.005,
        );
    } else if h > 0.5 && sh::rnd(seed, id, 55) < 0.6 {
        stroke(
            k.b(HI),
            f,
            [u[0] + 0.014, y[1] - 0.03],
            [u[0] + 0.014, y[1] - h * e],
            0.012,
            d[1] + 0.005,
        );
    }
}

/// A timber-framed wall over `u` by `y` on the face `d` out, with a gable
/// to `apex` over its middle (no higher than `y[1]`: none; the wall is then
/// under the eaves and its plate sits lower, clear of the slope): plaster
/// in two washes, a bressummer, a plate, posts, rails and braces. No post
/// or brace crosses a window's width in `gaps` (its ends along the wall
/// and its top), and no beam crosses a window that reaches it.
#[allow(clippy::too_many_arguments)]
fn timber(k: &mut Kit, f: &Fr, u: P2, y: P2, apex: f32, d: f32, gaps: &[[f32; 3]], seed: u32) {
    let (mid, half) = ((u[0] + u[1]) * 0.5, (u[1] - u[0]) * 0.5);
    let gabled = apex > y[1] + 0.1;
    let mut wall = vec![[u[0], y[0]], [u[1], y[0]], [u[1], y[1]]];
    if gabled {
        wall.push([mid, apex]);
    }
    wall.push([u[0], y[1]]);
    fface(k.b(PL), f, &wall, d);
    if k.fine {
        // The wash is uneven: lighter patches on the plaster.
        let n = ((u[1] - u[0]) * (y[1] - y[0]) * 1.1) as u32 + 2;
        for i in 0..n {
            let c = [
                sh::range(seed, i, 61, u[0] + 0.3, u[1] - 0.3),
                sh::range(seed, i, 62, y[0] + 0.4, (y[1] - 0.2).max(y[0] + 0.45)),
            ];
            let (a, e, s) = (
                sh::range(seed, i, 63, 0.1, 0.26),
                sh::range(seed, i, 64, 0.07, 0.2),
                sh::range(seed, i, 65, -0.06, 0.06),
            );
            fface(
                k.b(PL + 1),
                f,
                &[
                    [c[0] - a, c[1] - e + s],
                    [c[0] + a, c[1] - e],
                    [c[0] + a * 0.8, c[1] + e],
                    [c[0] - a * 0.9, c[1] + e + s],
                ],
                d + 0.004,
            );
            // A few slanting pen strokes beside it.
            let h0 = [
                sh::range(seed, i, 66, u[0] + 0.25, u[1] - 0.35),
                sh::range(seed, i, 67, y[0] + 0.4, (y[1] - 0.3).max(y[0] + 0.45)),
            ];
            for n in 0..3 {
                let (o, l) = (n as f32 * 0.035, sh::range(seed, i * 4 + n, 68, 0.07, 0.16));
                stroke(
                    k.b(INK),
                    f,
                    [h0[0] + o, h0[1]],
                    [h0[0] + o + l * 0.55, h0[1] + l],
                    0.007,
                    d + 0.008,
                );
            }
        }
    }
    let dm = [d, d + 0.07];
    let foot = y[0] + 0.26;
    let in_gap = |x: f32| gaps.iter().any(|g| x > g[0] - 0.02 && x < g[1] + 0.02);
    // What a level beam at the height `at` has left of the length `s`: all
    // but the windows that reach it.
    let clear = |s: P2, at: f32| {
        let mut spans = vec![s];
        for g in gaps.iter().filter(|g| g[2] > at - 0.08) {
            spans = spans
                .into_iter()
                .flat_map(|x| cut(x, [g[0] - 0.11, g[1] + 0.11]))
                .collect();
        }
        spans
    };
    // The bressummer and the plate (a gable's tie beam).
    beam(
        k,
        f,
        [u[0] - 0.03, u[1] + 0.03],
        [y[0], foot],
        [d, d + 0.11],
        seed,
        1,
    );
    let plate = if gabled {
        [y[1] - 0.15, y[1] + 0.05]
    } else {
        [y[1] - 0.34, y[1] - 0.16]
    };
    for (i, s) in clear([u[0], u[1]], plate[0]).into_iter().enumerate() {
        beam(
            k,
            f,
            s,
            plate,
            [d, d + if gabled { 0.1 } else { 0.08 }],
            seed,
            2 + i as u32,
        );
    }
    let top = plate[0];
    if top - foot < 0.3 {
        return;
    }
    // The posts: the corners, each window's jambs, and one every 0.85 m.
    let mut marks = vec![u[0] + 0.1, u[1] - 0.1];
    for g in gaps {
        marks.push(g[0] - 0.055);
        marks.push(g[1] + 0.055);
    }
    marks.sort_by(f32::total_cmp);
    let mut posts = Vec::new();
    for w in marks.windows(2) {
        posts.push(w[0]);
        let width = w[1] - w[0];
        if width > 1.15 && !in_gap((w[0] + w[1]) * 0.5) {
            let n = (width / 0.85).round().max(2.0) as u32;
            posts.extend((1..n).map(|i| w[0] + width * i as f32 / n as f32));
        }
    }
    posts.push(u[1] - 0.1);
    for (i, p) in posts.iter().enumerate() {
        let hw = if i == 0 || i + 1 == posts.len() {
            0.1
        } else {
            0.06
        };
        beam(k, f, [p - hw, p + hw], [foot, top], dm, seed, 10 + i as u32);
    }
    // The rails and the braces, bay by bay.
    let rails = (((top - foot) / 1.4).round() as u32).max(1);
    for (i, w) in posts.windows(2).enumerate() {
        let (a, e) = (w[0] + 0.06, w[1] - 0.06);
        if e - a < 0.12 || in_gap((a + e) * 0.5) {
            continue;
        }
        let id = 40 + i as u32 * 7;
        let mut lo = foot;
        for r in 1..=rails + 1 {
            let hi = if r > rails {
                top
            } else {
                foot + (top - foot) * (r as f32 - 0.56) / rails as f32
            };
            if r <= rails {
                beam(k, f, [a, e], [hi - 0.06, hi + 0.06], dm, seed, id + r);
            }
            let (pa, pe) = (
                lo + if r == 1 { 0.0 } else { 0.06 },
                hi - if r > rails { 0.0 } else { 0.06 },
            );
            if e - a > 0.3 && pe - pa > 0.3 {
                let m = k.b(TI + (i + r as usize) % 2);
                if r == 1 && (i + seed as usize).is_multiple_of(2) {
                    diag(m, f, [a, pa], [e, pe], 0.085, dm);
                    diag(m, f, [a, pe], [e, pa], 0.085, dm);
                } else if (a + e) * 0.5 < mid {
                    diag(m, f, [a, pa], [e, pe], 0.085, dm);
                } else {
                    diag(m, f, [a, pe], [e, pa], 0.085, dm);
                }
            }
            lo = hi;
        }
    }
    if !gabled {
        return;
    }
    // The gable: a king post, a collar and queen posts under the rakes.
    let rise = apex - y[1];
    let rake = |x: f32| y[1] + rise * (1.0 - (x - mid).abs() / half);
    let over = gaps
        .iter()
        .filter(|g| mid > g[0] && mid < g[1])
        .map(|g| g[2] + 0.12)
        .fold(y[1] + 0.05, f32::max);
    beam(
        k,
        f,
        [mid - 0.07, mid + 0.07],
        [over, apex - 0.2],
        dm,
        seed,
        90,
    );
    let yc = y[1] + rise * 0.5;
    let hc = half * 0.5 - 0.08;
    for (i, s) in clear([mid - hc, mid + hc], yc - 0.06)
        .into_iter()
        .enumerate()
    {
        beam(k, f, s, [yc - 0.06, yc + 0.06], dm, seed, 91 + i as u32);
    }
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let x = mid + s * half * 0.46;
        beam(
            k,
            f,
            [x - 0.055, x + 0.055],
            [y[1] + 0.05, rake(x) - 0.16],
            dm,
            seed,
            95 + i as u32,
        );
        let x2 = mid + s * half * 0.5;
        diag(
            k.b(TI),
            f,
            [mid + s * half * 0.76, y[1] + 0.05],
            [x2, rake(x2) - 0.2],
            0.08,
            dm,
        );
    }
}

/// The barge boards down a timber gable's rakes from its point at (`uc`,
/// `apex`), `half` wide at the eaves `ye`, standing out to the roof's verge.
fn barge(k: &mut Kit, f: &Fr, uc: f32, apex: f32, half: f32, tg: f32, d: f32) {
    let run = half + OV + 0.04;
    for s in [-1.0f32, 1.0] {
        let (ue, ye) = (uc + s * run, apex - run * tg);
        fprism(
            k.b(TI),
            f,
            &[
                [ue, ye - 0.3],
                [uc, apex - 0.3],
                [uc, apex + 0.03],
                [ue, ye + 0.03],
            ],
            [d, d + OVF + 0.02],
        );
        fprism(
            k.b(TI + 1),
            f,
            &[
                [ue, ye - 0.2],
                [uc, apex - 0.2],
                [uc, apex - 0.04],
                [ue, ye - 0.04],
            ],
            [d + OVF, d + OVF + 0.045],
        );
        if k.fine {
            stroke(
                k.b(HI),
                f,
                [ue - s * 0.1, ye + 0.1 * tg - 0.055],
                [uc + s * 0.25, apex - 0.25 * tg - 0.055],
                0.014,
                d + OVF + 0.05,
            );
        }
    }
}

// ---- roofs -------------------------------------------------------------------

/// A side of a roof's solid: what lies under it is inside (`n`·p <= `d`).
#[derive(Clone, Copy)]
struct Plane {
    n: V3,
    d: f32,
    /// A slated slope (else an end or an underside nothing is drawn on).
    slated: bool,
}

/// A roof as a convex solid: the space under all its planes.
struct Solid {
    p: Vec<Plane>,
}

fn clip(poly: &[V3], pl: &Plane) -> Vec<V3> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, c) = (poly[i], poly[(i + 1) % poly.len()]);
        let (da, dc) = (dot(pl.n, a) - pl.d, dot(pl.n, c) - pl.d);
        if da <= 0.0 {
            out.push(a);
        }
        if (da < 0.0 && dc > 0.0) || (da > 0.0 && dc < 0.0) {
            let t = da / (da - dc);
            out.push(add(a, mul(sub(c, a), t)));
        }
    }
    out
}

impl Solid {
    fn inside(&self, q: V3, eps: f32) -> bool {
        self.p.iter().all(|pl| dot(pl.n, q) <= pl.d - eps)
    }

    /// The face on plane `i`: its plane cut by all the others.
    fn face(&self, i: usize) -> Vec<V3> {
        let pl = self.p[i];
        let c = mul(pl.n, pl.d);
        let t1 = normalize(if pl.n[1].abs() > 0.9 {
            cross(pl.n, [1.0, 0.0, 0.0])
        } else {
            cross(UP, pl.n)
        });
        let t2 = cross(pl.n, t1);
        let far = |a: f32, e: f32| add(c, add(mul(t1, a * 60.0), mul(t2, e * 60.0)));
        let mut poly = vec![
            far(-1.0, -1.0),
            far(1.0, -1.0),
            far(1.0, 1.0),
            far(-1.0, 1.0),
        ];
        for (j, q) in self.p.iter().enumerate() {
            if j != i {
                poly = clip(&poly, q);
                if poly.len() < 3 {
                    return Vec::new();
                }
            }
        }
        poly
    }

    /// Its top's height over (x, z), if it covers that point.
    fn top(&self, x: f32, z: f32) -> Option<f32> {
        let mut y = f32::MAX;
        let mut floor = f32::MIN;
        for pl in &self.p {
            let rest = pl.d - pl.n[0] * x - pl.n[2] * z;
            if pl.n[1] > 0.01 {
                y = y.min(rest / pl.n[1]);
            } else if pl.n[1] < -0.01 {
                floor = floor.max(rest / pl.n[1]);
            } else if rest < 0.0 {
                return None;
            }
        }
        (y < f32::MAX && y >= floor).then_some(y)
    }
}

/// A gabled roof's solid, its ridge along z over `xc` at `apex`, its slopes
/// `t` steep (their tangent), from `zb` (back) to `zf` (front), down to `low`.
fn gabled(xc: f32, apex: f32, t: f32, z: P2, low: f32, x: P2) -> Solid {
    let nm = (1.0 + t * t).sqrt();
    Solid {
        p: vec![
            Plane {
                n: [-t / nm, 1.0 / nm, 0.0],
                d: (apex - xc * t) / nm,
                slated: true,
            },
            Plane {
                n: [t / nm, 1.0 / nm, 0.0],
                d: (apex + xc * t) / nm,
                slated: true,
            },
            Plane {
                n: [0.0, 0.0, 1.0],
                d: z[1],
                slated: false,
            },
            Plane {
                n: [0.0, 0.0, -1.0],
                d: -z[0],
                slated: false,
            },
            Plane {
                n: DOWN,
                d: -low,
                slated: false,
            },
            Plane {
                n: [-1.0, 0.0, 0.0],
                d: -x[0],
                slated: false,
            },
            Plane {
                n: [1.0, 0.0, 0.0],
                d: x[1],
                slated: false,
            },
        ],
    }
}

/// Clip a convex polygon (a, b) to the rectangle `a`..`b`.
fn clip_rect(poly: &[P2], a: P2, c: P2) -> Vec<P2> {
    let mut cur = poly.to_vec();
    for (axis, lim, keep_less) in [
        (0usize, a[0], false),
        (0, a[1], true),
        (1, c[0], false),
        (1, c[1], true),
    ] {
        let mut out = Vec::with_capacity(cur.len() + 2);
        let side = |p: P2| {
            if keep_less {
                p[axis] - lim
            } else {
                lim - p[axis]
            }
        };
        for i in 0..cur.len() {
            let (p, q) = (cur[i], cur[(i + 1) % cur.len()]);
            let (dp, dq) = (side(p), side(q));
            if dp <= 0.0 {
                out.push(p);
            }
            if (dp < 0.0 && dq > 0.0) || (dp > 0.0 && dq < 0.0) {
                out.push(lerp2(p, q, dp / (dp - dq)));
            }
        }
        cur = out;
        if cur.len() < 3 {
            return Vec::new();
        }
    }
    cur
}

/// Slate the slope `i` of the roof `si`: an ink underlay on the slope and
/// slates laid one by one in bonded courses over it, each a plate lifted at
/// its lower edge (its edge drawn in ink), in three tones; none where
/// another roof covers it whole.
fn slate(k: &mut Kit, solids: &[Solid], si: usize, i: usize, seed: u32) {
    let pl = solids[si].p[i];
    let poly = solids[si].face(i);
    if poly.len() < 3 {
        return;
    }
    let h = normalize(cross(UP, pl.n));
    let s = cross(pl.n, h);
    let to3 = |a: f32, e: f32, lift: f32| add(add(mul(h, a), mul(s, e)), mul(pl.n, pl.d + lift));
    let flat: Vec<P2> = poly.iter().map(|p| [dot(*p, h), dot(*p, s)]).collect();
    let under: Vec<V3> = poly.iter().map(|p| sub(*p, mul(pl.n, 0.012))).collect();
    if k.dens < 0.45 {
        face_n(k.b(SL + 1), &poly, pl.n);
        face_n(k.b(INK), &under, mul(pl.n, -1.0));
        return;
    }
    face_n(k.b(INK), &poly, pl.n);
    face_n(k.b(INK), &under, mul(pl.n, -1.0));
    let (amin, amax) = flat
        .iter()
        .fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p[0]), m.1.max(p[0])));
    let (bmin, bmax) = flat
        .iter()
        .fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p[1]), m.1.max(p[1])));
    let (g, sw) = (0.3 / k.dens.sqrt(), 0.37 / k.dens.sqrt());
    let nt = normalize(add(pl.n, mul(s, 0.03 / g)));
    let seed = seed ^ (si as u32 * 977 + i as u32 * 131);
    let mut row = 0u32;
    while bmin + row as f32 * g < bmax && row < 200 {
        let b0 = bmin + row as f32 * g;
        let mut a = amin - sw * sh::rnd(seed, row, 1);
        let mut col = 0u32;
        while a < amax && col < 400 {
            let id = row * 419 + col;
            let wid = sw * sh::range(seed, id, 2, 0.78, 1.25);
            let piece = clip_rect(&flat, [a + 0.011, a + wid - 0.011], [b0, b0 + g]);
            a += wid;
            col += 1;
            if piece.len() < 3 || sh::rnd(seed, id, 3) < 0.012 {
                continue;
            }
            // Left out only where another roof covers all of it: a slate
            // that is half covered runs into that roof, so no gap shows.
            if solids.iter().enumerate().any(|(j, o)| {
                j != si && piece.iter().all(|q| o.inside(to3(q[0], q[1], 0.02), 0.004))
            }) {
                continue;
            }
            let extra = sh::range(seed, id, 4, 0.0, 0.007);
            let lift = |e: f32| 0.008 + extra + 0.03 * (1.0 - (e - b0) / g);
            let r = sh::rnd(seed, id, 5);
            let tone = SL
                + if r < 0.34 {
                    0
                } else if r < 0.76 {
                    1
                } else {
                    2
                };
            let top: Vec<V3> = piece.iter().map(|p| to3(p[0], p[1], lift(p[1]))).collect();
            face_n(k.b(tone), &top, nt);
            // Its lower edge, drawn.
            for j in 0..piece.len() {
                let (p, q) = (piece[j], piece[(j + 1) % piece.len()]);
                if (p[1] - b0).abs() < 1e-4 && (q[1] - b0).abs() < 1e-4 {
                    face_n(
                        k.b(INK),
                        &[
                            to3(p[0], b0, lift(b0)),
                            to3(q[0], b0, lift(b0)),
                            to3(q[0], b0, 0.0),
                            to3(p[0], b0, 0.0),
                        ],
                        mul(s, -1.0),
                    );
                }
            }
            if k.fine && sh::rnd(seed, id, 8) < 0.22 && piece.len() == 4 {
                // A pen tick down the slate from its upper edge.
                let a = lerp(
                    piece[0][0].min(piece[2][0]),
                    piece[0][0].max(piece[2][0]),
                    sh::range(seed, id, 9, 0.2, 0.8),
                );
                let (e0, e1) = (b0 + g * sh::range(seed, id, 10, 0.45, 0.6), b0 + g * 0.96);
                face_n(
                    k.b(INK),
                    &[
                        to3(a - 0.006, e0, lift(e0) + 0.004),
                        to3(a + 0.006, e0, lift(e0) + 0.004),
                        to3(a + 0.006, e1, lift(e1) + 0.004),
                        to3(a - 0.006, e1, lift(e1) + 0.004),
                    ],
                    nt,
                );
            }
            if k.fine && sh::rnd(seed, id, 6) < 0.3 && piece.len() == 4 {
                // A pale catch of light on a slate's lower edge.
                let (pa, pe) = (
                    piece[0][0].min(piece[2][0]) + 0.03,
                    piece[0][0].max(piece[2][0]) - 0.05,
                );
                if pe - pa > 0.08 {
                    face_n(
                        k.b(HI),
                        &[
                            to3(pa, b0 + 0.012, lift(b0 + 0.012) + 0.004),
                            to3(pe, b0 + 0.012, lift(b0 + 0.012) + 0.004),
                            to3(pe, b0 + 0.028, lift(b0 + 0.028) + 0.004),
                            to3(pa, b0 + 0.028, lift(b0 + 0.028) + 0.004),
                        ],
                        nt,
                    );
                }
            }
        }
        row += 1;
    }
}

/// A ridge from `a` to `c`: its capping in short lengths and a cresting of
/// small iron trefoils, left out wherever another roof stands over it.
fn ridge(k: &mut Kit, solids: &[Solid], own: usize, a: V3, c: V3) {
    let len = sub(c, a);
    let l = dot(len, len).sqrt();
    if l < 0.3 {
        return;
    }
    let t = mul(len, 1.0 / l);
    let side = normalize(cross(UP, t));
    let n = ((l / 0.34).round() as u32).max(1);
    let step = l / n as f32;
    for i in 0..n {
        let p = add(a, mul(t, (i as f32 + 0.5) * step));
        if solids
            .iter()
            .enumerate()
            .any(|(j, o)| j != own && o.inside(add(p, mul(UP, 0.06)), 0.0))
            || !solids[own].inside(sub(p, mul(UP, 0.08)), -0.02)
        {
            continue;
        }
        // The capping: a short angled tile.
        let (hl, w) = (step * 0.5 - 0.008, 0.11);
        let at = |along: f32, across: f32, up: f32| {
            add(add(p, mul(t, along)), add(mul(side, across), mul(UP, up)))
        };
        for sgn in [-1.0f32, 1.0] {
            face_n(
                k.b(SL),
                &[
                    at(-hl, 0.0, 0.07),
                    at(hl, 0.0, 0.07),
                    at(hl, sgn * w, -0.05),
                    at(-hl, sgn * w, -0.05),
                ],
                normalize(add(mul(side, sgn * 0.75), UP)),
            );
        }
        // The cresting: a stem, a cross arm and a point, seen from both sides.
        if !k.fine && i % 2 == 1 {
            continue;
        }
        let shapes: [&[P2]; 3] = [
            &[[-0.02, 0.06], [0.02, 0.06], [0.02, 0.17], [-0.02, 0.17]],
            &[[-0.085, 0.14], [0.085, 0.14], [0.06, 0.2], [-0.06, 0.2]],
            &[[-0.045, 0.2], [0.045, 0.2], [0.0, 0.31]],
        ];
        for sh2 in shapes {
            let pts: Vec<V3> = sh2.iter().map(|q| at(q[0], 0.0, q[1])).collect();
            face_n(k.b(IRON), &pts, side);
            face_n(k.b(IRON), &pts, mul(side, -1.0));
        }
    }
}

/// An iron finial: a spike through a ball and a collar, its foot at `at`.
fn finial(k: &mut Kit, at: V3, s: f32) {
    let prof: Vec<P2> = [
        [0.0, 0.0],
        [0.055, 0.0],
        [0.055, 0.07],
        [0.022, 0.11],
        [0.022, 0.3],
        [0.08, 0.37],
        [0.08, 0.41],
        [0.022, 0.48],
        [0.014, 0.53],
        [0.05, 0.6],
        [0.014, 0.67],
        [0.0, 1.0],
    ]
    .iter()
    .map(|p| [p[0] * s, p[1] * s])
    .collect();
    let mut m = b::revolve(&prof, 5);
    geo::transform(&mut m, [1.0; 3], at);
    geo::merge(&mut k.b(IRON).mesh, &m);
}

/// The four coursed faces of a stone shaft round `c` (x, z), `half` its
/// half sizes, from `y[0]` up to `y[1]`.
fn shaft(k: &mut Kit, c: P2, half: P2, y: P2, seed: u32) {
    let (cx, cz, hx, hz) = (c[0], c[1], half[0], half[1]);
    let frames = [
        (Fr::new([cx - hx, 0.0, cz + hz], [1.0, 0.0, 0.0]), 2.0 * hx),
        (Fr::new([cx + hx, 0.0, cz + hz], [0.0, 0.0, -1.0]), 2.0 * hz),
        (Fr::new([cx + hx, 0.0, cz - hz], [-1.0, 0.0, 0.0]), 2.0 * hx),
        (Fr::new([cx - hx, 0.0, cz - hz], [0.0, 0.0, 1.0]), 2.0 * hz),
    ];
    for (i, (f, w)) in frames.iter().enumerate() {
        stonework(
            k,
            f,
            [0.0, *w],
            y,
            0.0,
            &[],
            None,
            &ASHLAR,
            seed ^ (0x51 + i as u32),
        );
    }
}

/// A stone stack round `c` (x, z), `half` its half sizes, from `base` up
/// to `top`: one coursed body to a moulded band, then two shafts side by
/// side, each under its own stepped cap and pot.
fn chimney(k: &mut Kit, c: P2, half: P2, base: f32, top: f32, seed: u32) {
    let (cx, cz, hx, hz) = (c[0], c[1], half[0], half[1]);
    let split = top - 1.0;
    shaft(k, c, half, [base, split], seed);
    wbox(
        k.b(DR + 1),
        [cx - hx - 0.07, cx + hx + 0.07],
        [split, split + 0.12],
        [cz - hz - 0.07, cz + hz + 0.07],
    );
    wbox(
        k.b(DR),
        [cx - hx - 0.03, cx + hx + 0.03],
        [split + 0.12, split + 0.2],
        [cz - hz - 0.03, cz + hz + 0.03],
    );
    // The dark between the two shafts.
    wbox(
        k.b(INK),
        [cx - 0.06, cx + 0.06],
        [split + 0.2, top - 0.3],
        [cz - hz + 0.1, cz + hz - 0.1],
    );
    for s in [-1.0f32, 1.0] {
        let (sx, shx, shz) = (cx + s * hx * 0.52, hx * 0.48 - 0.03, hz - 0.05);
        shaft(
            k,
            [sx, cz],
            [shx, shz],
            [split + 0.2, top - 0.3],
            seed ^ if s < 0.0 { 0x100 } else { 0x200 },
        );
        for (i, (g, y)) in [
            (0.05f32, [top - 0.3, top - 0.2]),
            (0.1, [top - 0.2, top - 0.08]),
            (0.04, [top - 0.08, top]),
        ]
        .into_iter()
        .enumerate()
        {
            wbox(
                k.b(DR + i % 2),
                [sx - shx - g, sx + shx + g],
                y,
                [cz - shz - g, cz + shz + g],
            );
        }
        let h = 0.6 + 0.07 * s;
        let prof = [
            [0.0, 0.0],
            [0.17, 0.0],
            [0.17, 0.07],
            [0.13, 0.11],
            [0.115, h - 0.1],
            [0.15, h - 0.07],
            [0.15, h],
            [0.1, h],
            [0.1, h - 0.2],
            [0.0, h - 0.2],
        ];
        let mut m = b::revolve(&prof, 8);
        geo::transform(&mut m, [1.0; 3], [sx, top, cz]);
        geo::merge(&mut k.b(TI + 1).mesh, &m);
    }
}

/// A round iron pipe through `pts`, with a collar at each turn.
fn pipe(k: &mut Kit, pts: &[V3]) {
    for w in pts.windows(2) {
        geo::merge(&mut k.b(IRON).mesh, &b::rod(w[0], w[1], 0.042, 6));
    }
    for p in &pts[1..pts.len().max(2) - 1] {
        geo::merge(
            &mut k.b(IRON).mesh,
            &b::rod(
                [p[0], p[1] - 0.035, p[2]],
                [p[0], p[1] + 0.035, p[2]],
                0.06,
                6,
            ),
        );
    }
}

// ---- small things ----------------------------------------------------------------

/// A lantern on an iron bracket at `u`, its foot at `y`, on the face `d`
/// out: a warm glow behind a drawn lattice.
fn lantern(k: &mut Kit, f: &Fr, u: f32, y: f32, d: f32) {
    fbox(
        k.b(IRON),
        f,
        [u - 0.02, u + 0.02],
        [y + 0.64, y + 0.68],
        [d, d + 0.36],
    );
    dprism(
        k.b(IRON),
        f,
        &[
            [d, y + 0.36],
            [d + 0.035, y + 0.36],
            [d + 0.3, y + 0.64],
            [d + 0.265, y + 0.64],
        ],
        [u - 0.015, u + 0.015],
    );
    let dc = d + 0.3;
    fbox(
        k.b(IRON),
        f,
        [u - 0.012, u + 0.012],
        [y + 0.52, y + 0.64],
        [dc - 0.012, dc + 0.012],
    );
    pyramid(k.b(IRON), f.at(u, y + 0.42, dc), 0.15, 0.13);
    let c = |su: f32, sd: f32, topp: bool| {
        let (h, yy) = if topp {
            (0.125, y + 0.42)
        } else {
            (0.08, y + 0.1)
        };
        f.at(u + su * h, yy, dc + sd * h)
    };
    let sides: [(P2, P2, V3); 4] = [
        ([-1.0, 1.0], [1.0, 1.0], f.n),
        ([1.0, 1.0], [1.0, -1.0], f.u),
        ([1.0, -1.0], [-1.0, -1.0], mul(f.n, -1.0)),
        ([-1.0, -1.0], [-1.0, 1.0], mul(f.u, -1.0)),
    ];
    for (p, q, n) in sides {
        face_n(
            k.b(LAMP),
            &[
                c(p[0], p[1], false),
                c(q[0], q[1], false),
                c(q[0], q[1], true),
                c(p[0], p[1], true),
            ],
            n,
        );
    }
    // The lattice on the pane that faces out.
    for s in [-1.0f32, 1.0] {
        stroke(
            k.b(INK),
            f,
            [u - s * 0.08, y + 0.12],
            [u + s * 0.11, y + 0.4],
            0.012,
            dc + 0.13,
        );
        stroke(
            k.b(INK),
            f,
            [u - s * 0.02, y + 0.12],
            [u + s * 0.12, y + 0.27],
            0.012,
            dc + 0.13,
        );
    }
    fbox(
        k.b(IRON),
        f,
        [u - 0.09, u + 0.09],
        [y + 0.06, y + 0.1],
        [dc - 0.09, dc + 0.09],
    );
    fbox(
        k.b(IRON),
        f,
        [u - 0.14, u + 0.14],
        [y + 0.4, y + 0.43],
        [dc - 0.14, dc + 0.14],
    );
    fbox(
        k.b(IRON),
        f,
        [u - 0.02, u + 0.02],
        [y, y + 0.06],
        [dc - 0.02, dc + 0.02],
    );
}

/// An ivy leaf: five lobes round its stalk's end at `at`, `size` to its
/// longest tip, in the plane that faces `n`, its mid lobe along `ax`; its
/// midrib drawn in ink.
fn ivy_leaf(k: &mut Kit, at: V3, n: V3, ax: V3, size: f32, tone: usize) {
    const RIM: [P2; 11] = [
        [-158.0, 0.46],
        [-126.0, 0.76],
        [-97.0, 0.5],
        [-63.0, 0.94],
        [-31.0, 0.6],
        [0.0, 1.1],
        [31.0, 0.6],
        [63.0, 0.94],
        [97.0, 0.5],
        [126.0, 0.76],
        [158.0, 0.46],
    ];
    let bx = cross(n, ax);
    let pt = |c: f32, s: f32, o: f32| {
        add(
            at,
            add(add(mul(ax, c * size), mul(bx, s * size)), mul(n, o)),
        )
    };
    let m = k.b(tone);
    let base = m.vertex(at, n);
    for p in RIM {
        let a = p[0].to_radians();
        m.vertex(pt(a.cos() * p[1], a.sin() * p[1], 0.0), n);
    }
    for i in 1..=RIM.len() as u32 {
        m.tri(base, base + i, base + 1 + i % RIM.len() as u32);
    }
    face_n(
        k.b(INK),
        &[
            pt(-0.1, -0.03, 0.005),
            pt(-0.1, 0.03, 0.005),
            pt(0.96, 0.0, 0.005),
        ],
        n,
    );
}

/// Ivy on a wall: a stem drawn up the line `pts` (u, y) on the face `d`
/// out and `count` leaves hung within `spread` of it, their tips down.
#[allow(clippy::too_many_arguments)]
fn vine(k: &mut Kit, f: &Fr, pts: &[P2], d: f32, spread: f32, count: u32, size: P2, seed: u32) {
    if pts.len() < 2 {
        return;
    }
    for w in pts.windows(2) {
        diag(k.b(TI), f, w[0], w[1], 0.035, [d - 0.01, d + 0.03]);
    }
    let count = (count as f32 * k.dens.max(0.4)) as u32;
    for i in 0..count {
        let t = sh::rnd(seed, i, 1) * (pts.len() - 1) as f32;
        let seg = (t as usize).min(pts.len() - 2);
        let p = lerp2(pts[seg], pts[seg + 1], t - seg as f32);
        // A leaf hangs tip down: none reaches under the paving.
        let sz = sh::range(seed, i, 8, size[0], size[1]);
        let at = f.at(
            p[0] + sh::range(seed, i, 2, -spread, spread),
            (p[1] + sh::range(seed, i, 3, -0.18, 0.18)).max(PAVE + 0.04 + sz * 1.12),
            d + sh::range(seed, i, 4, 0.04, 0.13),
        );
        let n = normalize(add(
            add(f.n, mul(f.u, sh::range(seed, i, 5, -0.45, 0.45))),
            mul(UP, sh::range(seed, i, 6, -0.1, 0.45)),
        ));
        let phi = sh::range(seed, i, 7, -1.15, 1.15);
        let a0 = f.dir(phi.sin(), -phi.cos());
        let ax = normalize(sub(a0, mul(n, dot(a0, n))));
        ivy_leaf(
            k,
            at,
            n,
            ax,
            sz,
            IVY + usize::from(sh::rnd(seed, i, 9) < 0.45),
        );
    }
}

/// A plant at a wall's foot: a rosette of pointed blades.
fn plant(k: &mut Kit, at: V3, seed: u32, id: u32) {
    let blades = 5 + (sh::rnd(seed, id, 1) * 3.0) as u32;
    for i in 0..blades {
        let a = sh::TAU * (i as f32 + sh::rnd(seed, id * 16 + i, 2)) / blades as f32;
        let (len, h) = (
            sh::range(seed, id * 16 + i, 3, 0.12, 0.26),
            sh::range(seed, id * 16 + i, 4, 0.14, 0.34),
        );
        let dir = [a.cos(), 0.0, a.sin()];
        let side = [-a.sin() * 0.035, 0.0, a.cos() * 0.035];
        let (mid, tip) = (
            add(at, [dir[0] * len * 0.5, h * 0.75, dir[2] * len * 0.5]),
            add(at, [dir[0] * len, h, dir[2] * len]),
        );
        let n = normalize([-dir[0] * 0.6, 0.8, -dir[2] * 0.6]);
        let pts = [
            sub(at, side),
            add(at, side),
            add(mid, side),
            tip,
            sub(mid, side),
        ];
        let tone = IVY + usize::from(sh::rnd(seed, id * 16 + i, 5) < 0.6);
        face_n(k.b(tone), &pts, n);
        face_n(k.b(tone), &pts, mul(n, -1.0));
    }
}

/// Paving over `x` by `z`: big flat stones in rows along x on an ink bed.
fn paving(k: &mut Kit, x: P2, z: P2, seed: u32) {
    if x[1] - x[0] < 0.1 || z[1] - z[0] < 0.1 {
        return;
    }
    wbox(k.b(INK), x, [0.0, 0.03], z);
    let rows = ((z[1] - z[0]) / 0.44).round().max(1.0) as u32;
    let rd = (z[1] - z[0]) / rows as f32;
    for r in 0..rows {
        let (za, zb) = (
            z[0] + r as f32 * rd + 0.012,
            z[0] + (r + 1) as f32 * rd - 0.012,
        );
        let (mut a, mut i) = (x[0], 0u32);
        while a < x[1] - 1e-3 && i < 400 {
            let id = r * 211 + i;
            let mut l = sh::range(seed, id, 1, 0.45, 0.95) / k.dens.max(0.4).sqrt();
            if x[1] - (a + l) < 0.35 {
                l = x[1] - a;
            }
            let top = PAVE - sh::range(seed, id, 2, 0.0, 0.025);
            wbox(
                k.b(PV + usize::from(sh::rnd(seed, id, 3) < 0.45)),
                [a + 0.012, a + l - 0.012],
                [0.02, top],
                [za, zb],
            );
            if k.fine && sh::rnd(seed, id, 4) < 0.3 {
                let (p, q) = (
                    a + l * sh::range(seed, id, 5, 0.15, 0.5),
                    a + l * sh::range(seed, id, 6, 0.55, 0.9),
                );
                let zz = lerp(za, zb, sh::range(seed, id, 7, 0.2, 0.8));
                face_n(
                    k.b(INK),
                    &[
                        [p, top + 0.004, zz],
                        [q, top + 0.004, zz + 0.03],
                        [q, top + 0.004, zz + 0.04],
                        [p, top + 0.004, zz + 0.01],
                    ],
                    UP,
                );
            }
            a += l;
            i += 1;
        }
    }
}

// ---- the houses ----------------------------------------------------------------------

/// One house of the row: its ground floor's ends along x, the upper
/// storey's ends (wider by the side jetty at the row's ends), what it is
/// built of and which way its front is arranged.
#[derive(Clone, Copy)]
struct House {
    x: P2,
    up: P2,
    stone: bool,
    var: u32,
    first: bool,
    last: bool,
}

/// The row's heights and slopes.
#[derive(Clone, Copy)]
struct Row {
    zf: f32,
    /// The timber houses' eaves, the stone houses' and the long roof's.
    e: f32,
    es: f32,
    em: f32,
    /// The slopes' tangents: the long roof, the timber gables (the two
    /// arrangements of a timber house), the stone gables.
    tm: f32,
    tgs: [f32; 2],
    ts: f32,
    seed: u32,
}

impl Row {
    fn depth(&self) -> f32 {
        2.0 * self.zf
    }

    /// A timber house's gable slope.
    fn tg(&self, h: &House) -> f32 {
        self.tgs[h.var as usize % 2]
    }

    /// A house's ridge height.
    fn apex(&self, h: &House) -> f32 {
        if h.stone {
            self.es + ((h.x[1] - h.x[0]) * 0.5 - 0.42) * self.ts
        } else {
            self.e + (h.up[1] - h.up[0]) * 0.5 * self.tg(h)
        }
    }
}

/// A timber house's stone ground floor on the wall `f` (`w` long, its face
/// 0 out): the plinth, the rubble round `wins` and an optional door, the
/// windows, the door with its steps, the corbels under a jetty `jet[0]`
/// deep whose floor runs `jet[1]` and `jet[2]` past the wall's ends.
#[allow(clippy::too_many_arguments)]
fn ground(
    k: &mut Kit,
    f: &Fr,
    w: f32,
    wins: &[Win],
    door_at: Option<f32>,
    jet: [f32; 3],
    st: &Stone,
    seed: u32,
) {
    let mut holes: Vec<[f32; 4]> = wins.iter().flat_map(|x| x.holes(0.13)).collect();
    let mut low = Vec::new();
    if let Some(cu) = door_at {
        let d = door(k, f, cu, 0.44, 1.26, 0.0, false, seed ^ 0x21);
        holes.extend(d.holes(0.0));
        holes.push([cu - 0.44, cu + 0.44, 0.0, FLOOR + 0.3]);
        low.push([cu - 0.6, cu + 0.6, 0.0, PLN + 0.2]);
        steps(k, f, cu, 0.62, 0.1, seed ^ 0x22);
    }
    stonework(
        k,
        f,
        [0.0, w],
        [PLN, JET],
        0.0,
        &holes,
        None,
        st,
        seed ^ 0x23,
    );
    stonework(
        k,
        f,
        [-0.1, w + 0.1],
        [0.0, PLN],
        0.1,
        &low,
        None,
        &BLOCKS,
        seed ^ 0x24,
    );
    // The plinth's weathered top.
    let mut tops = vec![[-0.1, w + 0.1]];
    for l in &low {
        tops = tops
            .into_iter()
            .flat_map(|s| cut(s, [l[0], l[1]]))
            .collect();
    }
    for s in tops {
        face_n(
            k.b(PV + 1),
            &[
                f.at(s[0], PLN, -0.02),
                f.at(s[1], PLN, -0.02),
                f.at(s[1], PLN, 0.1),
                f.at(s[0], PLN, 0.1),
            ],
            UP,
        );
    }
    for (i, x) in wins.iter().enumerate() {
        window(k, f, x, 0.0, true, seed ^ (0x31 + i as u32));
    }
    if jet[0] > 0.05 {
        let n = ((w / 0.8).round() as usize).max(2);
        for i in 0..n {
            corbel(
                k,
                f,
                0.14 + (w - 0.28) * i as f32 / (n - 1) as f32,
                0.0,
                jet[0],
                i,
            );
        }
        face_n(
            k.b(TI),
            &[
                f.at(-jet[1], JET, 0.0),
                f.at(w + jet[2], JET, 0.0),
                f.at(w + jet[2], JET, jet[0]),
                f.at(-jet[1], JET, jet[0]),
            ],
            DOWN,
        );
    }
}

/// A timber house: its walls all round, its front gable and its details.
fn timber_house(k: &mut Kit, r: &Row, h: &House, seed: u32) {
    let (x0, x1, zf, d) = (h.x[0], h.x[1], r.zf, r.depth());
    let w = x1 - x0;
    let apex = r.apex(h);
    let lancet = |cu: f32| Win {
        cu,
        y0: 1.72,
        hw: 0.13,
        hs: 0.72,
        rho: 3.0,
        lights: 1,
        foil: false,
        dark: false,
    };
    // The front.
    let ff = Fr::new([x0, 0.0, zf], [1.0, 0.0, 0.0]);
    let (wins, door_at): (Vec<Win>, f32) = if h.var == 0 {
        (
            vec![Win {
                cu: w * 0.24,
                y0: 1.72,
                hw: 0.3,
                hs: 0.74,
                rho: 2.0,
                lights: 2,
                foil: true,
                dark: false,
            }],
            w * 0.66,
        )
    } else {
        (
            vec![
                Win {
                    cu: w * 0.19,
                    y0: 1.72,
                    hw: 0.27,
                    hs: 0.74,
                    rho: 2.0,
                    lights: 2,
                    foil: false,
                    dark: false,
                },
                lancet(w * 0.86),
            ],
            w * 0.54,
        )
    };
    ground(
        k,
        &ff,
        w,
        &wins,
        Some(door_at),
        [JF, x0 - h.up[0], h.up[1] - x1],
        &RUBBLE,
        seed ^ 0x100,
    );
    let (ua, ub) = (h.up[0] - x0, h.up[1] - x0);
    let uc = (ua + ub) * 0.5;
    let storey = r.e - JET;
    let mut ups: Vec<Win> = Vec::new();
    if h.var == 0 {
        // One tall traceried window up into the gable.
        ups.push(Win {
            cu: uc,
            y0: JET + 0.6,
            hw: 0.43,
            hs: (storey + 0.3 - 0.6).max(0.5),
            rho: 2.0,
            lights: 2,
            foil: true,
            dark: false,
        });
    } else {
        // Two lancets side by side, and a small pair in the gable.
        if storey > 1.2 {
            for s in [-1.0f32, 1.0] {
                ups.push(Win {
                    cu: uc + s * 0.25,
                    y0: JET + 0.58,
                    hw: 0.2,
                    hs: (storey - 1.1).max(0.3),
                    rho: 2.2,
                    lights: 1,
                    foil: false,
                    dark: false,
                });
            }
        }
        ups.push(Win {
            cu: uc,
            y0: r.e + 0.42,
            hw: 0.26,
            hs: 0.5,
            rho: 2.0,
            lights: 2,
            foil: false,
            dark: false,
        });
    }
    let reach = ups.iter().map(Win::top).fold(0.0f32, f32::max);
    let gaps = [[uc - 0.55, uc + 0.55, reach]];
    timber(
        k,
        &ff,
        [ua, ub],
        [JET, r.e],
        apex - 0.06,
        JF,
        &gaps,
        seed ^ 0x110,
    );
    for (i, x) in ups.iter().enumerate() {
        window(k, &ff, x, JF, false, seed ^ (0x120 + i as u32));
    }
    barge(k, &ff, uc, apex, (ub - ua) * 0.5, r.tg(h), JF);
    finial(k, ff.at(uc, apex - 0.02, JF + OVF * 0.5), 0.95);
    // The back: coarser stone, plainer framing.
    let fb = Fr::new([x1, 0.0, -zf], [-1.0, 0.0, 0.0]);
    ground(k, &fb, w, &[], None, [0.0; 3], &BACK, seed ^ 0x200);
    timber(
        k,
        &fb,
        [x1 - h.up[1], x1 - h.up[0]],
        [JET, r.e],
        apex - 0.06,
        0.0,
        &[],
        seed ^ 0x210,
    );
    // The row's ends: a side wall with a lancet, a jetty, a small window
    // and a dormer on the slope over it.
    for (end, fs, u) in [
        (
            h.first,
            Fr::new([x0, 0.0, -zf], [0.0, 0.0, 1.0]),
            [0.0, d + JF],
        ),
        (h.last, Fr::new([x1, 0.0, zf], [0.0, 0.0, -1.0]), [-JF, d]),
    ] {
        if !end {
            continue;
        }
        let mid = d * 0.5;
        ground(
            k,
            &fs,
            d,
            &[lancet(mid)],
            None,
            [
                JS,
                if h.first { 0.0 } else { JF },
                if h.first { JF } else { 0.0 },
            ],
            &RUBBLE,
            seed ^ 0x300,
        );
        let wc = (u[0] + u[1]) * 0.5;
        let small = Win {
            cu: wc,
            y0: JET + 0.55,
            hw: 0.17,
            hs: 0.3,
            rho: 2.0,
            lights: 1,
            foil: false,
            dark: false,
        };
        let gap = if storey > 1.2 {
            vec![[wc - 0.27, wc + 0.27, small.top()]]
        } else {
            Vec::new()
        };
        timber(k, &fs, u, [JET, r.e], 0.0, JS, &gap, seed ^ 0x310);
        if storey > 1.2 {
            window(k, &fs, &small, JS, false, seed ^ 0x320);
        }
        dormer(
            k,
            r.tg(h),
            r.e,
            &fs,
            lerp(u[0], u[1], if h.first { 0.3 } else { 0.7 }),
            seed ^ 0x330,
        );
    }
}

/// A small gabled dormer on an end house's outer slope (`tg` steep over
/// the eaves at `eaves`), its front `u` along the side wall `f`: a lancet's
/// glow under its own slates.
fn dormer(k: &mut Kit, tg: f32, eaves: f32, f: &Fr, u: f32, seed: u32) {
    let inset = 0.3;
    let (hw, y0) = (0.34, eaves + inset * tg - 0.05);
    let (y1, ya) = (y0 + 0.62, y0 + 0.62 + hw * 1.5);
    let d = JS - inset;
    fface(
        k.b(PL),
        f,
        &[
            [u - hw, y0],
            [u + hw, y0],
            [u + hw, y1],
            [u, ya],
            [u - hw, y1],
        ],
        d,
    );
    for s in [-1.0f32, 1.0] {
        fbox(
            k.b(TI),
            f,
            [u + s * hw - 0.05, u + s * hw + 0.05],
            [y0, y1],
            [d, d + 0.05],
        );
    }
    fbox(
        k.b(TI + 1),
        f,
        [u - hw, u + hw],
        [y0 - 0.02, y0 + 0.08],
        [d, d + 0.07],
    );
    window(
        k,
        f,
        &Win {
            cu: u,
            y0: y0 + 0.14,
            hw: 0.13,
            hs: 0.3,
            rho: 2.4,
            lights: 1,
            foil: false,
            dark: false,
        },
        d,
        false,
        seed,
    );
    // Its roof back to the slope, its cheeks and its barge boards.
    let back = |y: f32| d - (y - y0 + 0.05) / tg;
    for s in [-1.0f32, 1.0] {
        let (e, yb) = (u + s * (hw + 0.12), y1 - 0.18);
        let n = normalize(f.dir(s * 1.5, 1.0));
        face_n(
            k.b(SL + 1),
            &[
                f.at(e, yb, d + 0.12),
                f.at(u, ya + 0.02, d + 0.12),
                f.at(u, ya + 0.02, back(ya)),
                f.at(e, yb, back(yb)),
            ],
            n,
        );
        face_n(
            k.b(INK),
            &[
                f.at(e, yb - 0.03, d + 0.12),
                f.at(u, ya - 0.01, d + 0.12),
                f.at(u, ya - 0.01, back(ya)),
                f.at(e, yb - 0.03, back(yb)),
            ],
            mul(n, -1.0),
        );
        face_n(
            k.b(PL),
            &[
                f.at(u + s * hw, y0, d),
                f.at(u + s * hw, y1, d),
                f.at(u + s * hw, y1, back(y1)),
            ],
            f.dir(s, 0.0),
        );
        diag(
            k.b(TI),
            f,
            [e, yb - 0.02],
            [u, ya],
            0.1,
            [d + 0.04, d + 0.14],
        );
        // The slates' courses, drawn.
        for c in 1..3 {
            let t = c as f32 / 3.0;
            let (pu, py) = (lerp(e, u, t), lerp(yb, ya + 0.02, t));
            face_n(
                k.b(INK),
                &[
                    f.at(pu, py + 0.006, d + 0.12),
                    f.at(pu + s * 0.02, py - 0.02, d + 0.12),
                    f.at(pu + s * 0.02, py - 0.02, back(py)),
                    f.at(pu, py + 0.006, back(py)),
                ],
                n,
            );
        }
    }
    finial(k, f.at(u, ya, d + 0.06), 0.5);
}

/// A stone house: piers with pinnacles, a grand door under a crocketed
/// hood between lanterns, a blind arcade, a tall traceried window and a
/// coped gable; plain coursed stone behind and on the sides.
fn stone_house(k: &mut Kit, r: &Row, h: &House, seed: u32) {
    let (x0, x1, zf, d) = (h.x[0], h.x[1], r.zf, r.depth());
    let w = x1 - x0;
    let (uc, apex) = (w * 0.5, r.apex(h));
    let hg = w * 0.5 - 0.42;
    let ff = Fr::new([x0, 0.0, zf], [1.0, 0.0, 0.0]);
    let edge = apex - w * 0.5 * r.ts;
    // The piers: coursed stone on three faces, two string courses, a cap
    // and a pinnacle.
    let ptop = r.es + 0.2;
    for (i, pa) in [0.0, w - PW].into_iter().enumerate() {
        let s = seed ^ (0x400 + i as u32 * 16);
        stonework(
            k,
            &ff,
            [pa, pa + PW],
            [0.0, ptop],
            PD,
            &[],
            None,
            &ASHLAR,
            s,
        );
        stonework(
            k,
            &Fr::new(ff.at(pa + PW, 0.0, PD), mul(ff.n, -1.0)),
            [0.0, PD + 0.05],
            [0.0, ptop],
            0.0,
            &[],
            None,
            &ASHLAR,
            s ^ 1,
        );
        stonework(
            k,
            &Fr::new(ff.at(pa, 0.0, -0.05), ff.n),
            [0.0, PD + 0.05],
            [0.0, ptop],
            0.0,
            &[],
            None,
            &ASHLAR,
            s ^ 2,
        );
        stonework(
            k,
            &ff,
            [pa - 0.05, pa + PW + 0.05],
            [0.0, PLN + 0.12],
            PD + 0.09,
            &[],
            None,
            &BLOCKS,
            s ^ 3,
        );
        for y in [JET + 0.1, r.es - 0.75] {
            fbox(
                k.b(DR + 1),
                &ff,
                [pa - 0.04, pa + PW + 0.04],
                [y, y + 0.13],
                [0.0, PD + 0.05],
            );
            stroke(
                k.b(HI),
                &ff,
                [pa - 0.02, y + 0.117],
                [pa + PW * 0.8, y + 0.117],
                0.014,
                PD + 0.055,
            );
        }
        fbox(
            k.b(DR),
            &ff,
            [pa - 0.05, pa + PW + 0.05],
            [ptop, ptop + 0.15],
            [-0.05, PD + 0.06],
        );
        let c = ff.at(pa + PW * 0.5, ptop + 0.15, PD * 0.5);
        pyramid(k.b(DR + 1), c, 0.2, 0.95);
        for (g, y) in [(0.17f32, 0.22f32), (0.11, 0.48)] {
            let p = [c[0], c[1] + y, c[2]];
            wbox(
                k.b(DR),
                [p[0] - g, p[0] + g],
                [p[1], p[1] + 0.035],
                [p[2] - g, p[2] + g],
            );
        }
        finial(k, [c[0], c[1] + 0.9, c[2]], 0.42);
    }
    // The bay between them.
    let (ba, be) = (PW, w - PW);
    let sill = r.es - 1.6;
    let big = Win {
        cu: uc,
        y0: sill,
        hw: (hg * 0.52).min(0.9),
        hs: 1.25,
        rho: 2.0,
        lights: 2,
        foil: true,
        dark: false,
    };
    let slit = Win {
        cu: uc,
        y0: apex - 1.5,
        hw: 0.085,
        hs: 0.36,
        rho: 3.0,
        lights: 1,
        foil: false,
        dark: true,
    };
    let dw = door(k, &ff, uc, 0.6, 1.42, 0.0, true, seed ^ 0x440);
    let arcade = sill - 0.72 > dw.top() - 0.2;
    let mut holes = dw.holes(0.0);
    holes.push([uc - 0.6, uc + 0.6, 0.0, FLOOR + 0.3]);
    holes.extend(big.holes(0.13));
    holes.extend(slit.holes(0.0));
    if arcade {
        holes.push([ba, be, sill - 0.72, sill - 0.12]);
    }
    stonework(
        k,
        &ff,
        [ba, be],
        [PLN, apex - 0.1],
        0.0,
        &holes,
        Some([uc, apex - 0.05, r.ts]),
        &ASHLAR,
        seed ^ 0x450,
    );
    stonework(
        k,
        &ff,
        [ba, be],
        [0.0, PLN],
        0.1,
        &[[uc - 0.82, uc + 0.82, 0.0, PLN + 0.2]],
        None,
        &BLOCKS,
        seed ^ 0x451,
    );
    steps(k, &ff, uc, 0.82, 0.1, seed ^ 0x452);
    window(k, &ff, &big, 0.0, true, seed ^ 0x460);
    window(k, &ff, &slit, 0.0, true, seed ^ 0x461);
    // The hood over the door: two crocketed rakes to a finial, a trefoil
    // pierced under its point, a slender pinnacle either side.
    let (fy, ya) = (dw.ys() + 0.2, (dw.top() + 0.9).min(sill - 0.2));
    for s in [-1.0f32, 1.0] {
        fprism(
            k.b(DR + 1),
            &ff,
            &[
                [uc + s * 1.0, fy],
                [uc, ya],
                [uc, ya - 0.18],
                [uc + s * 0.89, fy],
            ],
            [0.0, 0.13],
        );
        for c in 1..5 {
            let t = c as f32 / 5.0;
            let (pu, py) = (lerp(uc + s * 1.0, uc, t), lerp(fy, ya, t));
            fbox(
                k.b(DR),
                &ff,
                [pu - 0.045 + s * 0.03, pu + 0.045 + s * 0.03],
                [py + 0.0, py + 0.09],
                [0.03, 0.12],
            );
        }
        fbox(
            k.b(DR),
            &ff,
            [uc + s * 1.0 - 0.06, uc + s * 1.0 + 0.06],
            [FLOOR + 0.3, fy + 0.3],
            [0.0, 0.15],
        );
        pyramid(
            k.b(DR + 1),
            ff.at(uc + s * 1.0, fy + 0.3, 0.075),
            0.075,
            0.55,
        );
        lantern(k, &ff, uc + s * 1.26, dw.ys() - 0.38, 0.0);
    }
    fbox(
        k.b(DR),
        &ff,
        [uc - 0.035, uc + 0.035],
        [ya - 0.02, ya + 0.32],
        [0.03, 0.11],
    );
    fbox(
        k.b(DR),
        &ff,
        [uc - 0.11, uc + 0.11],
        [ya + 0.13, ya + 0.2],
        [0.03, 0.11],
    );
    for (du, dy) in [(0.0f32, -0.42f32), (-0.1, -0.58), (0.1, -0.58)] {
        let c = [uc + du, ya + dy];
        let hex: Vec<P2> = (0..6)
            .map(|i| {
                [
                    c[0] + 0.062 * (i as f32 * sh::TAU / 6.0).cos(),
                    c[1] + 0.062 * (i as f32 * sh::TAU / 6.0).sin(),
                ]
            })
            .collect();
        fface(k.b(INK), &ff, &hex, 0.032);
    }
    // The blind arcade between two string courses.
    if arcade {
        let (y0, y1) = (sill - 0.72, sill - 0.12);
        fbox(
            k.b(DR + 1),
            &ff,
            [ba - 0.02, be + 0.02],
            [y0, y0 + 0.12],
            [-0.03, 0.09],
        );
        fbox(
            k.b(DR + 1),
            &ff,
            [ba - 0.02, be + 0.02],
            [y1, sill],
            [-0.03, 0.12],
        );
        stroke(
            k.b(HI),
            &ff,
            [ba, sill - 0.013],
            [be - 0.4, sill - 0.013],
            0.014,
            0.125,
        );
        fface(
            k.b(DR),
            &ff,
            &[[ba, y0 + 0.12], [be, y0 + 0.12], [be, y1], [ba, y1]],
            -0.02,
        );
        let n = (((be - ba) / 0.52).round() as u32).max(3);
        let pitch = (be - ba - 0.1) / n as f32;
        for i in 0..n {
            let a = Win {
                cu: ba + 0.05 + pitch * (i as f32 + 0.5),
                y0: y0 + 0.15,
                hw: pitch * 0.5 - 0.06,
                hs: 0.13,
                rho: 2.0,
                lights: 1,
                foil: false,
                dark: true,
            };
            fface(k.b(PV), &ff, &a.outline(0.0, 3), -0.012);
            ring(
                k.b(DR + 1),
                &ff,
                &a.outline(0.0, 3),
                &a.outline(0.04, 3),
                0.01,
            );
        }
    }
    // The gable's coping, its apex stone and its finial.
    for s in [-1.0f32, 1.0] {
        let (ue, ye) = (uc + s * (hg + 0.34), apex - (hg + 0.34) * r.ts);
        fprism(
            k.b(DR + 1),
            &ff,
            &[
                [ue, ye - 0.14],
                [uc, apex - 0.14],
                [uc, apex + 0.16],
                [ue, ye + 0.16],
            ],
            [-0.12, 0.13],
        );
        let n = (((hg + 0.34) / 0.5) as u32).max(2);
        for c in 1..n {
            let t = c as f32 / n as f32;
            let (pu, py) = (lerp(ue, uc, t), lerp(ye, apex, t));
            stroke(
                k.b(INK),
                &ff,
                [pu, py - 0.14],
                [pu, py + 0.16],
                0.013,
                0.135,
            );
        }
    }
    fbox(
        k.b(DR),
        &ff,
        [uc - 0.16, uc + 0.16],
        [apex + 0.02, apex + 0.26],
        [-0.12, 0.16],
    );
    finial(k, ff.at(uc, apex + 0.26, 0.02), 0.6);
    // The back and the sides: plain coursed stone (the sides down to the
    // ground at the row's ends, else from the neighbours' eaves up).
    let fb = Fr::new([x1, 0.0, -zf], [-1.0, 0.0, 0.0]);
    let rear = Win {
        cu: uc,
        y0: JET + 0.5,
        hw: 0.36,
        hs: 0.8,
        rho: 2.0,
        lights: 2,
        foil: false,
        dark: false,
    };
    stonework(
        k,
        &fb,
        [0.0, w],
        [PLN, apex - 0.1],
        0.0,
        &rear.holes(0.13),
        Some([uc, apex - 0.05, r.ts]),
        &BACK,
        seed ^ 0x470,
    );
    stonework(
        k,
        &fb,
        [-0.1, w + 0.1],
        [0.0, PLN],
        0.1,
        &[],
        None,
        &BLOCKS,
        seed ^ 0x471,
    );
    window(k, &fb, &rear, 0.0, true, seed ^ 0x472);
    for (i, (end, fs)) in [
        (h.first, Fr::new([x0, 0.0, -zf], [0.0, 0.0, 1.0])),
        (h.last, Fr::new([x1, 0.0, zf], [0.0, 0.0, -1.0])),
    ]
    .into_iter()
    .enumerate()
    {
        let from = if end { PLN } else { r.e - 0.3 };
        stonework(
            k,
            &fs,
            [0.0, d],
            [from, edge + 0.02],
            0.0,
            &[],
            None,
            &BACK,
            seed ^ (0x480 + i as u32),
        );
        if end {
            stonework(
                k,
                &fs,
                [-0.1, d + 0.1],
                [0.0, PLN],
                0.1,
                &[],
                None,
                &BLOCKS,
                seed ^ (0x490 + i as u32),
            );
        }
    }
}

/// The asset in the Gothic Hand-Drawn style.
pub fn generate(v: &Values, seed: u32) -> Output {
    let count = ((v.f("count") * 0.6).round() as i32).clamp(1, 5) as usize;
    let w = v.f("width").clamp(5.4, 9.0) * 0.52;
    let depth = v.f("depth").clamp(7.0, 14.0) * 0.4;
    let floors = v.f("floors").round().clamp(1.0, 4.0) as u32;
    let pitch = v.f("pitch").clamp(22.0, 55.0);
    let dens = v.density().clamp(0.2, 1.0);
    let mut k = Kit {
        m: (0..BINS).map(|_| MeshBuilder::new()).collect(),
        fine: dens >= 0.75,
        dens,
    };
    let zf = depth * 0.5;
    let e = JET
        + if floors < 2 {
            0.36
        } else {
            1.55 + (floors - 2) as f32 * 2.4
        };
    let tan = |deg: f32| deg.min(76.0).to_radians().tan();
    let r = Row {
        zf,
        e,
        es: e + 1.7,
        em: e + 0.9,
        tm: tan(pitch + 14.0),
        tgs: [tan(pitch + 26.0), tan(pitch + 28.5)],
        ts: tan(pitch + 24.0),
        seed,
    };

    // The houses along the row: timber and stone by turns.
    let widths: Vec<(bool, f32)> = (0..count)
        .map(|i| {
            let stone = count > 1 && i % 2 == 1;
            (
                stone,
                if stone {
                    w * 1.12
                } else if count > 1 {
                    w * 0.94
                } else {
                    w
                },
            )
        })
        .collect();
    let total: f32 = widths.iter().map(|x| x.1).sum();
    let mut x = -total * 0.5;
    let mut houses = Vec::with_capacity(count);
    for (i, (stone, hw)) in widths.iter().enumerate() {
        let (first, last) = (i == 0, i + 1 == count);
        let up = if *stone {
            [x, x + hw]
        } else {
            [
                x - if first { JS } else { 0.0 },
                x + hw + if last { JS } else { 0.0 },
            ]
        };
        houses.push(House {
            x: [x, x + hw],
            up,
            stone: *stone,
            var: (i as u32 / 2) % 2,
            first,
            last,
        });
        x += hw;
    }

    // The roofs: each house's own gabled roof and, behind them, one long
    // roof with its ridge along the row, hipped into the end houses' slopes.
    let mut solids: Vec<Solid> = houses
        .iter()
        .map(|h| {
            let (xc, apex) = ((h.up[0] + h.up[1]) * 0.5, r.apex(h));
            if h.stone {
                let low = apex - (h.x[1] - h.x[0]) * 0.5 * r.ts;
                gabled(xc, apex, r.ts, [-zf - 0.1, zf + 0.1], low - 0.02, h.x)
            } else {
                let low = r.e - OV * r.tg(h);
                gabled(
                    xc,
                    apex,
                    r.tg(h),
                    [-zf - OV, zf + JF + OVF],
                    low,
                    [h.up[0] - OV, h.up[1] + OV],
                )
            }
        })
        .collect();
    let zm = zf + 0.25;
    let ridge_y = r.em + zm * r.tm;
    // A long roof over each run of timber houses, ended by a stone house's
    // side wall (a stone house's own gable stands through the row) or
    // hipped into an end house's outer slope, a finger's width under it.
    let mut runs: Vec<P2> = Vec::new();
    if count > 1 {
        let nm = (1.0 + r.tm * r.tm).sqrt();
        let mut i = 0;
        while i < count {
            if houses[i].stone {
                i += 1;
                continue;
            }
            let mut j = i;
            while j + 1 < count && !houses[j + 1].stone {
                j += 1;
            }
            let mut p = vec![
                Plane {
                    n: [0.0, 1.0 / nm, r.tm / nm],
                    d: (r.em + r.tm * zm) / nm,
                    slated: true,
                },
                Plane {
                    n: [0.0, 1.0 / nm, -r.tm / nm],
                    d: (r.em + r.tm * zm) / nm,
                    slated: true,
                },
                Plane {
                    n: DOWN,
                    d: -(r.em - 0.1),
                    slated: false,
                },
                Plane {
                    n: [0.0, 0.0, 1.0],
                    d: zm,
                    slated: false,
                },
                Plane {
                    n: [0.0, 0.0, -1.0],
                    d: zm,
                    slated: false,
                },
            ];
            let (l, rt) = (solids[i].p[0], solids[j].p[1]);
            p.push(if i == 0 {
                Plane {
                    d: l.d - 0.03,
                    slated: false,
                    ..l
                }
            } else {
                Plane {
                    n: [-1.0, 0.0, 0.0],
                    d: -houses[i].x[0],
                    slated: false,
                }
            });
            p.push(if j + 1 == count {
                Plane {
                    d: rt.d - 0.03,
                    slated: false,
                    ..rt
                }
            } else {
                Plane {
                    n: [1.0, 0.0, 0.0],
                    d: houses[j].x[1],
                    slated: false,
                }
            });
            solids.push(Solid { p });
            runs.push([houses[i].up[0], houses[j].up[1]]);
            i = j + 1;
        }
    }
    for si in 0..solids.len() {
        for i in 0..solids[si].p.len() {
            if solids[si].p[i].slated {
                slate(&mut k, &solids, si, i, seed ^ 0x5a7e);
            }
        }
    }
    for (i, h) in houses.iter().enumerate() {
        let (xc, apex) = ((h.up[0] + h.up[1]) * 0.5, r.apex(h));
        let (zb, zfr) = if h.stone {
            (-zf - 0.05, zf - 0.14)
        } else {
            (-zf - OV, zf + JF + OVF - 0.1)
        };
        ridge(&mut k, &solids, i, [xc, apex, zfr], [xc, apex, zb]);
    }
    for (i, run) in runs.iter().enumerate() {
        ridge(
            &mut k,
            &solids,
            count + i,
            [run[0] - 1.0, ridge_y, 0.0],
            [run[1] + 1.0, ridge_y, 0.0],
        );
    }

    // The houses.
    for (i, h) in houses.iter().enumerate() {
        let s = r.seed.wrapping_add(i as u32 * 7919);
        if h.stone {
            stone_house(&mut k, &r, h, s);
        } else {
            timber_house(&mut k, &r, h, s);
        }
    }

    // The stacks: on a timber house's ridge towards the back, or astride
    // its party wall, by turns; a little over its own house's ridge.
    for (i, h) in houses.iter().enumerate().filter(|(_, h)| !h.stone) {
        let (c, half) = if h.var == 0 {
            ([(h.up[0] + h.up[1]) * 0.5, -depth * 0.2], [0.5, 0.42])
        } else {
            ([h.x[0] - 0.02, -depth * 0.04], [0.46, 0.5])
        };
        let corners = [
            [c[0] - half[0], c[1] - half[1]],
            [c[0] + half[0], c[1] - half[1]],
            [c[0] + half[0], c[1] + half[1]],
            [c[0] - half[0], c[1] + half[1]],
        ];
        let base = corners
            .iter()
            .map(|q| {
                solids
                    .iter()
                    .filter_map(|s| s.top(q[0], q[1]))
                    .fold(r.e, f32::max)
            })
            .fold(f32::MAX, f32::min)
            - 0.15;
        let top = r.apex(h).max(ridge_y)
            + if count == 1 {
                1.2
            } else if h.var == 0 {
                0.5
            } else {
                0.6
            };
        chimney(
            &mut k,
            c,
            half,
            base.min(top - 1.6),
            top,
            seed ^ (0x600 + i as u32),
        );
    }

    // The gutters and the downpipes.
    for h in houses.iter().filter(|h| !h.stone) {
        let apex = r.apex(h);
        let xc = (h.up[0] + h.up[1]) * 0.5;
        // An end's outer eaves: a gutter along the side, a pipe down the back corner.
        for (end, s, xe, xw) in [
            (h.first, -1.0f32, h.up[0], h.x[0]),
            (h.last, 1.0, h.up[1], h.x[1]),
        ] {
            if !end {
                continue;
            }
            let (gx, gy) = (xe + s * (OV + 0.06), r.e - OV * r.tg(h) - 0.03);
            geo::merge(
                &mut k.b(IRON).mesh,
                &b::bar([gx, gy, -zf - OV], [gx, gy, zf + JF + OVF], 0.13, 0.1),
            );
            let pz = -zf + 0.4;
            pipe(
                &mut k,
                &[
                    [gx, gy - 0.05, pz],
                    [xe + s * 0.07, gy - 0.36, pz],
                    [xe + s * 0.07, JET + 0.06, pz],
                    [xw + s * 0.08, JET - 0.34, pz],
                    [xw + s * 0.2, PLN + 0.1, pz],
                    [xw + s * 0.2, PAVE + 0.2, pz],
                    [xw + s * 0.36, PAVE + 0.06, pz],
                ],
            );
        }
        // Where the long roof shows beside the gable: a short gutter and a
        // pipe down beside the neighbour's pier.
        if count > 1 {
            let reach = (apex - r.em) / r.tg(h);
            for (open, s, xe) in [(!h.last, 1.0f32, h.up[1]), (!h.first, -1.0, h.up[0])] {
                if !open || reach >= (h.up[1] - h.up[0]) * 0.5 - 0.1 {
                    continue;
                }
                let (ga, gy, gz) = (xc + s * reach, r.em - 0.06, zm + 0.07);
                geo::merge(
                    &mut k.b(IRON).mesh,
                    &b::bar([ga.min(xe), gy, gz], [ga.max(xe), gy, gz], 0.13, 0.1),
                );
                let px = xe - s * 0.15;
                let (zu, zg) = (zf + JF + 0.1, zf + 0.09);
                pipe(
                    &mut k,
                    &[
                        [px, gy - 0.05, gz],
                        [px, gy - 0.4, zf + JF + OVF + 0.12],
                        [px, r.e - OV * r.tg(h) - 0.5, zf + JF + OVF + 0.12],
                        [px, r.e - OV * r.tg(h) - 0.85, zu],
                        [px, JET + 0.06, zu],
                        [px, JET - 0.36, zg],
                        [px, PLN + 0.25, zg],
                        [px, PLN - 0.05, zg + 0.1],
                        [px, PAVE + 0.2, zg + 0.1],
                        [px, PAVE + 0.06, zg + 0.26],
                    ],
                );
            }
        }
    }

    // The paving all round, and what grows on it.
    let (xl, xr) = (houses[0].x[0] - 0.4, houses[count - 1].x[1] + 0.4);
    paving(&mut k, [xl, xr], [zf, zf + 1.36], seed ^ 0x701);
    paving(&mut k, [xl, xr], [-zf - 0.34, -zf], seed ^ 0x702);
    paving(&mut k, [xl, xl + 0.4], [-zf, zf], seed ^ 0x703);
    paving(&mut k, [xr - 0.4, xr], [-zf, zf], seed ^ 0x704);
    let plants = (total / 0.85) as u32;
    for i in 0..plants {
        let px = lerp(
            xl + 0.5,
            xr - 0.5,
            (i as f32 + sh::rnd(seed, i, 71)) / plants as f32,
        );
        plant(
            &mut k,
            [px, PAVE - 0.01, zf + sh::range(seed, i, 72, 0.16, 0.3)],
            seed ^ 0x710,
            i,
        );
    }
    for i in 0..4 {
        let pz = lerp(-zf + 0.4, zf - 0.3, (i as f32 + sh::rnd(seed, i, 73)) / 4.0);
        plant(&mut k, [xl + 0.2, PAVE - 0.01, pz], seed ^ 0x720, i);
        plant(&mut k, [xr - 0.2, PAVE - 0.01, pz], seed ^ 0x730, i);
    }

    // The ivy: up a timber house's corner and round onto its side, hung
    // from a stone house's pier, and under a jetty.
    for (i, h) in houses.iter().enumerate() {
        let s = seed ^ (0x800 + i as u32 * 32);
        let ff = Fr::new([h.x[0], 0.0, zf], [1.0, 0.0, 0.0]);
        let w = h.x[1] - h.x[0];
        if h.stone {
            vine(
                &mut k,
                &ff,
                &[[0.3, 2.4], [0.42, 3.3], [0.3, 4.2]],
                PD + 0.03,
                0.34,
                52,
                [0.15, 0.3],
                s,
            );
            vine(
                &mut k,
                &ff,
                &[[0.62, 0.3], [0.5, 1.4], [0.56, 2.5]],
                0.14,
                0.1,
                9,
                [0.12, 0.2],
                s ^ 1,
            );
        } else if h.var == 0 {
            let ua = h.up[0] - h.x[0];
            vine(
                &mut k,
                &ff,
                &[[0.08, 0.2], [0.02, 1.2], [0.12, 2.2], [0.05, JET - 0.1]],
                0.05,
                0.26,
                62,
                [0.16, 0.32],
                s,
            );
            vine(
                &mut k,
                &ff,
                &[
                    [ua + 0.14, JET + 0.1],
                    [ua + 0.2, JET + 1.0],
                    [ua + 0.32, r.e + 0.5],
                    [ua + 0.75, r.e + 1.35],
                ],
                JF + 0.1,
                0.24,
                46,
                [0.15, 0.3],
                s ^ 1,
            );
            if h.first {
                let fs = Fr::new([h.x[0], 0.0, -zf], [0.0, 0.0, 1.0]);
                vine(
                    &mut k,
                    &fs,
                    &[
                        [depth - 0.2, 0.3],
                        [depth - 0.3, 1.6],
                        [depth - 0.12, JET - 0.2],
                    ],
                    0.05,
                    0.22,
                    26,
                    [0.15, 0.3],
                    s ^ 2,
                );
                vine(
                    &mut k,
                    &fs,
                    &[[depth + JF - 0.2, JET + 0.2], [depth + JF - 0.3, r.e - 0.1]],
                    JS + 0.05,
                    0.2,
                    14,
                    [0.15, 0.28],
                    s ^ 3,
                );
            }
        } else {
            vine(
                &mut k,
                &ff,
                &[[0.06, 2.5], [0.3, 2.95], [0.75, 3.1]],
                JF * 0.5,
                0.26,
                34,
                [0.15, 0.3],
                s,
            );
            vine(
                &mut k,
                &ff,
                &[[0.1, 0.3], [0.04, 1.5], [0.12, 2.6]],
                0.14,
                0.09,
                8,
                [0.12, 0.2],
                s ^ 1,
            );
            vine(
                &mut k,
                &ff,
                &[[w * 0.36, 2.3], [w * 0.3, 2.9]],
                0.06,
                0.2,
                12,
                [0.14, 0.26],
                s ^ 2,
            );
        }
    }

    // The parts: each tone its own flat colour, the glass and the lamps glowing.
    let glow = |c: V3, it: f32, o: u32| {
        sp::GLOW_BULB_WHITE
            .variant(0)
            .extras(0)
            .set_colour(0, c)
            .number(0, it / 8.0)
            .seed(seed ^ o)
    };
    let mut parts = Vec::with_capacity(BINS);
    for (i, mb) in k.m.into_iter().enumerate() {
        let mut m = mb.finish();
        if m.indices.is_empty() {
            continue;
        }
        sh::fix_winding(&mut m);
        parts.push(match i {
            GLASS => Part::surfaced(m, glow(GLOW[0], 1.0, 1)),
            GLASS_DEEP => Part::surfaced(m, glow(GLOW[1], 0.95, 2)),
            LAMP => Part::surfaced(m, glow(GLOW[2], 1.3, 3)),
            _ => Part::new(m, TONES[i]),
        });
    }
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::townhouse::PARAMS;

    fn make(d: f32) -> Output {
        generate(&Values::defaults(&PARAMS).with_density(d), 7)
    }

    #[test]
    fn the_gothic_row_stands_on_the_ground_within_its_budget() {
        let (hi, lo) = (
            make(1.0),
            make(evani_procedural::detail::Density::for_tier("low")),
        );
        let (t_hi, t_lo) = (hi.triangles(), lo.triangles());
        println!("buildings-townhouses (WK16): {t_hi} triangles at High, {t_lo} at Low");
        // Evani.commons takes an object of up to 100,000 triangles at High.
        assert!(
            hi.is_valid() && t_hi < 100_000 && t_hi > 20_000 && t_lo < t_hi,
            "{t_hi} / {t_lo}"
        );
        let (lo_b, hi_b) = hi.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo_b[1] > -1e-3, "base at {}", lo_b[1]);
        // Three houses about 10 m long on a shallow plot; the stone gable
        // near 9 m, its finial and the stacks' pots a little over it.
        assert!(
            hi_b[0] - lo_b[0] > 9.5 && hi_b[0] - lo_b[0] < 12.5,
            "length {}",
            hi_b[0] - lo_b[0]
        );
        assert!(
            hi_b[2] - lo_b[2] > 4.5 && hi_b[2] - lo_b[2] < 7.0,
            "depth {}",
            hi_b[2] - lo_b[2]
        );
        assert!(hi_b[1] > 8.5 && hi_b[1] < 11.5, "top at {}", hi_b[1]);
    }

    #[test]
    fn every_size_of_row_builds() {
        for (count, floors, pitch) in [
            (1.0, 1.0, 22.0),
            (3.0, 2.0, 33.0),
            (4.0, 3.0, 40.0),
            (8.0, 4.0, 55.0),
        ] {
            let mut v = Values::defaults(&PARAMS);
            for (name, x) in [("count", count), ("floors", floors), ("pitch", pitch)] {
                v.set(name, evani_procedural::spec::Value::F32(x));
            }
            let o = generate(&v, 3);
            assert!(
                o.is_valid() && o.triangles() > 5_000 && o.triangles() < 240_000,
                "count {count}: {} triangles",
                o.triangles()
            );
        }
    }

    #[test]
    fn the_registry_builds_both_styles() {
        use evani_core::params::ParamRegistry;
        let lib = crate::registry();
        let reg = ParamRegistry::new();
        let real = lib
            .generate(&reg, "buildings-townhouses", evani_procedural::REALISM)
            .unwrap();
        let gothic = lib.generate(&reg, "buildings-townhouses", GOTHIC).unwrap();
        assert!(!real.fallback && !gothic.fallback && gothic.style == GOTHIC);
        assert!(gothic.output.is_valid() && gothic.output != real.output);
        // Any other style still falls back to the photoreal terrace.
        let other = lib.generate(&reg, "buildings-townhouses", "WK08").unwrap();
        assert!(other.fallback && other.output == real.output);
        // The glass glows; nothing else is textured.
        let Output::Parts(ps) = gothic.output else {
            panic!("parts")
        };
        assert_eq!(
            ps.iter().filter(|p| p.surface.is_some()).count(),
            3,
            "two glass parts and the lamps"
        );
    }
}
