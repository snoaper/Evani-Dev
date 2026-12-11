// evani-block mod: feature = "material-bark-oak"
//! Oak bark in the Gothic Hand-Drawn style (Evani.commons column 206,
//! 2026-12-03): the catalogue's `bark.oak` ("Bark, oak": deep grey furrows
//! and ridges) shown the way its Gothic reference shows it, as a whole
//! section of an old oak's trunk standing on the floor: it rises from a
//! flared foot, bows over and ends in a sawn face, every bit of it clad in
//! thick, layered bark plates, drawn in ink.
//!
//! Everything is real geometry:
//!
//! - **The wood.** A tube along a bent spine (a cubic curve: up from the
//!   floor, then over towards the camera's right), its girth swelling a
//!   little here and there and flaring at the foot. Its surface is the
//!   furrows' dark floor.
//! - **The plates.** Fifteen strips of bark run along the trunk, each
//!   meandering round it with its neighbours (one slow noise draws the
//!   furrows, so both sides of a furrow wander together) and breathing
//!   wider and narrower. Each strip is broken across into plates seven to
//!   twenty-one centimetres long by cross breaks one to two centimetres
//!   wide. A plate is a thick slab two to three and a half centimetres
//!   proud of the wood, its outline ragged (jagged long sides, notched ends,
//!   now and then a bite out of it), its top rounded off to its rim; most
//!   carry a smaller plate stacked on them, some a third, so the bark reads
//!   as layered scales with stepped edges.
//! - **The sawn end.** A flat face across the trunk's end, with the growth
//!   rings and the drying cracks drawn on it in pen, and the bark round its
//!   rim.
//! - **Pen work.** Dark specks and short strokes along the grain on every
//!   plate's top, and a few pale rosettes of lichen, half a millimetre
//!   proud of the bark.
//!
//! The paint is the catalogue row itself ([`presets::BARK_OAK`], so a game
//! that lists the `bark` recipe draws it the same), in the Gothic style's
//! cold blue-greys: near-black furrows, slate plate sides, pale plate tops.
//!
//! [`piece`] is the whole trunk section, its foot centred on the origin,
//! standing on y = 0. The photoreal chunk of oak bark
//! ([`crate::oak_bark::piece`]) is untouched: this is the same material's
//! Gothic item ([`STYLE`]).

use std::f32::consts::TAU;

use evani_procedural::Part;
use evani_procedural::noise::{hash, value2, value3};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

type V3 = [f32; 3];

/// The art style this piece is the oak bark's item in (Gothic Hand-Drawn).
pub const STYLE: &str = "WK16";
/// The seed Evani.commons builds it with (column 206).
pub const SEED: u32 = 206;

/// The spine's control points (m): up from the floor, bowing over towards
/// +x and a little towards +z.
const SPINE: [V3; 4] = [
    [0.0, 0.0, 0.0],
    [0.0, 0.62, 0.0],
    [0.04, 1.16, 0.08],
    [0.96, 1.24, 0.36],
];
/// The wood's radius at the foot and at the sawn end (m), the extra flare
/// at the floor and how soon it dies away along the spine (m).
const R_FOOT: f32 = 0.31;
const R_END: f32 = 0.23;
const FLARE: f32 = 0.08;
const FLARE_LEN: f32 = 0.18;
/// Samples along the spine for its frames.
const FRAMES: usize = 240;
/// The wood tube's rings along and corners round (at full density).
const ALONG: usize = 120;
const ROUND: usize = 72;
/// Bark strips round the trunk.
const STRIPS: usize = 11;
/// A plate's length and the cross break after it (m), least and most.
const PLATE_LEN: [f32; 2] = [0.24, 0.6];
const BREAK: [f32; 2] = [0.012, 0.03];
/// A plate's height over the wood (m), least and most.
const HEIGHT: [f32; 2] = [0.042, 0.068];
/// How far a plate's foot sinks into the wood (m).
const SINK: f32 = 0.008;
/// A rim point every so far along a plate's long sides (m).
const STEP: f32 = 0.014;
/// How far the pen work stands off the bark (m).
const PROUD: f32 = 0.000_6;

/// The paints, by part.
const WOOD: usize = 0;
const SIDE: usize = 1;
const TOP: usize = 2;
const TOP2: usize = 3;
const CUT: usize = 4;
const INK: usize = 5;
const LICHEN: usize = 6;
const TONES: usize = 7;

/// A colour from sRGB bytes into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.set_colour(
        k,
        [
            srgb_to_linear(c[0]),
            srgb_to_linear(c[1]),
            srgb_to_linear(c[2]),
        ],
    )
}

/// `s` in colours A, B and C.
fn paint(s: Surface, a: [u8; 3], b: [u8; 3], c: [u8; 3]) -> Surface {
    col(col(col(s, 0, a), 1, b), 2, c)
}

/// The folded paint on the tops of the oak bark's plates.
#[cfg(feature = "wk16-palette")]
pub(crate) fn surface() -> Surface {
    surfaces(SEED)[TOP]
}

/// The paint of each part (index: [`WOOD`] ... [`LICHEN`]), in the Gothic
/// style's cold blue-greys.
fn surfaces(seed: u32) -> [Surface; TONES] {
    let oak = presets::BARK_OAK.seed(seed);
    // Dry crackle: the bark recipe's plated pattern at a few millimetres
    // (a cell `cell` uv across, `stretch` times as long along the grain),
    // narrow cracks `depth` deep: on the plates' tops it reads as the
    // reference's dark flecks on pale bark.
    let crackle = |a, b, c, scale: f32, cell: f32, stretch: f32, depth: f32| {
        paint(oak.variant(1), a, b, c)
            .number(1, depth)
            .number(2, 0.39)
            .number(3, ((cell - 0.02) / 0.98).clamp(0.0, 1.0))
            .number(4, ((stretch - 0.5) / 3.5).clamp(0.0, 1.0))
            .number(5, 0.0)
            .number(6, 0.0)
            .number(7, 0.498)
            .scale(scale)
    };
    // Fibrous strands along the grain (`scale` m a uv unit), `depth` deep.
    let fibres = |a, b, c, scale: f32, depth: f32| {
        paint(oak.variant(4), a, b, c)
            .number(1, depth)
            .number(2, 0.6)
            .number(5, 0.0)
            .number(6, 0.0)
            .scale(scale)
    };
    [
        // The furrows' floor: near-black slate fibres.
        fibres([46, 47, 52], [26, 27, 31], [58, 59, 64], 0.05, 0.5),
        // The plates' sides: dark slate, fibrous along the grain.
        fibres([70, 72, 80], [42, 43, 49], [84, 86, 94], 0.03, 0.55),
        // The plates' tops: pale blue-grey with dark flecks.
        crackle(
            [140, 144, 156],
            [72, 74, 84],
            [156, 160, 172],
            0.08,
            0.05,
            1.6,
            0.35,
        ),
        // The stacked plates' tops: paler still, where the key light lands.
        crackle(
            [160, 164, 176],
            [86, 88, 98],
            [174, 178, 188],
            0.08,
            0.05,
            1.6,
            0.3,
        ),
        // The sawn face: pale grey wood, fine fibres.
        fibres(
            [156, 158, 166],
            [122, 124, 134],
            [170, 172, 180],
            0.04,
            0.15,
        ),
        // Pen: near black ink, no pattern to speak of.
        fibres([16, 17, 23], [12, 13, 18], [20, 21, 28], 0.05, 0.0),
        // Lichen: pale grey rosettes.
        crackle(
            [168, 174, 188],
            [126, 132, 148],
            [182, 188, 200],
            0.04,
            0.05,
            1.0,
            0.2,
        ),
    ]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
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
    if l > 1e-12 {
        mul(v, 1.0 / l)
    } else {
        [0.0, 1.0, 0.0]
    }
}

fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    add(a, mul(sub(b, a), t))
}

/// A seeded number in [-1, 1) from smooth noise.
fn wave(x: f32, y: f32, seed: u32) -> f32 {
    value2(x, y, seed) * 2.0 - 1.0
}

/// Seeded numbers in [0, 1), one after another.
struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 = hash(self.0.wrapping_add(0x9e37_79b9));
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, r: [f32; 2]) -> f32 {
        r[0] + (r[1] - r[0]) * self.unit()
    }
}

/// The trunk's spine: points at even steps along its length, each with its
/// frame (tangent, and two directions across it carried along without
/// twisting).
struct Spine {
    pos: Vec<V3>,
    tan: Vec<V3>,
    n: Vec<V3>,
    b: Vec<V3>,
    len: f32,
    seed: u32,
}

fn bezier(t: f32) -> V3 {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    let mut p = [0.0; 3];
    for (c, k) in SPINE.iter().zip(w) {
        p = add(p, mul(*c, k));
    }
    p
}

impl Spine {
    fn new(seed: u32) -> Self {
        const FINE: usize = 800;
        let pts: Vec<V3> = (0..=FINE).map(|i| bezier(i as f32 / FINE as f32)).collect();
        let mut acc = vec![0.0f32; pts.len()];
        for i in 1..pts.len() {
            let d = sub(pts[i], pts[i - 1]);
            acc[i] = acc[i - 1] + dot(d, d).sqrt();
        }
        let len = acc[FINE];
        let mut pos = Vec::with_capacity(FRAMES + 1);
        let mut j = 0;
        for i in 0..=FRAMES {
            let s = len * i as f32 / FRAMES as f32;
            while j + 1 < FINE && acc[j + 1] < s {
                j += 1;
            }
            let span = (acc[j + 1] - acc[j]).max(1e-9);
            pos.push(lerp3(
                pts[j],
                pts[j + 1],
                ((s - acc[j]) / span).clamp(0.0, 1.0),
            ));
        }
        let mut tan = Vec::with_capacity(pos.len());
        for i in 0..pos.len() {
            let (a, b) = (pos[i.saturating_sub(1)], pos[(i + 1).min(FRAMES)]);
            tan.push(norm(sub(b, a)));
        }
        // The foot stands upright: its rings lie flat on the floor.
        tan[0] = [0.0, 1.0, 0.0];
        let mut n = Vec::with_capacity(pos.len());
        let mut b = Vec::with_capacity(pos.len());
        let mut cur = [0.0, 0.0, 1.0];
        for t in &tan {
            cur = norm(sub(cur, mul(*t, dot(cur, *t))));
            n.push(cur);
            b.push(cross(*t, cur));
        }
        Self {
            pos,
            tan,
            n,
            b,
            len,
            seed,
        }
    }

    /// The frame at `s` m along: centre, tangent, and the two across.
    fn frame(&self, s: f32) -> (V3, V3, V3, V3) {
        let x = (s / self.len).clamp(0.0, 1.0) * FRAMES as f32;
        let i = (x.floor() as usize).min(FRAMES - 1);
        let f = x - i as f32;
        (
            lerp3(self.pos[i], self.pos[i + 1], f),
            norm(lerp3(self.tan[i], self.tan[i + 1], f)),
            norm(lerp3(self.n[i], self.n[i + 1], f)),
            norm(lerp3(self.b[i], self.b[i + 1], f)),
        )
    }

    /// The way out from the spine at `s` m along, `a` radians round.
    fn out(&self, s: f32, a: f32) -> V3 {
        let (_, _, n, b) = self.frame(s);
        norm(add(mul(n, a.cos()), mul(b, a.sin())))
    }

    /// The wood's radius at `s` m along, `a` radians round: narrowing
    /// towards the end, flared at the foot, swelling a little here and
    /// there.
    fn radius(&self, s: f32, a: f32) -> f32 {
        let t = (s / self.len).clamp(0.0, 1.0);
        let base = R_FOOT + (R_END - R_FOOT) * t * t * (3.0 - 2.0 * t);
        let flare = FLARE
            * (-s / FLARE_LEN).exp()
            * (1.0 + 0.5 * value3([a.cos() * 1.6, a.sin() * 1.6, 0.0], self.seed ^ 0x1f));
        let lump = 0.06 * (value3([a.cos() * 1.3, a.sin() * 1.3, s * 2.4], self.seed ^ 0x2b) - 0.5);
        base * (1.0 + lump) + flare
    }

    /// The point `h` m out from the wood at `s` m along, `a` radians round.
    fn point(&self, s: f32, a: f32, h: f32) -> V3 {
        let (c, _, n, b) = self.frame(s);
        let d = norm(add(mul(n, a.cos()), mul(b, a.sin())));
        add(c, mul(d, self.radius(s, a) + h))
    }
}

/// One paint's triangles as they are built.
#[derive(Default)]
struct Bin {
    mesh: Mesh,
    uvs: Vec<[f32; 2]>,
}

impl Bin {
    /// A flat triangle facing `out`'s side, its uv laid along the face's
    /// main axis.
    fn tri(&mut self, p: [V3; 3], out: V3) {
        let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(f, f) < 1e-22 {
            return;
        }
        let f = norm(f);
        let (n, order) = if dot(f, out) < 0.0 {
            (mul(f, -1.0), [0, 2, 1])
        } else {
            (f, [0, 1, 2])
        };
        let a = [n[0].abs(), n[1].abs(), n[2].abs()];
        for i in order {
            let q = p[i];
            self.mesh.indices.push(self.mesh.vertices.len() as u32);
            self.mesh
                .vertices
                .push([q[0], q[1], q[2], n[0], n[1], n[2]]);
            self.uvs.push(if a[1] >= a[0] && a[1] >= a[2] {
                [q[0], q[2]]
            } else if a[0] >= a[2] {
                [q[2], q[1]]
            } else {
                [q[0], q[1]]
            });
        }
    }

    /// A quad (corners in order round it) as two flat triangles.
    fn quad(&mut self, p: [V3; 4], out: V3) {
        self.tri([p[0], p[1], p[2]], out);
        self.tri([p[0], p[2], p[3]], out);
    }
}

type Bins = [Bin; TONES];

/// The wood: a tube along the spine, closed at the foot (on the floor).
fn wood(sp: &Spine, density: f32, bins: &mut Bins) {
    let along = ((ALONG as f32 * density) as usize).max(24);
    let round = ((ROUND as f32 * density) as usize).max(24);
    let grid: Vec<Vec<V3>> = (0..=along)
        .map(|i| {
            let s = sp.len * i as f32 / along as f32;
            (0..=round)
                .map(|j| sp.point(s, TAU * j as f32 / round as f32, 0.0))
                .collect()
        })
        .collect();
    for i in 0..along {
        let s = sp.len * (i as f32 + 0.5) / along as f32;
        for j in 0..round {
            let out = sp.out(s, TAU * (j as f32 + 0.5) / round as f32);
            bins[WOOD].quad(
                [
                    grid[i][j],
                    grid[i][j + 1],
                    grid[i + 1][j + 1],
                    grid[i + 1][j],
                ],
                out,
            );
        }
    }
    // The foot, just above the floor so the two never fight.
    let c = [0.0, 0.001, 0.0];
    for j in 0..round {
        let (p, q) = (grid[0][j], grid[0][j + 1]);
        bins[WOOD].tri(
            [c, [p[0], 0.001, p[2]], [q[0], 0.001, q[2]]],
            [0.0, -1.0, 0.0],
        );
    }
}

/// A point on a plate's outline: angle round (radians) and length along (m).
type Pa = [f32; 2];

/// One slab of bark: its outline, how far out its foot, rim and top stand.
/// Builds it and answers its top's flat middle as triangles (for the pen).
fn slab(
    sp: &Spine,
    rim: &[Pa],
    foot: f32,
    edge: f32,
    top: f32,
    tones: (usize, usize),
    bins: &mut Bins,
) -> Vec<[V3; 3]> {
    let n = rim.len();
    let c = rim.iter().fold([0.0, 0.0], |a, p| {
        [a[0] + p[0] / n as f32, a[1] + p[1] / n as f32]
    });
    let mid: Vec<Pa> = rim
        .iter()
        .map(|p| [c[0] + 0.62 * (p[0] - c[0]), c[1] + 0.62 * (p[1] - c[1])])
        .collect();
    let c3 = sp.point(c[1], c[0], top);
    let up = sp.out(c[1], c[0]);
    let m3: Vec<V3> = mid.iter().map(|p| sp.point(p[1], p[0], top)).collect();
    let r_top: Vec<V3> = rim.iter().map(|p| sp.point(p[1], p[0], edge)).collect();
    let r_foot: Vec<V3> = rim.iter().map(|p| sp.point(p[1], p[0], foot)).collect();
    let middle = sp.point(c[1], c[0], 0.5 * (foot + edge));
    let mut flat = Vec::with_capacity(n);
    for i in 0..n {
        let k = (i + 1) % n;
        bins[tones.0].tri([c3, m3[i], m3[k]], up);
        flat.push([c3, m3[i], m3[k]]);
        bins[tones.0].quad([m3[i], r_top[i], r_top[k], m3[k]], up);
        let face = mul(
            add(add(r_top[i], r_top[k]), add(r_foot[i], r_foot[k])),
            0.25,
        );
        bins[tones.1].quad(
            [r_top[i], r_foot[i], r_foot[k], r_top[k]],
            sub(face, middle),
        );
    }
    flat
}

/// The pen work on a plate's top: dark specks and short strokes along the
/// grain, now and then a lichen rosette.
fn pen(sp: &Spine, flat: &[[V3; 3]], area: f32, rng: &mut Rng, density: f32, bins: &mut Bins) {
    if flat.is_empty() {
        return;
    }
    let pick = |rng: &mut Rng| -> Option<(V3, V3)> {
        let t = flat[((rng.unit() * flat.len() as f32) as usize).min(flat.len() - 1)];
        let (mut u, mut v) = (rng.unit(), rng.unit());
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        let p = add(t[0], add(mul(sub(t[1], t[0]), u), mul(sub(t[2], t[0]), v)));
        let f = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        if dot(f, f) < 1e-20 {
            return None;
        }
        Some((p, norm(f)))
    };
    let specks = (area / 0.0002 * density) as usize;
    for _ in 0..specks {
        let Some((p, nrm)) = pick(rng) else { continue };
        // The grain runs along the spine: strokes lie along it.
        let s_near = nearest_s(sp, p);
        let along = sp.frame(s_near).1;
        let along = norm(sub(along, mul(nrm, dot(along, nrm))));
        let across = cross(nrm, along);
        let up = if dot(nrm, sub(p, sp.frame(s_near).0)) < 0.0 {
            mul(nrm, -1.0)
        } else {
            nrm
        };
        let base = add(p, mul(up, PROUD));
        if rng.unit() < 0.6 {
            let r = 0.0015 + 0.0025 * rng.unit() + if rng.unit() < 0.12 { 0.004 } else { 0.0 };
            let a0 = rng.unit() * TAU;
            let q: [V3; 3] = std::array::from_fn(|k| {
                let a = a0 + k as f32 * TAU / 3.0 + 0.5 * (rng.unit() - 0.5);
                add(base, add(mul(along, a.cos() * r), mul(across, a.sin() * r)))
            });
            bins[INK].tri(q, up);
        } else {
            let len = 0.008 + 0.014 * rng.unit();
            let w = 0.0006 + 0.0008 * rng.unit();
            let tilt = 0.25 * (rng.unit() - 0.5);
            let dir = norm(add(along, mul(across, tilt)));
            let side = cross(up, dir);
            let (a, b) = (
                add(base, mul(dir, -0.5 * len)),
                add(base, mul(dir, 0.5 * len)),
            );
            let (l, r) = (add(base, mul(side, w)), add(base, mul(side, -w)));
            bins[INK].tri([a, l, b], up);
            bins[INK].tri([a, b, r], up);
        }
    }
    if rng.unit() < 0.07 {
        let Some((p, nrm)) = pick(rng) else { return };
        let s_near = nearest_s(sp, p);
        let up = if dot(nrm, sub(p, sp.frame(s_near).0)) < 0.0 {
            mul(nrm, -1.0)
        } else {
            nrm
        };
        let along = norm(sub(
            sp.frame(s_near).1,
            mul(up, dot(sp.frame(s_near).1, up)),
        ));
        let across = cross(up, along);
        let base = add(p, mul(up, 2.0 * PROUD));
        let r = 0.016 + 0.012 * rng.unit();
        let lobes = 7;
        for k in 0..lobes {
            let a = k as f32 * TAU / lobes as f32 + 0.3 * rng.unit();
            let reach = r * (0.75 + 0.35 * rng.unit());
            let at = |ang: f32, rr: f32| {
                add(
                    base,
                    add(mul(along, ang.cos() * rr), mul(across, ang.sin() * rr)),
                )
            };
            let (l, tip, rr) = (
                at(a - 0.32, reach * 0.7),
                at(a, reach),
                at(a + 0.32, reach * 0.7),
            );
            bins[LICHEN].tri([base, l, tip], up);
            bins[LICHEN].tri([base, tip, rr], up);
            // A dark vein down the lobe's middle.
            let v = mul(cross(up, norm(sub(tip, base))), 0.0005);
            bins[INK].quad(
                [
                    add(base, v),
                    add(add(at(a, reach * 0.8), v), mul(up, 0.0003)),
                    add(add(at(a, reach * 0.8), mul(v, -1.0)), mul(up, 0.0003)),
                    add(base, mul(v, -1.0)),
                ],
                up,
            );
        }
    }
}

/// How far along the spine (m) the point nearest `p` is.
fn nearest_s(sp: &Spine, p: V3) -> f32 {
    let mut best = (f32::MAX, 0usize);
    for (i, q) in sp.pos.iter().enumerate().step_by(4) {
        let d = sub(p, *q);
        let d = dot(d, d);
        if d < best.0 {
            best = (d, i);
        }
    }
    sp.len * best.1 as f32 / FRAMES as f32
}

/// A plate's outline round its strip's middle `mid(s)`, `w(s)` radians
/// either side, from `s0` to `s1` m along; an end at the trunk's foot or
/// its sawn end is cut straight.
fn outline(
    sp: &Spine,
    s0: f32,
    s1: f32,
    mid: &dyn Fn(f32) -> f32,
    w: &dyn Fn(f32) -> f32,
    step: f32,
    rng: &mut Rng,
) -> Vec<Pa> {
    let n = (((s1 - s0) / step).ceil() as usize).max(3);
    let cut0 = s0 <= 0.0;
    let cut1 = s1 >= sp.len;
    let mut rim = Vec::with_capacity(2 * n + 6);
    let jag = |rng: &mut Rng| {
        let x = rng.unit();
        if x < 0.05 {
            0.74 + 2.0 * x
        } else {
            1.0 + 0.07 * (rng.unit() - 0.5) * 2.0
        }
    };
    // Up the right side.
    for i in 0..=n {
        let s = s0 + (s1 - s0) * i as f32 / n as f32;
        let k = if i == 0 || i == n {
            0.92
        } else {
            jag(rng) * (1.0 + 0.2 * wave(s * 9.0, 0.7, sp.seed ^ 0x3c))
        };
        rim.push([mid(s) + w(s) * k, s]);
    }
    // Across the far end.
    for f in [0.62f32, 0.2, -0.2, -0.62] {
        let ds = if cut1 {
            0.0
        } else {
            0.012 * (rng.unit() - 0.3) + 0.006 * (1.0 - f.abs())
        };
        rim.push([mid(s1) + w(s1) * f * 0.95, (s1 + ds).min(sp.len)]);
    }
    // Down the left side.
    for i in (0..=n).rev() {
        let s = s0 + (s1 - s0) * i as f32 / n as f32;
        let k = if i == 0 || i == n {
            0.92
        } else {
            jag(rng) * (1.0 + 0.2 * wave(s * 9.0, 2.9, sp.seed ^ 0x3c))
        };
        rim.push([mid(s) - w(s) * k, s]);
    }
    // Across the near end.
    for f in [-0.62f32, -0.2, 0.2, 0.62] {
        let ds = if cut0 {
            0.0
        } else {
            -0.012 * (rng.unit() - 0.3) - 0.006 * (1.0 - f.abs())
        };
        rim.push([mid(s0) + w(s0) * f * 0.95, (s0 + ds).max(0.0)]);
    }
    rim
}

/// The plates of bark, strip by strip.
fn plates(sp: &Spine, seed: u32, density: f32, bins: &mut Bins) {
    let mut rng = Rng(seed ^ 0x51ed_270b);
    let step = STEP / density.max(0.25);
    let half = TAU / STRIPS as f32 * 0.5;
    for k in 0..STRIPS {
        let a0 = k as f32 * TAU / STRIPS as f32 + 0.1 * (rng.unit() - 0.5);
        let kk = k as f32 * 3.7;
        // The furrows meander together: both sides of a strip follow one
        // slow wave, and its width breathes.
        let mid = move |s: f32| a0 + 0.22 * s + 0.26 * wave(s * 2.4, kk, seed ^ 0x77);
        let wide = 0.64 + 0.12 * rng.unit();
        let w = move |s: f32| half * wide * (1.0 + 0.16 * wave(s * 4.3, kk + 1.5, seed ^ 0x99));
        let mut s = -rng.range([0.0, 0.12]);
        while s < sp.len {
            let l = rng.range(PLATE_LEN);
            let (s0, s1) = (s.max(0.0), (s + l).min(sp.len));
            s += l + rng.range(BREAK);
            if s1 - s0 < 0.03 {
                continue;
            }
            let rim = outline(sp, s0, s1, &mid, &w, step, &mut rng);
            let h = rng.range(HEIGHT);
            let flat = slab(sp, &rim, -SINK, h * 0.96, h, (TOP, SIDE), bins);
            let r = sp.radius(0.5 * (s0 + s1), mid(0.5 * (s0 + s1)));
            let area = (s1 - s0) * 2.0 * w(0.5 * (s0 + s1)) * r;
            // Most plates carry a smaller one stacked on them, some a third.
            let tiers = match rng.unit() {
                x if x < 0.25 => 0,
                x if x < 0.75 => 1,
                _ => 2,
            };
            let (mut cur, mut h_at, mut last, mut last_area) = (rim, h, flat, area);
            for _ in 0..tiers {
                let n = cur.len() as f32;
                let c = cur
                    .iter()
                    .fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
                let f = 0.55 + 0.25 * rng.unit();
                let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
                let shift = [
                    side * (0.25 + 0.2 * rng.unit()) * w(c[1]),
                    0.3 * (rng.unit() - 0.5) * (s1 - s0),
                ];
                let next: Vec<Pa> = cur
                    .iter()
                    .map(|p| {
                        let j = f * (0.86 + 0.28 * rng.unit());
                        [
                            c[0] + shift[0] + j * (p[0] - c[0]),
                            (c[1] + shift[1] + j * (p[1] - c[1])).clamp(0.0, sp.len),
                        ]
                    })
                    .collect();
                let t = 0.012 + 0.012 * rng.unit();
                last = slab(
                    sp,
                    &next,
                    -SINK,
                    h_at + t * 0.96,
                    h_at + t,
                    (TOP2, SIDE),
                    bins,
                );
                last_area *= f * f;
                h_at += t;
                cur = next;
            }
            pen(sp, &last, last_area, &mut rng, density, bins);
        }
    }
}

/// The sawn end: a flat face across the trunk with its growth rings and
/// drying cracks in pen, and the bark round its rim.
fn sawn(sp: &Spine, seed: u32, density: f32, bins: &mut Bins) {
    let s = sp.len;
    let (c, t, n, b) = sp.frame(s);
    let round = ((96.0 * density) as usize).max(32);
    let dir = |a: f32| norm(add(mul(n, a.cos()), mul(b, a.sin())));
    let at = |a: f32, rho: f32, lift: f32| add(add(c, mul(dir(a), rho)), mul(t, lift));
    let face = 0.000_8;
    // The face itself.
    for j in 0..round {
        let (a, a2) = (
            TAU * j as f32 / round as f32,
            TAU * (j + 1) as f32 / round as f32,
        );
        bins[CUT].tri(
            [
                at(0.0, 0.0, face),
                at(a, sp.radius(s, a), face),
                at(a2, sp.radius(s, a2), face),
            ],
            t,
        );
        // The bark round the rim, set back a little behind the plates' ends.
        let (h, h2) = (
            0.05 + 0.016 * wave(a * 3.0, 0.5, seed),
            0.05 + 0.016 * wave(a2 * 3.0, 0.5, seed),
        );
        bins[SIDE].quad(
            [
                at(a, sp.radius(s, a), -0.001),
                at(a, sp.radius(s, a) + h, -0.001),
                at(a2, sp.radius(s, a2) + h2, -0.001),
                at(a2, sp.radius(s, a2), -0.001),
            ],
            t,
        );
    }
    // The growth rings: thin wobbling pen lines, closer towards the bark.
    let rings = 13;
    for k in 1..=rings {
        let f = (k as f32 / (rings as f32 + 0.6)).powf(0.8);
        let w = 0.0011 + 0.0007 * (k % 3) as f32 * 0.5;
        let ring = |a: f32| {
            sp.radius(s, a) * f * (1.0 + 0.03 * wave(a * 2.0, k as f32 * 1.3, seed ^ 0x5a))
        };
        for j in 0..round {
            let (a, a2) = (
                TAU * j as f32 / round as f32,
                TAU * (j + 1) as f32 / round as f32,
            );
            let (r, r2) = (ring(a), ring(a2));
            bins[INK].quad(
                [
                    at(a, r - w, face + PROUD),
                    at(a, r + w, face + PROUD),
                    at(a2, r2 + w, face + PROUD),
                    at(a2, r2 - w, face + PROUD),
                ],
                t,
            );
        }
    }
    // The drying cracks: dark wedges out from near the pith.
    let mut rng = Rng(seed ^ 0xc4ac_4d11);
    for _ in 0..9 {
        let a = rng.unit() * TAU;
        let (r0, r1) = (0.04 + 0.1 * rng.unit(), 0.55 + 0.35 * rng.unit());
        let wide = 0.004 + 0.003 * rng.unit();
        let steps = 6;
        for i in 0..steps {
            let (u, v) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let ra = sp.radius(s, a);
            let (p, q) = (ra * (r0 + (r1 - r0) * u), ra * (r0 + (r1 - r0) * v));
            let (wa, wb) = (
                wide * (1.0 - u) / p.max(0.01),
                wide * (1.0 - v) / q.max(0.01),
            );
            let bend = 0.04 * wave(u * 3.0, a, seed);
            let bend2 = 0.04 * wave(v * 3.0, a, seed);
            let lift = face + 2.0 * PROUD;
            bins[INK].quad(
                [
                    at(a + bend - wa, p, lift),
                    at(a + bend + wa, p, lift),
                    at(a + bend2 + wb, q, lift),
                    at(a + bend2 - wb.max(1e-5), q, lift),
                ],
                t,
            );
        }
    }
}

/// The trunk section of oak bark in the Gothic Hand-Drawn style: its foot
/// centred on the origin, standing on y = 0. `density` thins the mesh
/// (1 = the default, the High tier).
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.25, 1.0);
    let sp = Spine::new(seed);
    let mut bins: Bins = Default::default();
    wood(&sp, density, &mut bins);
    plates(&sp, seed, density, &mut bins);
    sawn(&sp, seed, density, &mut bins);
    let paints = surfaces(seed);
    bins.into_iter()
        .zip(paints)
        .filter(|(b, _)| !b.mesh.indices.is_empty())
        .map(|(b, s)| Part::surfaced_uv(b.mesh, s, b.uvs))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(v: &[Part]) -> u32 {
        v.iter().map(|p| p.mesh.triangles()).sum()
    }

    #[test]
    fn the_trunk_is_whole_and_within_the_budget() {
        let parts = piece(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let n = tris(&parts);
        println!("gothic oak bark triangles: {n}");
        assert!(n > 20_000 && n < 96_000, "triangles {n}");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len());
            for v in &p.mesh.vertices {
                assert!(v.iter().all(|x| x.is_finite()));
                assert!(v[1] > -0.002, "below the floor: {v:?}");
            }
        }
    }

    #[test]
    fn it_is_deterministic_and_thins_with_density() {
        let a = tris(&piece(SEED, 1.0));
        assert_eq!(a, tris(&piece(SEED, 1.0)));
        assert!(tris(&piece(SEED, 0.5)) < a);
    }
}
