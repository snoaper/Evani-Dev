//! Shops, Gothic Hand-Drawn (`buildings-shops`; Evani.commons column 160,
//! 2026-12-01): a medieval shop as an ink-and-wash drawing in cold
//! blue-greys, standing on its own cobbled plot. Two gabled wings side by
//! side face the front (+z), a low link between them.
//!
//! The stall wing (left, -x): a timber-framed ground floor round an open
//! stall (a plank counter with a cloth, bottles and wares, shelves behind, a
//! hanging lantern, arched braces in the corners) between pointed lattice
//! windows lit from inside, under a striped cloth awning on a pole and
//! braces; a jettied timber storey on joist ends and brackets with a
//! traceried two-light window over a flower box, and a steep slated gable
//! with flared eaves, barge boards, a ridge crest and a finial.
//!
//! The link: one more lattice window under a small awning, a low slated
//! roof crossing between the wings, a stone stack with three pots behind.
//!
//! The stone wing (right, +x): coursed stone below a string course, a
//! gabled porch (clustered jambs, a pointed arch of voussoirs in two orders,
//! a pierced head with a foiled circle, a trefoil in the gablet, copings and
//! a finial) up four stone steps between two lanterns on brackets, the shop
//! seen through it (shelves of bottles, a counter, a lantern); stepped
//! piers with pinnacles at the corners; a timber-framed storey and gable
//! with a traceried window on a stone sill. Its side wall (+x) is stone: a
//! plinth, a blind arcade of three pointed bays on colonnettes, a slated
//! pent, two glowing pointed windows and a corbel table under the eaves; a
//! second stack on the roof.
//!
//! Round it: barrels, crates, a sack, piles of apples, ivy climbing the
//! corners, the pier and the roof, tufts between the cobbles.
//!
//! The drawing is real geometry: every stone, slate, cobble, timber and
//! leaf is its own piece in a flat tone, standing a few centimetres proud
//! of an ink-dark backing, so the joints read as pen lines from any side
//! and the engine's ink outline (evani-fx `outline`) finds every edge; pen
//! marks and pale edge highlights are thin strips on the pieces. Only the
//! glass and the lanterns are surfaced (the catalogue's glow).
//!
//! Written fresh for Evani.Dev. The split into parts (walls laid as panels
//! on a wall's own frame, openings, one gable-roof routine laid in slate)
//! is the usual procedural-building idea; the jetty, the stall with its
//! board and awning, the two-light window under a foiled circle and the
//! double-lapped slating follow how such buildings were made; the ivy
//! climbs with a wobble and hangs where it comes loose.
//!
//! The front faces +z; the stall wing is at -x.

use evani_procedural::geo::{MeshBuilder, normalize};
use evani_procedural::surface::presets as sp;
use evani_procedural::{Output, ParamSpec as P, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The stone's mid tone and the awning cloth's (linear).
pub const COLOR: V3 = [0.19, 0.197, 0.243];
pub const CLOTH: V3 = [0.5, 0.515, 0.62];

pub const PARAMS: [P; 6] = [
    P::num("width", 5.1, 4.4, 8.0).unit("m").describe("The stall wing's frontage (m)"),
    P::num("depth", 5.0, 4.2, 7.0).unit("m").describe("Depth (m)"),
    P::num("ivy", 1.0, 0.0, 1.5).describe("How much ivy climbs it"),
    P::num("goods", 1.0, 0.0, 1.0).step(1.0).describe("Barrels, crates and wares (0: none)"),
    P::color("color", COLOR).describe("Stone colour"),
    P::color("awning", CLOTH).describe("Awning cloth colour"),
];

// ---- the tones (linear), one mesh each ---------------------------------

const INK: usize = 0;
/// Wall stone: three tones from `ST`.
const ST: usize = 1;
/// Dressed pale stone: two tones from `DR`.
const DR: usize = 4;
/// Cobbles and steps: three tones from `PV`.
const PV: usize = 6;
/// Timber: two tones from `TI`.
const TI: usize = 9;
/// The panels between the timbers: two tones from `PL`.
const PL: usize = 11;
/// Slate: three tones from `SL`, then the slates' pale butt edge.
const SL: usize = 13;
const SLE: usize = 16;
const IRON: usize = 17;
/// Cloth: the awning's two stripes from `CL`.
const CL: usize = 18;
/// Ivy: pale and shaded.
const IVY: usize = 20;
/// Pale edge highlights.
const HI: usize = 22;
/// Barrels and crates: two tones from `WD`.
const WD: usize = 23;
/// Glowing glass (bright panes, the deeper ground), the lattice windows'
/// warm light and the lanterns.
const GLASS: usize = 25;
const GLASS_DEEP: usize = 26;
const WARM: usize = 27;
const LAMP: usize = 28;
/// The lit back wall of the stall and of the shop behind the porch.
const ROOM: usize = 29;
const BINS: usize = 30;

const TONES: [V3; 25] = [
    [0.008, 0.009, 0.014],
    [0.105, 0.110, 0.142],
    [0.140, 0.146, 0.186],
    [0.190, 0.197, 0.243],
    [0.280, 0.289, 0.350],
    [0.340, 0.350, 0.418],
    [0.290, 0.298, 0.362],
    [0.360, 0.368, 0.440],
    [0.430, 0.438, 0.520],
    [0.290, 0.300, 0.368],
    [0.345, 0.356, 0.430],
    [0.120, 0.126, 0.163],
    [0.150, 0.157, 0.200],
    [0.130, 0.142, 0.190],
    [0.175, 0.190, 0.246],
    [0.225, 0.242, 0.308],
    [0.500, 0.525, 0.640],
    [0.060, 0.064, 0.086],
    [0.500, 0.515, 0.620],
    [0.350, 0.360, 0.440],
    [0.920, 0.950, 1.000],
    [0.560, 0.600, 0.720],
    [0.800, 0.830, 0.960],
    [0.280, 0.290, 0.355],
    [0.190, 0.198, 0.250],
];
/// The windows' glow (bright panes, the deeper ground), the lattice
/// windows' warm light and the lanterns'.
const GLOW: [V3; 4] = [[0.30, 0.70, 0.98], [0.17, 0.50, 0.80], [1.0, 0.93, 0.80], [1.0, 0.95, 0.86]];

/// The lit rooms' dim back walls.
const ROOM_GLOW: V3 = [0.62, 0.6, 0.6];

// ---- the sizes (m) -------------------------------------------------------

/// The cobbles' top.
const PAVE: f32 = 0.22;
/// The front walls' plane.
const ZF: f32 = 2.3;
/// The stall wing: its right side, the jetty's underside and reach, its
/// eaves and its roof's pitch (degrees).
const XL1: f32 = -0.9;
const JET: f32 = 3.1;
const JETTY: f32 = 0.32;
const EL: f32 = 4.9;
const PITCH_L: f32 = 53.0;
/// The stone wing: its sides, the string course, its eaves and its apex.
const XR0: f32 = 0.5;
const XR1: f32 = 4.6;
const RS: f32 = 3.5;
const ER: f32 = 5.6;
const AR: f32 = 9.2;
/// The porch: its middle along the stone wing's front, the opening's half
/// width, how far it stands out, the steps' rise and going and the shop
/// floor they reach.
const PC: f32 = 2.05;
const PH: f32 = 0.8;
const PD: f32 = 0.4;
const RISE: f32 = 0.18;
const GOING: f32 = 0.36;
const FLOOR: f32 = PAVE + 4.0 * RISE;
const UP: V3 = [0.0, 1.0, 0.0];
const DOWN: V3 = [0.0, -1.0, 0.0];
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
    [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]]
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
}

impl Kit {
    fn b(&mut self, i: usize) -> &mut MeshBuilder {
        &mut self.m[i]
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
        let n = if dot(n, sub(mid(pts), inside)) < 0.0 { mul(n, -1.0) } else { n };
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
    let ring = |yy: f32| [[x[0], yy, z[0]], [x[1], yy, z[0]], [x[1], yy, z[1]], [x[0], yy, z[1]]];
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
        let a = ngon([base[0], base[1] + w[0][0] * s, base[2]], w[0][1] * s, sides, phase);
        let c = ngon([base[0], base[1] + w[1][0] * s, base[2]], w[1][1] * s, sides, phase);
        prism(m, &a, &c);
    }
}

/// A square bar from `a` to `c`, `w` across and `h` deep.
fn beam3(m: &mut MeshBuilder, a: V3, c: V3, w: f32, h: f32) {
    let d = normalize(sub(c, a));
    let side = if d[1].abs() > 0.99 { X } else { normalize(cross(d, UP)) };
    let up = cross(side, d);
    let ring = |p: V3| [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(i, j)| add(p, add(mul(side, i * w * 0.5), mul(up, j * h * 0.5))));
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
        Self { o, u, v: UP, n: cross(u, UP) }
    }

    fn new(o: V3, u: V3, v: V3) -> Self {
        Self { o, u, v, n: normalize(cross(u, v)) }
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
        Self { o: add(self.o, mul(self.n, d)), ..*self }
    }
}

fn rect(u: P2, v: P2) -> [P2; 4] {
    [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]]
}

fn centre(poly: &[P2]) -> P2 {
    let n = poly.len().max(1) as f32;
    [poly.iter().map(|p| p[0]).sum::<f32>() / n, poly.iter().map(|p| p[1]).sum::<f32>() / n]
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
    if nx * ((p[0] + q[0]) * 0.5 - c[0]) + ny * ((p[1] + q[1]) * 0.5 - c[1]) < 0.0 { [-nx, -ny] } else { [nx, ny] }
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
        face(m, &[f.at(p[0], p[1], d[0]), f.at(q[0], q[1], d[0]), f.at(q[0], q[1], d[1]), f.at(p[0], p[1], d[1])], f.dir(e[0], e[1]));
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
    vec![[p[0] - px, p[1] - py], [q[0] - px, q[1] - py], [q[0] + px, q[1] + py], [p[0] + px, p[1] + py]]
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
/// the stones' mean length, how far they stand out of their ink backing and
/// the joint between them.
#[derive(Clone, Copy)]
struct Stone {
    tones: [usize; 3],
    h: f32,
    len: f32,
    proud: f32,
    gap: f32,
}

const RUBBLE: Stone = Stone { tones: [ST, ST + 1, ST + 2], h: 0.27, len: 0.44, proud: 0.05, gap: 0.035 };
const ASHLAR: Stone = Stone { tones: [ST + 1, ST + 2, DR], h: 0.33, len: 0.52, proud: 0.05, gap: 0.032 };
const BLOCKS: Stone = Stone { tones: [ST + 2, DR, DR + 1], h: 0.37, len: 0.6, proud: 0.06, gap: 0.036 };
const BACK: Stone = Stone { tones: [ST, ST, ST + 1], h: 0.42, len: 0.8, proud: 0.04, gap: 0.035 };
const DEEP: Stone = Stone { tones: [ST, ST, ST + 1], h: 0.3, len: 0.46, proud: 0.02, gap: 0.03 };
const COBBLE: Stone = Stone { tones: [PV, PV + 1, PV + 2], h: 0.42, len: 0.52, proud: 0.06, gap: 0.05 };
const KERB: Stone = Stone { tones: [PV, PV + 1, ST + 2], h: 0.21, len: 0.56, proud: 0.05, gap: 0.045 };

/// Coursed stones over `u` x `v` of the surface, each its own piece proud
/// of an ink backing. `holes` are left free of stones (an opening's
/// dressings go there), `voids` of the backing too (a way through);
/// `outline` clips both (a gable).
#[allow(clippy::too_many_arguments)]
fn stonework(k: &mut Kit, f: &Fr, u: P2, v: P2, holes: &[[f32; 4]], voids: &[[f32; 4]], outline: Option<&[P2]>, st: &Stone, seed: u32) {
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
            let tone = st.tones[r.pick(3)];
            let proud = st.proud * r.r(0.72, 1.12);
            let (mark, light, a, c) = (r.chance(0.5), r.chance(0.4), r.f(), r.f());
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
                slab(k.b(tone), f, &poly, [0.0, proud]);
                if !k.fine || cut {
                    continue;
                }
                let (w, t) = (p[2] - p[0], p[3] - p[1]);
                // A pale top edge where the light catches it, a pen mark or two.
                if light && w > 0.2 {
                    flat(k.b(HI), f, &rect([p[0] + 0.02, p[2] - w * 0.3 * a], [p[3] - 0.035, p[3] - 0.012]), proud + 0.003);
                }
                if mark && w > 0.24 && t > 0.14 {
                    let (mx, my) = (p[0] + w * (0.2 + 0.4 * a), p[1] + t * (0.25 + 0.4 * c));
                    stroke(k.b(INK), f, [mx, my], [mx + w * 0.26, my + t * (c - 0.5) * 0.3], 0.02, proud + 0.003);
                    if c > 0.6 {
                        stroke(k.b(INK), f, [mx + w * 0.05, my - 0.045], [mx + w * 0.2, my - 0.04], 0.016, proud + 0.003);
                    }
                    if a > 0.62 {
                        // A crack from the top edge.
                        let cx = p[0] + w * (0.15 + 0.7 * c);
                        let (q0, q1, q2) = ([cx, p[3] - 0.012], [cx + 0.035, p[3] - t * 0.45], [cx - 0.015, p[3] - t * 0.82]);
                        stroke(k.b(INK), f, q0, q1, 0.016, proud + 0.003);
                        stroke(k.b(INK), f, q1, q2, 0.012, proud + 0.003);
                    }
                }
            }
        }
    }
}

/// Stonework on the three free faces of a block standing `depth` out of the
/// wall `f`, with a top.
fn block(k: &mut Kit, f: &Fr, u: P2, v: P2, depth: f32, st: &Stone, seed: u32) {
    stonework(k, &f.out(depth), u, v, &[], &[], None, st, seed);
    stonework(k, &Fr::wall(f.at(u[0], 0.0, 0.0), f.n), [0.0, depth], v, &[], &[], None, st, seed ^ 0x11);
    stonework(k, &Fr::wall(f.at(u[1], 0.0, depth), mul(f.n, -1.0)), [0.0, depth], v, &[], &[], None, st, seed ^ 0x22);
    face(k.b(INK), &[f.at(u[0], v[1], 0.0), f.at(u[1], v[1], 0.0), f.at(u[1], v[1], depth), f.at(u[0], v[1], depth)], UP);
}

/// Stonework on the four faces of an upright shaft, with a top.
fn tower(k: &mut Kit, x: P2, z: P2, y: P2, st: &Stone, seed: u32) {
    let (w, d) = (x[1] - x[0], z[1] - z[0]);
    stonework(k, &Fr::wall([x[0], 0.0, z[1]], X), [0.0, w], y, &[], &[], None, st, seed);
    stonework(k, &Fr::wall([x[1], 0.0, z[1]], NZ), [0.0, d], y, &[], &[], None, st, seed ^ 0x31);
    stonework(k, &Fr::wall([x[1], 0.0, z[0]], NX), [0.0, w], y, &[], &[], None, st, seed ^ 0x32);
    stonework(k, &Fr::wall([x[0], 0.0, z[0]], Z), [0.0, d], y, &[], &[], None, st, seed ^ 0x33);
    face(k.b(INK), &[[x[0], y[1], z[0]], [x[1], y[1], z[0]], [x[1], y[1], z[1]], [x[0], y[1], z[1]]], UP);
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
fn framed(k: &mut Kit, f: &Fr, u: P2, v: P2, outline: Option<&[P2]>, voids: &[[f32; 4]], posts: &[f32], rails: &[f32], braces: &[[f32; 4]], seed: u32) {
    let mut r = Rng::new(seed);
    let fit = |poly: Vec<P2>| -> Vec<P2> {
        match outline {
            Some(o) => clip_to(&poly, o),
            None => poly,
        }
    };
    let free = |p: P2| !voids.iter().any(|h| p[0] > h[0] && p[0] < h[2] && p[1] > h[1] && p[1] < h[3]) && outline.is_none_or(|o| inside(p, o));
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
            let (cu, cv, w, h) = (r.r(u[0], u[1]), r.r(v[0], v[1]), r.r(0.16, 0.34), r.r(0.4, 1.0));
            if free([cu, cv]) && free([cu + w, cv + h]) && free([cu, cv + h]) && free([cu + w, cv]) {
                flat(k.b(PL + 1), f, &rect([cu, cu + w], [cv, cv + h]), 0.003);
            }
        }
        for _ in 0..(size * 2.2) as u32 {
            let (cu, cv, l, lean) = (r.r(u[0], u[1]), r.r(v[0], v[1]), r.r(0.12, 0.34), r.r(-0.08, 0.08));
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
            let top = poly.iter().map(|q| q[1]).fold(p[1], f32::max).min(poly.iter().filter(|q| q[1] > p[1] + 0.01).map(|q| q[1]).fold(p[3], f32::min));
            if k.fine && poly.len() >= 4 && top - p[1] > 0.5 {
                flat(k.b(HI), f, &rect([p[0] + 0.015, p[0] + 0.04], [p[1] + 0.06, lerp(p[1], top, r.r(0.4, 0.9))]), 0.083);
                stroke(k.b(INK), f, [pu + 0.03, lerp(p[1], top, 0.2)], [pu + 0.04, lerp(p[1], top, r.r(0.5, 0.8))], 0.012, 0.083);
            }
        }
    }
    for &rv in rails {
        let tone = TI + r.pick(2);
        for p in cut_rect([u[0], rv - 0.1, u[1], rv + 0.1], voids) {
            let poly = fit(rect([p[0], p[2]], [p[1], p[3]]).to_vec());
            slab(k.b(tone), f, &poly, [0.0, 0.066]);
            if k.fine && poly.len() == 4 && p[2] - p[0] > 0.5 && area(&poly) > (p[2] - p[0]) * (p[3] - p[1]) - 1e-4 {
                flat(k.b(HI), f, &rect([p[0] + 0.05, lerp(p[0], p[2], r.r(0.4, 0.9))], [p[3] - 0.04, p[3] - 0.015]), 0.069);
            }
        }
    }
    for c in braces {
        let poly = fit(bar_poly([c[0], c[1]], [c[2], c[3]], 0.15));
        slab(k.b(TI + r.pick(2)), f, &poly, [0.0, 0.05]);
    }
}

// ---- openings ------------------------------------------------------------

/// A pointed window: its middle along the wall, its sill, its half width
/// and the height its arch springs from.
#[derive(Clone, Copy)]
struct Win {
    cx: f32,
    sill: f32,
    hw: f32,
    spring: f32,
}

/// The surround's width and how far its stones tail into the wall.
const SUR: f32 = 0.12;
const TAIL: f32 = 0.08;

impl Win {
    /// The rectangle its dressings fill (no wall stones there).
    fn hole(&self) -> [f32; 4] {
        [self.cx - self.hw - SUR - TAIL, self.sill - 0.14, self.cx + self.hw + SUR + TAIL, self.spring + arch_rise(self.hw + SUR) + 0.03]
    }
}

/// A foiled circle of bar tracery: a ring and `foils` cusps pointing in.
fn roundel(k: &mut Kit, f: &Fr, c: P2, r: f32, foils: usize, tone: usize, d: P2) {
    strip(k.b(tone), f, &circle(c, r, 14), r * 0.2, d);
    for i in 0..foils {
        let a = (i as f32 + 0.5) / foils as f32 * 2.0 * PI + PI * 0.5;
        let (ca, sa) = (a.cos(), a.sin());
        let w = r * 0.3;
        let tri = [[c[0] + ca * r - sa * w, c[1] + sa * r + ca * w], [c[0] + ca * r + sa * w, c[1] + sa * r - ca * w], [c[0] + ca * r * 0.34, c[1] + sa * r * 0.34]];
        slab(k.b(tone), f, &tri, d);
    }
}

/// A two-light window with a foiled circle in its head, in a dressed stone
/// surround on a sill, its glass glowing. `proud`: how far the wall's own
/// face stands out of the frame; `wall`: the wall's tone round its arch.
fn window(k: &mut Kit, f: &Fr, w: &Win, proud: f32, wall: usize, seed: u32) {
    let mut r = Rng::new(seed);
    let n = 7;
    let (inner, outer) = (arch(w.cx, w.spring, w.hw, n), arch(w.cx, w.spring, w.hw + SUR, n));
    let hole = w.hole();
    // The glass: the deeper ground, then the bright panes of each light.
    let mut glass = vec![[w.cx - w.hw, w.sill], [w.cx + w.hw, w.sill]];
    glass.extend(inner.iter().rev());
    flat(k.b(GLASS_DEEP), f, &glass, 0.012);
    let hw2 = w.hw * 0.5;
    for s in [-1.0f32, 1.0] {
        let cx = w.cx + s * hw2;
        let mut pane = vec![[cx - hw2 + 0.03, w.sill + 0.03], [cx + hw2 - 0.03, w.sill + 0.03]];
        pane.extend(arch(cx, w.spring, hw2 - 0.03, 4).iter().rev());
        flat(k.b(GLASS), f, &pane, 0.016);
    }
    let rc = [w.cx, w.spring + w.hw * 1.03];
    flat(k.b(GLASS), f, &circle(rc, w.hw * 0.3, 10)[..10], 0.016);
    // The surround: jamb stones in and out, wedge stones round the arch.
    let dd = [0.0, proud + 0.05];
    for s in [-1.0f32, 1.0] {
        let rows = ((w.spring - w.sill) / 0.3).round().max(1.0) as u32;
        let rh = (w.spring - w.sill) / rows as f32;
        for i in 0..rows {
            let tail = if i % 2 == 0 { TAIL } else { 0.0 };
            let (a, c) = (w.cx + s * w.hw, w.cx + s * (w.hw + SUR + tail));
            fbox(k.b(DR + (i as usize + r.pick(2)) % 2), f, [a.min(c), a.max(c)], [w.sill + i as f32 * rh + 0.012, w.sill + (i + 1) as f32 * rh - 0.012], dd);
        }
    }
    arch_band(k, f, &inner, &outer, dd, [DR, DR + 1]);
    // The wall round the arch, and beside the jambs' short stones.
    for s in [0usize, 1] {
        let x = if s == 0 { hole[0] } else { hole[2] };
        let mut fan = vec![[x, hole[3]], [x, w.spring]];
        let side: Vec<P2> = if s == 0 { outer[..=n].to_vec() } else { outer[n..].iter().rev().copied().collect() };
        fan.extend(side);
        fan.push([w.cx, hole[3]]);
        flat(k.b(wall), f, &fan, proud);
    }
    for s in [-1.0f32, 1.0] {
        let (a, c) = (w.cx + s * (w.hw + SUR), w.cx + s * (w.hw + SUR + TAIL));
        flat(k.b(wall), f, &rect([a.min(c), a.max(c)], [w.sill, w.spring]), proud - 0.004);
    }
    fbox(k.b(DR + 1), f, [hole[0] - 0.03, hole[2] + 0.03], [w.sill - 0.14, w.sill], [0.0, proud + 0.13]);
    if k.fine {
        flat(k.b(HI), f, &rect([hole[0], hole[2] - 0.1], [w.sill - 0.035, w.sill - 0.012]), proud + 0.133);
    }
    // The tracery: a mullion, two pointed lights and the foiled circle.
    let td = [0.016, proud + 0.02];
    bar(k.b(DR), f, [w.cx, w.sill], [w.cx, w.spring + hw2 * 0.6], 0.06, td);
    for s in [-1.0f32, 1.0] {
        strip(k.b(DR), f, &arch(w.cx + s * hw2, w.spring, hw2 - 0.01, 5), 0.05, td);
    }
    roundel(k, f, rc, w.hw * 0.33, 4, DR, td);
    if k.fine {
        // The glazing bars.
        let mut y = w.sill + 0.26;
        while y < w.spring + 0.05 {
            stroke(k.b(INK), f, [w.cx - w.hw + 0.02, y], [w.cx + w.hw - 0.02, y], 0.016, 0.02);
            y += 0.26;
        }
        for s in [-1.0f32, 1.0] {
            stroke(k.b(INK), f, [w.cx + s * hw2, w.sill + 0.02], [w.cx + s * hw2, w.spring + hw2 * 1.2], 0.014, 0.02);
        }
    }
}

/// A small pointed window of leaded lozenges in a timber frame, lit warm
/// from inside.
fn lattice(k: &mut Kit, f: &Fr, w: &Win) {
    let inner = arch(w.cx, w.spring, w.hw, 5);
    let mut glass = vec![[w.cx - w.hw, w.sill], [w.cx + w.hw, w.sill]];
    glass.extend(inner.iter().rev());
    flat(k.b(WARM), f, &glass, 0.03);
    // The leads.
    let top = w.spring + arch_rise(w.hw);
    let step = if k.fine { 0.15 } else { 0.3 };
    let mut c = w.sill - 2.0 * w.hw;
    while c < top {
        for s in [-1.0f32, 1.0] {
            let poly = clip_to(&bar_poly([w.cx - s * w.hw, c], [w.cx + s * w.hw, c + 2.0 * w.hw], 0.02), &glass);
            if poly.len() >= 3 {
                flat(k.b(INK), f, &poly, 0.034);
            }
        }
        c += step;
    }
    // The frame, a sill board and a middle bar.
    let d = [0.0, 0.11];
    for s in [-1.0f32, 1.0] {
        bar(k.b(TI + 1), f, [w.cx + s * (w.hw + 0.04), w.sill], [w.cx + s * (w.hw + 0.04), w.spring], 0.09, d);
    }
    strip(k.b(TI + 1), f, &arch(w.cx, w.spring, w.hw + 0.04, 5), 0.09, d);
    fbox(k.b(TI), f, [w.cx - w.hw - 0.14, w.cx + w.hw + 0.14], [w.sill - 0.1, w.sill], [0.0, 0.16]);
    bar(k.b(TI + 1), f, [w.cx, w.sill], [w.cx, top - 0.02], 0.035, [0.03, 0.07]);
}

// ---- roofs -----------------------------------------------------------------

/// Slates laid one by one in lapped courses over `w` x `l` of a slope, each
/// tilted on the course below, over an ink underlay.
fn slates(k: &mut Kit, f: &Fr, w: f32, l: f32, seed: u32) {
    fbox(k.b(INK), f, [0.0, w], [0.0, l], [-0.07, 0.0]);
    face(k.b(INK), &[f.at(0.0, 0.0, -0.07), f.at(w, 0.0, -0.07), f.at(w, l, -0.07), f.at(0.0, l, -0.07)], mul(f.n, -1.0));
    let mut r = Rng::new(seed);
    let rows = (l / (0.37 * k.coarse)).round().max(1.0) as u32;
    let g = l / rows as f32;
    let sw = 0.44 * k.coarse;
    for row in 0..rows {
        let v0 = row as f32 * g;
        let v1 = (v0 + g * 1.1).min(l);
        let mut x = -r.f() * sw * 0.3 - if row % 2 == 1 { sw * 0.5 } else { 0.0 };
        while x < w {
            let ww = sw * r.r(0.78, 1.25);
            let (x0, x1) = (x.max(0.0) + 0.016, (x + ww).min(w) - 0.016);
            x += ww;
            if x1 - x0 < 0.07 {
                continue;
            }
            let lift = r.r(0.036, 0.062);
            let slip = if r.chance(0.07) { r.r(0.02, 0.06) } else { 0.0 };
            let tone = SL + r.pick(3);
            let (a, c) = ((v0 - slip).max(0.0), v1 - slip);
            let top = [f.at(x0, a, lift), f.at(x1, a, lift), f.at(x1, c, 0.012), f.at(x0, c, 0.012)];
            face_away(k.b(tone), &top, f.at((x0 + x1) * 0.5, (a + c) * 0.5, -1.0));
            face(k.b(SLE), &[f.at(x0, a, 0.0), f.at(x1, a, 0.0), f.at(x1, a, lift), f.at(x0, a, lift)], mul(f.v, -1.0));
            if k.fine && r.chance(0.45) && x1 - x0 > 0.2 {
                let (mx, my) = (lerp(x0, x1, r.r(0.2, 0.6)), lerp(a, c, r.r(0.3, 0.7)));
                let p = |uu: f32, vv: f32| f.at(uu, vv, lerp(lift, 0.012, (vv - a) / (c - a)) + 0.004);
                let (q0, q1) = ([mx, my], [mx + (x1 - x0) * 0.25, my - 0.06]);
                let poly = bar_poly(q0, q1, 0.02);
                let pts: Vec<V3> = poly.iter().map(|q| p(q[0], q[1])).collect();
                face(k.b(INK), &pts, f.n);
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
        [self.o[0] + self.ax[0] * x + self.az[0] * z, y, self.o[2] + self.ax[2] * x + self.az[2] * z]
    }
}

/// A gabled roof: half its span, its eaves and apex heights, its ridge's
/// ends (back, front), the flared foot below the eaves, which ends carry
/// barge boards and a finial, and whether its ridge is crested.
struct Roof {
    at: Loc,
    half: f32,
    eave: f32,
    apex: f32,
    z: P2,
    flare: f32,
    ends: [bool; 2],
    crest: bool,
}

const KNOB: [P2; 5] = [[0.0, 0.04], [0.07, 0.065], [0.13, 0.03], [0.2, 0.045], [0.36, 0.0]];
const FINIAL: [P2; 11] = [[0.0, 0.075], [0.55, 0.075], [0.57, 0.15], [0.66, 0.15], [0.69, 0.06], [0.8, 0.06], [0.9, 0.13], [1.0, 0.11], [1.08, 0.045], [1.2, 0.07], [1.55, 0.0]];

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
            slates(k, &Fr::new(sub(main.o, mul(vf, r.flare)), u, vf), w, r.flare, seed ^ (i as u32 * 91 + 9));
        }
    }
    // The ridge roll and its crest.
    let prof: [P2; 5] = [[-0.16, -0.11], [0.16, -0.11], [0.11, 0.05], [0.0, 0.11], [-0.11, 0.05]];
    let ring = |z: f32| prof.map(|p| r.at.p(p[0], r.apex + p[1], z));
    prism(k.b(SL), &ring(r.z[0] - 0.03), &ring(r.z[1] + 0.03));
    if r.crest {
        let mut z = r.z[1] - 0.5;
        while z > r.z[0] + 0.25 {
            turned(k.b(IRON), r.at.p(0.0, r.apex + 0.1, z), &KNOB, 4, PI * 0.25, 1.0);
            z -= 0.62;
        }
    }
    // The verges: barge boards and a finial.
    for e in 0..2 {
        if !r.ends[e] {
            continue;
        }
        let g = if e == 1 { Fr::new(r.at.p(0.0, 0.0, r.z[1]), r.at.ax, UP) } else { Fr::new(r.at.p(0.0, 0.0, r.z[0]), mul(r.at.ax, -1.0), UP) };
        for s in [-1.0f32, 1.0] {
            let (ox, oy) = (-s * rise / len * 0.1, -r.half / len * 0.1);
            let (eave, apex) = ([s * r.half + ox, r.eave + oy], [ox * 0.3, r.apex + oy]);
            bar(k.b(TI + 1), &g, eave, apex, 0.24, [-0.14, 0.05]);
            if k.fine {
                stroke(k.b(HI), &g, [eave[0] - ox * 0.9, eave[1] - oy * 0.9], [lerp(eave[0], apex[0], 0.7) - ox * 0.9, lerp(eave[1], apex[1], 0.7) - oy * 0.9], 0.025, 0.053);
            }
            if r.flare > 0.0 {
                let foot = [s * (r.half + r.flare * pf.cos()) - s * pf.sin() * 0.1, r.eave - r.flare * pf.sin() - pf.cos() * 0.1];
                bar(k.b(TI), &g, foot, eave, 0.24, [-0.14, 0.045]);
            }
        }
        let zf = if e == 1 { r.z[1] - 0.06 } else { r.z[0] + 0.06 };
        turned(k.b(IRON), r.at.p(0.0, r.apex - 0.3, zf), &FINIAL, 6, 0.0, 1.0);
    }
}

/// A stone pinnacle standing on `c`: a shaft with a pointed niche in each
/// face, four gablets, a spire and a knob.
fn pinnacle(k: &mut Kit, c: V3, w: f32) {
    let h = w * 0.5;
    let (shaft, spire) = (w * 2.1, w * 2.5);
    wbox(k.b(DR + 1), [c[0] - h - 0.05, c[0] + h + 0.05], [c[1], c[1] + 0.1], [c[2] - h - 0.05, c[2] + h + 0.05]);
    wbox(k.b(DR), [c[0] - h, c[0] + h], [c[1] + 0.1, c[1] + 0.1 + shaft], [c[2] - h, c[2] + h]);
    let top = c[1] + 0.1 + shaft;
    wbox(k.b(DR + 1), [c[0] - h - 0.04, c[0] + h + 0.04], [top, top + 0.07], [c[2] - h - 0.04, c[2] + h + 0.04]);
    for (o, u) in [([c[0] - h, 0.0, c[2] + h], X), ([c[0] + h, 0.0, c[2] + h], NZ), ([c[0] + h, 0.0, c[2] - h], NX), ([c[0] - h, 0.0, c[2] - h], Z)] {
        let f = Fr::wall(o, u);
        let (y0, y1) = (c[1] + 0.1 + shaft * 0.16, c[1] + 0.1 + shaft * 0.62);
        let mut niche = vec![[h - w * 0.2, y0], [h + w * 0.2, y0]];
        niche.extend(arch(h, y1, w * 0.2, 3).iter().rev());
        flat(k.b(ST), &f, &niche, 0.004);
        slab(k.b(DR + 1), &f, &[[-0.03, top - 0.02], [w + 0.03, top - 0.02], [h, top + w * 0.75]], [-0.02, 0.05]);
    }
    let base = ngon([c[0], top + 0.07, c[2]], h * 1.25, 4, PI * 0.25);
    let tip = [c[0], top + 0.07 + spire, c[2]];
    prism(k.b(DR), &base, &[tip; 4]);
    turned(k.b(DR + 1), [tip[0], tip[1] - 0.12, tip[2]], &[[0.0, 0.02], [0.06, 0.075], [0.12, 0.03], [0.26, 0.0]], 4, PI * 0.25, 1.0);
}

/// A stone stack on `c` (x, z) from `y[0]` to `y[1]` with a cap and pots.
fn chimney(k: &mut Kit, c: P2, half: P2, y: P2, pots: u32, seed: u32) {
    let (x, z) = ([c[0] - half[0], c[0] + half[0]], [c[1] - half[1], c[1] + half[1]]);
    tower(k, x, z, y, &BLOCKS, seed);
    wbox(k.b(DR), [x[0] - 0.12, x[1] + 0.12], [y[1], y[1] + 0.17], [z[0] - 0.12, z[1] + 0.12]);
    wbox(k.b(DR + 1), [x[0] - 0.04, x[1] + 0.04], [y[1] + 0.17, y[1] + 0.3], [z[0] - 0.04, z[1] + 0.04]);
    for i in 0..pots {
        let t = if pots > 1 { i as f32 / (pots - 1) as f32 - 0.5 } else { 0.0 };
        let (px, pz) = (c[0] + t * (half[0] * 2.0 - 0.36), c[1] + if i % 2 == 1 { -0.1 } else { 0.08 } * half[1].min(1.0));
        let s = if i % 2 == 1 { 1.25 } else { 1.0 };
        let base = [px, y[1] + 0.3, pz];
        turned(k.b(DR - (i as usize % 2)), base, &[[0.0, 0.15], [0.06, 0.17], [0.1, 0.125], [0.5, 0.105], [0.52, 0.14], [0.6, 0.14]], 8, 0.0, s);
        face(k.b(INK), &ngon([px, y[1] + 0.3 + 0.6 * s - 0.01, pz], 0.1 * s, 8, 0.0), UP);
    }
}

// ---- cloth, lanterns and goods ---------------------------------------------

/// A striped cloth awning on the wall `f`: from `top` on the wall out by
/// `out` and down by `drop`, over `u`, with a scalloped valance, a pole
/// along its edge and braces back to the wall.
#[allow(clippy::too_many_arguments)]
fn awning(k: &mut Kit, f: &Fr, u: P2, top: f32, out: f32, drop: f32, panels: u32, seed: u32) {
    let mut r = Rng::new(seed);
    let pw = (u[1] - u[0]) / panels as f32;
    let slope = normalize([0.0, -drop, out]);
    for i in 0..panels {
        let (a, c) = (u[0] + i as f32 * pw, u[0] + (i + 1) as f32 * pw);
        let tone = CL + (i as usize % 2);
        let sag = r.r(0.02, 0.06);
        // The sheet in two lengths with a little sag, then the valance.
        let row = |t: f32, s: f32| [f.at(a, top - drop * t - s, 0.04 + out * t), f.at(c, top - drop * t - s, 0.04 + out * t)];
        let (r0, r1, r2) = (row(0.0, 0.0), row(0.55, sag), row(1.0, 0.0));
        for (p, q) in [(r0, r1), (r1, r2)] {
            let quad = [p[0], p[1], q[1], q[0]];
            let under = quad.map(|x| add(x, [0.0, -0.025, 0.0]));
            prism(k.b(tone), &quad, &under);
        }
        let e = out + 0.04;
        let (y, h) = (top - drop, r.r(0.24, 0.31));
        let val = [[a, y + 0.02], [c, y + 0.02], [c, y - h * 0.72], [(a + c) * 0.5, y - h], [a, y - h * 0.78]];
        let pts: Vec<V3> = val.iter().map(|p| f.at(p[0], p[1], e + (y - p[1]) * 0.12)).collect();
        let back: Vec<V3> = pts.iter().map(|p| sub(*p, mul(f.n, 0.02))).collect();
        prism(k.b(tone), &pts, &back);
        if k.fine {
            // A fold drawn down each panel.
            let m = lerp(a, c, r.r(0.3, 0.7));
            let p = |t: f32| add(f.at(m, top - drop * t - sag * (1.0 - (2.0 * t - 1.1).abs()).max(0.0), 0.04 + out * t), [0.0, 0.006, 0.0]);
            let (p0, p1) = (p(0.12), p(0.9));
            let side = mul(f.u, 0.008);
            face(k.b(CL + 1 - (i as usize % 2)), &[sub(p0, side), add(p0, side), add(p1, side), sub(p1, side)], cross(f.u, slope));
        }
    }
    // The pole along the edge and the braces.
    let (pa, pc) = (f.at(u[0] - 0.08, top - drop + 0.01, out + 0.02), f.at(u[1] + 0.08, top - drop + 0.01, out + 0.02));
    beam3(k.b(TI), pa, pc, 0.07, 0.07);
    for p in [pa, pc] {
        turned(k.b(IRON), [p[0], p[1] - 0.06, p[2]], &[[0.0, 0.0], [0.03, 0.055], [0.09, 0.055], [0.12, 0.0]], 6, 0.0, 1.0);
    }
    for uu in [u[0] + 0.06, u[1] - 0.06] {
        beam3(k.b(TI + 1), f.at(uu, top - drop - 0.75, 0.09), f.at(uu, top - drop - 0.02, out - 0.05), 0.07, 0.07);
    }
}

/// A lantern hung from `top`: an iron cage round a glowing light.
fn lantern(k: &mut Kit, top: V3, s: f32) {
    let base = [top[0], top[1] - 0.72 * s, top[2]];
    let q = PI * 0.25;
    turned(k.b(IRON), base, &[[0.0, 0.0], [0.05, 0.05], [0.09, 0.1], [0.12, 0.12]], 4, q, s);
    turned(k.b(LAMP), base, &[[0.12, 0.105], [0.44, 0.155]], 4, q, s);
    turned(k.b(IRON), base, &[[0.44, 0.19], [0.47, 0.19], [0.58, 0.07], [0.62, 0.035], [0.72, 0.02]], 4, q, s);
    for i in 0..4 {
        let a = q + i as f32 * PI * 0.5;
        let p = |h: f32, rr: f32| [base[0] + a.cos() * rr * s, base[1] + h * s, base[2] + a.sin() * rr * s];
        beam3(k.b(IRON), p(0.11, 0.115), p(0.45, 0.165), 0.026 * s, 0.026 * s);
    }
    for (i, a) in [0.0f32, PI * 0.5].into_iter().enumerate() {
        // A bar across each pane.
        let (dx, dz) = (a.cos(), a.sin());
        let rr = 0.094 * s;
        for sd in [-1.0f32, 1.0] {
            let c = [base[0] - dz * rr * sd, base[1] + 0.28 * s, base[2] + dx * rr * sd];
            let h = 0.1 * s;
            beam3(k.b(IRON), [c[0] - dx * h, c[1], c[2] - dz * h], [c[0] + dx * h, c[1], c[2] + dz * h], 0.014 * s, 0.014 * s + i as f32 * 0.001);
        }
    }
}

/// A lantern on a bracket standing `reach` out of the wall at (u, y).
fn bracket_lantern(k: &mut Kit, f: &Fr, u: f32, y: f32, d: f32, reach: f32) {
    beam3(k.b(IRON), f.at(u, y, d), f.at(u, y, d + reach), 0.04, 0.04);
    beam3(k.b(IRON), f.at(u, y - 0.32, d), f.at(u, y - 0.03, d + reach * 0.7), 0.03, 0.03);
    fbox(k.b(IRON), f, [u - 0.05, u + 0.05], [y - 0.4, y + 0.08], [d, d + 0.03]);
    turned(k.b(IRON), f.at(u, y - 0.03, d + reach), &[[0.0, 0.03], [0.05, 0.05], [0.1, 0.0]], 6, 0.0, 1.0);
    lantern(k, f.at(u, y - 0.02, d + reach - 0.04), 0.95);
}

/// A barrel of staves in two tones under iron hoops.
fn barrel(k: &mut Kit, c: V3, r: f32, h: f32) {
    let prof = [[0.0, 0.82], [0.16, 0.94], [0.5, 1.0], [0.84, 0.94], [1.0, 0.82]];
    let sides = 12;
    let axis = [c[0], c[1] + h * 0.5, c[2]];
    for w in prof.windows(2) {
        let a = ngon([c[0], c[1] + w[0][0] * h, c[2]], w[0][1] * r, sides, 0.0);
        let d = ngon([c[0], c[1] + w[1][0] * h, c[2]], w[1][1] * r, sides, 0.0);
        for i in 0..sides {
            let j = (i + 1) % sides;
            face_away(k.b(WD + i % 2), &[a[i], a[j], d[j], d[i]], axis);
        }
    }
    for (y, rr) in [(0.1, 0.9), (0.3, 0.975), (0.66, 0.985), (0.86, 0.925)] {
        turned(k.b(IRON), [c[0], c[1] + y * h, c[2]], &[[0.0, rr * r + 0.014], [0.055, (rr + 0.012) * r + 0.014]], sides, 0.0, 1.0);
    }
    face(k.b(WD + 1), &ngon([c[0], c[1] + h - 0.035, c[2]], 0.8 * r, sides, 0.0), UP);
    face(k.b(INK), &ngon([c[0], c[1] + h - 0.002, c[2]], 0.83 * r, sides, 0.0), UP);
    face(k.b(WD), &ngon([c[0], c[1] + h - 0.001, c[2]], 0.74 * r, sides, 0.0), UP);
}

/// A boarded crate on `c` (its base's middle).
fn crate_box(k: &mut Kit, c: V3, s: V3) {
    let (hx, hz) = (s[0] * 0.5, s[2] * 0.5);
    wbox(k.b(WD + 1), [c[0] - hx, c[0] + hx], [c[1], c[1] + s[1]], [c[2] - hz, c[2] + hz]);
    for (o, u, w) in [([c[0] - hx, 0.0, c[2] + hz], X, s[0]), ([c[0] + hx, 0.0, c[2] + hz], NZ, s[2]), ([c[0] + hx, 0.0, c[2] - hz], NX, s[0]), ([c[0] - hx, 0.0, c[2] - hz], Z, s[2])] {
        let f = Fr::wall(o, u);
        let (y0, y1) = (c[1], c[1] + s[1]);
        let b = 0.075;
        fbox(k.b(WD), &f, [0.0, w], [y0, y0 + b], [0.0, 0.03]);
        fbox(k.b(WD), &f, [0.0, w], [y1 - b, y1], [0.0, 0.03]);
        fbox(k.b(WD), &f, [0.0, b], [y0 + b, y1 - b], [0.0, 0.028]);
        fbox(k.b(WD), &f, [w - b, w], [y0 + b, y1 - b], [0.0, 0.028]);
        bar(k.b(WD), &f, [b, y0 + b], [w - b, y1 - b], 0.065, [0.0, 0.02]);
        bar(k.b(WD), &f, [b, y1 - b], [w - b, y0 + b], 0.065, [0.0, 0.014]);
    }
    let t = Fr::new([c[0] - hx, c[1] + s[1], c[2] + hz], X, NZ);
    for i in 0..3 {
        let a = i as f32 * s[0] / 3.0;
        fbox(k.b(WD), &t, [a + 0.012, a + s[0] / 3.0 - 0.012], [0.01, s[2] - 0.01], [0.0, 0.02]);
    }
}

/// A round thing (an apple, a stone) sitting on `c`.
fn ball(m: &mut MeshBuilder, c: V3, r: f32) {
    turned(m, c, &[[0.0, 0.0], [0.3, 0.76], [1.0, 1.0], [1.7, 0.76], [2.0, 0.0]], 6, 0.3, r);
}

/// A pile of apples on `c`.
fn pile(k: &mut Kit, c: V3, n: u32, spread: f32, seed: u32) {
    let mut r = Rng::new(seed);
    for i in 0..n {
        let (a, d) = (r.r(0.0, 2.0 * PI), spread * r.r(0.25, 1.0));
        let top = i >= n * 2 / 3;
        let (d, y) = if top { (d * 0.35, 0.1) } else { (d, 0.0) };
        ball(k.b(DR - 1 + r.pick(3)), [c[0] + a.cos() * d, c[1] + y, c[2] + a.sin() * d], r.r(0.06, 0.08));
    }
}

/// A bottle standing on `c`.
fn bottle(k: &mut Kit, c: V3, s: f32, tone: usize) {
    turned(k.b(tone), c, &[[0.0, 0.035], [0.015, 0.05], [0.11, 0.05], [0.15, 0.018], [0.2, 0.018], [0.205, 0.027], [0.225, 0.027]], 6, 0.0, s);
}

/// A row of bottles along `f.u` from `a`.
fn bottles(k: &mut Kit, a: V3, dir: V3, n: u32, gap: f32, seed: u32) {
    let mut r = Rng::new(seed);
    for i in 0..n {
        let tone = [GLASS, ST + 2, GLASS_DEEP, DR, IRON, DR + 1][r.pick(6)];
        bottle(k, add(a, mul(dir, i as f32 * gap + r.r(-0.02, 0.02))), r.r(0.85, 1.5), tone);
    }
}

// ---- ivy ---------------------------------------------------------------------

/// An ivy leaf's outline: (degrees from its tip, radius).
const LEAF: [P2; 10] = [[0.0, 1.0], [30.0, 0.62], [62.0, 0.86], [96.0, 0.56], [128.0, 0.62], [180.0, 0.2], [232.0, 0.62], [264.0, 0.56], [298.0, 0.86], [330.0, 0.62]];

/// A five-lobed leaf at `c` in the plane of `ex` (across) and `ey` (to its
/// tip).
fn leaf(k: &mut Kit, c: V3, ex: V3, ey: V3, size: f32, tone: usize, both: bool) {
    let n = normalize(cross(ex, ey));
    let at = |x: f32, y: f32, d: f32| add(c, add(add(mul(ex, x * size), mul(ey, y * size)), mul(n, d)));
    let mut pts = vec![at(0.0, 0.0, 0.0)];
    pts.extend(LEAF.iter().map(|p| {
        let a = p[0].to_radians();
        at(a.sin() * p[1], a.cos() * p[1], 0.0)
    }));
    pts.push(pts[1]);
    face(k.b(tone), &pts, n);
    if both {
        let back: Vec<V3> = pts.iter().map(|p| sub(*p, mul(n, 0.004))).collect();
        face(k.b(IVY + 1), &back, mul(n, -1.0));
    }
    if k.fine {
        // The midrib and two side veins, drawn.
        let w = 0.025;
        face(k.b(IVY + 1 - (tone - IVY).min(1)), &[at(-w, -0.1, 0.003), at(w, -0.1, 0.003), at(0.0, 0.85, 0.003)], n);
        for s in [-1.0f32, 1.0] {
            face(k.b(IVY + 1 - (tone - IVY).min(1)), &[at(0.0, 0.02, 0.003), at(s * 0.04, -0.03, 0.003), at(s * 0.62, 0.3, 0.003)], n);
        }
    }
}

/// Ivy along a line of points (u, v) on a surface: a stem, and `count`
/// leaves scattered `spread` round it, each turned and tilted its own way,
/// most with their tips down.
#[allow(clippy::too_many_arguments)]
fn vine(k: &mut Kit, f: &Fr, pts: &[P2], d: f32, spread: f32, count: u32, size: P2, both: bool, seed: u32) {
    let count = (count as f32 * k.ivy).round() as u32;
    if count == 0 || pts.len() < 2 {
        return;
    }
    let mut r = Rng::new(seed);
    strip(k.b(IVY + 1), f, pts, 0.03, [d - 0.03, d]);
    let segs = pts.len() - 1;
    for i in 0..count {
        let t = (i as f32 + r.f()) / count as f32 * segs as f32;
        let s = (t as usize).min(segs - 1);
        let (p, q) = (pts[s], pts[s + 1]);
        let tt = t - s as f32;
        let (cu, cv) = (lerp(p[0], q[0], tt) + r.r(-spread, spread), lerp(p[1], q[1], tt) + r.r(-spread, spread) * 0.7);
        let turn = PI + r.r(-0.9, 0.9);
        let (ca, sa) = (turn.cos(), turn.sin());
        let ex = f.dir(ca, sa);
        let ey = f.dir(-sa, ca);
        let n = normalize(add(f.n, add(mul(ex, r.r(-0.45, 0.45)), mul(ey, r.r(-0.5, 0.25)))));
        let ex = normalize(sub(ex, mul(n, dot(ex, n))));
        let ey = cross(n, ex);
        let sz = r.r(size[0], size[1]) * 1.3;
        leaf(k, f.at(cu, cv, d + r.r(0.01, 0.1)), ex, ey, sz, IVY + usize::from(r.chance(0.3)), both);
    }
}

/// A tuft of blades growing from `c`.
fn tuft(k: &mut Kit, c: V3, seed: u32) {
    let mut r = Rng::new(seed);
    for _ in 0..(5.0 * k.ivy.min(1.0)) as u32 {
        let a = r.r(0.0, 2.0 * PI);
        let (dx, dz) = (a.cos(), a.sin());
        let (h, lean, w) = (r.r(0.1, 0.24), r.r(0.03, 0.12), 0.018);
        let tip = [c[0] + dx * lean, c[1] + h, c[2] + dz * lean];
        let pts = [[c[0] - dz * w, c[1], c[2] + dx * w], [c[0] + dz * w, c[1], c[2] - dx * w], tip];
        let tone = IVY + r.pick(2);
        if let Some(n) = own_normal(&pts) {
            let n = if n[1] < 0.0 { mul(n, -1.0) } else { n };
            face(k.b(tone), &pts, n);
            let back = pts.map(|p| sub(p, mul(n, 0.003)));
            face(k.b(IVY + 1), &back, mul(n, -1.0));
        }
    }
}

// ---- the plot ----------------------------------------------------------------

/// The cobbled plot over `x` x `z`, its edge a kerb of bigger stones; no
/// cobbles are laid under the `foot`prints (x0, z0, x1, z1).
fn plot(k: &mut Kit, x: P2, z: P2, foot: &[[f32; 4]], seed: u32) {
    wbox(k.b(INK), x, [0.0, PAVE - 0.07], z);
    let top = Fr::new([x[0], PAVE - 0.06, z[1]], X, NZ);
    let holes: Vec<[f32; 4]> = foot.iter().map(|h| [h[0] - x[0], z[1] - h[3], h[2] - x[0], z[1] - h[1]]).collect();
    stonework(k, &top, [0.0, x[1] - x[0]], [0.0, z[1] - z[0]], &holes, &[], None, &COBBLE, seed);
    let (w, d) = (x[1] - x[0], z[1] - z[0]);
    let y = [0.0, PAVE - 0.012];
    stonework(k, &Fr::wall([x[0], 0.0, z[1]], X), [0.0, w], y, &[], &[], None, &KERB, seed ^ 0x41);
    stonework(k, &Fr::wall([x[1], 0.0, z[1]], NZ), [0.0, d], y, &[], &[], None, &KERB, seed ^ 0x42);
    stonework(k, &Fr::wall([x[1], 0.0, z[0]], NX), [0.0, w], y, &[], &[], None, &KERB, seed ^ 0x43);
    stonework(k, &Fr::wall([x[0], 0.0, z[0]], Z), [0.0, d], y, &[], &[], None, &KERB, seed ^ 0x44);
}

/// Stone steps up to the porch: each a row of blocks.
fn steps(k: &mut Kit, x: P2, z0: f32, seed: u32) {
    let mut r = Rng::new(seed);
    for i in 0..4 {
        let (y0, y1) = (PAVE + i as f32 * RISE - 0.02, PAVE + (i + 1) as f32 * RISE);
        let z1 = z0 + GOING * (4 - i) as f32;
        wbox(k.b(INK), [x[0] + 0.02, x[1] - 0.02], [y0, y1 - 0.02], [z0 - 0.3, z1 - 0.02]);
        let mut a = x[0];
        while a < x[1] - 0.01 {
            let mut c = a + r.r(0.5, 0.8);
            if x[1] - c < 0.3 {
                c = x[1];
            }
            let tone = [PV + 1, PV + 2, PV + 2, DR][r.pick(4)];
            let lift = r.r(-0.012, 0.006);
            wbox(k.b(tone), [a + 0.018, c - 0.018], [y0 + 0.01, y1 + lift], [z1 - GOING - 0.05, z1]);
            if k.fine && r.chance(0.6) {
                let f = Fr::wall([a, 0.0, z1], X);
                flat(k.b(HI), &f, &rect([0.05, (c - a) * r.r(0.5, 0.9)], [y1 + lift - 0.035, y1 + lift - 0.012]), 0.003);
            }
            a = c;
        }
    }
}

// ---- the stall wing ------------------------------------------------------------

/// The open stall in the wall `f` over `u`: a counter with its cloth and
/// wares, the room behind with shelves, braces in the corners and a lantern.
fn stall(k: &mut Kit, f: &Fr, u: P2, head: f32, goods: bool, seed: u32) {
    let mut r = Rng::new(seed);
    let deep = 1.3;
    // The room: back, sides, ceiling and floor, all in shade.
    let c = |uu: f32, y: f32, d: f32| f.at(uu, y, d);
    face(k.b(ROOM), &[c(u[0], PAVE, -deep), c(u[1], PAVE, -deep), c(u[1], head, -deep), c(u[0], head, -deep)], f.n);
    face(k.b(INK), &[c(u[0], PAVE, -deep), c(u[0], PAVE, 0.0), c(u[0], head, 0.0), c(u[0], head, -deep)], f.u);
    face(k.b(INK), &[c(u[1], PAVE, -deep), c(u[1], PAVE, 0.0), c(u[1], head, 0.0), c(u[1], head, -deep)], mul(f.u, -1.0));
    face(k.b(INK), &[c(u[0], head, -deep), c(u[1], head, -deep), c(u[1], head, 0.0), c(u[0], head, 0.0)], DOWN);
    face(k.b(PL + 1), &[c(u[0], PAVE, -deep), c(u[1], PAVE, -deep), c(u[1], PAVE, 0.0), c(u[0], PAVE, 0.0)], UP);
    let back = f.out(-deep);
    // The back wall's boards, two shelves and what stands on them.
    let mut x = u[0] + 0.02;
    while x < u[1] - 0.05 {
        let w = r.r(0.2, 0.32).min(u[1] - 0.02 - x);
        stroke(k.b(INK), &back, [x + w, PAVE + 0.02], [x + w, head - 0.02], 0.018, 0.004);
        x += w;
    }
    let w = u[1] - u[0];
    for (y, a, c2) in [(1.72, 0.12, 0.5), (2.12, 0.1, 0.42)] {
        fbox(k.b(TI), &back, [u[0] + w * a, u[0] + w * c2], [y - 0.05, y], [0.0, 0.26]);
        if goods {
            bottles(k, back.at(u[0] + w * a + 0.1, y, 0.14), f.u, (w * (c2 - a) / 0.2) as u32, 0.2, seed ^ (y * 10.0) as u32);
        }
    }
    // The counter: a top on a plank front between the posts.
    let top = PAVE + 0.98;
    let mut x = u[0];
    while x < u[1] - 0.02 {
        let pw = r.r(0.2, 0.3).min(u[1] - x);
        fbox(k.b(WD + r.pick(2)), f, [x + 0.01, x + pw - 0.01], [PAVE + 0.16, top - 0.07], [-0.03, 0.03]);
        x += pw;
    }
    fbox(k.b(TI), f, [u[0], u[1]], [PAVE, PAVE + 0.16], [-0.03, 0.07]);
    let t = Fr::new(f.at(u[0] - 0.05, top - 0.07, 0.16), f.u, mul(f.n, -1.0));
    prism(k.b(TI + 1), &rect([0.0, w + 0.1], [0.0, 0.62]).map(|p| t.at(p[0], p[1], 0.0)), &rect([0.0, w + 0.1], [0.0, 0.62]).map(|p| t.at(p[0], p[1], 0.07)));
    if k.fine {
        flat(k.b(HI), f, &rect([u[0], u[1] - w * 0.3], [top - 0.03, top - 0.008]), 0.163);
    }
    // The cloth over the counter's front.
    let (ca, cc) = (u[0] + w * 0.6, u[0] + w * 0.86);
    let cloth = [[ca, top + 0.006], [cc, top + 0.006], [cc, top - 0.5], [(ca + cc) * 0.5 + 0.05, top - 0.62], [ca, top - 0.52]];
    slab(k.b(CL), f, &cloth, [0.16, 0.185]);
    prism(k.b(CL), &rect([ca, cc], [0.0, 0.4]).map(|p| f.at(p[0], top + 0.005, 0.17 - p[1])), &rect([ca, cc], [0.0, 0.4]).map(|p| f.at(p[0], top + 0.02, 0.17 - p[1])));
    if k.fine {
        for i in 0..3 {
            let x = lerp(ca, cc, 0.2 + 0.3 * i as f32);
            stroke(k.b(CL + 1), f, [x, top - 0.05], [x + 0.02, top - 0.42], 0.016, 0.188);
        }
        strip(k.b(CL + 1), f, &[[ca + 0.03, top - 0.44], [(ca + cc) * 0.5 + 0.05, top - 0.54], [cc - 0.03, top - 0.42]], 0.02, [0.185, 0.19]);
    }
    if goods {
        // Bottles in a row, a bowl of apples and a stack of wrapped goods.
        bottles(k, f.at(u[0] + 0.2, top, -0.12), f.u, 5, 0.23, seed ^ 0x77);
        let bowl = f.at(u[0] + w * 0.55, top, -0.1);
        turned(k.b(WD), bowl, &[[0.0, 0.1], [0.02, 0.14], [0.09, 0.2], [0.1, 0.18]], 8, 0.0, 1.0);
        pile(k, add(bowl, [0.0, 0.05, 0.0]), 7, 0.12, seed ^ 0x78);
        for i in 0..4 {
            let (a, y) = (u[0] + w * 0.8 + r.r(-0.03, 0.03), top + i as f32 * 0.085);
            let s = f.at(a, y, -0.2);
            wbox(k.b(DR - (i % 2)), [s[0] - 0.19 + i as f32 * 0.012, s[0] + 0.19 - i as f32 * 0.012], [y + 0.004, y + 0.08], [s[2] - 0.14, s[2] + 0.14]);
        }
    }
    // Arched braces in the opening's corners, and the lantern.
    for s in [0usize, 1] {
        let (x0, sg) = if s == 0 { (u[0], 1.0) } else { (u[1], -1.0) };
        let pts: Vec<P2> = (0..=5)
            .map(|i| {
                let a = i as f32 / 5.0 * PI * 0.5;
                [x0 + sg * 0.62 * (1.0 - a.cos()), head - 0.62 + 0.62 * a.sin()]
            })
            .collect();
        strip(k.b(TI + 1), f, &pts, 0.11, [-0.04, 0.05]);
    }
    beam3(k.b(IRON), f.at(u[0] + w * 0.52, head, -0.25), f.at(u[0] + w * 0.52, head - 0.2, -0.25), 0.02, 0.02);
    lantern(k, f.at(u[0] + w * 0.52, head - 0.18, -0.25), 1.05);
}

/// The stall wing: the timber ground floor round its stall, the jettied
/// storey and its gable, and its roof.
fn stall_wing(k: &mut Kit, x0: f32, zb: f32, goods: bool, seed: u32) {
    let w = XL1 - x0;
    let half = w * 0.5;
    let al = EL + half * PITCH_L.to_radians().tan();
    let front = Fr::wall([x0, 0.0, ZF], X);
    // The ground floor's front: a lattice window, the stall, another window.
    let (uo0, uo1) = (1.42, w - 1.16);
    let head = 2.72;
    let sill = PAVE + 0.2;
    framed(k, &front, [0.0, w], [PAVE, JET], None, &[[uo0, PAVE, uo1, head]], &[0.1, uo0 - 0.1, uo1 + 0.1, w - 0.1], &[sill, head + 0.12, JET - 0.12], &[[0.26, sill + 0.1, 1.2, sill + 0.75], [0.26, sill + 0.75, 1.2, sill + 0.1], [uo1 + 0.24, sill + 0.1, w - 0.24, sill + 0.75], [uo1 + 0.24, sill + 0.75, w - 0.24, sill + 0.1]], seed);
    lattice(k, &front, &Win { cx: 0.76, sill: 1.32, hw: 0.24, spring: 2.0 });
    lattice(k, &front, &Win { cx: (uo1 + w) * 0.5 + 0.05, sill: 1.32, hw: 0.24, spring: 2.0 });
    stall(k, &front, [uo0, uo1], head, goods, seed ^ 0x51);
    // Stone pads under the posts.
    for pu in [0.1, uo0 - 0.1, uo1 + 0.1] {
        fbox(k.b(DR), &front, [pu - 0.19, pu + 0.19], [PAVE - 0.01, PAVE + 0.24], [0.0, 0.15]);
    }
    // The jetty: joist ends, brackets, the soffit and the bressummer.
    let upper = Fr::wall([x0, 0.0, ZF + JETTY], X);
    face(k.b(INK), &[front.at(0.0, JET - 0.02, 0.0), front.at(w, JET - 0.02, 0.0), front.at(w, JET - 0.02, JETTY), front.at(0.0, JET - 0.02, JETTY)], DOWN);
    let mut u = 0.3;
    while u < w - 0.2 {
        fbox(k.b(TI), &front, [u - 0.07, u + 0.07], [JET - 0.2, JET - 0.02], [0.05, JETTY + 0.05]);
        u += 0.52;
    }
    for pu in [0.1, uo0 - 0.1, uo1 + 0.1, w - 0.1] {
        dprism(k.b(TI + 1), &front, &[[0.07, JET - 0.2], [0.07, JET - 0.62], [0.13, JET - 0.62], [JETTY + 0.02, JET - 0.2]], [pu - 0.07, pu + 0.07]);
    }
    fbox(k.b(TI + 1), &upper, [-0.04, w + 0.04], [JET - 0.03, JET + 0.25], [0.0, 0.1]);
    if k.fine {
        flat(k.b(HI), &upper, &rect([0.1, w * 0.6], [JET + 0.2, JET + 0.228]), 0.103);
        let mut u = 0.35;
        while u < w {
            flat(k.b(INK), &upper, &rect([u - 0.02, u + 0.02], [JET + 0.09, JET + 0.13]), 0.103);
            u += 0.7;
        }
    }
    // The jettied storey and its gable.
    let win = Win { cx: half, sill: JET + 1.0, hw: 0.5, spring: JET + 1.95 };
    let hole = win.hole();
    let gable = [[0.0, JET + 0.25], [w, JET + 0.25], [w, EL], [half, al], [0.0, EL]];
    let collar = lerp(EL, al, 0.5);
    framed(
        k,
        &upper,
        [0.0, w],
        [JET + 0.25, al],
        Some(&gable),
        &[hole],
        &[0.1, hole[0] - 0.1, hole[2] + 0.1, w - 0.1, half],
        &[EL, collar, JET + 1.0],
        &[[0.24, JET + 0.4, hole[0] - 0.24, EL - 0.2], [w - 0.24, JET + 0.4, hole[2] + 0.24, EL - 0.2], [half - 0.9, EL + 0.2, half - 0.15, collar - 0.15], [half + 0.9, EL + 0.2, half + 0.15, collar - 0.15]],
        seed ^ 0x52,
    );
    flat(k.b(PL), &upper, &rect([hole[0], hole[2]], [hole[1], hole[3]]), 0.001);
    window(k, &upper, &win, 0.07, TI, seed ^ 0x53);
    // A trefoil cut in the gable's head.
    roundel(k, &upper, [half, lerp(collar, al, 0.36)], 0.2, 3, TI + 1, [0.0, 0.09]);
    // The flower box under the window, on two brackets.
    let by = JET + 0.62;
    fbox(k.b(WD), &upper, [half - 0.75, half + 0.75], [by, by + 0.26], [0.1, 0.4]);
    fbox(k.b(TI + 1), &upper, [half - 0.78, half + 0.78], [by + 0.2, by + 0.27], [0.1, 0.43]);
    for s in [-1.0f32, 1.0] {
        dprism(k.b(TI + 1), &upper, &[[0.1, by], [0.1, by - 0.3], [0.36, by]], [half + s * 0.55 - 0.05, half + s * 0.55 + 0.05]);
    }
    // The other walls: plainer framing.
    let left = Fr::wall([x0, 0.0, zb], Z);
    let d = ZF - zb;
    framed(k, &left, [0.0, d], [PAVE, JET], None, &[], &[0.1, d * 0.5, d - 0.1], &[sill, JET - 0.12], &[[0.24, sill + 0.1, d * 0.5 - 0.12, JET - 0.3], [d - 0.24, sill + 0.1, d * 0.5 + 0.12, JET - 0.3]], seed ^ 0x54);
    framed(k, &left, [0.0, d + JETTY], [JET, EL], None, &[], &[0.1, d * 0.5, d + JETTY - 0.1], &[JET + 0.1, EL - 0.1], &[[0.24, JET + 0.3, d * 0.5 - 0.12, EL - 0.3]], seed ^ 0x55);
    lattice(k, &left, &Win { cx: d * 0.75, sill: JET + 0.55, hw: 0.22, spring: JET + 1.1 });
    let right = Fr::wall([XL1, 0.0, ZF + JETTY], NZ);
    framed(k, &right, [0.0, d + JETTY], [JET, EL], None, &[], &[0.1, d + JETTY - 0.1], &[JET + 0.1, EL - 0.1], &[], seed ^ 0x56);
    framed(k, &Fr::wall([XL1, 0.0, ZF], NZ), [0.0, d], [PAVE, JET], None, &[], &[0.1, d - 0.1], &[sill], &[], seed ^ 0x57);
    let back = Fr::wall([XL1, 0.0, zb], NX);
    let bg = [[0.0, PAVE], [w, PAVE], [w, EL], [half, al], [0.0, EL]];
    framed(k, &back, [0.0, w], [PAVE, al], Some(&bg), &[], &[0.1, w * 0.33, w * 0.67, w - 0.1], &[sill, JET, EL, collar], &[[0.24, sill + 0.1, w * 0.33 - 0.12, JET - 0.2], [w - 0.24, sill + 0.1, w * 0.67 + 0.12, JET - 0.2]], seed ^ 0x58);
    roof(
        k,
        &Roof { at: Loc { o: [x0 + half, 0.0, 0.0], ax: X, az: Z }, half, eave: EL, apex: al, z: [zb - 0.3, ZF + JETTY + 0.42], flare: 0.75, ends: [true, true], crest: true },
        seed ^ 0x59,
    );
    // The awning over the stall and the window beside it.
    awning(k, &front, [0.04, uo1 + 0.2], JET - 0.18, 1.55, 0.62, 7, seed ^ 0x5a);
    // Ivy: hanging at the corner, round the flower box, up the roof's edge.
    vine(k, &front, &[[-0.12, JET + 0.5], [-0.2, JET - 0.3], [-0.14, 2.3], [-0.24, 1.55]], JETTY + 0.12, 0.26, 44, [0.14, 0.24], true, seed ^ 0x5b);
    vine(k, &upper, &[[half - 0.8, by + 0.3], [half - 0.2, by + 0.38], [half + 0.5, by + 0.3], [half + 0.85, by + 0.2]], 0.36, 0.2, 40, [0.13, 0.22], true, seed ^ 0x5c);
    vine(k, &upper, &[[half - 0.6, by + 0.2], [half - 0.66, by - 0.3], [half - 0.6, by - 0.62]], 0.4, 0.1, 9, [0.12, 0.19], true, seed ^ 0x5d);
    vine(k, &upper, &[[-0.1, JET + 0.7], [-0.02, JET + 1.3], [0.2, EL - 0.3]], 0.1, 0.2, 14, [0.13, 0.21], true, seed ^ 0x5e);
    let rise = al - EL;
    let slope = Fr::new([XL1, EL, ZF + JETTY + 0.42], NZ, normalize([-half, rise, 0.0]));
    vine(k, &slope, &[[0.12, -0.3], [0.2, 0.7], [0.5, 1.6], [0.42, 2.4]], 0.07, 0.3, 30, [0.14, 0.24], false, seed ^ 0x5f);
}

// ---- the link ----------------------------------------------------------------

/// The link between the wings: a framed front with one more lattice window
/// under a small awning, a low roof across and a stack behind.
fn link(k: &mut Kit, zb: f32, seed: u32) {
    let w = XR0 - XL1;
    let front = Fr::wall([XL1, 0.0, ZF], X);
    let top = 4.35;
    let sill = PAVE + 0.2;
    framed(k, &front, [0.0, w], [PAVE, top], None, &[], &[0.02, w - 0.1], &[sill, 2.84, JET + 0.05, top - 0.1], &[[0.2, JET + 0.25, w - 0.25, top - 0.25], [0.2, sill + 0.1, w - 0.25, sill + 0.75]], seed);
    lattice(k, &front, &Win { cx: w * 0.5 - 0.04, sill: 1.32, hw: 0.25, spring: 2.0 });
    awning(k, &front, [0.14, w - 0.12], 2.84, 0.95, 0.5, 3, seed ^ 0x61);
    let back = Fr::wall([XR0, 0.0, zb + 0.4], NX);
    stonework(k, &back, [0.0, w], [PAVE, top], &[], &[], None, &RUBBLE, seed ^ 0x62);
    // The low roof across, its ridge from wing to wing.
    let zc = (ZF + zb + 0.4) * 0.5;
    roof(
        k,
        &Roof { at: Loc { o: [0.0, 0.0, zc], ax: NZ, az: X }, half: ZF - zc + 0.12, eave: top, apex: 6.7, z: [XL1 - 1.25, XR0 + 0.75], flare: 0.0, ends: [false, false], crest: true },
        seed ^ 0x63,
    );
    chimney(k, [XL1 + 0.5, zc - 1.25], [0.54, 0.42], [4.2, 8.2], 3, seed ^ 0x64);
}

// ---- the stone wing ------------------------------------------------------------

/// A stepped pier standing out of the wall `f` over `u`: three stages with
/// weathered offsets, and a pinnacle on top.
fn pier(k: &mut Kit, f: &Fr, u: P2, depth: f32, tops: [f32; 3], seed: u32) {
    let mut y0 = PAVE - 0.01;
    let (mut a, mut c, mut d) = (u[0], u[1], depth);
    for (i, &y1) in tops.iter().enumerate() {
        block(k, f, [a, c], [y0, y1], d, &BLOCKS, seed ^ (i as u32 * 31 + 3));
        if i == 0 {
            // A base course standing a little further out.
            block(k, f, [a - 0.06, c + 0.06], [y0, y0 + 0.36], d + 0.07, &BLOCKS, seed ^ 0x99);
            dprism(k.b(DR), f, &[[0.0, y0 + 0.36], [d + 0.13, y0 + 0.36], [d + 0.06, y0 + 0.5], [0.0, y0 + 0.5]], [a - 0.07, c + 0.07]);
        }
        let (na, nc, nd) = (a + 0.05, c - 0.05, d - 0.1);
        let ring = |aa: f32, cc: f32, dd: f32, y: f32| [f.at(aa, y, 0.0), f.at(cc, y, 0.0), f.at(cc, y, dd), f.at(aa, y, dd)];
        if i < 2 {
            prism(k.b(DR + 1), &ring(a - 0.06, c + 0.06, d + 0.12, y1), &ring(na, nc, nd + 0.06, y1 + 0.24));
            y0 = y1 + 0.22;
            (a, c, d) = (na, nc, nd);
        } else {
            prism(k.b(DR + 1), &ring(a - 0.06, c + 0.06, d + 0.12, y1), &ring(a - 0.06, c + 0.06, d + 0.12, y1 + 0.1));
            let m = f.at((a + c) * 0.5, y1 + 0.1, d * 0.5);
            pinnacle(k, m, (c - a).min(d) * 0.72);
        }
    }
}

/// The porch on the wall `f`: jambs, the pointed arch in two orders, its
/// pierced head, the gablet with its trefoil, copings and finial, and the
/// shop seen through it.
fn porch(k: &mut Kit, f: &Fr, goods: bool, seed: u32) {
    let sp = FLOOR + 1.56;
    let n = 8;
    let (ring0, ring1, ring2) = (arch(PC, sp, PH, n), arch(PC, sp, PH + 0.13, n), arch(PC, sp, PH + 0.42, n));
    let front = f.out(PD);
    // The jambs: clustered shafts on bases under caps.
    for s in [-1.0f32, 1.0] {
        let (a, c) = (PC + s * PH, PC + s * (PH + 0.42));
        let u = [a.min(c), a.max(c)];
        block(k, f, u, [PAVE - 0.01, sp], PD, &BLOCKS, seed ^ if s > 0.0 { 7 } else { 8 });
        block(k, f, [u[0] - 0.05, u[1] + 0.05], [PAVE - 0.01, FLOOR + 0.22], PD + 0.06, &BLOCKS, seed ^ 0x19);
        fbox(k.b(DR + 1), &front, [u[0] - 0.05, u[1] + 0.05], [sp - 0.14, sp + 0.02], [-PD, 0.07]);
        for t in [0.1, 0.24, 0.36] {
            let x = a + s * t;
            bar(k.b(DR), &front, [x, FLOOR + 0.26], [x, sp - 0.16], 0.075, [0.0, 0.05 + t * 0.05]);
        }
        // The jamb's inner face.
        let (iu, nn) = if s < 0.0 { (a, f.u) } else { (a, mul(f.u, -1.0)) };
        face(k.b(ST), &[f.at(iu, FLOOR, 0.0), f.at(iu, FLOOR, PD), f.at(iu, sp, PD), f.at(iu, sp, 0.0)], nn);
    }
    // The arch: an inner order set back, the outer of wedge stones, and the
    // soffit between them.
    arch_band(k, &front, &ring0, &ring1, [-PD, -0.12], [DR + 1, DR]);
    arch_band(k, &front, &ring1, &ring2, [-0.3, 0.0], [DR, DR + 1]);
    let target = f.at(PC, sp + 0.3, 0.0);
    for i in 0..ring0.len() - 1 {
        let (p, q) = (ring0[i], ring0[i + 1]);
        let pts = [f.at(p[0], p[1], 0.0), f.at(q[0], q[1], 0.0), f.at(q[0], q[1], PD - 0.12), f.at(p[0], p[1], PD - 0.12)];
        if let Some(nn) = own_normal(&pts) {
            let nn = if dot(nn, sub(target, mid(&pts))) < 0.0 { mul(nn, -1.0) } else { nn };
            face(k.b(ST + (i % 2)), &pts, nn);
        }
    }
    // The gablet: its face between the arch and the raking copings.
    let (gy0, apex, gw) = (sp - 0.1, sp + 3.05, PH + 0.62);
    let rake = |y: f32| gw * (apex - y) / (apex - gy0);
    let mut r = Rng::new(seed);
    for s in [0usize, 1] {
        let side: Vec<P2> = if s == 0 { ring2[..=n].to_vec() } else { ring2[n..].iter().rev().copied().collect() };
        let sg = if s == 0 { -1.0 } else { 1.0 };
        for i in 0..side.len() - 1 {
            let (p, q) = (side[i], side[i + 1]);
            let (xp, xq) = (PC + sg * rake(p[1]).max((p[0] - PC).abs() + 0.02), PC + sg * rake(q[1]).max((q[0] - PC).abs() + 0.02));
            let quad = [p, q, [xq, q[1]], [xp, p[1]]];
            let c = centre(&quad);
            let poly = quad.map(|v| [lerp(v[0], c[0], 0.03), lerp(v[1], c[1], 0.03)]);
            slab(k.b(ST + 1 + r.pick(2)), &front, &poly, [-0.3, -0.035]);
        }
    }
    let ay = ring2[n][1];
    let kite = [[PC, ay + 0.01], [PC + rake(ay), ay], [PC, apex - 0.05], [PC - rake(ay), ay]];
    slab(k.b(ST + 2), &front, &kite, [-0.3, -0.035]);
    flat(k.b(INK), &front, &[[PC - gw, gy0], [PC + gw, gy0], [PC, apex]], -0.3);
    flat(k.b(ST), &front, &circle([PC, ay + 0.34], 0.2, 10)[..10], -0.03);
    roundel(k, &front, [PC, ay + 0.34], 0.21, 3, DR + 1, [-0.035, 0.02]);
    // The copings up the rakes, kneelers at their feet and the finial.
    for s in [-1.0f32, 1.0] {
        bar(k.b(DR), &front, [PC + s * (gw + 0.07), gy0 - 0.04], [PC + s * 0.02, apex + 0.05], 0.17, [-0.34, 0.06]);
        fbox(k.b(DR + 1), &front, [PC + s * gw - 0.16, PC + s * gw + 0.16], [gy0 - 0.2, gy0 + 0.06], [-0.34, 0.09]);
        if k.fine {
            stroke(k.b(HI), &front, [PC + s * (gw - 0.1), gy0 + 0.26], [PC + s * 0.3, apex - 0.45], 0.03, 0.063);
        }
        // Crockets: little knobs up each rake.
        for i in 1..5 {
            let t = i as f32 / 5.0;
            let c = front.at(PC + s * lerp(gw + 0.12, 0.08, t), lerp(gy0, apex, t) + 0.04, -0.14);
            ball(k.b(DR + 1), [c[0], c[1], c[2]], 0.055);
        }
    }
    turned(k.b(DR + 1), front.at(PC, apex - 0.02, -0.14), &[[0.0, 0.09], [0.08, 0.12], [0.16, 0.06], [0.3, 0.06], [0.38, 0.13], [0.46, 0.1], [0.52, 0.04], [0.95, 0.0]], 4, PI * 0.25, 1.0);
    // The pierced head inside the arch: a stone plate with a foiled circle
    // and cusps hanging below it.
    let ty = sp + 0.42;
    let inner = f.out(PD - 0.2);
    let mut plate: Vec<P2> = ring0.iter().copied().filter(|p| p[1] > ty).collect();
    if let (Some(a), Some(c)) = (plate.first().copied(), plate.last().copied()) {
        plate.insert(0, [a[0], ty]);
        plate.push([c[0], ty]);
        flat(k.b(ST + 1), &inner, &plate, 0.0);
        face(k.b(ST), &[inner.at(a[0], ty, 0.0), inner.at(c[0], ty, 0.0), inner.at(c[0], ty, -0.1), inner.at(a[0], ty, -0.1)], DOWN);
        let rc = [PC, ty + 0.5];
        flat(k.b(INK), &inner, &circle(rc, 0.27, 12)[..12], 0.004);
        roundel(k, &inner, rc, 0.28, 4, DR, [0.0, 0.05]);
        strip(k.b(DR), &inner, &plate[..=plate.len() / 2], 0.07, [0.0, 0.04]);
        strip(k.b(DR), &inner, &plate[plate.len() / 2..], 0.07, [0.0, 0.04]);
        for s in [-1.0f32, 1.0] {
            // Two foils under the plate, a cusp between them.
            let cx = PC + s * (c[0] - PC) * 0.5;
            let hwf = (c[0] - PC) * 0.5;
            let foil: Vec<P2> = (0..=6)
                .map(|i| {
                    let t = i as f32 / 6.0 * PI;
                    [cx - hwf * t.cos(), ty - 0.2 * t.sin()]
                })
                .collect();
            for sgm in foil.windows(2) {
                let poly = [sgm[0], sgm[1], [sgm[1][0], ty + 0.01], [sgm[0][0], ty + 0.01]];
                slab(k.b(ST + 1), &inner, &poly, [-0.08, 0.0]);
            }
            strip(k.b(DR), &inner, &foil, 0.05, [0.0, 0.04]);
        }
    }
    // The way through, and the shop behind: floor, walls, shelves.
    let (ra, rc2, deep, ceil) = (PC - PH - 0.25, PC + PH + 0.25, 1.9, sp + arch_rise(PH) + 0.05);
    let c = |uu: f32, y: f32, d: f32| f.at(uu, y, d);
    for s in [0usize, 1] {
        // The wall's own thickness round the arch's head, in shade.
        let x = if s == 0 { PC - PH } else { PC + PH };
        let mut fan = vec![[x, ceil], [x, sp]];
        let side: Vec<P2> = if s == 0 { ring0[..=n].to_vec() } else { ring0[n..].iter().rev().copied().collect() };
        fan.extend(side);
        fan.push([PC, ceil]);
        flat(k.b(INK), f, &fan, -0.012);
    }
    face(k.b(ROOM), &[c(ra, FLOOR, -deep), c(rc2, FLOOR, -deep), c(rc2, ceil, -deep), c(ra, ceil, -deep)], f.n);
    face(k.b(ROOM), &[c(ra, FLOOR, -deep), c(ra, FLOOR, -0.02), c(ra, ceil, -0.02), c(ra, ceil, -deep)], f.u);
    face(k.b(ROOM), &[c(rc2, FLOOR, -deep), c(rc2, FLOOR, -0.02), c(rc2, ceil, -0.02), c(rc2, ceil, -deep)], mul(f.u, -1.0));
    face(k.b(INK), &[c(ra, ceil, -deep), c(rc2, ceil, -deep), c(rc2, ceil, -0.02), c(ra, ceil, -0.02)], DOWN);
    for s in [-1.0f32, 1.0] {
        let (a, e) = (PC + s * PH, PC + s * (PH + 0.25));
        face(k.b(INK), &[c(a, FLOOR, -0.02), c(e, FLOOR, -0.02), c(e, ceil, -0.02), c(a, ceil, -0.02)], mul(f.n, -1.0));
    }
    // The floor: flags from the top step back into the shop.
    let fl = Fr::new(f.at(ra, FLOOR - 0.05, PD), f.u, mul(f.n, -1.0));
    stonework(k, &fl, [0.0, rc2 - ra], [0.0, deep + PD], &[[0.0, 0.0, PC - PH - ra, PD], [PC + PH - ra, 0.0, rc2 - ra, PD]], &[], None, &COBBLE, seed ^ 0x71);
    let back = f.out(-deep);
    let mut x = ra + 0.02;
    while x < rc2 - 0.05 {
        let w = r.r(0.2, 0.3).min(rc2 - 0.02 - x);
        stroke(k.b(INK), &back, [x + w, FLOOR + 0.02], [x + w, ceil - 0.02], 0.018, 0.004);
        x += w;
    }
    for y in [FLOOR + 0.85, FLOOR + 1.3, FLOOR + 1.75] {
        fbox(k.b(TI), &back, [ra + 0.15, PC + 0.3], [y - 0.05, y], [0.0, 0.24]);
        if goods {
            bottles(k, back.at(ra + 0.26, y, 0.13), f.u, 6, 0.17, seed ^ (y * 16.0) as u32);
        }
    }
    // Shelves along the shop's left wall too, where the porch shows them.
    let lw = Fr::wall(f.at(ra, 0.0, -0.1), mul(f.n, -1.0));
    for y in [FLOOR + 0.8, FLOOR + 1.25, FLOOR + 1.7] {
        fbox(k.b(TI), &lw, [0.25, deep - 0.3], [y - 0.05, y], [0.0, 0.24]);
        if goods {
            bottles(k, lw.at(0.36, y, 0.13), lw.u, 7, 0.2, seed ^ (y * 23.0) as u32);
        }
    }
    // A counter on the right with its wares, a small cloth over it, a lantern.
    let cb = f.at(PC + 0.42, FLOOR, -0.95);
    wbox(k.b(WD + 1), [cb[0] - 0.36, cb[0] + 0.36], [FLOOR, FLOOR + 0.8], [cb[2] - 0.3, cb[2] + 0.3]);
    wbox(k.b(TI + 1), [cb[0] - 0.4, cb[0] + 0.4], [FLOOR + 0.8, FLOOR + 0.87], [cb[2] - 0.34, cb[2] + 0.34]);
    let cf = Fr::wall([cb[0] - 0.36, 0.0, cb[2] + 0.3], X);
    for i in 0..3 {
        fbox(k.b(WD), &cf, [i as f32 * 0.24 + 0.012, (i + 1) as f32 * 0.24 - 0.012], [FLOOR + 0.04, FLOOR + 0.78], [0.0, 0.02]);
    }
    if goods {
        for i in 0..3 {
            let y = FLOOR + 0.87 + i as f32 * 0.08;
            wbox(k.b(DR - (i % 2)), [cb[0] - 0.24 + i as f32 * 0.03, cb[0] + 0.2 - i as f32 * 0.03], [y + 0.004, y + 0.075], [cb[2] - 0.15, cb[2] + 0.15]);
        }
    }
    let cloth = Fr::wall(f.at(PC + 0.02, 0.0, -0.75), f.u);
    awning(k, &cloth, [0.0, PH + 0.12], FLOOR + 2.0, 0.6, 0.34, 2, seed ^ 0x72);
    beam3(k.b(IRON), f.at(PC - 0.25, ceil, -0.7), f.at(PC - 0.25, FLOOR + 2.25, -0.7), 0.02, 0.02);
    lantern(k, f.at(PC - 0.25, FLOOR + 2.27, -0.7), 0.9);
}

/// The stone wing: its porch front between piers, the timber storey and
/// gable over it, its stone side with the blind arcade, its back and roof.
fn stone_wing(k: &mut Kit, zb: f32, goods: bool, seed: u32) {
    let w = XR1 - XR0;
    let half = w * 0.5;
    let front = Fr::wall([XR0, 0.0, ZF], X);
    let sp = FLOOR + 1.56;
    // The stone ground storey round the porch.
    let jamb = PH + 0.42;
    stonework(
        k,
        &front,
        [0.0, w],
        [PAVE - 0.01, RS],
        &[[PC - jamb, PAVE - 0.01, PC + jamb, sp + 1.2]],
        &[[PC - PH, FLOOR, PC + PH, sp + arch_rise(PH) + 0.05]],
        None,
        &ASHLAR,
        seed,
    );
    porch(k, &front, goods, seed ^ 0x81);
    steps(k, [XR0 + PC - 1.4, XR0 + PC + 1.4], ZF + PD, seed ^ 0x82);
    // The piers: one by the link, one clasping the corner, one at the back.
    pier(k, &front, [-0.3, 0.42], 0.5, [1.15, 3.1, 4.55], seed ^ 0x83);
    pier(k, &front, [w - 0.5, w + 0.5], 0.58, [1.2, 3.25, 4.95], seed ^ 0x84);
    let side = Fr::wall([XR1, 0.0, ZF], NZ);
    let d = ZF - zb;
    block(k, &side, [-0.56, 0.5], [PAVE - 0.01, 1.2], 0.5, &BLOCKS, seed ^ 0x85);
    block(k, &side, [-0.5, 0.45], [1.2, 3.25], 0.42, &BLOCKS, seed ^ 0x86);
    block(k, &side, [-0.4, 0.4], [3.25, 4.95], 0.34, &BLOCKS, seed ^ 0x87);
    pier(k, &side, [d - 0.42, d + 0.3], 0.46, [1.15, 3.1, 4.7], seed ^ 0x88);
    // Lanterns either side of the porch.
    for s in [-1.0f32, 1.0] {
        bracket_lantern(k, &front, PC + s * (PH + 0.62), sp + 0.55, PD - 0.3, 0.62);
    }
    // The string course, the timber storey and its gable.
    dprism(k.b(DR + 1), &front, &[[0.0, RS - 0.1], [0.1, RS - 0.1], [0.16, RS + 0.02], [0.16, RS + 0.1], [0.0, RS + 0.16]], [0.42, w - 0.5]);
    let win = Win { cx: PC, sill: 6.05, hw: 0.42, spring: 6.9 };
    let hole = win.hole();
    let gable = [[0.0, RS + 0.1], [w, RS + 0.1], [w, ER], [half, AR], [0.0, ER]];
    framed(
        k,
        &front,
        [0.0, w],
        [RS + 0.1, AR],
        Some(&gable),
        &[hole],
        &[0.1, PC - 1.0, PC + 1.0, w - 0.1],
        &[RS + 0.22, ER, hole[3] + 0.16],
        &[[0.24, RS + 0.4, PC - 1.12, ER - 0.2], [PC - 1.12, RS + 0.4, 0.24, ER - 0.2], [w - 0.24, RS + 0.4, PC + 1.12, ER - 0.2], [PC + 1.12, RS + 0.4, w - 0.24, ER - 0.2], [PC - 0.88, RS + 0.5, PC - 0.1, ER - 0.25], [PC + 0.88, RS + 0.5, PC + 0.1, ER - 0.25]],
        seed ^ 0x89,
    );
    flat(k.b(PL), &front, &rect([hole[0], hole[2]], [hole[1], hole[3]]), 0.001);
    window(k, &front, &win, 0.07, TI, seed ^ 0x8a);
    roundel(k, &front, [PC, lerp(hole[3], AR, 0.42)], 0.16, 3, TI + 1, [0.0, 0.09]);
    // Brackets carrying the gable's foot.
    for s in [-1.0f32, 1.0] {
        fbox(k.b(TI + 1), &front, [half + s * (half - 0.14) - 0.09, half + s * (half - 0.14) + 0.09], [ER - 0.32, ER + 0.06], [0.0, 0.2]);
    }
    // The stone side: plinth, blind arcade, pent, two windows, corbels.
    let (a, c) = (0.5, d - 0.42);
    block(k, &side, [a, c], [PAVE - 0.01, 1.05], 0.14, &BLOCKS, seed ^ 0x8b);
    dprism(k.b(DR + 1), &side, &[[0.0, 1.05], [0.2, 1.05], [0.05, 1.22], [0.0, 1.22]], [a, c]);
    stonework(k, &side, [a, c], [1.22, 1.62], &[], &[], None, &ASHLAR, seed ^ 0x8c);
    // A corbel table of little round arches under the arcade's sill.
    let mut u = a + 0.12;
    while u + 0.4 < c {
        let pts: Vec<P2> = (0..=4)
            .map(|i| {
                let t = i as f32 / 4.0 * PI;
                [u + 0.2 - 0.17 * t.cos(), 1.3 + 0.17 * t.sin()]
            })
            .collect();
        strip(k.b(DR), &side, &pts, 0.045, [0.05, 0.085]);
        u += 0.42;
    }
    fbox(k.b(DR + 1), &side, [a, c], [1.6, 1.72], [0.0, 0.13]);
    let (ay0, ay1) = (1.72, 3.22);
    stonework(k, &side, [a, c], [ay0, ay1], &[], &[], None, &DEEP, seed ^ 0x8d);
    let bays = 3;
    let bw = (c - a - 0.16) / bays as f32;
    let asp = ay0 + 0.82;
    for i in 0..bays {
        let cx = a + 0.08 + (i as f32 + 0.5) * bw;
        let hw = bw * 0.5 - 0.1;
        let (inner, outer) = (arch(cx, asp, hw, 6), arch(cx, asp, hw + 0.1, 6));
        arch_band(k, &side, &inner, &outer, [0.0, 0.13], [DR, DR + 1]);
        // The wall round each arch, standing forward of the bay.
        for s in [0usize, 1] {
            let x = if s == 0 { cx - bw * 0.5 } else { cx + bw * 0.5 };
            let mut fan = vec![[x, ay1], [x, asp]];
            let sd: Vec<P2> = if s == 0 { outer[..=6].to_vec() } else { outer[6..].iter().rev().copied().collect() };
            fan.extend(sd);
            fan.push([cx, ay1]);
            flat(k.b(ST + 1 + (i + s) % 2), &side, &fan, 0.1);
        }
    }
    for i in 0..=bays {
        // Colonnettes with caps and bases between the bays.
        let x = a + 0.08 + i as f32 * bw;
        bar(k.b(DR), &side, [x, ay0 + 0.1], [x, asp - 0.08], 0.1, [0.0, 0.14]);
        fbox(k.b(DR + 1), &side, [x - 0.09, x + 0.09], [asp - 0.1, asp + 0.02], [0.0, 0.17]);
        fbox(k.b(DR + 1), &side, [x - 0.09, x + 0.09], [ay0, ay0 + 0.12], [0.0, 0.17]);
    }
    // The pent: a narrow slated slope on a moulded course.
    fbox(k.b(DR + 1), &side, [a - 0.04, c + 0.04], [ay1, ay1 + 0.12], [0.0, 0.36]);
    let pv = normalize(add(mul(side.n, -0.4), [0.0, 0.4, 0.0]));
    slates(k, &Fr::new(side.at(a - 0.04, ay1 + 0.12, 0.44), side.u, pv), c - a + 0.08, 0.56, seed ^ 0x8e);
    // The upper wall with its two windows, and the corbel table.
    let (uy0, uy1) = (ay1 + 0.5, ER - 0.22);
    let wins = [Win { cx: lerp(a, c, 0.3), sill: uy0 + 0.36, hw: 0.29, spring: uy0 + 0.98 }, Win { cx: lerp(a, c, 0.7), sill: uy0 + 0.36, hw: 0.29, spring: uy0 + 0.98 }];
    stonework(k, &side, [a, c], [uy0 - 0.4, uy1], &[wins[0].hole(), wins[1].hole()], &[], None, &ASHLAR, seed ^ 0x8f);
    for (i, wn) in wins.iter().enumerate() {
        window(k, &side, wn, ASHLAR.proud, ST + 1, seed ^ (0x90 + i as u32));
    }
    fbox(k.b(DR + 1), &side, [0.3, d - 0.2], [uy1, ER], [0.0, 0.2]);
    let mut u = 0.5;
    while u < d - 0.4 {
        dprism(k.b(DR), &side, &[[0.0, uy1], [0.0, uy1 - 0.24], [0.06, uy1 - 0.24], [0.18, uy1]], [u - 0.07, u + 0.07]);
        u += 0.42;
    }
    // The back (framed over stone) and the wall towards the link.
    let back = Fr::wall([XR1, 0.0, zb], NX);
    stonework(k, &back, [0.0, w], [PAVE - 0.01, RS], &[], &[], None, &BACK, seed ^ 0xa0);
    let bg = [[0.0, RS], [w, RS], [w, ER], [half, AR], [0.0, ER]];
    framed(k, &back, [0.0, w], [RS, AR], Some(&bg), &[], &[0.1, half, w - 0.1], &[RS + 0.1, ER, lerp(ER, AR, 0.5)], &[[0.24, RS + 0.3, half - 0.12, ER - 0.2], [w - 0.24, RS + 0.3, half + 0.12, ER - 0.2]], seed ^ 0xa1);
    stonework(k, &Fr::wall([XR0, 0.0, zb], Z), [0.0, d], [PAVE - 0.01, ER], &[], &[], None, &BACK, seed ^ 0xa2);
    roof(
        k,
        &Roof { at: Loc { o: [XR0 + half, 0.0, 0.0], ax: X, az: Z }, half, eave: ER, apex: AR, z: [zb - 0.3, ZF + 0.42], flare: 0.6, ends: [true, true], crest: true },
        seed ^ 0xa3,
    );
    chimney(k, [XR1 - 0.85, zb + 0.95], [0.44, 0.38], [5.6, 9.45], 2, seed ^ 0xa4);
    // Ivy: up the wing's front beside the gablet, and up the corner pier.
    vine(k, &front, &[[w - 0.72, RS + 0.1], [w - 0.85, RS + 0.9], [w - 1.1, ER - 0.3], [w - 1.35, ER + 0.35]], 0.1, 0.24, 36, [0.14, 0.24], false, seed ^ 0xa5);
    vine(k, &front, &[[w - 0.6, 2.2], [w - 0.66, 2.9], [w - 0.62, RS + 0.1]], PD + 0.2, 0.1, 9, [0.12, 0.19], false, seed ^ 0xa6);
    vine(k, &side, &[[0.56, 0.5], [0.64, 1.5], [0.56, 2.5], [0.68, 3.4], [0.6, 4.2], [0.75, 4.9]], 0.44, 0.2, 52, [0.14, 0.25], false, seed ^ 0xa7);
}

/// The shop in the Gothic Hand-Drawn style.
pub fn generate(v: &Values, seed: u32) -> Output {
    let dens = v.density();
    let mut k = Kit { m: (0..BINS).map(|_| MeshBuilder::new()).collect(), fine: dens >= 0.95, coarse: (1.0 / dens.clamp(0.2, 1.0)).sqrt(), ivy: v.f("ivy").clamp(0.0, 1.5) * dens.min(1.0) };
    let (width, depth) = (v.f("width").clamp(4.4, 8.0), v.f("depth").clamp(4.2, 7.0));
    let goods = v.f("goods") >= 0.5;
    let (x0, zb) = (XL1 - width, ZF - depth);
    let (px, pz) = ([x0 - 0.85, XR1 + 1.3], [zb - 0.6, ZF + 3.0]);
    plot(&mut k, px, pz, &[[x0 + 0.1, zb + 0.1, XR1 - 0.1, ZF - 0.1]], seed);
    stall_wing(&mut k, x0, zb, goods, seed ^ 0x100);
    link(&mut k, zb, seed ^ 0x200);
    stone_wing(&mut k, zb, goods, seed ^ 0x300);
    if goods {
        // Barrels, crates and a sack round the front.
        barrel(&mut k, [x0 + 0.42, PAVE, ZF + 0.72], 0.38, 0.95);
        crate_box(&mut k, [x0 + 1.5, PAVE, ZF + 0.95], [0.82, 0.52, 0.6]);
        let tray = [x0 + 1.5, PAVE + 0.54, ZF + 0.95];
        turned(k.b(WD), tray, &[[0.0, 0.26], [0.03, 0.3], [0.1, 0.33], [0.11, 0.3]], 8, 0.0, 1.0);
        pile(&mut k, add(tray, [0.0, 0.05, 0.0]), 9, 0.2, seed ^ 0x401);
        barrel(&mut k, [XL1 + 0.95, PAVE, ZF + 0.62], 0.36, 0.9);
        pile(&mut k, [XL1 + 0.95, PAVE + 0.87, ZF + 0.62], 6, 0.17, seed ^ 0x402);
        crate_box(&mut k, [XL1 + 0.2, PAVE, ZF + 0.95], [0.62, 0.72, 0.56]);
        barrel(&mut k, [XR1 - 0.86, PAVE, ZF + 1.28], 0.4, 1.0);
        pile(&mut k, [XR1 - 0.86, PAVE + 0.97, ZF + 1.28], 5, 0.16, seed ^ 0x403);
        crate_box(&mut k, [XR1 - 1.7, PAVE, ZF + 2.05], [0.74, 0.52, 0.6]);
        crate_box(&mut k, [XR1 - 1.76, PAVE + 0.54, ZF + 2.0], [0.34, 0.2, 0.3]);
        let sack = [XR1 + 0.72, PAVE, ZF - 1.35];
        turned(k.b(CL + 1), sack, &[[0.0, 0.1], [0.04, 0.27], [0.14, 0.33], [0.3, 0.34], [0.44, 0.27], [0.54, 0.14], [0.58, 0.08], [0.62, 0.08], [0.7, 0.15], [0.74, 0.16]], 12, 0.2, 1.0);
        turned(k.b(IRON), add(sack, [0.0, 0.58, 0.0]), &[[0.0, 0.092], [0.035, 0.092]], 12, 0.2, 1.0);
    }
    // A plant by the first barrel and tufts between the cobbles.
    let lf = Fr::wall([x0 - 0.3, 0.0, ZF + 0.5], X);
    vine(&mut k, &lf, &[[0.0, PAVE + 0.05], [0.05, PAVE + 0.5], [0.2, PAVE + 0.95]], 0.0, 0.2, 14, [0.14, 0.24], true, seed ^ 0x404);
    let mut r = Rng::new(seed ^ 0x405);
    for _ in 0..14 {
        let (tx, tz) = (r.r(px[0] + 0.3, px[1] - 0.3), r.r(ZF + 0.5, pz[1] - 0.2));
        tuft(&mut k, [tx, PAVE - 0.02, tz], r.pick(10_000) as u32);
    }
    for (tx, tz) in [(XR1 + 0.5, ZF - 0.6), (XR1 + 0.62, ZF - 2.2), (XR1 - 0.3, ZF + 0.85), (XL1 + 0.5, ZF + 0.3), (x0 + 0.95, ZF + 0.5)] {
        tuft(&mut k, [tx, PAVE - 0.02, tz], (tx * 91.0 + tz * 57.0).abs() as u32);
    }

    // The parts: each tone its own flat colour, the glass and the lamps glowing.
    let stone = v.color("color");
    let cloth = v.color("awning");
    let tint = |i: usize| -> V3 {
        let t = TONES[i];
        match i {
            ST..TI => std::array::from_fn(|c| (t[c] * stone[c] / COLOR[c]).min(1.0)),
            CL => cloth,
            x if x == CL + 1 => mul(cloth, 0.7),
            _ => t,
        }
    };
    let glow = |c: V3, it: f32, o: u32| sp::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, c).number(0, it / 8.0).seed(seed ^ o);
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
            GLASS => Part::surfaced(m, glow(GLOW[0], 1.0, 1)),
            GLASS_DEEP => Part::surfaced(m, glow(GLOW[1], 0.95, 2)),
            WARM => Part::surfaced(m, glow(GLOW[2], 1.0, 3)),
            LAMP => Part::surfaced(m, glow(GLOW[3], 1.3, 4)),
            ROOM => Part::surfaced(m, glow(ROOM_GLOW, 0.3, 5)),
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
    fn the_gothic_shop_stands_on_its_plot_within_its_budget() {
        let (hi, lo) = (make(1.0, 7), make(evani_procedural::detail::Density::for_tier("low"), 7));
        let (t_hi, t_lo) = (hi.triangles(), lo.triangles());
        println!("buildings-shops (Gothic Hand-Drawn): {t_hi} triangles at High, {t_lo} at Low");
        // Evani.commons takes an object of up to 100,000 triangles at High.
        assert!(hi.is_valid() && lo.is_valid() && t_hi < 100_000 && t_hi > 30_000 && t_lo < t_hi, "{t_hi} / {t_lo}");
        let (lo_b, hi_b) = hi.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo_b[1] > -1e-3, "base at {}", lo_b[1]);
        // Two wings and the link about 12 m long on a plot nearly 9 m deep;
        // the stone gable's finial and the taller stack over 10 m.
        assert!(hi_b[0] - lo_b[0] > 12.0 && hi_b[0] - lo_b[0] < 14.5, "length {}", hi_b[0] - lo_b[0]);
        assert!(hi_b[2] - lo_b[2] > 8.0 && hi_b[2] - lo_b[2] < 9.5, "depth {}", hi_b[2] - lo_b[2]);
        assert!(hi_b[1] > 9.8 && hi_b[1] < 11.6, "top at {}", hi_b[1]);
    }

    #[test]
    fn every_size_of_shop_builds_and_a_seed_gives_one_shop() {
        for (width, depth, ivy, goods) in [(4.4, 4.2, 0.0, 0.0), (5.1, 5.0, 1.0, 1.0), (8.0, 7.0, 1.5, 1.0)] {
            let mut v = Values::defaults(&PARAMS);
            for (name, x) in [("width", width), ("depth", depth), ("ivy", ivy), ("goods", goods)] {
                v.set(name, evani_procedural::spec::Value::F32(x));
            }
            let o = generate(&v, 3);
            assert!(o.is_valid() && o.triangles() > 20_000 && o.triangles() < 140_000, "width {width}: {} triangles", o.triangles());
        }
        assert!(make(1.0, 11) == make(1.0, 11), "the same seed, the same shop");
        assert!(make(1.0, 11) != make(1.0, 12), "another seed lays other stones");
    }

    #[test]
    fn only_the_glass_and_the_lanterns_glow() {
        let Output::Parts(ps) = make(1.0, 7) else { panic!("parts") };
        assert_eq!(ps.iter().filter(|p| p.surface.is_some()).count(), 5, "blue glass twice, the warm lattice, the lanterns and the lit rooms");
        // The drawing's tones: cold (blue over red) and dark to pale.
        let flat: Vec<&Part> = ps.iter().filter(|p| p.surface.is_none()).collect();
        assert!(flat.len() >= 20 && flat.iter().all(|p| p.color[2] >= p.color[0]), "every flat tone is a cold grey");
        assert!(flat.iter().any(|p| p.color[1] < 0.02) && flat.iter().any(|p| p.color[1] > 0.4), "ink to pale leaf");
    }

    #[test]
    fn the_registry_builds_the_shop() {
        use evani_core::params::ParamRegistry;
        let lib = crate::registry();
        let g = lib.generate(&ParamRegistry::new(), "buildings-shops", evani_procedural::REALISM).unwrap();
        assert!(g.output.is_valid() && g.output.triangles() > 30_000);
        assert!(g.output.bounds().is_some_and(|(lo, _)| lo[1] >= -1e-3));
    }

    #[test]
    fn an_arch_is_pointed_and_a_rectangle_is_cut_round_a_hole() {
        let a = arch(1.0, 2.0, 0.5, 6);
        assert_eq!(a.len(), 13);
        assert!((a[0][0] - 0.5).abs() < 1e-4 && (a[12][0] - 1.5).abs() < 1e-4 && (a[6][0] - 1.0).abs() < 1e-4);
        assert!((a[6][1] - (2.0 + arch_rise(0.5))).abs() < 1e-3, "its point stands 0.866 of its span over the springing");
        let pieces = cut_rect([0.0, 0.0, 4.0, 2.0], &[[1.0, 0.5, 2.0, 1.5]]);
        let left: f32 = pieces.iter().map(|p| (p[2] - p[0]) * (p[3] - p[1])).sum();
        assert_eq!(pieces.len(), 4);
        assert!((left - 7.0).abs() < 1e-4, "8 less the hole's 1");
        let tri = clip_to(&rect([0.0, 2.0], [0.0, 2.0]), &[[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]);
        assert!((area(&tri) - 2.0).abs() < 1e-4);
    }
}
