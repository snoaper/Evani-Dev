//! Apartment buildings, Gothic Hand-Drawn (`buildings-apartment-buildings`;
//! Evani.commons column 170, 2026-12-01): a Gothic Revival mansion block as
//! an ink-and-wash drawing in cold blue-greys, standing straight on the
//! ground. A long three-storey range under one steep slated roof faces the
//! front (+z), its ridge along x, with:
//!
//! * the cross gable at the left of the front, standing forward between
//!   two buttresses: two storeys of windows under a great three-light
//!   window with a six-lobed rose, blind tracery in its gable;
//! * the left range: two storeys of coursed stone with two-light traceried
//!   windows lit pale blue, balconies on corbels with arcaded balustrades,
//!   a slated pent over them, a timber-framed top storey and a gabled
//!   dormer over every bay;
//! * the entrance bay standing forward between two tall stepped buttresses
//!   with pinnacles: wide steps between lantern pedestals up to a portal of
//!   three stepped orders on shafts under a gablet with a trefoil, crockets
//!   and a finial (a boarded door on strap hinges under a traceried glass
//!   head), a balustraded balcony over it and a great three-light window
//!   with a foiled rose in a steep gable;
//! * the arcade: a loggia of three pointed arches on shafts, a gallery with
//!   an arcaded balustrade on posts over it under a slated pent, a timber
//!   storey and two dormers;
//! * the right wing standing forward: a plain stone bay and, between two
//!   buttresses, a bay of three balconies one over the other under a gable;
//! * the left end: a stone gable wall of four windows one over the other
//!   between buttresses, and a lower rear wing under its own gabled roof;
//! * stone stacks with pots, an iron crest of spikes on every ridge, tall
//!   slim pinnacles on every buttress and finials on every gable, hanging
//!   clusters of ivy, planters of leafy plants.
//!
//! The drawing is real geometry, as the Gothic shop's (column 160): every
//! stone, slate, timber and leaf is its own flat piece in a flat tone, a
//! few centimetres before an ink-dark backing, so the joints read as pen
//! lines from any side; pen marks and pale edge highlights are thin strips
//! on the pieces. Only the glass and the lanterns are surfaced (the
//! catalogue's glow).
//!
//! Round 2 (the review of round 1: flat, clean blocks, a plain roofscape):
//! the drawing follows a light from the front right (`KEY`), the way a
//! hatched drawing tells tone by its strokes. Stones turned to the light
//! are left clean with pale worn edges on the lit side; stones turned from
//! it, and those under an eave, a pent or a balcony (the kit's `shade`),
//! are a tone darker and hatched with short parallel strokes of one pitch
//! and lean, more of them the darker they stand; corners are chipped and
//! some stones cracked. Neighbouring stones and slates keep close in tone
//! (it drifts in patches), and the stone round the lanterns is drawn in
//! their warm light. The window heads are plate tracery (a quatrefoil over
//! two lights, a rose over three), the gables carry blind tracery, shafts
//! have capitals and bases, and the copings stand on kneelers.
//!
//! The drawing toolkit (faces and solids, a wall's own frame, coursed
//! stonework, timber framing, the two-light window, slating, the gable roof,
//! the pinnacle, the stack, the lantern, the ivy, the stepped pier) is the
//! Gothic shop's, copied from column 160's `shop_gothic.rs` and adapted
//! (bigger ashlar, a three-light head, stone copings, a leaner crest); the
//! building, its portal, arcade, balconies, dormers and lean-to roofs are
//! new. Written fresh for Evani.Dev: a facade split into storeys and bays,
//! each bay given its opening, is the usual procedural-building idea; the
//! stepped buttress, the two- and three-light windows under a foiled circle,
//! the orders of the portal and the dormers follow how such buildings were
//! made.
//!
//! `photoreal` 1 gives the photoreal brick block (crate::apartment, column
//! 81) at its own defaults instead, so that block stays in the library.
//!
//! The front faces +z; the left end is at -x.

use evani_procedural::geo::{MeshBuilder, normalize};
use evani_procedural::surface::presets as sp;
use evani_procedural::{Output, ParamSpec as P, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The wall stone's mid tone (linear).
pub const COLOR: V3 = [0.238, 0.247, 0.306];

pub const PARAMS: [P; 5] = [
    P::num("width", 29.0, 23.0, 36.0)
        .unit("m")
        .describe("Frontage (m): the left range grows with it"),
    P::num("depth", 7.0, 6.0, 9.0)
        .unit("m")
        .describe("The main range's depth (m)"),
    P::num("ivy", 1.0, 0.0, 1.5).describe("How much ivy climbs it"),
    P::color("color", COLOR).describe("Stone colour"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe(
        "1: the photoreal brick apartment block (its own defaults) instead of the Gothic drawing",
    ),
];

// ---- the tones (linear), one mesh each ---------------------------------

const INK: usize = 0;
/// Wall stone: three tones from `ST`.
const ST: usize = 1;
/// Dressed pale stone: two tones from `DR`.
const DR: usize = 4;
/// Steps and flags: three tones from `PV`.
const PV: usize = 6;
/// Timber, dark: two tones from `TI`.
const TI: usize = 9;
/// The pale panels between the timbers: two tones from `PL`.
const PL: usize = 11;
/// Slate: three tones from `SL`, then the slates' pale butt edge.
const SL: usize = 13;
const SLE: usize = 16;
const IRON: usize = 17;
/// Ivy: pale and shaded.
const IVY: usize = 18;
/// Pale edge highlights.
const HI: usize = 20;
/// Stone in a lantern's light: near it and further off.
const WARM: usize = 21;
/// Stone in the shade of an eave, a pent or a balcony.
const SH: usize = 23;
/// Glowing glass (bright panes, the deeper ground) and the lanterns.
const GLASS: usize = 24;
const GLASS_DEEP: usize = 25;
const LAMP: usize = 26;
const BINS: usize = 27;

const TONES: [V3; 24] = [
    [0.016, 0.017, 0.024],
    [0.205, 0.213, 0.266],
    [0.238, 0.247, 0.306],
    [0.275, 0.285, 0.350],
    [0.320, 0.331, 0.400],
    [0.385, 0.397, 0.472],
    [0.200, 0.207, 0.255],
    [0.255, 0.263, 0.320],
    [0.320, 0.330, 0.396],
    [0.050, 0.053, 0.072],
    [0.072, 0.076, 0.100],
    [0.360, 0.372, 0.445],
    [0.300, 0.310, 0.375],
    [0.100, 0.107, 0.142],
    [0.118, 0.126, 0.166],
    [0.138, 0.147, 0.192],
    [0.380, 0.398, 0.485],
    [0.035, 0.038, 0.052],
    [0.580, 0.605, 0.700],
    [0.330, 0.350, 0.435],
    [0.760, 0.790, 0.920],
    [0.520, 0.500, 0.465],
    [0.300, 0.296, 0.292],
    [0.150, 0.156, 0.198],
];
/// The windows' glow (bright panes, the deeper ground) and the lanterns'.
const GLOW: [V3; 3] = [[0.80, 0.91, 1.0], [0.42, 0.64, 0.95], [1.0, 0.86, 0.60]];
/// Where the drawing's light comes from (towards it): the front right,
/// above. Walls turned to it get pale worn edges, walls turned from it and
/// stones under an overhang are hatched.
const KEY: V3 = [0.42, 0.68, 0.60];

// ---- the sizes (m) -------------------------------------------------------

/// The entrance floor: six risers up.
const RISE: f32 = 0.17;
const GOING: f32 = 0.34;
const FLOOR: f32 = 6.0 * RISE;
/// The plinth's top, the string courses over the ground and first storeys
/// and the walls' top under the eaves.
const PLINTH: f32 = 1.2;
const S1: f32 = 4.3;
const S2: f32 = 7.9;
const EV: f32 = 11.6;
/// The roofs' slope (rise over run: 51 degrees) and their overhang.
const RS: f32 = 1.25;
const OV: f32 = 0.4;
/// The entrance bay: its sides along x, how far it stands forward and its
/// walls' top under its own gable.
const CX0: f32 = -4.0;
const CX1: f32 = 2.0;
const CD: f32 = 1.6;
const CE: f32 = 12.1;
/// Its gable's slope.
const CS: f32 = 1.5;
/// The right wing: its sides, how far it stands forward, where its balcony
/// bay starts and that bay's walls' top.
const WX0: f32 = 7.5;
const WX1: f32 = 13.0;
const WD: f32 = 1.0;
const WB: f32 = 2.6;
const WE: f32 = 12.3;
/// The arcade's screen stands this far before the wall, its floor this high.
const AD: f32 = 1.3;
const AF: f32 = 3.0 * RISE;
/// The rear wing: how far it runs back, its right end and its walls' top.
const RD: f32 = 4.0;
const RX1: f32 = -5.0;
const RE: f32 = 8.3;
const UP: V3 = [0.0, 1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
const NX: V3 = [-1.0, 0.0, 0.0];
const NZ: V3 = [0.0, 0.0, -1.0];
const PI: f32 = std::f32::consts::PI;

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

fn mid(pts: &[V3]) -> V3 {
    let n = pts.len().max(1) as f32;
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n)
}

/// A seeded stream of numbers in [0, 1).
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(noise::hash(seed ^ 0x51ed_270b))
    }

    fn f(&mut self) -> f32 {
        self.0 = noise::hash(self.0.wrapping_add(0x9e37_79b9));
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn r(&mut self, a: f32, c: f32) -> f32 {
        a + (c - a) * self.f()
    }

    fn pick(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.max(1) - 1)
    }

    fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

/// The meshes, one per tone, and how fine the drawing is.
struct Kit {
    m: Vec<MeshBuilder>,
    /// Pen marks and highlights (the High tier and up).
    fine: bool,
    /// How much bigger the stones, slates and cobbles are on a lower tier.
    coarse: f32,
    /// How much ivy (the param, thinner on a lower tier).
    ivy: f32,
    /// The lanterns: where each hangs and how far its light falls.
    lamps: Vec<(V3, f32)>,
    /// What stands over the wall being laid and shades it: (u, u, v, v)
    /// bands of that wall, set by whoever lays it.
    shade: Vec<[f32; 4]>,
}

impl Kit {
    fn b(&mut self, i: usize) -> &mut MeshBuilder {
        &mut self.m[i]
    }

    /// The tone a piece at `p` facing `n` is drawn in: `tone`, or a
    /// lantern's warm light where one falls on it.
    fn lit(&self, p: V3, n: V3, tone: usize) -> usize {
        let mut near = f32::MAX;
        for (l, reach) in &self.lamps {
            let d = sub(*l, p);
            if dot(d, n) > -0.05 {
                near = near.min(dot(d, d).sqrt() / reach);
            }
        }
        if near < 0.5 {
            WARM
        } else if near < 1.0 {
            WARM + 1
        } else {
            tone
        }
    }

    /// Whether the band `v0`..`v1` at `u` of the wall being laid is shaded.
    fn shaded(&self, u: f32, v0: f32, v1: f32) -> bool {
        self.shade
            .iter()
            .any(|s| u > s[0] && u < s[1] && v1 > s[2] && v0 < s[3])
    }
}

// ---- faces and solids ----------------------------------------------------

/// A flat convex face (or a fan from its first point) with the normal `n`.
fn face(m: &mut MeshBuilder, pts: &[V3], n: V3) {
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

/// A face's own normal (Newell), `None` for a face with no area.
fn own_normal(pts: &[V3]) -> Option<V3> {
    let mut n = [0.0f32; 3];
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        n[0] += (p[1] - q[1]) * (p[2] + q[2]);
        n[1] += (p[2] - q[2]) * (p[0] + q[0]);
        n[2] += (p[0] - q[0]) * (p[1] + q[1]);
    }
    (dot(n, n) > 1e-12).then(|| normalize(n))
}

/// A flat face turned away from `inside`.
fn face_away(m: &mut MeshBuilder, pts: &[V3], inside: V3) {
    if let Some(n) = own_normal(pts) {
        let n = if dot(n, sub(mid(pts), inside)) < 0.0 {
            mul(n, -1.0)
        } else {
            n
        };
        face(m, pts, n);
    }
}

/// A convex solid between two matching outlines: both ends and its sides.
fn prism(m: &mut MeshBuilder, a: &[V3], c: &[V3]) {
    if a.len() < 3 || a.len() != c.len() {
        return;
    }
    let inside = mul(add(mid(a), mid(c)), 0.5);
    face_away(m, a, inside);
    face_away(m, c, inside);
    for i in 0..a.len() {
        let j = (i + 1) % a.len();
        face_away(m, &[a[i], a[j], c[j], c[i]], inside);
    }
}

/// A box in the world's axes.
fn wbox(m: &mut MeshBuilder, x: P2, y: P2, z: P2) {
    let ring = |yy: f32| {
        [
            [x[0], yy, z[0]],
            [x[1], yy, z[0]],
            [x[1], yy, z[1]],
            [x[0], yy, z[1]],
        ]
    };
    prism(m, &ring(y[0]), &ring(y[1]));
}

/// A level polygon of `sides` round `c`.
fn ngon(c: V3, r: f32, sides: usize, phase: f32) -> Vec<V3> {
    (0..sides)
        .map(|i| {
            let a = phase + i as f32 / sides as f32 * 2.0 * PI;
            [c[0] + r * a.cos(), c[1], c[2] + r * a.sin()]
        })
        .collect()
}

/// A turned piece standing on `base`: rings of (height, radius), scaled.
fn turned(m: &mut MeshBuilder, base: V3, prof: &[P2], sides: usize, phase: f32, s: f32) {
    for w in prof.windows(2) {
        let a = ngon(
            [base[0], base[1] + w[0][0] * s, base[2]],
            w[0][1] * s,
            sides,
            phase,
        );
        let c = ngon(
            [base[0], base[1] + w[1][0] * s, base[2]],
            w[1][1] * s,
            sides,
            phase,
        );
        prism(m, &a, &c);
    }
}

/// A square bar from `a` to `c`, `w` across and `h` deep.
fn beam3(m: &mut MeshBuilder, a: V3, c: V3, w: f32, h: f32) {
    let d = normalize(sub(c, a));
    let side = if d[1].abs() > 0.99 {
        X
    } else {
        normalize(cross(d, UP))
    };
    let up = cross(side, d);
    let ring = |p: V3| {
        [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(i, j)| add(p, add(mul(side, i * w * 0.5), mul(up, j * h * 0.5))))
    };
    prism(m, &ring(a), &ring(c));
}

/// A surface's frame: its origin, the direction to the right along it
/// (seen from outside), the direction up it and its outward normal.
#[derive(Clone, Copy)]
struct Fr {
    o: V3,
    u: V3,
    v: V3,
    n: V3,
}

impl Fr {
    /// An upright wall from `o` on the ground along the level direction `u`.
    fn wall(o: V3, u: V3) -> Self {
        Self {
            o,
            u,
            v: UP,
            n: cross(u, UP),
        }
    }

    fn new(o: V3, u: V3, v: V3) -> Self {
        Self {
            o,
            u,
            v,
            n: normalize(cross(u, v)),
        }
    }

    /// The point `u` along, `v` up and `d` out.
    fn at(&self, u: f32, v: f32, d: f32) -> V3 {
        std::array::from_fn(|i| self.o[i] + self.u[i] * u + self.v[i] * v + self.n[i] * d)
    }

    /// A direction in the surface.
    fn dir(&self, du: f32, dv: f32) -> V3 {
        std::array::from_fn(|i| self.u[i] * du + self.v[i] * dv)
    }

    /// The same frame `d` further out.
    fn out(&self, d: f32) -> Self {
        Self {
            o: add(self.o, mul(self.n, d)),
            ..*self
        }
    }
}

fn rect(u: P2, v: P2) -> [P2; 4] {
    [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]]
}

fn centre(poly: &[P2]) -> P2 {
    let n = poly.len().max(1) as f32;
    [
        poly.iter().map(|p| p[0]).sum::<f32>() / n,
        poly.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

fn area(poly: &[P2]) -> f32 {
    let mut a = 0.0;
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        a += p[0] * q[1] - q[0] * p[1];
    }
    a.abs() * 0.5
}

/// The outward normal of the edge `p`..`q` of a convex polygon round `c`.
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

/// The part of a convex polygon behind the line through `a` whose outward
/// normal is `n`.
fn clip(poly: &[P2], a: P2, n: P2) -> Vec<P2> {
    let side = |p: P2| (p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1];
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sp, sq) = (side(p), side(q));
        if sp <= 0.0 {
            out.push(p);
        }
        if (sp < 0.0 && sq > 0.0) || (sp > 0.0 && sq < 0.0) {
            let t = sp / (sp - sq);
            out.push([lerp(p[0], q[0], t), lerp(p[1], q[1], t)]);
        }
    }
    out
}

/// The part of a convex polygon inside the convex `outline`.
fn clip_to(poly: &[P2], outline: &[P2]) -> Vec<P2> {
    let c = centre(outline);
    let mut out = poly.to_vec();
    for i in 0..outline.len() {
        if out.len() < 3 {
            break;
        }
        let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
        out = clip(&out, p, edge_out(p, q, c));
    }
    out
}

fn inside(p: P2, outline: &[P2]) -> bool {
    let c = centre(outline);
    (0..outline.len()).all(|i| {
        let (a, q) = (outline[i], outline[(i + 1) % outline.len()]);
        let n = edge_out(a, q, c);
        (p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1] <= 0.0
    })
}

/// A rectangle (u0, v0, u1, v1) less the `holes`: the pieces left.
fn cut_rect(r: [f32; 4], holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut out = vec![r];
    for h in holes {
        let mut next = Vec::with_capacity(out.len() + 3);
        for p in out {
            if p[2] <= h[0] || p[0] >= h[2] || p[3] <= h[1] || p[1] >= h[3] {
                next.push(p);
                continue;
            }
            if p[0] < h[0] {
                next.push([p[0], p[1], h[0], p[3]]);
            }
            if p[2] > h[2] {
                next.push([h[2], p[1], p[2], p[3]]);
            }
            let (a, c) = (p[0].max(h[0]), p[2].min(h[2]));
            if p[1] < h[1] {
                next.push([a, p[1], c, h[1]]);
            }
            if p[3] > h[3] {
                next.push([a, h[3], c, p[3]]);
            }
        }
        out = next;
    }
    out.retain(|p| p[2] - p[0] > 0.03 && p[3] - p[1] > 0.03);
    out
}

/// A flat convex polygon (u, v) on the surface, `d` out.
fn flat(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: f32) {
    let pts: Vec<V3> = poly.iter().map(|p| f.at(p[0], p[1], d)).collect();
    face(m, &pts, f.n);
}

/// A convex polygon (u, v) on the surface from `d[0]` out to `d[1]`: its
/// front and its edges.
fn slab(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: P2) {
    if poly.len() < 3 {
        return;
    }
    flat(m, f, poly, d[1]);
    let c = centre(poly);
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let e = edge_out(p, q, c);
        face(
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

fn fbox(m: &mut MeshBuilder, f: &Fr, u: P2, v: P2, d: P2) {
    slab(m, f, &rect(u, v), d);
}

/// The outline of a bar from `p` to `q`, `w` wide.
fn bar_poly(p: P2, q: P2, w: f32) -> Vec<P2> {
    let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
    let l = ex.hypot(ey);
    if l < 1e-4 {
        return Vec::new();
    }
    let (px, py) = (-ey / l * w * 0.5, ex / l * w * 0.5);
    vec![
        [p[0] - px, p[1] - py],
        [q[0] - px, q[1] - py],
        [q[0] + px, q[1] + py],
        [p[0] + px, p[1] + py],
    ]
}

/// A bar from `p` to `q` (u, v), `w` wide, from `d[0]` out to `d[1]`.
fn bar(m: &mut MeshBuilder, f: &Fr, p: P2, q: P2, w: f32, d: P2) {
    slab(m, f, &bar_poly(p, q, w), d);
}

/// A drawn line from `p` to `q` (u, v), `w` wide, `d` out.
fn stroke(m: &mut MeshBuilder, f: &Fr, p: P2, q: P2, w: f32, d: f32) {
    let poly = bar_poly(p, q, w);
    if poly.len() == 4 {
        flat(m, f, &poly, d);
    }
}

/// Bars along a line of points.
fn strip(m: &mut MeshBuilder, f: &Fr, pts: &[P2], w: f32, d: P2) {
    for s in pts.windows(2) {
        bar(m, f, s[0], s[1], w, d);
    }
}

/// An outline (d, v) seen from the surface's end, carried from `u[0]` to
/// `u[1]`: a convex moulding along a wall.
fn dprism(m: &mut MeshBuilder, f: &Fr, prof: &[P2], u: P2) {
    let a: Vec<V3> = prof.iter().map(|p| f.at(u[0], p[1], p[0])).collect();
    let c: Vec<V3> = prof.iter().map(|p| f.at(u[1], p[1], p[0])).collect();
    prism(m, &a, &c);
}

/// A pointed (equilateral) arch over `cx`: the points from its left
/// springing over its point to its right springing, `n` steps a side.
fn arch(cx: f32, spring: f32, hw: f32, n: usize) -> Vec<P2> {
    let r = 2.0 * hw;
    let mut pts = Vec::with_capacity(2 * n + 1);
    for i in 0..=n {
        let a = PI - PI / 3.0 * i as f32 / n as f32;
        pts.push([cx + hw + r * a.cos(), spring + r * a.sin()]);
    }
    for i in (0..n).rev() {
        let a = PI / 3.0 * i as f32 / n as f32;
        pts.push([cx - hw + r * a.cos(), spring + r * a.sin()]);
    }
    pts
}

/// How high such an arch stands over its springing.
fn arch_rise(hw: f32) -> f32 {
    hw * 1.732
}

/// A circle of `n` points.
fn circle(c: P2, r: f32, n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let a = i as f32 / n as f32 * 2.0 * PI;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

// ---- stonework -------------------------------------------------------------

/// How a wall's stones are laid: their three tones, the course height and
/// the stones' mean length, how far they stand out of their ink backing,
/// the joint between them, and whether they go without pen marks (a back).
#[derive(Clone, Copy)]
struct Stone {
    tones: [usize; 3],
    h: f32,
    len: f32,
    proud: f32,
    gap: f32,
    plain: bool,
}

/// The walls' ashlar, the buttresses' paler blocks, the plinth and the
/// troughs, the backs and the stacks.
const ASHLAR: Stone = Stone {
    tones: [ST, ST + 1, ST + 2],
    h: 0.3,
    len: 0.5,
    proud: 0.05,
    gap: 0.046,
    plain: false,
};
const BUTT: Stone = Stone {
    tones: [ST + 2, DR, DR],
    h: 0.36,
    len: 0.62,
    proud: 0.06,
    gap: 0.046,
    plain: false,
};
const BASE: Stone = Stone {
    tones: [ST + 1, ST + 2, DR],
    h: 0.34,
    len: 0.6,
    proud: 0.06,
    gap: 0.048,
    plain: false,
};
const BACKS: Stone = Stone {
    tones: [ST, ST + 1, ST + 1],
    h: 0.74,
    len: 1.45,
    proud: 0.04,
    gap: 0.04,
    plain: true,
};
const STACK: Stone = Stone {
    tones: [ST + 1, ST + 2, DR],
    h: 0.3,
    len: 0.44,
    proud: 0.05,
    gap: 0.04,
    plain: false,
};

/// Coursed stones over `u` x `v` of the surface, each its own flat piece
/// before an ink backing, so every joint is a pen line. `holes` are left
/// free of stones (an opening's dressings go there), `voids` of the backing
/// too (a way through); `outline` clips both (a gable).
///
/// The drawing on the stones follows the light (`KEY`), as a hatched
/// drawing does: tone is told by how many strokes there are. A wall turned
/// to the light gets pale worn edges on the side the light comes from and
/// is left clean; a wall turned from it, and any stone under an overhang
/// (the kit's `shade`), is drawn a tone darker and hatched with short
/// parallel strokes; chips and cracks go anywhere. Neighbouring stones keep
/// close in tone (it drifts in patches), and a lantern's light warms the
/// stones near it.
#[allow(clippy::too_many_arguments)]
fn stonework(
    k: &mut Kit,
    f: &Fr,
    u: P2,
    v: P2,
    holes: &[[f32; 4]],
    voids: &[[f32; 4]],
    outline: Option<&[P2]>,
    st: &Stone,
    seed: u32,
) {
    for p in cut_rect([u[0], v[0], u[1], v[1]], voids) {
        let mut poly = rect([p[0], p[2]], [p[1], p[3]]).to_vec();
        if let Some(o) = outline {
            poly = clip_to(&poly, o);
        }
        if poly.len() >= 3 {
            flat(k.b(INK), f, &poly, 0.0);
        }
    }
    let all: Vec<[f32; 4]> = holes.iter().chain(voids).copied().collect();
    let mut r = Rng::new(seed);
    let (h, len) = (st.h * k.coarse, st.len * k.coarse);
    let rows = ((v[1] - v[0]) / h).round().max(1.0) as u32;
    let rh = (v[1] - v[0]) / rows as f32;
    let g = st.gap * 0.5;
    // How the light meets this wall, and which upright edge it catches.
    let facing = dot(f.n, KEY);
    let right = dot(f.u, KEY) > 0.0;
    for row in 0..rows {
        let (y0, y1) = (v[0] + row as f32 * rh, v[0] + (row + 1) as f32 * rh);
        let mut x = u[0] - if row % 2 == 1 { len * 0.5 } else { 0.0 } - r.f() * len * 0.2;
        while x < u[1] {
            let l = len * r.r(0.65, 1.35);
            let (mut x0, mut x1) = (x.max(u[0]), (x + l).min(u[1]));
            x += l;
            // A sliver at an end joins its neighbour.
            if x1 - u[0] < 0.12 {
                continue;
            }
            if u[1] - x1 < 0.12 {
                x1 = u[1];
                x = u[1];
            }
            if x0 - u[0] < 0.12 {
                x0 = u[0];
            }
            let (xm, ym) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
            let at = f.at(xm, ym, 0.0);
            // The tone drifts in patches; a stone here and there is its own.
            let drift = noise::value3(mul(at, 0.5), seed ^ 0x77);
            let (own, pick) = (r.chance(0.14), r.pick(3));
            let ti = if own {
                pick
            } else {
                ((drift * 3.4 - 0.2).max(0.0) as usize).min(2)
            };
            let under = k.shaded(xm, y0, y1);
            let tone = if !under {
                st.tones[ti]
            } else if ti == 0 {
                SH
            } else {
                st.tones[ti - 1]
            };
            let tone = k.lit(at, f.n, tone);
            let proud = st.proud * r.r(0.72, 1.12);
            let (a, c, e) = (r.f(), r.f(), r.f());
            let (edge, side, chip, crack) = (r.f(), r.f(), r.f(), r.f());
            let (dash, hatch) = (r.f(), r.f());
            let full = [x0 + g, y0 + g, x1 - g, y1 - g];
            if full[2] - full[0] < 0.03 || full[3] - full[1] < 0.03 {
                continue;
            }
            let pieces = cut_rect(full, &all);
            let whole = pieces.len() == 1 && pieces[0] == full;
            for p in pieces {
                let mut poly = rect([p[0], p[2]], [p[1], p[3]]).to_vec();
                let mut cut = !whole;
                if let Some(o) = outline {
                    let before = area(&poly);
                    poly = clip_to(&poly, o);
                    cut |= poly.len() < 3 || area(&poly) < before - 1e-4;
                }
                if poly.len() < 3 || area(&poly) < 0.003 {
                    continue;
                }
                flat(k.b(tone), f, &poly, proud);
                if !k.fine || cut || st.plain {
                    continue;
                }
                let (w, t) = (p[2] - p[0], p[3] - p[1]);
                if w < 0.18 || t < 0.12 {
                    continue;
                }
                let d = proud + 0.003;
                // Worn pale edges where the light catches them: the top,
                // and the upright edge turned to the light.
                if !under && edge < if facing > 0.0 { 0.7 } else { 0.18 } {
                    flat(
                        k.b(HI),
                        f,
                        &rect(
                            [p[0] + 0.015, p[2] - w * 0.4 * a],
                            [p[3] - 0.048, p[3] - 0.006],
                        ),
                        d,
                    );
                }
                if !under && facing > 0.0 && side < 0.38 {
                    let s = if right {
                        [p[2] - 0.048, p[2] - 0.006]
                    } else {
                        [p[0] + 0.006, p[0] + 0.048]
                    };
                    flat(k.b(HI), f, &rect(s, [p[1] + t * 0.35 * c, p[3] - 0.01]), d);
                }
                // A chipped corner.
                if chip < 0.22 {
                    let s = 0.07 + 0.07 * a;
                    let (cx, sx) = if e < 0.5 { (p[0], 1.0) } else { (p[2], -1.0) };
                    let (cy, sy) = if c < 0.5 { (p[1], 1.0) } else { (p[3], -1.0) };
                    flat(
                        k.b(INK),
                        f,
                        &[[cx, cy], [cx + sx * s, cy], [cx, cy + sy * s * 0.8]],
                        d,
                    );
                }
                // A crack from the top edge.
                if crack < 0.14 {
                    let cx = p[0] + w * (0.15 + 0.7 * c);
                    let (q0, q1, q2) = (
                        [cx, p[3] - 0.012],
                        [cx + 0.035, p[3] - t * 0.45],
                        [cx - 0.015, p[3] - t * 0.82],
                    );
                    stroke(k.b(INK), f, q0, q1, 0.026, d);
                    stroke(k.b(INK), f, q1, q2, 0.02, d);
                }
                // Hatching, the more of it the darker the stone stands.
                let strokes = if under && hatch < 0.9 {
                    3 + (a * 3.0) as u32
                } else if facing < 0.0 && hatch < 0.7 {
                    2 + (a * 3.0) as u32
                } else if hatch < 0.14 {
                    2
                } else {
                    0
                };
                if strokes == 0 {
                    // A pen dash on a clean stone.
                    if dash < 0.45 {
                        let (mx, my) = (p[0] + w * (0.2 + 0.4 * a), p[1] + t * (0.25 + 0.4 * c));
                        stroke(
                            k.b(INK),
                            f,
                            [mx, my],
                            [mx + w * 0.26, my + t * (c - 0.5) * 0.3],
                            0.028,
                            d,
                        );
                    }
                    continue;
                }
                let hl = t * (0.45 + 0.4 * c);
                let pitch = 0.085;
                let lean = hl * 0.4;
                let start =
                    p[0] + 0.05 + lean + (w - 0.1 - lean - pitch * strokes as f32).max(0.0) * e;
                for i in 0..strokes {
                    let hx = start + i as f32 * pitch;
                    if hx > p[2] - 0.02 {
                        break;
                    }
                    stroke(
                        k.b(INK),
                        f,
                        [hx, p[3] - 0.02],
                        [hx - lean, p[3] - 0.02 - hl],
                        0.026,
                        d,
                    );
                }
            }
        }
    }
}

/// Stonework on the three free faces of a block standing `depth` out of the
/// wall `f`, with a top.
fn block(k: &mut Kit, f: &Fr, u: P2, v: P2, depth: f32, st: &Stone, seed: u32) {
    stonework(k, &f.out(depth), u, v, &[], &[], None, st, seed);
    stonework(
        k,
        &Fr::wall(f.at(u[0], 0.0, 0.0), f.n),
        [0.0, depth],
        v,
        &[],
        &[],
        None,
        st,
        seed ^ 0x11,
    );
    stonework(
        k,
        &Fr::wall(f.at(u[1], 0.0, depth), mul(f.n, -1.0)),
        [0.0, depth],
        v,
        &[],
        &[],
        None,
        st,
        seed ^ 0x22,
    );
    face(
        k.b(INK),
        &[
            f.at(u[0], v[1], 0.0),
            f.at(u[1], v[1], 0.0),
            f.at(u[1], v[1], depth),
            f.at(u[0], v[1], depth),
        ],
        UP,
    );
}

/// Stonework on the four faces of an upright shaft, with a top.
fn tower(k: &mut Kit, x: P2, z: P2, y: P2, st: &Stone, seed: u32) {
    let (w, d) = (x[1] - x[0], z[1] - z[0]);
    stonework(
        k,
        &Fr::wall([x[0], 0.0, z[1]], X),
        [0.0, w],
        y,
        &[],
        &[],
        None,
        st,
        seed,
    );
    stonework(
        k,
        &Fr::wall([x[1], 0.0, z[1]], NZ),
        [0.0, d],
        y,
        &[],
        &[],
        None,
        st,
        seed ^ 0x31,
    );
    stonework(
        k,
        &Fr::wall([x[1], 0.0, z[0]], NX),
        [0.0, w],
        y,
        &[],
        &[],
        None,
        st,
        seed ^ 0x32,
    );
    stonework(
        k,
        &Fr::wall([x[0], 0.0, z[0]], Z),
        [0.0, d],
        y,
        &[],
        &[],
        None,
        st,
        seed ^ 0x33,
    );
    face(
        k.b(INK),
        &[
            [x[0], y[1], z[0]],
            [x[1], y[1], z[0]],
            [x[1], y[1], z[1]],
            [x[0], y[1], z[1]],
        ],
        UP,
    );
}

/// A band of wedge stones between two matching curves.
fn arch_band(k: &mut Kit, f: &Fr, inner: &[P2], outer: &[P2], d: P2, tones: [usize; 2]) {
    for i in 0..inner.len().min(outer.len()).saturating_sub(1) {
        let q = [inner[i], inner[i + 1], outer[i + 1], outer[i]];
        let c = centre(&q);
        let poly = q.map(|p| [lerp(p[0], c[0], 0.045), lerp(p[1], c[1], 0.045)]);
        slab(k.b(tones[i % 2]), f, &poly, d);
    }
}

// ---- timber framing ----------------------------------------------------

/// A timber-framed wall over `u` x `v`: dark panels, then posts (at these
/// `u`), rails (at these `v`) and braces (u, v to u, v) standing proud of
/// them. `voids` are left open; `outline` clips everything (a gable).
#[allow(clippy::too_many_arguments)]
fn framed(
    k: &mut Kit,
    f: &Fr,
    u: P2,
    v: P2,
    outline: Option<&[P2]>,
    voids: &[[f32; 4]],
    posts: &[f32],
    rails: &[f32],
    braces: &[[f32; 4]],
    seed: u32,
) {
    let mut r = Rng::new(seed);
    let fit = |poly: Vec<P2>| -> Vec<P2> {
        match outline {
            Some(o) => clip_to(&poly, o),
            None => poly,
        }
    };
    let free = |p: P2| {
        !voids
            .iter()
            .any(|h| p[0] > h[0] && p[0] < h[2] && p[1] > h[1] && p[1] < h[3])
            && outline.is_none_or(|o| inside(p, o))
    };
    for p in cut_rect([u[0], v[0], u[1], v[1]], voids) {
        let poly = fit(rect([p[0], p[2]], [p[1], p[3]]).to_vec());
        if poly.len() >= 3 {
            flat(k.b(PL), f, &poly, 0.0);
        }
    }
    let size = (u[1] - u[0]) * (v[1] - v[0]);
    if k.fine {
        // Planks of a second tone and the cracks of old daub.
        for _ in 0..(size * 0.5) as u32 {
            let (cu, cv, w, h) = (
                r.r(u[0], u[1]),
                r.r(v[0], v[1]),
                r.r(0.16, 0.34),
                r.r(0.4, 1.0),
            );
            if free([cu, cv]) && free([cu + w, cv + h]) && free([cu, cv + h]) && free([cu + w, cv])
            {
                flat(k.b(PL + 1), f, &rect([cu, cu + w], [cv, cv + h]), 0.003);
            }
        }
        for _ in 0..(size * 2.2) as u32 {
            let (cu, cv, l, lean) = (
                r.r(u[0], u[1]),
                r.r(v[0], v[1]),
                r.r(0.12, 0.34),
                r.r(-0.08, 0.08),
            );
            if free([cu, cv]) && free([cu + lean, cv + l]) {
                stroke(k.b(INK), f, [cu, cv], [cu + lean, cv + l], 0.018, 0.006);
            }
        }
    }
    for &pu in posts {
        let tone = TI + r.pick(2);
        for p in cut_rect([pu - 0.1, v[0], pu + 0.1, v[1]], voids) {
            let poly = fit(rect([p[0], p[2]], [p[1], p[3]]).to_vec());
            slab(k.b(tone), f, &poly, [0.0, 0.08]);
            let top = poly.iter().map(|q| q[1]).fold(p[1], f32::max).min(
                poly.iter()
                    .filter(|q| q[1] > p[1] + 0.01)
                    .map(|q| q[1])
                    .fold(p[3], f32::min),
            );
            if k.fine && poly.len() >= 4 && top - p[1] > 0.5 {
                flat(
                    k.b(HI),
                    f,
                    &rect(
                        [p[0] + 0.015, p[0] + 0.04],
                        [p[1] + 0.06, lerp(p[1], top, r.r(0.4, 0.9))],
                    ),
                    0.083,
                );
                stroke(
                    k.b(INK),
                    f,
                    [pu + 0.03, lerp(p[1], top, 0.2)],
                    [pu + 0.04, lerp(p[1], top, r.r(0.5, 0.8))],
                    0.012,
                    0.083,
                );
            }
        }
    }
    for &rv in rails {
        let tone = TI + r.pick(2);
        for p in cut_rect([u[0], rv - 0.1, u[1], rv + 0.1], voids) {
            let poly = fit(rect([p[0], p[2]], [p[1], p[3]]).to_vec());
            slab(k.b(tone), f, &poly, [0.0, 0.066]);
            if k.fine
                && poly.len() == 4
                && p[2] - p[0] > 0.5
                && area(&poly) > (p[2] - p[0]) * (p[3] - p[1]) - 1e-4
            {
                flat(
                    k.b(HI),
                    f,
                    &rect(
                        [p[0] + 0.05, lerp(p[0], p[2], r.r(0.4, 0.9))],
                        [p[3] - 0.04, p[3] - 0.015],
                    ),
                    0.069,
                );
            }
        }
    }
    for c in braces {
        let poly = fit(bar_poly([c[0], c[1]], [c[2], c[3]], 0.15));
        slab(k.b(TI + r.pick(2)), f, &poly, [0.0, 0.05]);
    }
}

// ---- openings ------------------------------------------------------------

/// A pointed window: its middle along the wall, its sill, its half width,
/// the height its arch springs from, and its lights (1: one plain light, a
/// back's; 2: two under a foiled circle; 3: three under a rose).
#[derive(Clone, Copy)]
struct Win {
    cx: f32,
    sill: f32,
    hw: f32,
    spring: f32,
    lights: u32,
}

/// The surround's width and how far its stones tail into the wall.
const SUR: f32 = 0.12;
const TAIL: f32 = 0.08;

impl Win {
    /// The rectangle its dressings fill (no wall stones there).
    fn hole(&self) -> [f32; 4] {
        [
            self.cx - self.hw - SUR - TAIL,
            self.sill - 0.14,
            self.cx + self.hw + SUR + TAIL,
            self.spring + arch_rise(self.hw + SUR) + 0.03,
        ]
    }
}

/// A foiled opening of plate tracery round `c`: a stone disc in an ink
/// ring, pierced by `foils` round lobes about an eye (three: a trefoil,
/// four: a quatrefoil, six: a rose, its eye a light of its own). `tones`:
/// the stone, and what shows through it (glowing glass, or ink for a blind
/// one).
fn foil(k: &mut Kit, f: &Fr, c: P2, r: f32, foils: usize, tones: [usize; 2], d: f32) {
    flat(k.b(INK), f, &circle(c, r + 0.03, 12)[..12], d - 0.003);
    flat(k.b(tones[0]), f, &circle(c, r, 12)[..12], d);
    let n = foils.max(3) as f32;
    // The lobes just run into their neighbours, inside the disc's rim.
    let s = (PI / n).sin();
    let off = r * 0.9 / (1.0 + 1.1 * s);
    let lr = off * s * 1.1;
    for i in 0..foils.max(3) {
        let a = i as f32 / n * 2.0 * PI + PI * 0.5;
        flat(
            k.b(tones[1]),
            f,
            &circle([c[0] + a.cos() * off, c[1] + a.sin() * off], lr, 8)[..8],
            d + 0.004,
        );
    }
    let eye = if foils >= 5 {
        off - lr - r * 0.07
    } else {
        off * 0.6
    };
    flat(k.b(tones[1]), f, &circle(c, eye, 8)[..8], d + 0.004);
}

/// A band of flat wedge stones between two matching curves, `d` out.
fn arch_flat(k: &mut Kit, f: &Fr, inner: &[P2], outer: &[P2], d: f32, tones: [usize; 2]) {
    for i in 0..inner.len().min(outer.len()).saturating_sub(1) {
        let q = [inner[i], inner[i + 1], outer[i + 1], outer[i]];
        let c = centre(&q);
        let poly = q.map(|p| [lerp(p[0], c[0], 0.06), lerp(p[1], c[1], 0.06)]);
        flat(k.b(tones[i % 2]), f, &poly, d);
    }
}

/// A traceried window in a dressed stone surround on a sill, its glass
/// glowing: plate tracery, a stone head pierced by the pointed heads of its
/// lights and a foiled opening over them (two lights under a quatrefoil,
/// three under a six-lobed rose; one plain light on a back). `proud`: how
/// far the wall's own face stands out of the frame; `wall`: the wall's
/// tone round its arch.
fn window(k: &mut Kit, f: &Fr, w: &Win, proud: f32, wall: usize, seed: u32) {
    let mut r = Rng::new(seed);
    let n = if w.lights == 1 { 4 } else { 6 };
    let (inner, outer) = (
        arch(w.cx, w.spring, w.hw, n),
        arch(w.cx, w.spring, w.hw + SUR, n),
    );
    let hole = w.hole();
    // The glass: the deeper ground, then the bright panes of each light.
    let mut glass = vec![[w.cx - w.hw, w.sill], [w.cx + w.hw, w.sill]];
    glass.extend(inner.iter().rev());
    flat(k.b(GLASS_DEEP), f, &glass, 0.012);
    let lights = w.lights.max(1);
    let lw = w.hw / lights as f32;
    let light = |i: u32| w.cx - w.hw + (2 * i + 1) as f32 * lw;
    // Three lights' heads spring lower, to leave the rose its room.
    let ls = if lights == 3 { w.spring - lw } else { w.spring };
    if lights == 1 {
        let mut pane = vec![
            [w.cx - w.hw + 0.05, w.sill + 0.05],
            [w.cx + w.hw - 0.05, w.sill + 0.05],
        ];
        pane.extend(arch(w.cx, w.spring, w.hw - 0.05, 3).iter().rev());
        flat(k.b(GLASS), f, &pane, 0.016);
    }
    // The surround: jamb stones in and out, wedge stones round the arch.
    let dd = proud + 0.05;
    for s in [-1.0f32, 1.0] {
        let rows = ((w.spring - w.sill) / 0.36).round().max(1.0) as u32;
        let rh = (w.spring - w.sill) / rows as f32;
        for i in 0..rows {
            let tail = if i % 2 == 0 { TAIL } else { 0.0 };
            let (a, c) = (w.cx + s * w.hw, w.cx + s * (w.hw + SUR + tail));
            flat(
                k.b(DR + (i as usize + r.pick(2)) % 2),
                f,
                &rect(
                    [a.min(c), a.max(c)],
                    [
                        w.sill + i as f32 * rh + 0.014,
                        w.sill + (i + 1) as f32 * rh - 0.014,
                    ],
                ),
                dd,
            );
        }
    }
    arch_flat(k, f, &inner, &outer, dd, [DR, DR + 1]);
    // The wall round the arch, and beside the jambs' short stones.
    for s in [0usize, 1] {
        let x = if s == 0 { hole[0] } else { hole[2] };
        let mut fan = vec![[x, hole[3]], [x, w.spring]];
        let side: Vec<P2> = if s == 0 {
            outer[..=n].to_vec()
        } else {
            outer[n..].iter().rev().copied().collect()
        };
        fan.extend(side);
        fan.push([w.cx, hole[3]]);
        flat(k.b(wall), f, &fan, proud);
    }
    for s in [-1.0f32, 1.0] {
        let (a, c) = (w.cx + s * (w.hw + SUR), w.cx + s * (w.hw + SUR + TAIL));
        flat(
            k.b(wall),
            f,
            &rect([a.min(c), a.max(c)], [w.sill, w.spring]),
            proud - 0.004,
        );
    }
    fbox(
        k.b(DR + 1),
        f,
        [hole[0] - 0.03, hole[2] + 0.03],
        [w.sill - 0.14, w.sill],
        [0.0, proud + 0.13],
    );
    if lights == 1 {
        return;
    }
    if k.fine {
        flat(
            k.b(HI),
            f,
            &rect([hole[0], hole[2] - 0.1], [w.sill - 0.035, w.sill - 0.012]),
            proud + 0.133,
        );
    }
    // The tracery: the stone head, the lights cut through it, the mullions
    // and the foiled opening.
    let td = proud + 0.02;
    let mut head = vec![[w.cx - w.hw, ls], [w.cx + w.hw, ls]];
    head.extend(inner.iter().rev());
    flat(k.b(DR), f, &head, td);
    for i in 0..lights {
        let cx = light(i);
        let mut edge = vec![[cx - lw + 0.008, ls - 0.02], [cx + lw - 0.008, ls - 0.02]];
        edge.extend(arch(cx, ls, lw - 0.008, 3).iter().rev());
        flat(k.b(INK), f, &edge, td + 0.002);
        let mut pane = vec![
            [cx - lw + 0.035, w.sill + 0.03],
            [cx + lw - 0.035, w.sill + 0.03],
        ];
        pane.extend(arch(cx, ls, lw - 0.035, 3).iter().rev());
        flat(k.b(GLASS), f, &pane, td + 0.004);
    }
    let (rc, rr, foils) = if lights == 3 {
        ([w.cx, w.spring + w.hw * 0.78], w.hw * 0.5, 6)
    } else {
        ([w.cx, w.spring + w.hw * 1.02], w.hw * 0.34, 4)
    };
    foil(k, f, rc, rr, foils, [DR + 1, GLASS], td + 0.004);
    if k.fine {
        // The glazing bars.
        let mut y = w.sill + 0.3;
        while y < ls + 0.05 {
            stroke(
                k.b(INK),
                f,
                [w.cx - w.hw + 0.03, y],
                [w.cx + w.hw - 0.03, y],
                0.018,
                td + 0.007,
            );
            y += 0.3;
        }
    }
    for i in 1..lights {
        let x = w.cx - w.hw + 2.0 * i as f32 * lw;
        stroke(k.b(DR), f, [x, w.sill], [x, ls + lw * 0.5], 0.07, td + 0.01);
    }
    if lights == 3 {
        // A second order round the great window's head.
        let hood = arch(w.cx, w.spring, w.hw + SUR + 0.13, n);
        arch_flat(k, f, &outer, &hood, proud + 0.1, [DR + 1, DR]);
    }
}

// ---- roofs -----------------------------------------------------------------

/// Slates laid one by one in lapped courses over `w` x `l` of a slope, each
/// tilted on the course below, over an ink underlay; every course's butt
/// edge is a pale line. Neighbouring slates keep close in tone, as the
/// stones do.
fn slates(k: &mut Kit, f: &Fr, w: f32, l: f32, seed: u32) {
    fbox(k.b(INK), f, [0.0, w], [0.0, l], [-0.07, 0.0]);
    face(
        k.b(INK),
        &[
            f.at(0.0, 0.0, -0.07),
            f.at(w, 0.0, -0.07),
            f.at(w, l, -0.07),
            f.at(0.0, l, -0.07),
        ],
        mul(f.v, -1.0),
    );
    let mut r = Rng::new(seed);
    let rows = (l / (0.31 * k.coarse)).round().max(1.0) as u32;
    let g = l / rows as f32;
    let sw = 0.38 * k.coarse;
    for row in 0..rows {
        let v0 = row as f32 * g;
        let v1 = (v0 + g * 1.1).min(l);
        face(
            k.b(SLE),
            &[
                f.at(0.016, v0, 0.0),
                f.at(w - 0.016, v0, 0.0),
                f.at(w - 0.016, v0, 0.046),
                f.at(0.016, v0, 0.046),
            ],
            mul(f.v, -1.0),
        );
        let mut x = -r.f() * sw * 0.3 - if row % 2 == 1 { sw * 0.5 } else { 0.0 };
        while x < w {
            let ww = sw * r.r(0.78, 1.25);
            let (x0, x1) = (x.max(0.0) + 0.018, (x + ww).min(w) - 0.018);
            x += ww;
            if x1 - x0 < 0.07 {
                continue;
            }
            let lift = r.r(0.04, 0.056);
            let slip = if r.chance(0.07) { r.r(0.02, 0.06) } else { 0.0 };
            let drift = noise::value3(mul(f.at((x0 + x1) * 0.5, v0, 0.0), 0.45), seed ^ 0x55);
            let tone = SL
                + if r.chance(0.2) {
                    r.pick(3)
                } else {
                    ((drift * 3.4 - 0.2).max(0.0) as usize).min(2)
                };
            let (a, c) = ((v0 - slip).max(0.0), v1 - slip);
            let top = [
                f.at(x0, a, lift),
                f.at(x1, a, lift),
                f.at(x1, c, 0.012),
                f.at(x0, c, 0.012),
            ];
            face_away(k.b(tone), &top, f.at((x0 + x1) * 0.5, (a + c) * 0.5, -1.0));
            if !k.fine || x1 - x0 < 0.2 {
                continue;
            }
            let p = |uu: f32, vv: f32| f.at(uu, vv, lerp(lift, 0.012, (vv - a) / (c - a)) + 0.004);
            let mark = r.f();
            if mark < 0.42 {
                // A pen mark down the slate.
                let (mx, my) = (lerp(x0, x1, r.r(0.2, 0.7)), lerp(a, c, r.r(0.45, 0.8)));
                let poly = bar_poly([mx, my], [mx + 0.03, my - (c - a) * 0.4], 0.026);
                let pts: Vec<V3> = poly.iter().map(|q| p(q[0], q[1])).collect();
                face(k.b(INK), &pts, f.n);
            } else if mark < 0.6 {
                // A worn pale corner at its foot.
                let x2 = lerp(x0, x1, r.r(0.3, 0.6));
                let pts = [p(x0, a + 0.008), p(x2, a + 0.008), p(x0, a + 0.05)];
                face(k.b(SLE), &pts, f.n);
            }
        }
    }
}

/// Where a roof stands: a point on the ground under its ridge, the level
/// direction across it and the one along its ridge (to its front).
#[derive(Clone, Copy)]
struct Loc {
    o: V3,
    ax: V3,
    az: V3,
}

impl Loc {
    fn p(&self, x: f32, y: f32, z: f32) -> V3 {
        [
            self.o[0] + self.ax[0] * x + self.az[0] * z,
            y,
            self.o[2] + self.ax[2] * x + self.az[2] * z,
        ]
    }
}

/// A gabled roof: half its span, its eaves and apex heights, its ridge's
/// ends (back, front), the flared foot below the eaves, which ends carry
/// verges and a finial, whether its ridge is crested, whether its verges
/// are stone copings (else timber barge boards), how far a verge's foot is
/// tucked in from the eaves (a coping stands on the wall's corner, not over
/// the eaves) and how big its finials are (1: 3 m).
struct Roof {
    at: Loc,
    half: f32,
    eave: f32,
    apex: f32,
    z: P2,
    flare: f32,
    ends: [bool; 2],
    crest: bool,
    stone: bool,
    tuck: f32,
    fin: f32,
}

/// A gable's iron finial: a tall slim stem with two knops under a spike.
const FINIAL: [P2; 11] = [
    [0.0, 0.06],
    [1.0, 0.055],
    [1.05, 0.14],
    [1.2, 0.14],
    [1.26, 0.05],
    [1.55, 0.045],
    [1.7, 0.11],
    [1.86, 0.09],
    [1.98, 0.04],
    [2.2, 0.055],
    [3.0, 0.0],
];

fn roof(k: &mut Kit, r: &Roof, seed: u32) {
    let rise = r.apex - r.eave;
    let len = r.half.hypot(rise);
    let pf = (rise.atan2(r.half) - 0.42).max(0.25);
    let w = r.z[1] - r.z[0];
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let u = mul(r.at.az, -s);
        let zo = if s > 0.0 { r.z[1] } else { r.z[0] };
        let vm = normalize(add(mul(r.at.ax, -s * r.half), [0.0, rise, 0.0]));
        let main = Fr::new(r.at.p(s * r.half, r.eave, zo), u, vm);
        slates(k, &main, w, len, seed ^ (i as u32 * 77 + 5));
        if r.flare > 0.0 {
            let vf = normalize(add(mul(r.at.ax, -s * pf.cos()), [0.0, pf.sin(), 0.0]));
            slates(
                k,
                &Fr::new(sub(main.o, mul(vf, r.flare)), u, vf),
                w,
                r.flare,
                seed ^ (i as u32 * 91 + 9),
            );
        }
    }
    // The ridge roll and its crest.
    let prof: [P2; 5] = [
        [-0.16, -0.11],
        [0.16, -0.11],
        [0.11, 0.05],
        [0.0, 0.11],
        [-0.11, 0.05],
    ];
    let ring = |z: f32| prof.map(|p| r.at.p(p[0], r.apex + p[1], z));
    prism(k.b(SL), &ring(r.z[0] - 0.03), &ring(r.z[1] + 0.03));
    if r.crest {
        // An iron crest: a rail of spikes along the ridge.
        beam3(
            k.b(IRON),
            r.at.p(0.0, r.apex + 0.2, r.z[0] + 0.2),
            r.at.p(0.0, r.apex + 0.2, r.z[1] - 0.2),
            0.03,
            0.03,
        );
        let mut z = r.z[1] - 0.45;
        while z > r.z[0] + 0.25 {
            let c = r.at.p(0.0, r.apex + 0.09, z);
            prism(
                k.b(IRON),
                &ngon(c, 0.05, 4, PI * 0.25),
                &[[c[0], c[1] + 0.4, c[2]]; 4],
            );
            z -= 0.5;
        }
    }
    // The verges: copings or barge boards, and a finial.
    for e in 0..2 {
        if !r.ends[e] {
            continue;
        }
        let g = if e == 1 {
            Fr::new(r.at.p(0.0, 0.0, r.z[1]), r.at.ax, UP)
        } else {
            Fr::new(r.at.p(0.0, 0.0, r.z[0]), mul(r.at.ax, -1.0), UP)
        };
        for s in [-1.0f32, 1.0] {
            let (ox, oy) = (-s * rise / len * 0.1, -r.half / len * 0.1);
            let foot = r.half - r.tuck;
            let (eave, apex) = (
                [s * foot + ox, r.eave + r.tuck * rise / r.half + oy],
                [ox * 0.3, r.apex + oy],
            );
            bar(
                k.b(if r.stone { DR } else { TI + 1 }),
                &g,
                eave,
                apex,
                if r.stone { 0.28 } else { 0.24 },
                [-0.14, 0.05],
            );
            if r.stone && r.tuck > 0.0 {
                // The kneeler the coping stands on.
                fbox(
                    k.b(DR + 1),
                    &g,
                    [s * foot - 0.2, s * foot + 0.2],
                    [eave[1] - 0.3, eave[1] + 0.08],
                    [-0.16, 0.08],
                );
            }
            if k.fine {
                stroke(
                    k.b(HI),
                    &g,
                    [eave[0] - ox * 0.9, eave[1] - oy * 0.9],
                    [
                        lerp(eave[0], apex[0], 0.7) - ox * 0.9,
                        lerp(eave[1], apex[1], 0.7) - oy * 0.9,
                    ],
                    0.03,
                    0.053,
                );
            }
            if r.flare > 0.0 {
                let foot = [
                    s * (r.half + r.flare * pf.cos()) - s * pf.sin() * 0.1,
                    r.eave - r.flare * pf.sin() - pf.cos() * 0.1,
                ];
                bar(k.b(TI), &g, foot, eave, 0.24, [-0.14, 0.045]);
            }
        }
        if r.fin > 0.0 {
            let zf = if e == 1 { r.z[1] - 0.06 } else { r.z[0] + 0.06 };
            turned(
                k.b(IRON),
                r.at.p(0.0, r.apex - 0.2, zf),
                &FINIAL,
                6,
                0.0,
                r.fin,
            );
        }
    }
}

/// A stone pinnacle standing on `c`: a shaft with a pointed niche in each
/// face, four gablets, a tall slim spire with two collars and a knop.
fn pinnacle(k: &mut Kit, c: V3, w: f32) {
    let h = w * 0.5;
    let (shaft, spire) = (w * 2.9, w * 7.2);
    wbox(
        k.b(DR + 1),
        [c[0] - h - 0.05, c[0] + h + 0.05],
        [c[1], c[1] + 0.1],
        [c[2] - h - 0.05, c[2] + h + 0.05],
    );
    wbox(
        k.b(DR),
        [c[0] - h, c[0] + h],
        [c[1] + 0.1, c[1] + 0.1 + shaft],
        [c[2] - h, c[2] + h],
    );
    let top = c[1] + 0.1 + shaft;
    wbox(
        k.b(DR + 1),
        [c[0] - h - 0.04, c[0] + h + 0.04],
        [top, top + 0.07],
        [c[2] - h - 0.04, c[2] + h + 0.04],
    );
    for (o, u) in [
        ([c[0] - h, 0.0, c[2] + h], X),
        ([c[0] + h, 0.0, c[2] + h], NZ),
        ([c[0] + h, 0.0, c[2] - h], NX),
        ([c[0] - h, 0.0, c[2] - h], Z),
    ] {
        let f = Fr::wall(o, u);
        let (y0, y1) = (c[1] + 0.1 + shaft * 0.12, c[1] + 0.1 + shaft * 0.66);
        let mut niche = vec![[h - w * 0.24, y0], [h + w * 0.24, y0]];
        niche.extend(arch(h, y1, w * 0.24, 3).iter().rev());
        flat(k.b(INK), &f, &niche, 0.004);
        slab(
            k.b(DR + 1),
            &f,
            &[
                [-0.03, top - 0.02],
                [w + 0.03, top - 0.02],
                [h, top + w * 0.9],
            ],
            [-0.02, 0.05],
        );
    }
    let foot = h * 1.15;
    let base = ngon([c[0], top + 0.07, c[2]], foot, 4, PI * 0.25);
    let tip = [c[0], top + 0.07 + spire, c[2]];
    prism(k.b(DR), &base, &[tip; 4]);
    for t in [0.36f32, 0.66] {
        let (y, rr) = (top + 0.07 + spire * t, foot * (1.0 - t) * 0.707 + 0.035);
        wbox(
            k.b(DR + 1),
            [c[0] - rr, c[0] + rr],
            [y, y + 0.07],
            [c[2] - rr, c[2] + rr],
        );
    }
    turned(
        k.b(DR + 1),
        [tip[0], tip[1] - 0.16, tip[2]],
        &[
            [0.0, 0.02],
            [0.07, 0.085],
            [0.14, 0.03],
            [0.22, 0.06],
            [0.28, 0.025],
            [0.5, 0.0],
        ],
        4,
        PI * 0.25,
        1.0,
    );
}

/// A stone stack on `c` (x, z) from `y[0]` to `y[1]` with a cap and pots.
fn chimney(k: &mut Kit, c: P2, half: P2, y: P2, pots: u32, seed: u32) {
    let (x, z) = (
        [c[0] - half[0], c[0] + half[0]],
        [c[1] - half[1], c[1] + half[1]],
    );
    tower(k, x, z, y, &STACK, seed);
    wbox(
        k.b(DR),
        [x[0] - 0.12, x[1] + 0.12],
        [y[1], y[1] + 0.17],
        [z[0] - 0.12, z[1] + 0.12],
    );
    wbox(
        k.b(DR + 1),
        [x[0] - 0.04, x[1] + 0.04],
        [y[1] + 0.17, y[1] + 0.3],
        [z[0] - 0.04, z[1] + 0.04],
    );
    for i in 0..pots {
        let t = if pots > 1 {
            i as f32 / (pots - 1) as f32 - 0.5
        } else {
            0.0
        };
        let (px, pz) = (
            c[0] + t * (half[0] * 2.0 - 0.36),
            c[1] + if i % 2 == 1 { -0.1 } else { 0.08 } * half[1].min(1.0),
        );
        let s = if i % 2 == 1 { 1.25 } else { 1.0 };
        let base = [px, y[1] + 0.3, pz];
        turned(
            k.b(DR - (i as usize % 2)),
            base,
            &[
                [0.0, 0.15],
                [0.06, 0.17],
                [0.1, 0.125],
                [0.5, 0.105],
                [0.52, 0.14],
                [0.6, 0.14],
            ],
            8,
            0.0,
            s,
        );
        face(
            k.b(INK),
            &ngon([px, y[1] + 0.3 + 0.6 * s - 0.01, pz], 0.1 * s, 8, 0.0),
            UP,
        );
    }
}

/// A lantern hung from `top`: an iron cage round a glowing light.
fn lantern(k: &mut Kit, top: V3, s: f32) {
    let base = [top[0], top[1] - 0.72 * s, top[2]];
    let q = PI * 0.25;
    turned(
        k.b(IRON),
        base,
        &[[0.0, 0.0], [0.05, 0.05], [0.09, 0.1], [0.12, 0.12]],
        4,
        q,
        s,
    );
    turned(k.b(LAMP), base, &[[0.12, 0.105], [0.44, 0.155]], 4, q, s);
    turned(
        k.b(IRON),
        base,
        &[
            [0.44, 0.19],
            [0.47, 0.19],
            [0.58, 0.07],
            [0.62, 0.035],
            [0.72, 0.02],
        ],
        4,
        q,
        s,
    );
    for i in 0..4 {
        let a = q + i as f32 * PI * 0.5;
        let p = |h: f32, rr: f32| {
            [
                base[0] + a.cos() * rr * s,
                base[1] + h * s,
                base[2] + a.sin() * rr * s,
            ]
        };
        beam3(
            k.b(IRON),
            p(0.11, 0.115),
            p(0.45, 0.165),
            0.026 * s,
            0.026 * s,
        );
    }
    for (i, a) in [0.0f32, PI * 0.5].into_iter().enumerate() {
        // A bar across each pane.
        let (dx, dz) = (a.cos(), a.sin());
        let rr = 0.094 * s;
        for sd in [-1.0f32, 1.0] {
            let c = [
                base[0] - dz * rr * sd,
                base[1] + 0.28 * s,
                base[2] + dx * rr * sd,
            ];
            let h = 0.1 * s;
            beam3(
                k.b(IRON),
                [c[0] - dx * h, c[1], c[2] - dz * h],
                [c[0] + dx * h, c[1], c[2] + dz * h],
                0.014 * s,
                0.014 * s + i as f32 * 0.001,
            );
        }
    }
}

// ---- ivy ---------------------------------------------------------------------

/// An ivy leaf's outline: (degrees from its tip, radius).
const LEAF: [P2; 10] = [
    [0.0, 1.0],
    [30.0, 0.62],
    [62.0, 0.86],
    [96.0, 0.56],
    [128.0, 0.62],
    [180.0, 0.2],
    [232.0, 0.62],
    [264.0, 0.56],
    [298.0, 0.86],
    [330.0, 0.62],
];

/// A five-lobed leaf at `c` in the plane of `ex` (across) and `ey` (to its
/// tip), inked round its edge, its ribs drawn.
fn leaf(k: &mut Kit, c: V3, ex: V3, ey: V3, size: f32, tone: usize, both: bool) {
    let n = normalize(cross(ex, ey));
    let at =
        |x: f32, y: f32, d: f32| add(c, add(add(mul(ex, x * size), mul(ey, y * size)), mul(n, d)));
    let outline = |grow: f32, d: f32| -> Vec<V3> {
        let mut pts = vec![at(0.0, 0.0, d)];
        pts.extend(LEAF.iter().map(|p| {
            let a = p[0].to_radians();
            at(a.sin() * p[1] * grow, a.cos() * p[1] * grow, d)
        }));
        pts.push(pts[1]);
        pts
    };
    // The ink round it: the same leaf a little bigger, behind.
    face(k.b(INK), &outline(1.0 + 0.045 / size, -0.004), n);
    face(k.b(tone), &outline(1.0, 0.0), n);
    if both {
        face(k.b(IVY + 1), &outline(1.0, -0.008), mul(n, -1.0));
    }
    if k.fine {
        // The midrib and two side veins, drawn.
        let w = 0.03;
        let rib = if tone == IVY { IVY + 1 } else { INK };
        face(
            k.b(rib),
            &[
                at(-w, -0.1, 0.003),
                at(w, -0.1, 0.003),
                at(0.0, 0.85, 0.003),
            ],
            n,
        );
        for s in [-1.0f32, 1.0] {
            face(
                k.b(rib),
                &[
                    at(0.0, 0.02, 0.003),
                    at(s * 0.05, -0.04, 0.003),
                    at(s * 0.62, 0.3, 0.003),
                ],
                n,
            );
        }
    }
}

/// One leaf on the surface `f` at (u, v), `d` out, its tip turned `turn`
/// from straight up, tilted its own way.
#[allow(clippy::too_many_arguments)]
fn wall_leaf(k: &mut Kit, f: &Fr, r: &mut Rng, at: P2, d: f32, turn: f32, size: f32, both: bool) {
    let (ca, sa) = (turn.cos(), turn.sin());
    let ex = f.dir(ca, sa);
    let ey = f.dir(-sa, ca);
    let n = normalize(add(
        f.n,
        add(mul(ex, r.r(-0.4, 0.4)), mul(ey, r.r(-0.45, 0.2))),
    ));
    let ex = normalize(sub(ex, mul(n, dot(ex, n))));
    let ey = cross(n, ex);
    let tone = IVY + usize::from(r.chance(0.32));
    leaf(k, f.at(at[0], at[1], d), ex, ey, size, tone, both);
}

/// A hanging cluster of ivy on the surface `f`: `count` big lobed leaves
/// lapping one over the next like tiles, tips down, from `top` (u, v) down
/// by `h`, `w` across at its widest, on a few stems.
#[allow(clippy::too_many_arguments)]
fn clump(k: &mut Kit, f: &Fr, top: P2, w: f32, h: f32, count: u32, d: f32, seed: u32) {
    let count = (count as f32 * k.ivy).round() as u32;
    if count == 0 {
        return;
    }
    let mut r = Rng::new(seed);
    // The cluster's half width down its length: full soon under its top,
    // drawn out to a tail; it sways as it hangs.
    let half = |t: f32| w * 0.5 * (0.3 + 0.7 * (PI * (t * 1.3).min(1.0)).sin()) * (1.0 - 0.55 * t);
    let sway = |t: f32| (t * 2.6 + seed as f32).sin() * w * 0.16 * t;
    for s in 0..3 {
        let x = (s as f32 - 1.0) * w * 0.22;
        let pts: Vec<P2> = (0..=4)
            .map(|i| {
                let t = i as f32 / 4.0 * (0.95 - 0.2 * (s as f32 - 1.0).abs());
                [top[0] + x * (1.0 - t) + sway(t), top[1] - t * h]
            })
            .collect();
        strip(k.b(IVY + 1), f, &pts, 0.03, [d - 0.02, d]);
    }
    // From the tail up, so each leaf laps the one below it.
    for i in (0..count).rev() {
        let t = (i as f32 + r.f()) / count as f32;
        let at = [
            top[0] + sway(t) + r.r(-1.0, 1.0) * half(t),
            top[1] - t * h + r.r(-0.06, 0.06),
        ];
        let (turn, sz) = (PI + r.r(-0.55, 0.55), lerp(0.42, 0.24, t) * r.r(0.85, 1.2));
        let out = d + 0.03 + (1.0 - t) * 0.16 + r.f() * 0.03;
        wall_leaf(k, f, &mut r, at, out, turn, sz, false);
    }
}

/// A tuft of leafy plants standing in a trough: `count` leaves fanning up
/// and out from the line `a`..`c` (x), at `z`, from the height `y`.
fn tuft(k: &mut Kit, x: P2, y: f32, z: f32, count: u32, seed: u32) {
    let count = (count as f32 * k.ivy.max(0.5)).round() as u32;
    let mut r = Rng::new(seed);
    for i in 0..count {
        let t = (i as f32 + r.f()) / count.max(1) as f32;
        // Out to the sides at the ends, up in the middle, forward a little.
        let side = (t - 0.5) * 2.0 + r.r(-0.3, 0.3);
        let fwd = r.r(-0.2, 0.75);
        let ey = normalize([side * 0.75, 1.0, fwd]);
        let ex = normalize(cross(ey, [0.0, 0.2, 1.0]));
        let ex = if dot(ex, ex) > 0.5 { ex } else { X };
        let sz = r.r(0.26, 0.4);
        let c = [
            lerp(x[0], x[1], 0.12 + 0.76 * t),
            y + sz * r.r(0.25, 0.6),
            z + r.r(-0.1, 0.1) + fwd * 0.12,
        ];
        let tone = IVY + usize::from(r.chance(0.35));
        leaf(k, c, ex, ey, sz, tone, true);
    }
}

/// A stepped buttress standing out of the wall `f` over `u`: a base course,
/// a stage up to each of `tops` with a weathered set-off between them, and
/// on top a pinnacle (or a last weathering dying into the wall).
fn pier(k: &mut Kit, f: &Fr, u: P2, depth: f32, tops: &[f32], pin: bool, seed: u32) {
    let (mut a, mut c, mut d) = (u[0], u[1], depth);
    let ring = |aa: f32, cc: f32, dd: f32, y: f32| {
        [
            f.at(aa, y, 0.0),
            f.at(cc, y, 0.0),
            f.at(cc, y, dd),
            f.at(aa, y, dd),
        ]
    };
    // The base course, standing a little further out under a chamfer.
    block(
        k,
        f,
        [a - 0.08, c + 0.08],
        [0.0, 0.56],
        d + 0.09,
        &BUTT,
        seed ^ 0x99,
    );
    prism(
        k.b(DR),
        &ring(a - 0.09, c + 0.09, d + 0.16, 0.56),
        &ring(a - 0.02, c + 0.02, d + 0.07, 0.74),
    );
    let mut y0 = 0.72;
    let last = tops.len().saturating_sub(1);
    for (i, &y1) in tops.iter().enumerate() {
        block(k, f, [a, c], [y0, y1], d, &BUTT, seed ^ (i as u32 * 31 + 3));
        if i < last {
            let (na, nc, nd) = (a + 0.06, c - 0.06, d - 0.14);
            prism(
                k.b(DR + 1),
                &ring(a - 0.06, c + 0.06, d + 0.11, y1),
                &ring(na, nc, nd + 0.05, y1 + 0.36),
            );
            if k.fine {
                flat(
                    k.b(HI),
                    &f.out(d + 0.11),
                    &rect([a - 0.03, c - (c - a) * 0.25], [y1 + 0.005, y1 + 0.03]),
                    0.003,
                );
            }
            y0 = y1 + 0.32;
            (a, c, d) = (na, nc, nd);
        } else if pin {
            prism(
                k.b(DR + 1),
                &ring(a - 0.06, c + 0.06, d + 0.11, y1),
                &ring(a - 0.06, c + 0.06, d + 0.11, y1 + 0.1),
            );
            let m = f.at((a + c) * 0.5, y1 + 0.1, d * 0.5);
            pinnacle(k, m, (c - a).min(d) * 0.62);
        } else {
            prism(
                k.b(DR + 1),
                &ring(a - 0.06, c + 0.06, d + 0.11, y1),
                &ring(a - 0.02, c + 0.02, 0.03, y1 + 0.7),
            );
        }
    }
}

// ---- courses, balconies, lean-to roofs and dormers -----------------------------

/// Where the main range stands: its left end, its front and back walls, its
/// roof's half span, eaves and ridge.
#[derive(Clone, Copy)]
struct Plan {
    x0: f32,
    zf: f32,
    zb: f32,
    half: f32,
    eave: f32,
    apex: f32,
}

impl Plan {
    /// The main roof's height over `z`.
    fn slope(&self, z: f32) -> f32 {
        self.eave + (self.half - z.abs()) * RS
    }

    /// Where the main roof's front slope stands at the height `y`.
    fn z_at(&self, y: f32) -> f32 {
        self.half - (y - self.eave) / RS
    }
}

/// A moulded string course along the wall `f` over `u` at `y`.
fn string_course(k: &mut Kit, f: &Fr, u: P2, y: f32) {
    dprism(
        k.b(DR + 1),
        f,
        &[
            [0.0, y - 0.09],
            [0.1, y - 0.09],
            [0.17, y + 0.02],
            [0.17, y + 0.09],
            [0.0, y + 0.16],
        ],
        u,
    );
    if k.fine {
        flat(
            k.b(HI),
            f,
            &rect([u[0] + 0.06, u[1] - 0.06], [y + 0.045, y + 0.075]),
            0.174,
        );
    }
}

/// The plinth along the wall `f` over `u`: big stones standing out under a
/// weathered course.
fn plinth(k: &mut Kit, f: &Fr, u: P2, seed: u32) {
    stonework(
        k,
        &f.out(0.14),
        u,
        [0.0, PLINTH - 0.16],
        &[],
        &[],
        None,
        &BASE,
        seed,
    );
    dprism(
        k.b(DR),
        f,
        &[
            [0.0, PLINTH - 0.16],
            [0.2, PLINTH - 0.16],
            [0.06, PLINTH],
            [0.0, PLINTH],
        ],
        u,
    );
}

/// A stone wall over `u` x `v` of `f` with its windows.
#[allow(clippy::too_many_arguments)]
fn wall(
    k: &mut Kit,
    f: &Fr,
    u: P2,
    v: P2,
    wins: &[Win],
    outline: Option<&[P2]>,
    st: &Stone,
    seed: u32,
) {
    let holes: Vec<[f32; 4]> = wins.iter().map(Win::hole).collect();
    stonework(k, f, u, v, &holes, &[], outline, st, seed);
    for (i, w) in wins.iter().enumerate() {
        window(k, f, w, st.proud, st.tones[1], seed ^ (0x51 + i as u32));
    }
}

/// A gable's outline over `u` of a wall: upright to `eave`, then up to the
/// point over its middle at the slope `s`.
fn gable(u: P2, eave: f32, s: f32) -> [P2; 5] {
    let m = (u[0] + u[1]) * 0.5;
    [
        [u[0], 0.0],
        [u[1], 0.0],
        [u[1], eave],
        [m, eave + (u[1] - u[0]) * 0.5 * s],
        [u[0], eave],
    ]
}

/// Blind tracery in a gable's head on the wall `f`, under its `apex` (u, v)
/// where the rakes fall at the slope `s`, filling `h` down from it: a mould
/// inside each rake, a blind trefoil, and a blind pointed panel either side
/// under it where there is room. `d`: how far out the wall's face stands.
fn gable_tracery(k: &mut Kit, f: &Fr, apex: P2, s: f32, h: f32, d: f32) {
    let inset = 0.3;
    let foot = h / s - inset;
    if foot < 0.35 {
        return;
    }
    for sg in [-1.0f32, 1.0] {
        stroke(
            k.b(DR + 1),
            f,
            [apex[0] + sg * foot, apex[1] - h],
            [apex[0], apex[1] - inset * s],
            0.075,
            d + 0.012,
        );
    }
    let yc = apex[1] - h * 0.55;
    let r = (h * 0.55 / s - inset - 0.14).min(0.46);
    if r > 0.14 {
        foil(k, f, [apex[0], yc], r, 3, [DR + 1, INK], d + 0.012);
    }
    // The side panels: pointed, a pale frame round an ink ground.
    let (hw, px) = ((foot * 0.2).min(0.2), foot * 0.6);
    let (sill, spring) = (apex[1] - h + 0.14, apex[1] - h + 0.14 + hw * 2.2);
    let top = spring + arch_rise(hw + 0.05);
    if hw > 0.09 && top < apex[1] - (px + hw + 0.05 + inset) * s {
        for sg in [-1.0f32, 1.0] {
            let cx = apex[0] + sg * px;
            for (grow, tone, out) in [(0.05, DR + 1, 0.012), (0.0, INK, 0.015)] {
                let mut p = vec![[cx - hw - grow, sill - grow], [cx + hw + grow, sill - grow]];
                p.extend(arch(cx, spring, hw + grow, 3).iter().rev());
                flat(k.b(tone), f, &p, d + out);
            }
        }
    }
}

/// A shaft's capital on the surface `f` over `x`: a necking, a bell
/// splaying up from the shaft's width `w` at `y`, and an abacus, `h` high
/// in all. `d`: the shaft's back and front.
fn capital(k: &mut Kit, f: &Fr, x: f32, w: f32, y: f32, h: f32, d: P2) {
    let ring = |hw: f32, yy: f32, out: f32| {
        [
            f.at(x - hw, yy, d[0]),
            f.at(x + hw, yy, d[0]),
            f.at(x + hw, yy, d[1] + out),
            f.at(x - hw, yy, d[1] + out),
        ]
    };
    let hw = w * 0.5;
    prism(
        k.b(DR + 1),
        &ring(hw + 0.03, y - 0.05, 0.03),
        &ring(hw + 0.03, y, 0.03),
    );
    prism(
        k.b(DR),
        &ring(hw, y, 0.0),
        &ring(hw + 0.08, y + h * 0.62, 0.08),
    );
    prism(
        k.b(DR + 1),
        &ring(hw + 0.11, y + h * 0.62, 0.11),
        &ring(hw + 0.11, y + h, 0.11),
    );
}

/// A shaft's base on the surface `f` over `x`: a block and a spreading
/// roll on it, `h` high in all, from `y`. `d`: the shaft's back and front.
fn shaft_base(k: &mut Kit, f: &Fr, x: f32, w: f32, y: f32, h: f32, d: P2) {
    let ring = |hw: f32, yy: f32, out: f32| {
        [
            f.at(x - hw, yy, d[0]),
            f.at(x + hw, yy, d[0]),
            f.at(x + hw, yy, d[1] + out),
            f.at(x - hw, yy, d[1] + out),
        ]
    };
    let hw = w * 0.5;
    prism(
        k.b(DR + 1),
        &ring(hw + 0.1, y, 0.1),
        &ring(hw + 0.1, y + h * 0.5, 0.1),
    );
    prism(
        k.b(DR),
        &ring(hw + 0.07, y + h * 0.5, 0.07),
        &ring(hw, y + h, 0.0),
    );
}

/// A small stone bud (a crocket, a post's cap) round `c`.
fn bud(m: &mut MeshBuilder, c: V3, r: f32) {
    let ring = ngon(c, r, 4, PI * 0.25);
    prism(m, &ring, &[[c[0], c[1] + r * 1.5, c[2]]; 4]);
    prism(m, &ring, &[[c[0], c[1] - r * 0.8, c[2]]; 4]);
}

/// A balustrade over `u` of the surface `f` standing on `y`: a bottom and a
/// top rail, posts, and little pointed openings between them.
fn balustrade(k: &mut Kit, f: &Fr, u: P2, y: f32, h: f32) {
    let w = u[1] - u[0];
    if w < 0.2 {
        return;
    }
    let n = (w / 0.36).round().max(1.0) as u32;
    let pw = w / n as f32;
    flat(k.b(INK), f, &rect(u, [y, y + h]), -0.05);
    fbox(k.b(DR), f, u, [y, y + 0.1], [-0.1, 0.02]);
    fbox(
        k.b(DR + 1),
        f,
        [u[0] - 0.03, u[1] + 0.03],
        [y + h - 0.12, y + h],
        [-0.13, 0.05],
    );
    let top = y + h - 0.12;
    for i in 0..n {
        let cx = u[0] + (i as f32 + 0.5) * pw;
        let hw = pw * 0.5 - 0.045;
        let sp = top - 0.05 - arch_rise(hw);
        let a = arch(cx, sp, hw, 2);
        // The stone left round each pointed opening.
        flat(
            k.b(DR),
            f,
            &[
                [cx - pw * 0.5, top],
                [cx - pw * 0.5, sp],
                a[0],
                a[1],
                a[2],
                [cx, top],
            ],
            -0.012,
        );
        flat(
            k.b(DR),
            f,
            &[
                [cx + pw * 0.5, top],
                [cx, top],
                a[2],
                a[3],
                a[4],
                [cx + pw * 0.5, sp],
            ],
            -0.012,
        );
    }
    for i in 0..=n {
        let x = u[0] + i as f32 * pw;
        fbox(
            k.b(DR),
            f,
            [x - 0.04, x + 0.04],
            [y + 0.1, top],
            [-0.05, 0.0],
        );
    }
    if k.fine {
        flat(
            k.b(HI),
            f,
            &rect([u[0] + 0.03, u[1] - w * 0.2], [y + h - 0.05, y + h - 0.025]),
            0.053,
        );
    }
}

/// A balcony on the wall `f`: a slab on corbels over `u` at `y`, standing
/// `d` out, a balustrade round its three free sides and posts at its corners.
fn balcony(k: &mut Kit, f: &Fr, u: P2, y: f32, d: f32) {
    fbox(
        k.b(DR + 1),
        f,
        [u[0] - 0.06, u[1] + 0.06],
        [y - 0.13, y],
        [0.0, d + 0.06],
    );
    fbox(k.b(DR), f, u, [y - 0.3, y - 0.13], [0.0, d]);
    let n = if u[1] - u[0] > 2.6 { 4 } else { 2 };
    for i in 0..n {
        let x = lerp(u[0] + 0.18, u[1] - 0.18, i as f32 / (n - 1) as f32);
        dprism(
            k.b(DR),
            f,
            &[
                [0.0, y - 0.3],
                [d - 0.1, y - 0.3],
                [d - 0.18, y - 0.5],
                [0.1, y - 0.98],
                [0.0, y - 0.98],
            ],
            [x - 0.11, x + 0.11],
        );
        if k.fine {
            flat(
                k.b(HI),
                &Fr::wall(f.at(x - 0.11, 0.0, 0.0), f.n),
                &rect([0.12, d - 0.2], [y - 0.36, y - 0.335]),
                0.002,
            );
        }
    }
    let h = 0.92;
    balustrade(k, &f.out(d), u, y, h);
    balustrade(k, &Fr::wall(f.at(u[0], 0.0, 0.0), f.n), [0.0, d], y, h);
    balustrade(
        k,
        &Fr::wall(f.at(u[1], 0.0, d), mul(f.n, -1.0)),
        [0.0, d],
        y,
        h,
    );
    for x in [u[0], u[1]] {
        let c = f.at(x, y, d);
        wbox(
            k.b(DR + 1),
            [c[0] - 0.085, c[0] + 0.085],
            [y, y + h + 0.1],
            [c[2] - 0.085, c[2] + 0.085],
        );
        bud(k.b(DR), [c[0], y + h + 0.16, c[2]], 0.09);
    }
}

/// A slated lean-to on the wall `f` over `u`: from `top` on the wall out by
/// `out` and down by `drop`, a board under its foot, its ends closed.
fn lean(k: &mut Kit, f: &Fr, u: P2, top: f32, out: f32, drop: f32, seed: u32) {
    let v = normalize(add(mul(f.n, -out), [0.0, drop, 0.0]));
    slates(
        k,
        &Fr::new(f.at(u[0], top - drop, out), f.u, v),
        u[1] - u[0],
        out.hypot(drop),
        seed,
    );
    let foot = top - drop;
    fbox(
        k.b(TI),
        f,
        u,
        [foot - 0.2, foot - 0.05],
        [out - 0.34, out - 0.05],
    );
    for (x, n) in [(u[0], mul(f.u, -1.0)), (u[1], f.u)] {
        face(
            k.b(TI + 1),
            &[
                f.at(x, top, 0.0),
                f.at(x, foot - 0.07, 0.0),
                f.at(x, foot - 0.07, out),
            ],
            n,
        );
    }
    // Brackets carrying its foot.
    let n = ((u[1] - u[0]) / 1.9).round().max(1.0) as u32;
    for i in 0..=n {
        let x = lerp(u[0] + 0.1, u[1] - 0.1, i as f32 / n as f32);
        dprism(
            k.b(TI + 1),
            f,
            &[
                [0.0, foot - 0.2],
                [out - 0.3, foot - 0.2],
                [0.0, foot - 0.2 - (out - 0.3) * 0.8],
            ],
            [x - 0.06, x + 0.06],
        );
    }
}

/// A gabled, timber-framed dormer on the main roof's front slope over `cx`:
/// its face a little behind the wall, a two-light window, a slated roof
/// running back into the slope, a finial.
fn dormer(k: &mut Kit, pl: &Plan, cx: f32, seed: u32) {
    let hw = 0.82;
    let zd = pl.zf - 0.35;
    let y0 = pl.slope(zd) - 0.12;
    let (ye, ya) = (y0 + 1.5, y0 + 1.5 + hw * 1.4);
    let f = Fr::wall([cx - hw, 0.0, zd], X);
    let win = Win {
        cx: hw,
        sill: y0 + 0.36,
        hw: 0.3,
        spring: y0 + 1.02,
        lights: 2,
    };
    let hole = win.hole();
    let mut g = gable([0.0, 2.0 * hw], ye, 1.4);
    g[0][1] = y0;
    g[1][1] = y0;
    framed(
        k,
        &f,
        [0.0, 2.0 * hw],
        [y0, ya],
        Some(&g),
        &[hole],
        &[0.08, 2.0 * hw - 0.08],
        &[y0 + 0.1, ye],
        &[],
        seed,
    );
    flat(
        k.b(PL + 1),
        &f,
        &rect([hole[0], hole[2]], [hole[1], hole[3]]),
        0.001,
    );
    window(k, &f, &win, 0.07, TI, seed ^ 0x3);
    // The cheeks, down to the slope.
    let zc = pl.z_at(ye);
    for (x, n) in [(cx - hw, NX), (cx + hw, X)] {
        face(k.b(TI + 1), &[[x, y0, zd], [x, ye, zd], [x, ye, zc]], n);
    }
    roof(
        k,
        &Roof {
            at: Loc {
                o: [cx, 0.0, 0.0],
                ax: X,
                az: Z,
            },
            half: hw + 0.2,
            eave: ye - 0.28,
            apex: ya,
            z: [(pl.z_at(ya) - 0.1).max(0.1), zd + 0.24],
            flare: 0.0,
            ends: [false, true],
            crest: false,
            stone: false,
            tuck: 0.0,
            fin: 0.42,
        },
        seed ^ 0x5,
    );
}

/// A stone trough of plants standing on the ground over `x` x `z`.
fn planter(k: &mut Kit, x: P2, z: P2, h: f32, seed: u32) {
    tower(k, x, z, [0.0, h], &BASE, seed);
    wbox(
        k.b(DR),
        [x[0] - 0.05, x[1] + 0.05],
        [h, h + 0.1],
        [z[0] - 0.05, z[1] + 0.05],
    );
    face(
        k.b(INK),
        &[
            [x[0], h + 0.102, z[0]],
            [x[1], h + 0.102, z[0]],
            [x[1], h + 0.102, z[1]],
            [x[0], h + 0.102, z[1]],
        ],
        UP,
    );
    let zm = (z[0] + z[1]) * 0.5;
    let n = ((x[1] - x[0]) * 9.0).round() as u32;
    tuft(k, x, h + 0.1, zm, n, seed ^ 0x7);
    tuft(
        k,
        [x[0] + 0.1, x[1] - 0.1],
        h + 0.1,
        zm + 0.12,
        n / 2,
        seed ^ 0x9,
    );
}

/// Stone steps `n` risers high over `x`, rising towards -z to `z_top`: each
/// a row of blocks.
fn steps(k: &mut Kit, x: P2, z_top: f32, n: u32, seed: u32) {
    let mut r = Rng::new(seed);
    for i in 0..n {
        let (y0, y1) = (i as f32 * RISE, (i + 1) as f32 * RISE);
        let z1 = z_top + GOING * (n - i) as f32;
        wbox(
            k.b(INK),
            [x[0] + 0.02, x[1] - 0.02],
            [(y0 - 0.02).max(0.0), y1 - 0.02],
            [z_top - 0.05, z1 - 0.02],
        );
        let mut a = x[0];
        while a < x[1] - 0.01 {
            let mut c = a + r.r(0.7, 1.15);
            if x[1] - c < 0.4 {
                c = x[1];
            }
            let tone = [PV, PV + 1, PV + 1, PV + 2][r.pick(4)];
            let tone = k.lit([(a + c) * 0.5, y1, z1 - GOING * 0.5], UP, tone);
            let lift = r.r(-0.012, 0.006);
            wbox(
                k.b(tone),
                [a + 0.018, c - 0.018],
                [y0 + 0.01, y1 + lift],
                [z1 - GOING - 0.05, z1],
            );
            if k.fine && r.chance(0.6) {
                flat(
                    k.b(HI),
                    &Fr::wall([a, 0.0, z1], X),
                    &rect(
                        [0.05, (c - a) * r.r(0.5, 0.9)],
                        [y1 + lift - 0.035, y1 + lift - 0.012],
                    ),
                    0.003,
                );
            }
            a = c;
        }
    }
}

/// A boarded door in the wall `f`: a pointed head of wedge stones over
/// planks on strap hinges.
fn door(k: &mut Kit, f: &Fr, cx: f32, y0: f32, hw: f32, spring: f32, seed: u32) {
    let mut r = Rng::new(seed);
    let (inner, outer) = (arch(cx, spring, hw, 5), arch(cx, spring, hw + 0.14, 5));
    let mut leaf = vec![[cx - hw, y0], [cx + hw, y0]];
    leaf.extend(inner.iter().rev());
    flat(k.b(INK), f, &leaf, 0.01);
    let planks = 5;
    let pw = 2.0 * hw / planks as f32;
    for i in 0..planks {
        let poly = clip_to(
            &rect(
                [
                    cx - hw + i as f32 * pw + 0.012,
                    cx - hw + (i + 1) as f32 * pw - 0.012,
                ],
                [y0 + 0.02, spring + arch_rise(hw)],
            ),
            &leaf,
        );
        if poly.len() >= 3 {
            flat(k.b(TI + (i + r.pick(2)) % 2), f, &poly, 0.03);
        }
    }
    for y in [y0 + 0.45, spring - 0.25] {
        fbox(
            k.b(IRON),
            f,
            [cx - hw + 0.03, cx + hw * 0.5],
            [y - 0.035, y + 0.035],
            [0.03, 0.045],
        );
    }
    arch_band(k, f, &inner, &outer, [0.0, 0.12], [DR, DR + 1]);
    for s in [-1.0f32, 1.0] {
        let (a, c) = (cx + s * hw, cx + s * (hw + 0.14));
        fbox(k.b(DR), f, [a.min(c), a.max(c)], [y0, spring], [0.0, 0.12]);
    }
}

// ---- the entrance bay ----------------------------------------------------------

/// How far the portal stands out of the bay's front.
const PD: f32 = 0.55;

/// The portal on the wall `f` round `pc`: three stepped orders on shafts,
/// the boarded door under a traceried glass head, and a gablet with a
/// trefoil, copings, crockets and a finial.
fn portal(k: &mut Kit, f: &Fr, pc: f32, seed: u32) {
    let rr = [1.0f32, 1.22, 1.46, 1.74];
    let sp = FLOOR + 2.1;
    let n = 8;
    let rings: Vec<Vec<P2>> = rr.iter().map(|r| arch(pc, sp, *r, n)).collect();
    let pf = f.out(PD);
    let deps: [P2; 3] = [[-1.0, -0.64], [-0.64, -0.3], [-PD, 0.0]];
    for s in [-1.0f32, 1.0] {
        for (i, d) in deps.iter().enumerate() {
            let (a, c) = (pc + s * rr[i], pc + s * rr[i + 1]);
            let u = [a.min(c), a.max(c)];
            // The jamb, in the lantern's light; a shaft on a base under
            // a capital before it.
            let x = (a + c) * 0.5;
            let jamb = k.lit(pf.at(x, 2.4, d[1]), pf.n, ST + 2);
            fbox(k.b(jamb), &pf, u, [0.0, sp], *d);
            let shaft = k.lit(pf.at(x, 2.4, d[1] + 0.07), pf.n, DR);
            bar(
                k.b(shaft),
                &pf,
                [x, FLOOR + 0.3],
                [x, sp - 0.26],
                0.13,
                [d[1], d[1] + 0.07],
            );
            capital(k, &pf, x, 0.13, sp - 0.26, 0.26, [d[1] - 0.06, d[1] + 0.07]);
            shaft_base(k, &pf, x, 0.13, FLOOR, 0.3, [d[1] - 0.06, d[1] + 0.07]);
            if k.fine {
                stroke(
                    k.b(HI),
                    &pf,
                    [x - 0.04, FLOOR + 0.5],
                    [x - 0.04, sp - 0.5],
                    0.022,
                    d[1] + 0.073,
                );
            }
        }
    }
    arch_band(k, &pf, &rings[0], &rings[1], deps[0], [DR + 1, DR]);
    arch_band(k, &pf, &rings[1], &rings[2], deps[1], [DR, DR + 1]);
    arch_band(k, &pf, &rings[2], &rings[3], [-0.3, 0.0], [DR + 1, DR]);
    // The door: planks on strap hinges, a transom, the glass head.
    let dd = -1.0;
    let top = sp + arch_rise(rr[1]);
    flat(
        k.b(INK),
        &pf,
        &rect([pc - rr[1], pc + rr[1]], [0.0, top]),
        dd - 0.012,
    );
    let mut r = Rng::new(seed);
    let planks = 8;
    let pw = 2.0 * rr[0] / planks as f32;
    for i in 0..planks {
        let a = pc - rr[0] + i as f32 * pw;
        fbox(
            k.b(TI + (i + r.pick(2)) % 2),
            &pf,
            [a + 0.012, a + pw - 0.012],
            [FLOOR + 0.02, sp - 0.02],
            [dd, dd + 0.05],
        );
    }
    for s in [-1.0f32, 1.0] {
        for y in [FLOOR + 0.5, FLOOR + 1.6] {
            let (a, c) = (pc + s * (rr[0] - 0.03), pc + s * 0.3);
            fbox(
                k.b(IRON),
                &pf,
                [a.min(c), a.max(c)],
                [y - 0.04, y + 0.04],
                [dd + 0.05, dd + 0.065],
            );
        }
        fbox(
            k.b(IRON),
            &pf,
            [pc + s * 0.12 - 0.04, pc + s * 0.12 + 0.04],
            [FLOOR + 1.0, FLOOR + 1.16],
            [dd + 0.05, dd + 0.08],
        );
    }
    fbox(
        k.b(DR),
        &pf,
        [pc - rr[0], pc + rr[0]],
        [sp - 0.02, sp + 0.1],
        [dd, dd + 0.1],
    );
    let mut glass = vec![[pc - rr[0], sp + 0.1], [pc + rr[0], sp + 0.1]];
    glass.extend(rings[0].iter().rev().filter(|p| p[1] > sp + 0.1));
    flat(k.b(GLASS_DEEP), &pf, &glass, dd + 0.012);
    let rc = [pc, sp + 0.94];
    let td = [dd + 0.016, dd + 0.07];
    foil(k, &pf, rc, 0.36, 4, [DR, GLASS], dd + 0.05);
    for s in [-1.0f32, 1.0] {
        let cx = pc + s * rr[0] * 0.5;
        let mut pane = vec![[cx - 0.4, sp + 0.13], [cx + 0.4, sp + 0.13]];
        pane.extend(arch(cx, sp + 0.13, 0.4, 3).iter().rev());
        flat(k.b(GLASS), &pf, &pane, dd + 0.016);
        strip(k.b(DR), &pf, &arch(cx, sp + 0.1, 0.46, 4), 0.06, td);
    }
    bar(k.b(DR), &pf, [pc, sp + 0.1], [pc, sp + 0.56], 0.06, td);
    // The gablet: its face between the arch and the raking copings.
    let (gy0, apex, gw) = (sp - 0.1, sp + 4.45, rr[3] + 0.3);
    let rake = |y: f32| gw * (apex - y) / (apex - gy0);
    for s in [0usize, 1] {
        let side: Vec<P2> = if s == 0 {
            rings[3][..=n].to_vec()
        } else {
            rings[3][n..].iter().rev().copied().collect()
        };
        let sg = if s == 0 { -1.0 } else { 1.0 };
        for i in 0..side.len() - 1 {
            let (p, q) = (side[i], side[i + 1]);
            let (xp, xq) = (
                pc + sg * rake(p[1]).max((p[0] - pc).abs() + 0.02),
                pc + sg * rake(q[1]).max((q[0] - pc).abs() + 0.02),
            );
            let quad = [p, q, [xq, q[1]], [xp, p[1]]];
            let c = centre(&quad);
            let poly = quad.map(|v| [lerp(v[0], c[0], 0.03), lerp(v[1], c[1], 0.03)]);
            slab(k.b(ST + 1 + r.pick(2)), &pf, &poly, [-PD, -0.035]);
        }
    }
    let ay = rings[3][n][1];
    let kite = [
        [pc, ay + 0.01],
        [pc + rake(ay), ay],
        [pc, apex - 0.05],
        [pc - rake(ay), ay],
    ];
    slab(k.b(ST + 2), &pf, &kite, [-PD, -0.035]);
    let tc = [pc, ay + 0.5];
    foil(k, &pf, tc, 0.3, 3, [DR + 1, INK], -0.03);
    for s in [-1.0f32, 1.0] {
        bar(
            k.b(DR),
            &pf,
            [pc + s * (gw + 0.07), gy0 - 0.04],
            [pc + s * 0.02, apex + 0.05],
            0.19,
            [-0.42, 0.07],
        );
        fbox(
            k.b(DR + 1),
            &pf,
            [pc + s * gw - 0.17, pc + s * gw + 0.17],
            [gy0 - 0.22, gy0 + 0.06],
            [-0.42, 0.1],
        );
        if k.fine {
            stroke(
                k.b(HI),
                &pf,
                [pc + s * (gw - 0.1), gy0 + 0.3],
                [pc + s * 0.34, apex - 0.6],
                0.03,
                0.073,
            );
        }
        for i in 1..6 {
            let t = i as f32 / 6.0;
            bud(
                k.b(DR + 1),
                pf.at(
                    pc + s * lerp(gw + 0.14, 0.1, t),
                    lerp(gy0, apex, t) + 0.05,
                    -0.17,
                ),
                0.075,
            );
        }
    }
    turned(
        k.b(DR + 1),
        pf.at(pc, apex - 0.02, -0.17),
        &[
            [0.0, 0.08],
            [0.08, 0.12],
            [0.16, 0.05],
            [0.5, 0.05],
            [0.58, 0.13],
            [0.68, 0.09],
            [0.76, 0.035],
            [1.5, 0.0],
        ],
        4,
        PI * 0.25,
        1.0,
    );
}

/// The entrance bay: its gabled front between two buttresses, the portal,
/// its steps between lantern pedestals, the balcony, the great window, its
/// sides and its roof.
fn entrance(k: &mut Kit, pl: &Plan, seed: u32) {
    let w = CX1 - CX0;
    let zc = pl.zf + CD;
    let pc = w * 0.5;
    let front = Fr::wall([CX0, 0.0, zc], X);
    let g = gable([0.0, w], CE, CS);
    let apex = g[3][1];
    let great = Win {
        cx: pc,
        sill: 8.75,
        hw: 1.12,
        spring: 10.85,
        lights: 3,
    };
    let sp = FLOOR + 2.1;
    let holes = [[pc - 2.2, 0.0, pc + 2.2, sp + 3.2], great.hole()];
    k.shade = vec![[0.0, w, S2 - 1.1, S2 - 0.28]];
    stonework(
        k,
        &front,
        [0.0, w],
        [0.0, apex],
        &holes,
        &[[pc - 1.46, 0.0, pc + 1.46, sp + arch_rise(1.46)]],
        Some(&g),
        &ASHLAR,
        seed,
    );
    // Round the portal, where the wall's stones stop short.
    for s in [-1.0f32, 1.0] {
        let (a, c) = (pc + s * 1.74, pc + s * 2.2);
        stonework(
            k,
            &front,
            [a.min(c), a.max(c)],
            [0.0, sp],
            &[],
            &[],
            None,
            &ASHLAR,
            seed ^ 0x21,
        );
    }
    let (gy0, gtop) = (sp - 0.1, sp + 4.45);
    stonework(
        k,
        &front,
        [pc - 2.2, pc],
        [gy0, sp + 3.2],
        &[],
        &[],
        Some(&[
            [pc - 2.2, gy0],
            [pc - 2.04, gy0],
            [pc, gtop],
            [pc - 2.2, gtop],
        ]),
        &ASHLAR,
        seed ^ 0x2e,
    );
    stonework(
        k,
        &front,
        [pc, pc + 2.2],
        [gy0, sp + 3.2],
        &[],
        &[],
        Some(&[
            [pc + 2.04, gy0],
            [pc + 2.2, gy0],
            [pc + 2.2, gtop],
            [pc, gtop],
        ]),
        &ASHLAR,
        seed ^ 0x2f,
    );
    k.shade.clear();
    portal(k, &front, pc, seed ^ 0x22);
    window(
        k,
        &front,
        &great,
        ASHLAR.proud,
        ASHLAR.tones[1],
        seed ^ 0x23,
    );
    // Blind tracery in the gable's head.
    gable_tracery(
        k,
        &front,
        [pc, apex - 0.25],
        CS,
        apex - 0.4 - great.hole()[3],
        ASHLAR.proud,
    );
    // The buttresses with their shields, the balcony between them.
    let tops = [1.5, 4.9, 8.6, 12.1];
    pier(k, &front, [-0.32, 0.74], 0.95, &tops, true, seed ^ 0x24);
    pier(
        k,
        &front,
        [w - 0.74, w + 0.32],
        0.95,
        &tops,
        true,
        seed ^ 0x25,
    );
    for x in [0.21, w - 0.21] {
        let d = 0.95 - 0.14 + BUTT.proud;
        slab(
            k.b(DR + 1),
            &front,
            &[
                [x - 0.2, 6.75],
                [x + 0.2, 6.75],
                [x + 0.2, 6.36],
                [x, 6.0],
                [x - 0.2, 6.36],
            ],
            [d, d + 0.05],
        );
        stroke(k.b(INK), &front, [x, 6.12], [x, 6.66], 0.03, d + 0.053);
        stroke(
            k.b(INK),
            &front,
            [x - 0.12, 6.5],
            [x + 0.12, 6.5],
            0.03,
            d + 0.053,
        );
    }
    balcony(k, &front, [0.84, w - 0.84], S2, 0.72);
    // The sides: stone where they show, and the cheeks over the main roof.
    let zs = pl.z_at(CE);
    let (len, hid) = (zc - zs, pl.zf - zs);
    let left = Fr::wall([CX0, 0.0, zs], Z);
    stonework(
        k,
        &left,
        [hid, len],
        [0.0, CE],
        &[],
        &[],
        None,
        &ASHLAR,
        seed ^ 0x26,
    );
    stonework(
        k,
        &left,
        [0.0, hid],
        [EV, CE],
        &[],
        &[],
        Some(&[[0.0, CE], [hid, EV], [hid, CE]]),
        &ASHLAR,
        seed ^ 0x27,
    );
    let right = Fr::wall([CX1, 0.0, zc], NZ);
    stonework(
        k,
        &right,
        [0.0, len - hid],
        [0.0, CE],
        &[],
        &[],
        None,
        &ASHLAR,
        seed ^ 0x28,
    );
    stonework(
        k,
        &right,
        [len - hid, len],
        [EV, CE],
        &[],
        &[],
        Some(&[[len - hid, EV], [len, CE], [len - hid, CE]]),
        &ASHLAR,
        seed ^ 0x29,
    );
    let rh = pc + 0.3;
    roof(
        k,
        &Roof {
            at: Loc {
                o: [CX0 + pc, 0.0, 0.0],
                ax: X,
                az: Z,
            },
            half: rh,
            eave: CE - 0.3 * CS,
            apex,
            z: [(pl.z_at(apex) - 0.1).max(0.1), zc + 0.42],
            flare: 0.0,
            ends: [false, true],
            crest: true,
            stone: true,
            tuck: 0.3,
            fin: 0.75,
        },
        seed ^ 0x2a,
    );
    // The steps and the landing, between two pedestals with lanterns.
    let z_top = zc + PD + 0.3;
    let cx = CX0 + pc;
    wbox(
        k.b(PV + 1),
        [cx - 1.74, cx + 1.74],
        [0.0, FLOOR],
        [zc - 0.5, z_top - 0.04],
    );
    steps(k, [cx - 2.05, cx + 2.05], z_top, 6, seed ^ 0x2b);
    for s in [-1.0f32, 1.0] {
        let px = cx + s * 2.55;
        let (x, z) = ([px - 0.46, px + 0.46], [zc + 0.95, zc + 1.87]);
        tower(
            k,
            x,
            z,
            [0.0, 1.9],
            &BUTT,
            seed ^ if s > 0.0 { 0x2c } else { 0x2d },
        );
        wbox(
            k.b(DR + 1),
            [x[0] - 0.07, x[1] + 0.07],
            [1.9, 2.06],
            [z[0] - 0.07, z[1] + 0.07],
        );
        let ring = |h: f32, y: f32| {
            [
                [px - h, y, z[0] + 0.46 - h],
                [px + h, y, z[0] + 0.46 - h],
                [px + h, y, z[0] + 0.46 + h],
                [px - h, y, z[0] + 0.46 + h],
            ]
        };
        prism(k.b(DR), &ring(0.46, 2.06), &ring(0.12, 2.34));
        let top = [px, 3.62, z[0] + 0.46];
        beam3(k.b(IRON), [px, 2.3, top[2]], [px, 2.58, top[2]], 0.07, 0.07);
        lantern(k, top, 1.45);
    }
}

// ---- the arcade ------------------------------------------------------------------

/// The arcade between the entrance bay and the right wing: a loggia of
/// three pointed arches on shafts, the gallery over it, its pent, the wall
/// behind with its door and windows, the timber storey and a dormer.
fn arcade(k: &mut Kit, pl: &Plan, seed: u32) {
    let aw = WX0 - CX1;
    let bw = aw / 3.0;
    let wf = Fr::wall([CX1, 0.0, pl.zf], X);
    let af = wf.out(AD);
    // The wall behind: a door in the right bay, windows, the timber storey.
    let low: Vec<Win> = (0..2)
        .map(|i| Win {
            cx: (i as f32 + 0.5) * bw,
            sill: 1.95,
            hw: 0.4,
            spring: 2.85,
            lights: 1,
        })
        .collect();
    let mid: Vec<Win> = (0..3)
        .map(|i| Win {
            cx: (i as f32 + 0.5) * bw,
            sill: 5.45,
            hw: 0.4,
            spring: 6.25,
            lights: 2,
        })
        .collect();
    let pent = 8.5;
    let dc = 2.5 * bw;
    let (dh, ds) = (0.5, AF + 1.75);
    let mut holes: Vec<[f32; 4]> = low.iter().chain(&mid).map(Win::hole).collect();
    holes.push([
        dc - dh - 0.16,
        AF,
        dc + dh + 0.16,
        ds + arch_rise(dh + 0.14) + 0.03,
    ]);
    // The loggia's own shade, the gallery's and the pent's.
    k.shade = vec![
        [0.0, aw, AF, S1 - 0.1],
        [0.0, aw, S1 + 0.1, S1 + 1.0],
        [0.0, aw, pent - 0.8, pent],
    ];
    stonework(
        k,
        &wf,
        [0.0, aw],
        [AF, pent],
        &holes,
        &[],
        None,
        &ASHLAR,
        seed,
    );
    k.shade.clear();
    for (i, w) in low.iter().chain(&mid).enumerate() {
        window(
            k,
            &wf,
            w,
            ASHLAR.proud,
            ASHLAR.tones[1],
            seed ^ (0x31 + i as u32),
        );
    }
    door(k, &wf, dc, AF, dh, ds, seed ^ 0x3a);
    let top: Vec<Win> = [0.27, 0.73]
        .iter()
        .map(|t| Win {
            cx: aw * t,
            sill: 9.3,
            hw: 0.36,
            spring: 10.05,
            lights: 2,
        })
        .collect();
    timber_storey(k, &wf, [0.0, aw], pent, &top, seed ^ 0x3b);
    // The floor, its low wall, and the steps to the door.
    wbox(
        k.b(PV + 1),
        [CX1, WX0],
        [0.0, AF],
        [pl.zf, pl.zf + AD + 0.1],
    );
    stonework(
        k,
        &af.out(0.1),
        [0.0, 2.0 * bw + 0.3],
        [0.0, AF - 0.01],
        &[],
        &[],
        None,
        &BASE,
        seed ^ 0x3c,
    );
    steps(
        k,
        [CX1 + 2.0 * bw + 0.3, WX0 - 0.3],
        pl.zf + AD + 0.1,
        3,
        seed ^ 0x3d,
    );
    // The arches on their shafts.
    let sp = AF + 2.2;
    let hw = bw * 0.5 - 0.15;
    let head = S1 - 0.1;
    for i in 0..=3 {
        let x = (i as f32 * bw).clamp(0.14, aw - 0.14);
        fbox(
            k.b(DR),
            &af,
            [x - 0.26, x + 0.26],
            [AF, AF + 0.26],
            [-0.44, 0.08],
        );
        shaft_base(k, &af, x, 0.24, AF + 0.26, 0.2, [-0.3, 0.0]);
        fbox(
            k.b(DR + 1),
            &af,
            [x - 0.12, x + 0.12],
            [AF + 0.46, sp - 0.3],
            [-0.3, 0.0],
        );
        capital(k, &af, x, 0.24, sp - 0.3, 0.3, [-0.3, 0.0]);
        if k.fine {
            stroke(
                k.b(HI),
                &af,
                [x - 0.07, AF + 0.6],
                [x - 0.07, sp - 0.4],
                0.025,
                0.003,
            );
        }
    }
    for i in 0..3 {
        let cx = (i as f32 + 0.5) * bw;
        let (inner, outer) = (arch(cx, sp, hw, 6), arch(cx, sp, hw + 0.15, 6));
        arch_band(k, &af, &inner, &outer, [-0.36, 0.0], [DR, DR + 1]);
        for s in [0usize, 1] {
            let x = if s == 0 { cx - bw * 0.5 } else { cx + bw * 0.5 };
            let mut fan = vec![[x, head], [x, sp]];
            let sd: Vec<P2> = if s == 0 {
                outer[..=6].to_vec()
            } else {
                outer[6..].iter().rev().copied().collect()
            };
            fan.extend(sd);
            fan.push([cx, head]);
            flat(k.b(ST + 1 + (i + s) % 2), &af, &fan, -0.02);
        }
    }
    // The gallery: its floor's edge, balustrade, posts and arched heads.
    fbox(k.b(DR + 1), &af, [0.0, aw], [head, S1 + 0.12], [-AD, 0.1]);
    let (gy, gt) = (S1 + 0.12, 7.0);
    for i in 0..3 {
        let (a, c) = (i as f32 * bw + 0.12, (i + 1) as f32 * bw - 0.12);
        balustrade(k, &af, [a, c], gy, 0.92);
        strip(
            k.b(DR),
            &af,
            &arch((a + c) * 0.5, gt - 0.75, (c - a) * 0.5, 3),
            0.09,
            [-0.12, 0.0],
        );
    }
    for i in 0..=3 {
        let x = (i as f32 * bw).clamp(0.12, aw - 0.12);
        fbox(k.b(DR), &af, [x - 0.1, x + 0.1], [gy, gt], [-0.2, 0.02]);
        capital(k, &af, x, 0.2, gt - 0.94, 0.18, [-0.2, 0.02]);
    }
    fbox(k.b(DR + 1), &af, [0.0, aw], [gt, gt + 0.24], [-0.26, 0.06]);
    lean(k, &wf, [0.0, aw], pent + 0.05, AD + 0.42, 1.28, seed ^ 0x3e);
    // A lantern hung by the door, plants at the low wall's foot.
    beam3(
        k.b(IRON),
        af.at(dc - 0.62, head, -0.7),
        af.at(dc - 0.62, head - 0.35, -0.7),
        0.03,
        0.03,
    );
    lantern(k, af.at(dc - 0.62, head - 0.33, -0.7), 1.0);
    planter(
        k,
        [CX1 + 0.5, CX1 + 1.7],
        [pl.zf + AD + 0.3, pl.zf + AD + 0.9],
        0.62,
        seed ^ 0x3f,
    );
    for (i, t) in [0.26f32, 0.74].into_iter().enumerate() {
        dormer(k, pl, CX1 + aw * t, seed ^ (0x40 + i as u32));
    }
}

/// A timber-framed storey over `u` of the wall `f` from `y` to the eaves,
/// with its windows.
fn timber_storey(k: &mut Kit, f: &Fr, u: P2, y: f32, wins: &[Win], seed: u32) {
    let holes: Vec<[f32; 4]> = wins.iter().map(Win::hole).collect();
    let n = ((u[1] - u[0]) / 1.25).round().max(2.0) as u32;
    let posts: Vec<f32> = (0..=n)
        .map(|i| lerp(u[0] + 0.1, u[1] - 0.1, i as f32 / n as f32))
        .collect();
    // A brace in every panel clear of the windows, leaning each way in turn.
    let mut braces = Vec::new();
    for (i, p) in posts.windows(2).enumerate() {
        if holes.iter().any(|h| h[0] < p[1] && h[2] > p[0]) {
            continue;
        }
        let (a, c) = if i % 2 == 0 {
            (p[0] + 0.1, p[1] - 0.1)
        } else {
            (p[1] - 0.1, p[0] + 0.1)
        };
        braces.push([a, y + 0.25, c, EV - 0.25]);
    }
    framed(
        k,
        f,
        u,
        [y, EV],
        None,
        &holes,
        &posts,
        &[y + 0.1, EV - 0.1],
        &braces,
        seed,
    );
    for (i, w) in wins.iter().enumerate() {
        let h = w.hole();
        flat(k.b(PL + 1), f, &rect([h[0], h[2]], [h[1], h[3]]), 0.001);
        window(k, f, w, 0.07, TI, seed ^ (0x61 + i as u32));
    }
}

// ---- the ranges --------------------------------------------------------------------

/// The buttresses' stages at a corner of the main range.
const STAGES: [f32; 4] = [1.6, 5.0, 8.4, 11.3];
/// The cross gable at the left of the front: its width, how far it stands
/// forward, its walls' top under its gable and the gable's slope.
const GW: f32 = 4.6;
const GD: f32 = 0.5;
const GE: f32 = 12.0;
const GS: f32 = 1.55;

/// The cross gable at the left of the front: a stone bay standing forward
/// between two buttresses, two storeys of windows under a great traceried
/// window and blind tracery in its gable, its roof running back into the
/// main one.
fn cross_gable(k: &mut Kit, pl: &Plan, seed: u32) {
    let zg = pl.zf + GD;
    let f = Fr::wall([pl.x0, 0.0, zg], X);
    let g = gable([0.0, GW], GE, GS);
    let apex = g[3][1];
    let c = GW * 0.5;
    let wins = [
        Win {
            cx: c,
            sill: 1.9,
            hw: 0.62,
            spring: 3.0,
            lights: 2,
        },
        Win {
            cx: c,
            sill: 5.3,
            hw: 0.62,
            spring: 6.45,
            lights: 2,
        },
        Win {
            cx: c,
            sill: 9.0,
            hw: 0.95,
            spring: 10.9,
            lights: 3,
        },
    ];
    plinth(k, &f, [0.8, GW - 0.5], seed ^ 0x1);
    // The string courses shade the stones under them.
    k.shade = vec![
        [0.0, GW, S1 - 0.5, S1 - 0.08],
        [0.0, GW, S2 - 0.5, S2 - 0.08],
    ];
    wall(
        k,
        &f,
        [0.0, GW],
        [PLINTH, apex],
        &wins,
        Some(&g),
        &ASHLAR,
        seed,
    );
    k.shade.clear();
    for y in [S1, S2] {
        string_course(k, &f, [0.9, GW - 0.55], y);
    }
    gable_tracery(
        k,
        &f,
        [c, apex - 0.25],
        GS,
        apex - 0.4 - wins[2].hole()[3],
        ASHLAR.proud,
    );
    pier(k, &f, [-0.12, 0.98], 1.0, &STAGES, true, seed ^ 0x2);
    pier(
        k,
        &f,
        [GW - 0.62, GW + 0.4],
        0.9,
        &[1.5, 4.9, 8.5, 11.6],
        true,
        seed ^ 0x3,
    );
    // Its sides: stone where they show, and the cheeks over the main roof.
    let zs = pl.z_at(GE);
    let (len, hid) = (zg - zs, pl.zf - zs);
    let left = Fr::wall([pl.x0, 0.0, zs], Z);
    stonework(
        k,
        &left,
        [hid, len],
        [0.0, GE],
        &[],
        &[],
        None,
        &ASHLAR,
        seed ^ 0x4,
    );
    stonework(
        k,
        &left,
        [0.0, hid],
        [EV, GE],
        &[],
        &[],
        Some(&[[0.0, GE], [hid, EV], [hid, GE]]),
        &ASHLAR,
        seed ^ 0x5,
    );
    let right = Fr::wall([pl.x0 + GW, 0.0, zg], NZ);
    stonework(
        k,
        &right,
        [0.0, len - hid],
        [0.0, GE],
        &[],
        &[],
        None,
        &ASHLAR,
        seed ^ 0x6,
    );
    stonework(
        k,
        &right,
        [len - hid, len],
        [EV, GE],
        &[],
        &[],
        Some(&[[len - hid, EV], [len, GE], [len - hid, GE]]),
        &ASHLAR,
        seed ^ 0x7,
    );
    roof(
        k,
        &Roof {
            at: Loc {
                o: [pl.x0 + c, 0.0, 0.0],
                ax: X,
                az: Z,
            },
            half: c + 0.12,
            eave: GE - 0.12 * GS,
            apex,
            z: [(pl.z_at(apex) - 0.1).max(0.1), zg + 0.36],
            flare: 0.0,
            ends: [false, true],
            crest: true,
            stone: true,
            tuck: 0.12,
            fin: 0.75,
        },
        seed ^ 0x8,
    );
}

/// The left range's front: the cross gable at its left (a front long
/// enough for one), then two stone storeys of windows and balconies, a
/// pent, the timber storey and a dormer over every bay.
fn left_range(k: &mut Kit, pl: &Plan, seed: u32) {
    let lw = CX0 - pl.x0;
    let f = Fr::wall([pl.x0, 0.0, pl.zf], X);
    let gw = if lw >= 8.4 { GW } else { 0.0 };
    // Where the bays start: clear of the cross gable's buttress, or of the
    // corner's.
    let m0 = if gw > 0.0 { gw + 0.6 } else { 1.2 };
    let n = ((lw - m0 - 0.2) / 3.8).round().max(1.0) as usize;
    let cols: Vec<f32> = (0..n)
        .map(|i| m0 + (lw - m0 - 0.2) * (i as f32 + 0.5) / n as f32)
        .collect();
    let pent = 8.55;
    let low = if gw > 0.0 { gw } else { 0.95 };
    let mut wins = Vec::new();
    // The pent and the balconies shade the stones under them.
    let mut shade = vec![[gw, lw, pent - 0.8, pent], [gw, lw, S1 - 0.45, S1 - 0.08]];
    for (i, &cx) in cols.iter().enumerate() {
        let bal = i % 2 == 0;
        wins.push(Win {
            cx,
            sill: if bal { 1.75 } else { 1.9 },
            hw: 0.5,
            spring: 2.95,
            lights: 2,
        });
        wins.push(Win {
            cx,
            sill: if bal { 4.75 } else { 5.3 },
            hw: 0.5,
            spring: 6.4,
            lights: 2,
        });
        if bal {
            for y in [1.52, S1 + 0.16] {
                shade.push([cx - 1.0, cx + 1.0, y - 1.1, y - 0.28]);
            }
        }
    }
    k.shade = shade;
    plinth(k, &f, [low.max(0.9), lw], seed ^ 0x1);
    wall(k, &f, [gw, lw], [PLINTH, pent], &wins, None, &ASHLAR, seed);
    k.shade.clear();
    string_course(k, &f, [low, lw], S1);
    for (i, &cx) in cols.iter().enumerate() {
        if i % 2 == 0 {
            balcony(k, &f, [cx - 0.95, cx + 0.95], 1.52, 0.7);
            balcony(k, &f, [cx - 0.95, cx + 0.95], S1 + 0.16, 0.7);
        }
    }
    lean(k, &f, [low, lw], pent + 0.05, 1.05, 0.85, seed ^ 0x2);
    let top: Vec<Win> = cols
        .iter()
        .map(|&cx| Win {
            cx,
            sill: 9.3,
            hw: 0.36,
            spring: 10.05,
            lights: 2,
        })
        .collect();
    timber_storey(k, &f, [gw, lw], pent, &top, seed ^ 0x3);
    if gw > 0.0 {
        cross_gable(k, pl, seed ^ 0x20);
    } else {
        pier(k, &f, [-0.12, 0.98], 1.0, &STAGES, true, seed ^ 0x4);
    }
    for (i, &cx) in cols.iter().enumerate() {
        dormer(k, pl, pl.x0 + cx, seed ^ (0x50 + i as u32));
    }
    // Ivy, in hanging clusters: off the balconies, down from the pent's
    // left end, by the entrance and at the wall's foot.
    if let Some(&c0) = cols.first() {
        let bf = f.out(0.7);
        clump(
            k,
            &bf,
            [c0 - 0.45, S1 + 0.5],
            1.5,
            2.5,
            34,
            0.05,
            seed ^ 0x6,
        );
        clump(k, &bf, [c0 + 0.5, 1.75], 1.25, 1.6, 20, 0.05, seed ^ 0x7);
        clump(
            k,
            &f,
            [low + 0.85, pent - 0.1],
            1.5,
            3.1,
            36,
            0.1,
            seed ^ 0x8,
        );
    }
    clump(k, &f, [lw - 0.8, 5.9], 1.35, 3.6, 38, 0.1, seed ^ 0xa);
    if let Some(&c1) = cols.last() {
        clump(k, &f, [c1 - 1.5, 2.5], 1.2, 2.0, 22, 0.1, seed ^ 0x9);
    }
    planter(
        k,
        [CX0 - 2.3, CX0 - 0.9],
        [pl.zf + 0.35, pl.zf + 1.0],
        0.66,
        seed ^ 0xb,
    );
}

/// The left end: the stone gable wall with its four windows between two
/// buttresses, and the lower rear wing under its own roof.
fn left_end(k: &mut Kit, pl: &Plan, seed: u32) {
    let ew = pl.zf - pl.zb;
    let f = Fr::wall([pl.x0, 0.0, pl.zb], Z);
    let g = gable([0.0, ew], EV, RS);
    let cx = ew * 0.5;
    let wins = [
        Win {
            cx,
            sill: 1.9,
            hw: 0.55,
            spring: 2.95,
            lights: 2,
        },
        Win {
            cx,
            sill: 5.3,
            hw: 0.55,
            spring: 6.4,
            lights: 2,
        },
        Win {
            cx,
            sill: 8.9,
            hw: 0.55,
            spring: 10.0,
            lights: 2,
        },
        Win {
            cx,
            sill: 12.35,
            hw: 0.45,
            spring: 13.05,
            lights: 2,
        },
    ];
    plinth(k, &f, [0.7, ew - 0.9], seed ^ 0x1);
    wall(
        k,
        &f,
        [0.0, ew],
        [PLINTH, pl.apex],
        &wins,
        Some(&g),
        &ASHLAR,
        seed,
    );
    for y in [S1, S2, EV] {
        string_course(k, &f, [0.75, ew - 0.95], y);
    }
    gable_tracery(
        k,
        &f,
        [cx, pl.apex - 0.3],
        RS,
        pl.apex - 0.45 - wins[3].hole()[3],
        ASHLAR.proud,
    );
    // The front corner's buttress stands at the cross gable's front.
    let gd = if CX0 - pl.x0 >= 8.4 { GD } else { 0.0 };
    pier(
        k,
        &f,
        [ew + gd - 0.98, ew + gd + 0.12],
        1.0,
        &STAGES,
        true,
        seed ^ 0x2,
    );
    pier(
        k,
        &f,
        [-0.35, 0.72],
        0.9,
        &[1.5, 4.8, 8.1, 10.9],
        true,
        seed ^ 0x3,
    );
    clump(k, &f, [ew - 1.5, 4.0], 1.2, 2.7, 26, 0.1, seed ^ 0x4);
    // The rear wing: its end wall, its back and its roof.
    let rf = Fr::wall([pl.x0, 0.0, pl.zb - RD], Z);
    let rg = gable([0.0, RD], RE, RS);
    let rc = RD * 0.5;
    let rw = [
        Win {
            cx: rc,
            sill: 1.9,
            hw: 0.5,
            spring: 2.95,
            lights: 2,
        },
        Win {
            cx: rc,
            sill: 5.3,
            hw: 0.5,
            spring: 6.3,
            lights: 2,
        },
        Win {
            cx: rc,
            sill: 8.55,
            hw: 0.3,
            spring: 9.05,
            lights: 1,
        },
    ];
    plinth(k, &rf, [0.75, RD], seed ^ 0x5);
    wall(
        k,
        &rf,
        [0.0, RD],
        [PLINTH, rg[3][1]],
        &rw,
        Some(&rg),
        &ASHLAR,
        seed ^ 0x6,
    );
    string_course(k, &rf, [0.8, RD - 0.3], S1);
    pier(
        k,
        &rf,
        [-0.12, 0.86],
        0.9,
        &[1.5, 4.6, 7.5],
        true,
        seed ^ 0x7,
    );
    let len = RX1 - pl.x0;
    let back = Fr::wall([RX1, 0.0, pl.zb - RD], NX);
    let bw: Vec<Win> = (0..2)
        .flat_map(|i| {
            [1.95, 5.35].map(|s| Win {
                cx: len * (0.28 + 0.44 * i as f32),
                sill: s,
                hw: 0.45,
                spring: s + 1.0,
                lights: 1,
            })
        })
        .collect();
    wall(
        k,
        &back,
        [0.0, len],
        [0.0, RE],
        &bw,
        None,
        &BACKS,
        seed ^ 0x8,
    );
    let end = Fr::wall([RX1, 0.0, pl.zb], NZ);
    stonework(
        k,
        &end,
        [0.0, RD],
        [0.0, rg[3][1]],
        &[],
        &[],
        Some(&rg),
        &BACKS,
        seed ^ 0x9,
    );
    roof(
        k,
        &Roof {
            at: Loc {
                o: [0.0, 0.0, pl.zb - rc],
                ax: NZ,
                az: X,
            },
            half: rc + 0.3,
            eave: RE - 0.3 * RS,
            apex: rg[3][1],
            z: [pl.x0 - 0.06, RX1 + 0.2],
            flare: 0.0,
            ends: [true, false],
            crest: true,
            stone: true,
            tuck: 0.3,
            fin: 0.6,
        },
        seed ^ 0xa,
    );
}

/// The right wing: a plain stone bay, the balcony bay under its gable
/// between two buttresses, its sides, and the right end of the main range.
fn right_wing(k: &mut Kit, pl: &Plan, seed: u32) {
    let w = WX1 - WX0;
    let zw = pl.zf + WD;
    let f = Fr::wall([WX0, 0.0, zw], X);
    let low = 11.0;
    // The plain bay.
    let pc = WB * 0.5 - 0.1;
    let pw = [
        Win {
            cx: pc,
            sill: 1.9,
            hw: 0.45,
            spring: 2.95,
            lights: 2,
        },
        Win {
            cx: pc,
            sill: 5.3,
            hw: 0.45,
            spring: 6.4,
            lights: 2,
        },
        Win {
            cx: pc,
            sill: 8.8,
            hw: 0.42,
            spring: 9.8,
            lights: 2,
        },
    ];
    let bc = (WB + w) * 0.5;
    k.shade = vec![[0.0, WB, low - 0.75, low]];
    for y in [S1 + 0.16, S2 + 0.12, 11.52] {
        k.shade.push([bc - 1.0, bc + 1.0, y - 1.1, y - 0.28]);
    }
    plinth(k, &f, [-0.14, w - 0.8], seed ^ 0x1);
    wall(k, &f, [0.0, WB], [PLINTH, low], &pw, None, &ASHLAR, seed);
    // The balcony bay under its gable.
    let g = gable([WB, w], WE, 1.6);
    let apex = g[3][1];
    let bwin = [
        Win {
            cx: bc,
            sill: 1.9,
            hw: 0.5,
            spring: 2.95,
            lights: 2,
        },
        Win {
            cx: bc,
            sill: 4.75,
            hw: 0.5,
            spring: 6.35,
            lights: 2,
        },
        Win {
            cx: bc,
            sill: 8.35,
            hw: 0.5,
            spring: 9.75,
            lights: 2,
        },
        Win {
            cx: bc,
            sill: 11.85,
            hw: 0.36,
            spring: 12.5,
            lights: 2,
        },
    ];
    wall(
        k,
        &f,
        [WB, w],
        [PLINTH, apex],
        &bwin,
        Some(&g),
        &ASHLAR,
        seed ^ 0x2,
    );
    k.shade.clear();
    for y in [S1, S2] {
        string_course(k, &f, [0.0, WB - 0.4], y);
    }
    balcony(k, &f, [bc - 0.92, bc + 0.92], S1 + 0.16, 0.72);
    balcony(k, &f, [bc - 0.92, bc + 0.92], S2 + 0.12, 0.72);
    balcony(k, &f, [bc - 0.8, bc + 0.8], 11.52, 0.6);
    let tops = [1.5, 4.9, 8.5, 11.5];
    pier(k, &f, [WB - 0.45, WB + 0.45], 0.9, &tops, true, seed ^ 0x3);
    pier(k, &f, [w - 0.86, w + 0.12], 0.95, &tops, true, seed ^ 0x4);
    clump(k, &f, [WB + 0.75, 6.6], 1.3, 4.4, 44, 0.12, seed ^ 0x5);
    let rh = (w - WB) * 0.5 + 0.25;
    roof(
        k,
        &Roof {
            at: Loc {
                o: [WX0 + bc, 0.0, 0.0],
                ax: X,
                az: Z,
            },
            half: rh,
            eave: WE - 0.25 * 1.6,
            apex,
            z: [(pl.z_at(apex) - 0.1).max(0.1), zw + 0.36],
            flare: 0.0,
            ends: [false, true],
            crest: true,
            stone: true,
            tuck: 0.25,
            fin: 0.7,
        },
        seed ^ 0x6,
    );
    // The skirt of slates over the plain bay, from the main roof's foot.
    let (sy, sz) = (low + 0.05, zw + 0.45);
    let run = sz - pl.zf;
    slates(
        k,
        &Fr::new([WX0 - 0.1, sy, sz], X, normalize([0.0, EV - sy, -run])),
        WB + 0.1 - rh + (w - WB) * 0.5,
        run.hypot(EV - sy),
        seed ^ 0x7,
    );
    face(
        k.b(TI + 1),
        &[
            [WX0 - 0.1, low, pl.zf],
            [WX0 - 0.1, low, sz],
            [WX0 - 0.1, sy, sz],
            [WX0 - 0.1, EV, pl.zf],
        ],
        NX,
    );
    fbox(k.b(TI), &f, [-0.1, WB - 0.3], [low - 0.16, low], [0.0, 0.4]);
    // Its left side, and the right end of the range with the gable over it.
    stonework(
        k,
        &Fr::wall([WX0, 0.0, pl.zf], Z),
        [0.0, WD],
        [0.0, low],
        &[],
        &[],
        None,
        &BACKS,
        seed ^ 0x8,
    );
    let ew = zw - pl.zb;
    let e = Fr::wall([WX1, 0.0, zw], NZ);
    let wins: Vec<Win> = [1.95, 5.35, 8.9]
        .iter()
        .flat_map(|&s| {
            [0.36, 0.72].map(|t| Win {
                cx: ew * t,
                sill: s,
                hw: 0.45,
                spring: s + 1.0,
                lights: 1,
            })
        })
        .collect();
    wall(k, &e, [0.0, ew], [0.0, EV], &wins, None, &BACKS, seed ^ 0x9);
    let mg: Vec<P2> = vec![[WD, EV], [ew, EV], [WD + (ew - WD) * 0.5, pl.apex]];
    stonework(
        k,
        &e,
        [WD, ew],
        [EV, pl.apex],
        &[],
        &[],
        Some(&mg),
        &BACKS,
        seed ^ 0xa,
    );
    stonework(
        k,
        &e,
        [0.0, WD],
        [EV, WE],
        &[],
        &[],
        None,
        &BACKS,
        seed ^ 0xb,
    );
    let ck = (WE - EV) / RS;
    stonework(
        k,
        &e,
        [WD, WD + ck],
        [EV, WE],
        &[],
        &[],
        Some(&[[WD, EV], [WD + ck, WE], [WD, WE]]),
        &BACKS,
        seed ^ 0xc,
    );
    pier(k, &e, [-0.12, 0.86], 0.95, &tops, true, seed ^ 0xd);
}

/// The Gothic apartment building.
fn building(k: &mut Kit, pl: &Plan, seed: u32) {
    left_range(k, pl, seed ^ 0x100);
    left_end(k, pl, seed ^ 0x200);
    entrance(k, pl, seed ^ 0x300);
    arcade(k, pl, seed ^ 0x400);
    right_wing(k, pl, seed ^ 0x500);
    // The back of the main range: all of it right of the rear wing, and
    // what shows over the rear wing's roof.
    let back = Fr::wall([WX1, 0.0, pl.zb], NX);
    let (a, len) = (WX1 - RX1, WX1 - pl.x0);
    let cols = ((a - 2.0) / 4.2).round().max(1.0) as u32;
    let wins: Vec<Win> = (0..cols)
        .flat_map(|i| {
            [1.95, 5.35, 8.9].map(|s| Win {
                cx: 1.0 + (a - 2.0) * (i as f32 + 0.5) / cols as f32,
                sill: s,
                hw: 0.45,
                spring: s + 1.0,
                lights: 1,
            })
        })
        .collect();
    wall(
        k,
        &back,
        [0.0, a],
        [0.0, EV],
        &wins,
        None,
        &BACKS,
        seed ^ 0x1,
    );
    stonework(
        k,
        &back,
        [a, len],
        [RE - 0.4, EV],
        &[],
        &[],
        None,
        &BACKS,
        seed ^ 0x2,
    );
    // The main roof, its stacks.
    roof(
        k,
        &Roof {
            at: Loc {
                o: [0.0, 0.0, 0.0],
                ax: NZ,
                az: X,
            },
            half: pl.half,
            eave: pl.eave,
            apex: pl.apex,
            z: [pl.x0 - 0.06, WX1 + 0.06],
            flare: 0.0,
            ends: [true, true],
            crest: true,
            stone: true,
            tuck: OV + 0.1,
            fin: 0.7,
        },
        seed ^ 0x3,
    );
    for (i, (x, z, top, pots)) in [
        (pl.x0 + 5.6, -0.4, 17.3, 2),
        (CX0 - 1.4, -1.3, 16.9, 3),
        (CX1 + 1.5, -0.7, 17.0, 3),
        (CX1 + 4.3, -1.5, 16.3, 3),
        (WX0 + 1.5, 0.3, 17.4, 3),
    ]
    .into_iter()
    .enumerate()
    {
        chimney(
            k,
            [x, z],
            [0.5, 0.42],
            [pl.slope(z) - 1.2, top],
            pots,
            seed ^ (0x10 + i as u32),
        );
    }
}

/// The apartment building in the Gothic Hand-Drawn style (`photoreal` 1:
/// the photoreal brick block at its own defaults instead).
pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return crate::apartment::generate(
            &Values::defaults(crate::apartment::PARAMS.as_ref()).with_density(v.density()),
            seed,
        );
    }
    let dens = v.density();
    let mut k = Kit {
        m: (0..BINS).map(|_| MeshBuilder::new()).collect(),
        fine: dens >= 0.95,
        coarse: (1.0 / dens.clamp(0.2, 1.0)).sqrt(),
        ivy: v.f("ivy").clamp(0.0, 1.5) * dens.min(1.0),
        lamps: Vec::new(),
        shade: Vec::new(),
    };
    let (width, depth) = (v.f("width").clamp(23.0, 36.0), v.f("depth").clamp(6.0, 9.0));
    let half = depth * 0.5;
    // The lanterns on the entrance's pedestals and the one in the arcade:
    // the stone near them is drawn in their light.
    let (ex, ez) = ((CX0 + CX1) * 0.5, half + CD + 1.41);
    k.lamps = vec![
        ([ex - 2.55, 3.05, ez], 2.5),
        ([ex + 2.55, 3.05, ez], 2.5),
        (
            [
                CX1 + (WX0 - CX1) * (2.5 / 3.0) - 0.62,
                S1 - 0.8,
                half + AD - 0.7,
            ],
            1.7,
        ),
    ];
    let pl = Plan {
        x0: WX1 - width,
        zf: half,
        zb: -half,
        half: half + OV,
        eave: EV - OV * RS,
        apex: EV + half * RS,
    };
    building(&mut k, &pl, seed);

    // The parts: each tone its own flat colour, the glass and the lamps glowing.
    let stone = v.color("color");
    let tint = |i: usize| -> V3 {
        let t = TONES[i];
        if (ST..TI).contains(&i) || i == SH {
            std::array::from_fn(|c| (t[c] * stone[c] / COLOR[c]).min(1.0))
        } else {
            t
        }
    };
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
        // A leaf's tip that hangs under the ground is pressed up to it.
        for p in &mut m.vertices {
            p[1] = p[1].max(0.0);
        }
        parts.push(match i {
            GLASS => Part::surfaced(m, glow(GLOW[0], 0.85, 1)),
            GLASS_DEEP => Part::surfaced(m, glow(GLOW[1], 0.9, 2)),
            LAMP => Part::surfaced(m, glow(GLOW[2], 1.6, 3)),
            _ => Part::new(m, tint(i)),
        });
    }
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(d: f32, seed: u32) -> Output {
        generate(&Values::defaults(&PARAMS).with_density(d), seed)
    }

    #[test]
    fn the_gothic_apartments_stand_on_the_ground_within_their_budget() {
        let (hi, lo) = (
            make(1.0, 7),
            make(evani_procedural::detail::Density::for_tier("low"), 7),
        );
        let (t_hi, t_lo) = (hi.triangles(), lo.triangles());
        println!(
            "buildings-apartment-buildings (Gothic Hand-Drawn): {t_hi} triangles at High, {t_lo} at Low"
        );
        // Evani.commons takes an object of up to 100,000 triangles at High.
        assert!(
            hi.is_valid() && lo.is_valid() && t_hi < 100_000 && t_hi > 50_000 && t_lo < t_hi,
            "{t_hi} / {t_lo}"
        );
        let (lo_b, hi_b) = hi.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo_b[1] > -1e-3, "base at {}", lo_b[1]);
        // A 29 m frontage with its buttresses, a 7 m range, the rear wing
        // behind it and the entrance's steps before it; the stacks and the
        // finials about 18 m.
        assert!(
            hi_b[0] - lo_b[0] > 30.0 && hi_b[0] - lo_b[0] < 32.5,
            "length {}",
            hi_b[0] - lo_b[0]
        );
        assert!(
            hi_b[2] - lo_b[2] > 15.0 && hi_b[2] - lo_b[2] < 17.5,
            "depth {}",
            hi_b[2] - lo_b[2]
        );
        assert!(hi_b[1] > 17.5 && hi_b[1] < 19.5, "top at {}", hi_b[1]);
    }

    #[test]
    fn every_size_builds_and_a_seed_gives_one_building() {
        for (width, depth, ivy) in [(23.0, 6.0, 0.0), (29.0, 7.0, 1.0), (36.0, 9.0, 1.5)] {
            let mut v = Values::defaults(&PARAMS);
            for (name, x) in [("width", width), ("depth", depth), ("ivy", ivy)] {
                v.set(name, evani_procedural::spec::Value::F32(x));
            }
            let o = generate(&v, 3);
            assert!(
                o.is_valid() && o.triangles() > 40_000 && o.triangles() < 130_000,
                "width {width}: {} triangles",
                o.triangles()
            );
        }
        assert!(
            make(1.0, 11) == make(1.0, 11),
            "the same seed, the same building"
        );
        assert!(
            make(1.0, 11) != make(1.0, 12),
            "another seed lays other stones"
        );
    }

    #[test]
    fn only_the_glass_and_the_lanterns_glow() {
        let Output::Parts(ps) = make(1.0, 7) else {
            panic!("parts")
        };
        assert_eq!(
            ps.iter().filter(|p| p.surface.is_some()).count(),
            3,
            "blue glass twice and the lanterns"
        );
        // The drawing's tones: cold (blue over red) and dark to pale, but
        // for the stone in the lanterns' warm light.
        let flat: Vec<&Part> = ps.iter().filter(|p| p.surface.is_none()).collect();
        let warm = flat.iter().filter(|p| p.color[2] < p.color[0]).count();
        assert!(
            flat.len() >= 20 && (1..=2).contains(&warm),
            "every flat tone is a cold grey but the lamplit stone's: {warm} warm of {}",
            flat.len()
        );
        assert!(
            flat.iter().any(|p| p.color[1] < 0.02) && flat.iter().any(|p| p.color[1] > 0.4),
            "ink to pale leaf"
        );
    }

    #[test]
    fn the_registry_builds_the_drawing_and_keeps_the_brick_block() {
        use evani_core::params::ParamRegistry;
        let lib = crate::registry();
        let g = lib
            .generate(
                &ParamRegistry::new(),
                "buildings-apartment-buildings",
                evani_procedural::REALISM,
            )
            .unwrap();
        assert!(
            g.output.is_valid() && g.output.triangles() > 50_000 && g.output.triangles() < 100_000
        );
        assert!(g.output.bounds().is_some_and(|(lo, _)| lo[1] >= -1e-3));
        // `photoreal` 1: column 81's brick block, as its own generator makes it.
        let mut v = Values::defaults(&PARAMS);
        v.set("photoreal", evani_procedural::spec::Value::F32(1.0));
        let brick =
            crate::apartment::generate(&Values::defaults(crate::apartment::PARAMS.as_ref()), 7);
        assert!(generate(&v, 7) == brick, "the photoreal block is unchanged");
    }

    #[test]
    fn an_arch_is_pointed_and_a_gable_stands_over_its_middle() {
        let a = arch(1.0, 2.0, 0.5, 6);
        assert_eq!(a.len(), 13);
        assert!(
            (a[0][0] - 0.5).abs() < 1e-4
                && (a[12][0] - 1.5).abs() < 1e-4
                && (a[6][0] - 1.0).abs() < 1e-4
        );
        assert!(
            (a[6][1] - (2.0 + arch_rise(0.5))).abs() < 1e-3,
            "its point stands 0.866 of its span over the springing"
        );
        let g = gable([1.0, 5.0], 10.0, 1.5);
        assert!((g[3][0] - 3.0).abs() < 1e-5 && (g[3][1] - 13.0).abs() < 1e-5);
        let pieces = cut_rect([0.0, 0.0, 4.0, 2.0], &[[1.0, 0.5, 2.0, 1.5]]);
        let left: f32 = pieces.iter().map(|p| (p[2] - p[0]) * (p[3] - p[1])).sum();
        assert_eq!(pieces.len(), 4);
        assert!((left - 7.0).abs() < 1e-4, "8 less the hole's 1");
    }
}
