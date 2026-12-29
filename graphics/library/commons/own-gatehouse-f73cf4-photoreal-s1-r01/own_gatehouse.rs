// evani-block mod: feature = "own-gatehouse-f73cf4"
// evani-block material: own-gatehouse-f73cf4 24400
// evani-block seed: own_gatehouse::SEED
// evani-block heap: own_gatehouse::parts(seed, 1.0)

//! The gatehouse (`own-gatehouse-f73cf4`, Evani.commons column 244,
//! photoreal, 2026-12-10): a small honey limestone gatehouse. A pointed
//! archway runs through it from gable to gable under a steep slate roof;
//! the gables carry stone copings with kneelers and an apex stone, a red
//! brick stack stands on the ridge at the back, each long wall has two
//! slit windows in dressed surrounds, and the passage is paved with setts.
//!
//! Everything is real geometry in the catalogue's stone recipe: every
//! walling stone is its own block with worn corners, an arris band and a
//! softly uneven face over a shallow mortar bed, every voussoir a wedge
//! through the wall, every slate a tilted plate with its own tail edge,
//! every brick and sett a piece. Stones are sorted into a few tones (each
//! its own part), damper at the walls' feet, weathered grey on the copings
//! and in deep shade inside the passage.
//!
//! The front gable faces +z; the building stands on y = 0 round the origin.

use evani_procedural::Part;
use evani_procedural::build as b;
use evani_procedural::geo::{self, Mesh, MeshBuilder};
use evani_procedural::noise::value3;
use evani_procedural::shapes as sh;
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use std::f32::consts::PI;

/// The default seed: what studio and Evani.commons captures build.
pub const SEED: u32 = 244;
/// Width (x), length (z) and the eaves' height (m).
pub const W: f32 = 4.6;
pub const L: f32 = 6.7;
pub const EAVE: f32 = 3.55;
/// The roof's pitch (degrees).
const PITCH: f32 = 52.0;
/// The gable walls' thickness (the arch rings' depth).
const T: f32 = 0.5;
/// The archway: span, springing height, arc radius and the ring's width.
const SPAN: f32 = 2.1;
const SPRING: f32 = 1.3;
const R: f32 = 2.1;
const RING: f32 = 0.34;
/// Half the passage's width behind the rings.
const PASS: f32 = SPAN * 0.5 + 0.05;
const PLINTH: f32 = 0.34;
const JOINT: f32 = 0.02;
/// The mortar bed's depth behind the walls' nominal face.
const BED: f32 = -0.006;
/// The eaves' overhang and the copings' width.
const OV: f32 = 0.14;
const COPE: f32 = 0.38;
/// The copings' face up the rake and how far they stand above the slates.
const COPE_W: f32 = 0.27;
const COPE_UP: f32 = 0.075;
/// The slit windows: half width, sill and head.
const SLIT: f32 = 0.1;
const SILL: f32 = 2.4;
const HEAD: f32 = 2.97;

type P2 = [f32; 2];

fn ridge() -> f32 {
    EAVE + W * 0.5 * PITCH.to_radians().tan()
}

/// A flat frame: a point `u` along `t`, `v` along `up`, `d` out along `n`
/// (`t` x `up` = `n`, so a polygon counter-clockwise in (u, v) faces out).
#[derive(Clone, Copy)]
struct Frame {
    o: [f32; 3],
    t: [f32; 3],
    up: [f32; 3],
    n: [f32; 3],
}

impl Frame {
    fn wall(o: [f32; 3], t: [f32; 3], n: [f32; 3]) -> Self {
        Self { o, t, up: [0.0, 1.0, 0.0], n }
    }

    fn at(&self, u: f32, v: f32, d: f32) -> [f32; 3] {
        std::array::from_fn(|k| self.o[k] + self.t[k] * u + self.up[k] * v + self.n[k] * d)
    }
}

fn area(p: &[P2]) -> f32 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        a += q[0] * r[1] - r[0] * q[1];
    }
    a * 0.5
}

fn mid(p: &[P2]) -> P2 {
    let k = 1.0 / p.len().max(1) as f32;
    p.iter().fold([0.0, 0.0], |m, q| [m[0] + q[0] * k, m[1] + q[1] * k])
}

/// `p` without repeated points.
fn tidy(p: &[P2]) -> Vec<P2> {
    let near = |a: &P2, c: &P2| (a[0] - c[0]).abs() + (a[1] - c[1]).abs() < 2e-4;
    let mut out: Vec<P2> = Vec::with_capacity(p.len());
    for q in p {
        if out.last().is_none_or(|l| !near(l, q)) {
            out.push(*q);
        }
    }
    while out.len() > 1 && near(&out[0], &out[out.len() - 1]) {
        out.pop();
    }
    out
}

fn left(a: P2, c: P2) -> P2 {
    let (x, y) = (c[0] - a[0], c[1] - a[1]);
    let l = (x * x + y * y).sqrt().max(1e-9);
    [-y / l, x / l]
}

/// `p` (counter-clockwise) with every edge moved `d` inwards.
fn inset(p: &[P2], d: f32) -> Vec<P2> {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, c, e) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (n0, n1) = (left(a, c), left(c, e));
            let k = (1.0 + n0[0] * n1[0] + n0[1] * n1[1]).max(0.3);
            [c[0] + d * (n0[0] + n1[0]) / k, c[1] + d * (n0[1] + n1[1]) / k]
        })
        .collect()
}

/// `p` with every edge moved `d` inwards where that leaves a sound outline
/// (no edge turned round, a fair share of the area left); a sliver is drawn
/// in towards its middle instead.
fn bedded(p: &[P2], d: f32) -> Vec<P2> {
    let q = inset(p, d);
    let n = p.len();
    let sound = (0..n).all(|i| {
        let j = (i + 1) % n;
        (p[j][0] - p[i][0]) * (q[j][0] - q[i][0]) + (p[j][1] - p[i][1]) * (q[j][1] - q[i][1]) > 0.0
    });
    if sound && area(&q) > 0.25 * area(p) {
        return q;
    }
    let m = mid(p);
    let k = (2.0 * d / area(p).max(1e-6).sqrt()).min(0.45);
    p.iter().map(|v| [v[0] + (m[0] - v[0]) * k, v[1] + (m[1] - v[1]) * k]).collect()
}

/// The part of `p` on the left of the line from `a` to `c`.
fn clip(p: &[P2], a: P2, c: P2) -> Vec<P2> {
    let side = |q: P2| (c[0] - a[0]) * (q[1] - a[1]) - (c[1] - a[1]) * (q[0] - a[0]);
    let mut out = Vec::new();
    for i in 0..p.len() {
        let (q, e) = (p[i], p[(i + 1) % p.len()]);
        let (sq, se) = (side(q), side(e));
        if sq >= 0.0 {
            out.push(q);
        }
        if (sq >= 0.0) != (se >= 0.0) {
            let k = sq / (sq - se);
            out.push([q[0] + (e[0] - q[0]) * k, q[1] + (e[1] - q[1]) * k]);
        }
    }
    out
}

/// `p` with its long edges split, so a big face has more points to lump.
fn refine(p: &[P2], max: f32) -> Vec<P2> {
    let mut out = Vec::new();
    for i in 0..p.len() {
        let (q, e) = (p[i], p[(i + 1) % p.len()]);
        let len = ((e[0] - q[0]).powi(2) + (e[1] - q[1]).powi(2)).sqrt();
        let n = ((len / max).ceil() as u32).clamp(1, 3);
        for j in 0..n {
            let k = j as f32 / n as f32;
            out.push([q[0] + (e[0] - q[0]) * k, q[1] + (e[1] - q[1]) * k]);
        }
    }
    out
}

/// `p` with every point moved up to `amp` each way: a hand-cut stone's
/// uneven edges (stone `id`).
fn wobble(p: &[P2], seed: u32, id: u32, amp: f32) -> Vec<P2> {
    p.iter()
        .enumerate()
        .map(|(i, q)| {
            let k = id.wrapping_mul(37).wrapping_add(i as u32);
            [q[0] + sh::range(seed, k, 11, -amp, amp), q[1] + sh::range(seed, k, 12, -amp, amp)]
        })
        .collect()
}

/// `p` with every corner knocked off `r` along its two edges (never more
/// than a third of an edge): a walling stone's worn corners.
fn worn(p: &[P2], r: f32) -> Vec<P2> {
    let n = p.len();
    let mut out = Vec::with_capacity(n * 2);
    for i in 0..n {
        let (a, c, e) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        for q in [a, e] {
            let len = ((q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2)).sqrt().max(1e-6);
            let k = r.min(len * 0.33) / len;
            out.push([c[0] + (q[0] - c[0]) * k, c[1] + (q[1] - c[1]) * k]);
        }
    }
    out
}

fn mirror(p: &[P2]) -> Vec<P2> {
    p.iter().rev().map(|q| [W - q[0], q[1]]).collect()
}

fn rect(u: [f32; 2], v: [f32; 2]) -> Vec<P2> {
    vec![[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]]
}

/// A flat four-cornered face, wound to look towards `want`.
fn face(out: &mut Mesh, p: [[f32; 3]; 4], want: [f32; 3]) {
    let e = |a: [f32; 3], c: [f32; 3]| [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let (x, y) = (e(p[0], p[1]), e(p[0], p[3]));
    let mut n = geo::normalize([x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]]);
    let flip = n[0] * want[0] + n[1] * want[1] + n[2] * want[2] < 0.0;
    if flip {
        n = [-n[0], -n[1], -n[2]];
    }
    let mut m = MeshBuilder::new();
    let i: [u32; 4] = std::array::from_fn(|k| m.vertex(p[k], n));
    if flip {
        m.quad(i[0], i[3], i[2], i[1]);
    } else {
        m.quad(i[0], i[1], i[2], i[3]);
    }
    geo::merge(out, &m.finish());
}

/// How a stone is cut: its face and its back (depths along the frame's
/// normal), its rolled arris, how lumpy its face is, and whether its sides
/// show (a stone standing proud, or one that runs through the wall).
#[derive(Clone, Copy)]
struct Cut {
    front: f32,
    back: f32,
    bev: f32,
    relief: f32,
    sides: bool,
}

/// One stone over the outline `poly` (counter-clockwise in the frame).
fn stone(out: &mut Mesh, f: &Frame, poly: &[P2], c: Cut, seed: u32) {
    let p = tidy(poly);
    let a = area(&p);
    if p.len() < 3 || a < 2e-3 {
        return;
    }
    let bev = c.bev.min(a.sqrt() * 0.12);
    let q = bedded(&p, bev);
    let n = p.len() as u32;
    let m = mid(&q);
    let lump = |u: f32, v: f32, k: f32| {
        let w = f.at(u, v, 0.0);
        let broad = value3([w[0] * 6.0, w[1] * 6.0, w[2] * 6.0], seed) * 2.0 - 1.0;
        let fine = value3([w[0] * 19.0, w[1] * 19.0, w[2] * 19.0], seed ^ 0x51) * 2.0 - 1.0;
        let lean = (sh::range(seed, 1, 21, -2.0, 2.0) * (u - m[0]) + sh::range(seed, 1, 22, -2.0, 2.0) * (v - m[1])) * if c.sides { 0.0 } else { 1.0 };
        let d = c.front + c.relief * (k * (broad + 0.8 * fine) + lean);
        if c.sides { d } else { d.max(c.back + 0.008) }
    };
    let arris = if c.sides { c.front - bev } else { c.back };
    let rim: Vec<[f32; 3]> = q.iter().map(|v| f.at(v[0], v[1], lump(v[0], v[1], 0.6))).collect();
    // The worn arris is a band of its own, so the face keeps its own light
    // and the stone reads cut, not pillowed.
    let mut mb = MeshBuilder::new();
    for v in &p {
        mb.vertex(f.at(v[0], v[1], arris), f.n);
    }
    for v in &rim {
        mb.vertex(*v, f.n);
    }
    for i in 0..n {
        mb.quad(i, (i + 1) % n, n + (i + 1) % n, n + i);
    }
    let mut band = mb.finish();
    geo::smooth_normals(&mut band);
    geo::merge(out, &band);
    let mut rings: Vec<Vec<[f32; 3]>> = vec![rim];
    if c.relief > 0.0 {
        rings.push(
            q.iter()
                .enumerate()
                .map(|(i, v)| {
                    let t = sh::range(seed, i as u32, 23, 0.3, 0.72);
                    let w = [v[0] + (m[0] - v[0]) * t, v[1] + (m[1] - v[1]) * t];
                    f.at(w[0], w[1], lump(w[0], w[1], 1.0))
                })
                .collect(),
        );
    }
    // The face: softly uneven, under its own light.
    let mut mb = MeshBuilder::new();
    for r in &rings {
        for v in r {
            mb.vertex(*v, f.n);
        }
    }
    let last = (rings.len() as u32 - 1) * n;
    for j in 0..rings.len() as u32 - 1 {
        for i in 0..n {
            mb.quad(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i);
        }
    }
    let centre = mb.vertex(f.at(m[0], m[1], lump(m[0], m[1], 1.0)), f.n);
    for i in 0..n {
        mb.tri(last + i, last + (i + 1) % n, centre);
    }
    let mut mesh = mb.finish();
    geo::smooth_normals(&mut mesh);
    geo::merge(out, &mesh);
    if c.sides {
        for i in 0..p.len() {
            let (s, e) = (p[i], p[(i + 1) % p.len()]);
            let o = left(e, s);
            let want = f.at(o[0], o[1], 0.0);
            let want = [want[0] - f.o[0], want[1] - f.o[1], want[2] - f.o[2]];
            face(out, [f.at(s[0], s[1], arris), f.at(e[0], e[1], arris), f.at(e[0], e[1], c.back), f.at(s[0], s[1], c.back)], want);
        }
    }
}

/// The back of a stone that is seen from behind (a coping above the
/// slates): its outline `poly` at depth `d`, looking the frame's other way.
fn back(out: &mut Mesh, f: &Frame, poly: &[P2], d: f32) {
    let mut mb = MeshBuilder::new();
    let n = [-f.n[0], -f.n[1], -f.n[2]];
    for v in poly {
        mb.vertex(f.at(v[0], v[1], d), n);
    }
    for i in 1..poly.len().saturating_sub(1) as u32 {
        mb.tri(0, i + 1, i);
    }
    geo::merge(out, &mb.finish());
}

/// The sides of the outline `poly` from depth `d0` back to `d1`: a stone's
/// run through the wall, in a material of its own.
fn reveal(out: &mut Mesh, f: &Frame, poly: &[P2], d0: f32, d1: f32) {
    for i in 0..poly.len() {
        let (s, e) = (poly[i], poly[(i + 1) % poly.len()]);
        let o = left(e, s);
        let want = f.at(o[0], o[1], 0.0);
        let want = [want[0] - f.o[0], want[1] - f.o[1], want[2] - f.o[2]];
        face(out, [f.at(s[0], s[1], d0), f.at(e[0], e[1], d0), f.at(e[0], e[1], d1), f.at(s[0], s[1], d1)], want);
    }
}

struct Blk {
    u: [f32; 2],
    v: [f32; 2],
    id: u32,
}

/// Random coursed walling over `u` by `v`: courses `h` high of stones `w`
/// long, a joint forced at each of `breaks`.
fn lay(seed: u32, u: [f32; 2], v: [f32; 2], w: [f32; 2], h: [f32; 2], breaks: &[f32]) -> Vec<Blk> {
    let mut out = Vec::new();
    let (mut y, mut k) = (v[0], 0u32);
    while y < v[1] - 1e-3 {
        let mut hh = sh::range(seed, k, 1, h[0], h[1]);
        if v[1] - (y + hh) < h[0] * 0.7 {
            hh = v[1] - y;
        }
        let (mut x, mut i) = (u[0], 0u32);
        while x < u[1] - 1e-3 {
            let id = k * 613 + i;
            let ww = sh::range(seed, id, 2, if i == 0 { w[0] * 0.55 } else { w[0] }, w[1]);
            let stop = breaks.iter().copied().filter(|s| *s > x + 1e-3).fold(u[1], f32::min);
            let end = if x + ww > stop - w[0] * 0.5 { stop } else { x + ww };
            out.push(Blk { u: [x, end], v: [y, y + hh], id });
            x = end;
            i += 1;
        }
        y += hh;
        k += 1;
    }
    out
}

/// The meshes, one per material.
#[derive(Default)]
struct Kit {
    /// Walling stone: four honey tones, weathered grey, damp.
    stone: [Mesh; 6],
    /// Dressed stone: the rings, quoins, surrounds, copings and ridge.
    dress: [Mesh; 3],
    mortar: Mesh,
    slate: [Mesh; 4],
    brick: [Mesh; 3],
    pave: [Mesh; 3],
    /// The slates' deck, the eaves' boards and the slits' depth.
    dark: Mesh,
    /// The passage's own walling (three tones), mortar and setts: the same
    /// stone, in the deep shade no daylight reaches.
    deep: [Mesh; 3],
    deep_mortar: Mesh,
    deep_pave: Mesh,
    /// The copings and the apex stone: the same stone, weathered grey.
    cope: [Mesh; 2],
}

/// A walling stone's tone; the walls' feet are damp and grey.
fn tone(seed: u32, id: u32, y: f32, damp: f32) -> usize {
    let r = sh::rnd(seed, id, 7);
    if sh::rnd(seed, id, 8) < damp * (1.0 - y / 0.7).clamp(0.0, 1.0).powf(1.5) {
        return 5;
    }
    match r {
        r if r < 0.34 => 0,
        r if r < 0.56 => 1,
        r if r < 0.74 => 2,
        r if r < 0.95 => 3,
        _ => 4,
    }
}

/// One of the three dressed tones for piece `id`.
fn pick(seed: u32, id: u32) -> usize {
    (seed.wrapping_add(id) % 3) as usize
}

fn rough(seed: u32, id: u32, relief: f32) -> Cut {
    Cut { front: sh::range(seed, id, 9, 0.0, 0.016), back: BED - 0.003, bev: sh::range(seed, id, 10, 0.007, 0.013), relief, sides: false }
}

fn dressed(front: f32, back: f32) -> Cut {
    Cut { front, back, bev: 0.01, relief: 0.004, sides: true }
}

/// The arch's left edge at height `v` for the arc radius `r` (u in a gable
/// wall's frame).
fn ring_left(v: f32, r: f32) -> f32 {
    let cx = W * 0.5;
    if v <= SPRING {
        return cx - SPAN * 0.5 - (r - R);
    }
    let dy = v - SPRING;
    if dy >= r { cx } else { (cx - SPAN * 0.5 + R - (r * r - dy * dy).sqrt()).min(cx) }
}

/// A gable wall: its walling round the arch, the plinth, the arch's ring
/// and jambs, and the mortar behind them.
fn gable_wall(k: &mut Kit, f: &Frame, seed: u32, fine: f32) {
    let (cx, top) = (W * 0.5, ridge());
    let ro = R + RING;
    let apex = SPRING + (ro * ro - (R - SPAN * 0.5).powi(2)).sqrt() - 0.03;
    let rakes = |p: Vec<P2>| clip(&clip(&p, [cx, top], [0.0, EAVE]), [W, EAVE], [cx, top]);
    let put = |k: &mut Kit, poly: Vec<P2>, id: u32, y: f32| {
        let poly = tidy(&poly);
        if poly.len() < 3 || area(&poly) < 6e-3 {
            return;
        }
        let poly = worn(&bedded(&poly, JOINT * 0.5), sh::range(seed, id, 13, 0.012, 0.034));
        let poly = wobble(&refine(&poly, 0.26 / fine), seed, id, 0.006);
        stone(&mut k.stone[tone(seed, id, y, 0.3)], f, &poly, rough(seed, id, 0.013), seed.wrapping_add(id));
    };
    // Beside the arch: each half laid on its own, cut to the ring's back.
    for (half, s) in [(0u32, seed), (1, seed ^ 0x9e37)] {
        for bl in lay(s, [0.0, cx], [PLINTH, apex], [0.32, 0.78], [0.2, 0.4], &[]) {
            let poly = clip(&rect(bl.u, bl.v), [ring_left(bl.v[0], ro - 0.03), bl.v[0]], [ring_left(bl.v[1], ro - 0.03), bl.v[1]]);
            let poly = rakes(if half == 0 { poly } else { mirror(&poly) });
            put(k, poly, bl.id + half * 7919, bl.v[0]);
        }
        // The plinth: one course of big stones standing out.
        for bl in lay(s ^ 0x77, [0.0, cx - SPAN * 0.5 - RING], [0.0, PLINTH], [0.5, 0.9], [PLINTH, PLINTH], &[]) {
            let poly = inset(&rect(bl.u, bl.v), JOINT * 0.4);
            let poly = if half == 0 { poly } else { mirror(&poly) };
            stone(&mut k.stone[tone(s, bl.id, 0.0, 1.0)], f, &wobble(&refine(&poly, 0.26), s, bl.id, 0.004), Cut { front: 0.026, back: -0.02, bev: 0.012, relief: 0.007, sides: true }, s.wrapping_add(bl.id));
        }
    }
    for bl in lay(seed ^ 0x33, [0.0, W], [apex, top], [0.32, 0.78], [0.2, 0.4], &[]) {
        put(k, rakes(rect(bl.u, bl.v)), bl.id + 30011, bl.v[0]);
    }
    // The ring: seven voussoirs a side, meeting in a joint at the point;
    // behind its face each runs through the wall in the passage's shade.
    let c = cx - SPAN * 0.5 + R;
    let end = (-(R - SPAN * 0.5) / ro).acos();
    let pt = |a: f32, r: f32| [c + r * a.cos(), SPRING + r * a.sin()];
    for i in 0..7u32 {
        let (a0, a1) = (PI - (PI - end) * i as f32 / 7.0, PI - (PI - end) * (i + 1) as f32 / 7.0);
        let am = (a0 + a1) * 0.5;
        let poly = clip(&[pt(a0, R), pt(am, R), pt(a1, R), pt(a1, ro), pt(am, ro), pt(a0, ro)], [cx, 0.0], [cx, 10.0]);
        let poly = inset(&tidy(&poly), 0.005);
        for (side, poly) in [(0u32, poly.clone()), (1, mirror(&poly))] {
            let id = i * 2 + side;
            stone(&mut k.dress[pick(seed, id)], f, &poly, dressed(0.035 + sh::range(seed, id, 3, 0.0, 0.006), -0.09), seed.wrapping_add(id));
            reveal(&mut k.deep[pick(seed, id)], f, &poly, -0.09, -T);
        }
    }
    // The jambs: a base stone, then long and short stones up to the springing.
    for side in 0..2u32 {
        let mut y = 0.0;
        for j in 0..4u32 {
            let h = if j == 0 { 0.36 } else { (SPRING - 0.36) / 3.0 };
            let w = if j == 0 { RING + 0.07 } else if j % 2 == 1 { RING + 0.16 } else { RING };
            let poly = rect([cx - SPAN * 0.5 - w, cx - SPAN * 0.5], [y + 0.004, y + h - 0.004]);
            let poly = if side == 0 { poly } else { mirror(&poly) };
            stone(&mut k.dress[pick(seed, j + side)], f, &poly, dressed(if j == 0 { 0.06 } else { 0.036 }, -0.09), seed.wrapping_add(j * 5 + side));
            reveal(&mut k.deep[pick(seed, j + side)], f, &poly, -0.09, -T);
            y += h;
        }
    }
    // The coping: long stones up each rake, a little proud of the gable and
    // above the slates, each rake's foot on a kneeler at the eaves.
    let p = PITCH.to_radians();
    let len = cx / p.cos();
    let n = (len / 0.56).round().max(1.0) as u32;
    let at = |s: f32, h: f32| [p.cos() * s - p.sin() * h, EAVE + p.sin() * s + p.cos() * h];
    let (lo, hi) = (COPE_UP - COPE_W, COPE_UP);
    for i in 0..n {
        let s0 = -0.16 + (len + 0.4) * i as f32 / n as f32 + 0.004;
        let s1 = -0.16 + (len + 0.4) * (i + 1) as f32 / n as f32 - 0.004;
        let poly = tidy(&clip(&[at(s0, lo), at(s1, lo), at(s1, hi), at(s0, hi)], [cx, 0.0], [cx, 10.0]));
        for (side, poly) in [(0u32, poly.clone()), (1, mirror(&poly))] {
            let id = 40 + i * 2 + side;
            let cut = Cut { front: 0.045 + sh::range(seed, id, 3, 0.0, 0.008), back: 0.05 - COPE, bev: 0.012, relief: 0.006, sides: true };
            stone(&mut k.cope[(id % 2) as usize], f, &poly, cut, seed.wrapping_add(id));
            back(&mut k.cope[(id % 2) as usize], f, &poly, 0.05 - COPE);
        }
    }
    for side in 0..2u32 {
        let poly = rect([-0.09, 0.25], [EAVE - 0.36, EAVE - 0.12]);
        let poly = if side == 0 { poly } else { mirror(&poly) };
        stone(&mut k.cope[side as usize], f, &poly, Cut { front: 0.05, back: 0.05 - COPE, bev: 0.012, relief: 0.005, sides: true }, seed.wrapping_add(70 + side));
        back(&mut k.cope[side as usize], f, &poly, 0.05 - COPE);
    }
    // The mortar bed behind the stones, and round the opening.
    let rb = R + 0.012;
    let uj = cx - SPAN * 0.5 - 0.012;
    let rake = |u: f32| EAVE + (top - EAVE) * (1.0 - (u - cx).abs() / cx);
    let sill = |u: f32| SPRING + (rb * rb - (c - u).powi(2)).max(0.0).sqrt();
    let strip = |k: &mut Kit, u0: f32, u1: f32, b0: f32, b1: f32| {
        for m in [false, true] {
            let x = |u: f32| if m { W - u } else { u };
            face(&mut k.mortar, [f.at(x(u0), b0, BED), f.at(x(u1), b1, BED), f.at(x(u1), rake(u1), BED), f.at(x(u0), rake(u0), BED)], f.n);
            // The opening's own lining, through the wall.
            let want = f.at(cx, SPRING * 0.5, -T * 0.5);
            let at = f.at(x(u0), b0, 0.0);
            if u0 >= uj - 1e-4 {
                face(&mut k.mortar, [f.at(x(u0), b0, 0.0), f.at(x(u1), b1, 0.0), f.at(x(u1), b1, -T), f.at(x(u0), b0, -T)], [want[0] - at[0], want[1] - at[1], want[2] - at[2]]);
            }
        }
    };
    strip(k, 0.0, uj, 0.0, 0.0);
    for i in 0..10u32 {
        let (u0, u1) = (uj + (cx - uj) * i as f32 / 10.0, uj + (cx - uj) * (i + 1) as f32 / 10.0);
        strip(k, u0, u1, sill(u0), sill(u1));
    }
    for m in [false, true] {
        let u = if m { W - uj } else { uj };
        let (want, at) = (f.at(cx, 1.0, 0.0), f.at(u, 1.0, 0.0));
        face(&mut k.mortar, [f.at(u, 0.0, 0.0), f.at(u, SPRING, 0.0), f.at(u, SPRING, -T), f.at(u, 0.0, -T)], [want[0] - at[0], 0.0, want[2] - at[2]]);
    }
}

/// A long wall: walling, plinth, two slit windows in dressed surrounds.
fn side_wall(k: &mut Kit, f: &Frame, wins: [f32; 2], seed: u32, fine: f32) {
    let breaks: Vec<f32> = wins.iter().flat_map(|c| [c - SLIT, c + SLIT]).collect();
    for bl in lay(seed, [0.0, L], [PLINTH, EAVE], [0.24, 0.48], [0.15, 0.25], &breaks) {
        let mut v = bl.v;
        if wins.iter().any(|c| bl.u[0] > c - SLIT - 1e-3 && bl.u[1] < c + SLIT + 1e-3) {
            if v[0] < SILL {
                v[1] = v[1].min(SILL);
            } else if v[1] > HEAD {
                v[0] = v[0].max(HEAD);
            } else {
                continue;
            }
        }
        let poly = worn(&inset(&rect(bl.u, v), JOINT * 0.5), sh::range(seed, bl.id, 13, 0.01, 0.028));
        let poly = wobble(&refine(&poly, 0.26 / fine), seed, bl.id, 0.005);
        // The far end's foot is the dampest.
        let damp = 0.5 + 0.9 * bl.u[0] / L;
        stone(&mut k.stone[tone(seed, bl.id, v[0] - PLINTH, damp)], f, &poly, rough(seed, bl.id, 0.006), seed.wrapping_add(bl.id));
    }
    for bl in lay(seed ^ 0x77, [0.0, L], [0.0, PLINTH], [0.5, 0.9], [PLINTH, PLINTH], &[]) {
        let poly = wobble(&refine(&inset(&rect(bl.u, bl.v), JOINT * 0.4), 0.26), seed, bl.id, 0.004);
        stone(&mut k.stone[tone(seed, bl.id, 0.0, 1.4)], f, &poly, Cut { front: 0.026, back: -0.02, bev: 0.012, relief: 0.007, sides: true }, seed.wrapping_add(bl.id));
    }
    // The mortar bed, open at the slits.
    let mut cuts = vec![0.0, L];
    cuts.extend(&breaks);
    cuts.sort_by(f32::total_cmp);
    for c in cuts.windows(2) {
        let slit = wins.iter().any(|w| (c[0] + c[1]) * 0.5 > w - SLIT && (c[0] + c[1]) * 0.5 < w + SLIT);
        let spans: &[[f32; 2]] = if slit { &[[0.0, SILL], [HEAD, EAVE]] } else { &[[0.0, EAVE]] };
        for s in spans {
            face(&mut k.mortar, [f.at(c[0], s[0], BED), f.at(c[1], s[0], BED), f.at(c[1], s[1], BED), f.at(c[0], s[1], BED)], f.n);
        }
    }
    for (wi, c) in wins.iter().enumerate() {
        let id = wi as u32 * 31;
        let put = |k: &mut Kit, u: [f32; 2], v: [f32; 2], j: u32| {
            stone(&mut k.dress[pick(seed, id + j)], f, &inset(&rect(u, v), 0.004), Cut { front: 0.014, back: BED, bev: 0.01, relief: 0.004, sides: false }, seed.wrapping_add(id + j));
        };
        put(k, [c - 0.3, c + 0.3], [SILL - 0.2, SILL], 0);
        put(k, [c - 0.3, c + 0.3], [HEAD, HEAD + 0.22], 1);
        let h = (HEAD - SILL) / 3.0;
        for j in 0..3u32 {
            let w = if j % 2 == 0 { 0.17 } else { 0.25 };
            let v = [SILL + h * j as f32, SILL + h * (j + 1) as f32];
            put(k, [c - SLIT - w, c - SLIT], v, 2 + j * 2);
            put(k, [c + SLIT, c + SLIT + 0.42 - w], v, 3 + j * 2);
        }
        // The slit itself: a dark shaft behind the surround's short reveal.
        let (u0, u1, d0, d1) = (c - SLIT, c + SLIT, BED, -0.3);
        face(&mut k.dark, [f.at(u0, SILL, d1), f.at(u1, SILL, d1), f.at(u1, HEAD, d1), f.at(u0, HEAD, d1)], f.n);
        face(&mut k.dark, [f.at(u0, SILL, d0), f.at(u0, SILL, d1), f.at(u0, HEAD, d1), f.at(u0, HEAD, d0)], f.t);
        face(&mut k.dark, [f.at(u1, SILL, d0), f.at(u1, SILL, d1), f.at(u1, HEAD, d1), f.at(u1, HEAD, d0)], [-f.t[0], -f.t[1], -f.t[2]]);
        face(&mut k.dark, [f.at(u0, SILL, d0), f.at(u1, SILL, d0), f.at(u1, SILL, d1), f.at(u0, SILL, d1)], [0.0, 1.0, 0.0]);
        face(&mut k.dark, [f.at(u0, HEAD, d0), f.at(u1, HEAD, d0), f.at(u1, HEAD, d1), f.at(u0, HEAD, d1)], [0.0, -1.0, 0.0]);
    }
}

/// The passage: its two walls, the pointed vault and the rings' backs.
fn passage(k: &mut Kit, seed: u32) {
    let len = L - 2.0 * T;
    let rv = R + PASS - SPAN * 0.5;
    let xc = rv - PASS;
    let end = (-xc / rv).acos();
    let rows = ((rv * (PI - end)) / 0.3).ceil() as u32;
    for side in 0..2u32 {
        let sx = if side == 0 { -1.0 } else { 1.0 };
        let (t, oz) = ([0.0, 0.0, sx], -sx * (L * 0.5 - T));
        let f = Frame::wall([sx * PASS, 0.0, oz], t, [-sx, 0.0, 0.0]);
        let s = seed.wrapping_add(side * 1013);
        for bl in lay(s, [0.0, len], [0.0, SPRING], [0.26, 0.5], [0.17, 0.27], &[]) {
            let poly = inset(&rect(bl.u, bl.v), JOINT * 0.5);
            stone(&mut k.deep[tone(s, bl.id, bl.v[0], 0.3) % 3], &f, &wobble(&poly, s, bl.id, 0.004), rough(s, bl.id, 0.006), s.wrapping_add(bl.id));
        }
        face(&mut k.deep_mortar, [f.at(0.0, 0.0, BED), f.at(len, 0.0, BED), f.at(len, SPRING, BED), f.at(0.0, SPRING, BED)], f.n);
        for j in 0..rows {
            let ang = |i: u32| PI - (PI - end) * i as f32 / rows as f32;
            let pt = |a: f32| [-sx * (rv * a.cos() + xc), SPRING + rv * a.sin()];
            let (p0, p1) = (pt(ang(j)), pt(ang(j + 1)));
            let ch = ((p1[0] - p0[0]).powi(2) + (p1[1] - p0[1]).powi(2)).sqrt();
            let up = [(p1[0] - p0[0]) / ch, (p1[1] - p0[1]) / ch, 0.0];
            let fr = Frame { o: [p0[0], p0[1], oz], t, up, n: [-sx * up[1], sx * up[0], 0.0] };
            for bl in lay(s ^ (j + 5), [0.0, len], [0.0, ch], [0.3, 0.6], [ch, ch], &[]) {
                let poly = inset(&rect(bl.u, bl.v), JOINT * 0.5);
                stone(&mut k.deep[tone(s, bl.id + j * 97, 2.0, 0.0) % 3], &fr, &poly, rough(s, bl.id, 0.0), s.wrapping_add(bl.id));
            }
            face(&mut k.deep_mortar, [fr.at(0.0, 0.0, BED), fr.at(len, 0.0, BED), fr.at(len, ch, BED), fr.at(0.0, ch, BED)], fr.n);
            // The step between a ring's back and the vault, at both ends.
            let q = |p: [f32; 2]| [-sx * xc + (p[0] + sx * xc) * R / rv, SPRING + (p[1] - SPRING) * R / rv];
            for z in [oz, -oz] {
                face(&mut k.deep_mortar, [[p0[0], p0[1], z], [p1[0], p1[1], z], [q(p1)[0], q(p1)[1], z], [q(p0)[0], q(p0)[1], z]], [0.0, 0.0, -z]);
            }
        }
        for z in [oz, -oz] {
            face(&mut k.deep_mortar, [[sx * PASS, 0.0, z], [sx * PASS, SPRING, z], [sx * SPAN * 0.5, SPRING, z], [sx * SPAN * 0.5, 0.0, z]], [0.0, 0.0, -z]);
        }
    }
    // The setts, laid in rows across the passage, with an apron at each end.
    let far = L + 0.64;
    let f = Frame { o: [-PASS, 0.0, L * 0.5 + 0.32], t: [1.0, 0.0, 0.0], up: [0.0, 0.0, -1.0], n: [0.0, 1.0, 0.0] };
    for bl in lay(seed ^ 0xabc, [0.0, 2.0 * PASS], [0.0, far], [0.17, 0.33], [0.12, 0.19], &[]) {
        let poly = inset(&rect(bl.u, bl.v), 0.006);
        let cut = Cut { front: 0.036 + sh::range(seed, bl.id, 4, 0.0, 0.006), back: 0.026, bev: 0.009, relief: 0.003, sides: false };
        // Under the roof the setts lie in the passage's shade.
        let inside = bl.v[0] > 0.32 + T * 0.5 && bl.v[1] < far - 0.32 - T * 0.5;
        let m = if inside { &mut k.deep_pave } else { &mut k.pave[(sh::rnd(seed, bl.id, 5) * 3.0) as usize % 3] };
        stone(m, &f, &poly, cut, seed.wrapping_add(bl.id));
    }
    let (w, y) = (2.0 * PASS, 0.028);
    face(&mut k.stone[5], [f.at(0.0, 0.0, y), f.at(w, 0.0, y), f.at(w, far, y), f.at(0.0, far, y)], f.n);
    for (a, c, want) in [([0.0, 0.0], [w, 0.0], [0.0, 0.0, 1.0]), ([0.0, far], [w, far], [0.0, 0.0, -1.0]), ([0.0, 0.0], [0.0, far], [-1.0, 0.0, 0.0]), ([w, 0.0], [w, far], [1.0, 0.0, 0.0])] {
        face(&mut k.stone[5], [f.at(a[0], a[1], 0.0), f.at(c[0], c[1], 0.0), f.at(c[0], c[1], y), f.at(a[0], a[1], y)], want);
    }
}

/// A dressed block: a box with rolled edges, turned by `turn` about z.
fn block(out: &mut Mesh, size: [f32; 3], turn: f32, at: [f32; 3]) {
    let mut m = b::rounded_box(size, 0.014, 3, [0.0, 0.0, 0.0]);
    if turn != 0.0 {
        sh::rotate(&mut m, [0.0, 0.0, 1.0], turn);
    }
    geo::transform(&mut m, [1.0; 3], at);
    geo::merge(out, &m);
}

/// The corners' quoins, long and short in turn up each corner, a finger
/// proud of the walling.
fn quoins(k: &mut Kit, seed: u32) {
    let h = (EAVE - 0.14) / 11.0;
    for (ci, (sx, sz)) in [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].into_iter().enumerate() {
        for j in 0..11u32 {
            let id = ci as u32 * 16 + j;
            let q = if j == 0 { 0.03 } else { 0.012 };
            let (a, c) = if (j + ci as u32).is_multiple_of(2) { (0.44, 0.25) } else { (0.25, 0.44) };
            let (a, c) = (a + sh::range(seed, id, 1, -0.05, 0.05) + q, c + sh::range(seed, id, 2, -0.05, 0.05) + q);
            let t = if j == 0 { 5 } else { tone(seed, id, 2.0, 0.0) };
            block(&mut k.stone[t], [a, h - 0.014, c], 0.0, [sx * (W * 0.5 + q - a * 0.5), j as f32 * h + 0.007, sz * (L * 0.5 + q - c * 0.5)]);
        }
    }
}

/// The front gable's apex stone: a neck, a broad cap and its top.
fn apex(k: &mut Kit, seed: u32) {
    let (top, z) = (ridge(), L * 0.5 + 0.05 - COPE * 0.5);
    block(&mut k.cope[(seed % 2) as usize], [0.36, 0.4, COPE], 0.0, [0.0, top - 0.2, z]);
    block(&mut k.cope[((seed + 1) % 2) as usize], [0.5, 0.1, COPE + 0.1], 0.0, [0.0, top + 0.2, z]);
    block(&mut k.cope[(seed % 2) as usize], [0.32, 0.07, COPE - 0.08], 0.0, [0.0, top + 0.3, z]);
}

/// The roof: slates laid one by one in courses on both slopes, the eaves'
/// boards and the ridge pieces.
fn roof(k: &mut Kit, seed: u32) {
    let (p, top) = (PITCH.to_radians(), ridge());
    let (run, sl) = (L - 2.0 * (COPE - 0.05), (W * 0.5 + OV) / p.cos());
    let courses = (sl / 0.172).round().max(1.0) as u32;
    let e = sl / courses as f32;
    for side in 0..2u32 {
        let sx = if side == 0 { 1.0 } else { -1.0 };
        let f = Frame { o: [sx * (W * 0.5 + OV), EAVE - OV * p.tan(), sx * run * 0.5], t: [0.0, 0.0, -sx], up: [-sx * p.cos(), p.sin(), 0.0], n: [sx * p.sin(), p.cos(), 0.0] };
        face(&mut k.dark, [f.at(0.0, 0.0, 0.003), f.at(run, 0.0, 0.003), f.at(run, sl, 0.003), f.at(0.0, sl, 0.003)], f.n);
        let s = seed.wrapping_add(side * 4099);
        for c in 0..courses {
            for bl in lay(s ^ (c * 131 + 17), [0.0, run], [0.0, 1.0], [0.16, 0.25], [1.0, 1.0], &[]) {
                let id = c * 409 + bl.id;
                let j = |ch: u32, a: f32| sh::range(s, id, ch, -a, a);
                let (u0, u1) = (bl.u[0] + 0.003, bl.u[1] - 0.003);
                let (v0, v1) = (c as f32 * e - if c == 0 { 0.03 } else { 0.0 } + j(1, 0.006), (c + 1) as f32 * e + 0.03);
                let (tail, head, skew) = (0.017 + j(2, 0.003), 0.005, j(3, 0.004));
                // Now and then a slate has lost a corner of its tail.
                let chip = if sh::rnd(s, id, 4) < 0.07 { (u1 - u0) * sh::range(s, id, 5, 0.1, 0.25) } else { 0.0 };
                let (a, bq, cq, d) = ([u0, v0 + skew + chip], [u1, v0 - skew], [u1, v1], [u0, v1]);
                let m = &mut k.slate[(sh::rnd(s, id, 6) * 4.0) as usize % 4];
                let at = |q: [f32; 2], dep: f32| f.at(q[0], q[1], dep);
                face(m, [at(a, tail), at(bq, tail), at(cq, head), at(d, head)], f.n);
                let down = [-f.up[0], -f.up[1], -f.up[2]];
                if chip > 0.0 {
                    let x = [u0 + chip, v0];
                    face(m, [at(a, tail), at(x, tail), at(bq, tail), at(bq, tail - 0.001)], f.n);
                    face(m, [at(a, tail), at(x, tail), at(x, 0.004), at(a, 0.004)], down);
                    face(m, [at(x, tail), at(bq, tail), at(bq, 0.004), at(x, 0.004)], down);
                } else {
                    face(m, [at(a, tail), at(bq, tail), at(bq, 0.004), at(a, 0.004)], down);
                }
            }
        }
        // The eaves: a board under the slates' tails and one closing to the wall.
        let (x0, x1, y) = (W * 0.5, W * 0.5 + OV - 0.03, EAVE - OV * p.tan());
        geo::merge(&mut k.dark, &b::cbox([0.02, 0.045, L - 2.0 * COPE], [sx * x1, y, 0.0]));
        geo::merge(&mut k.dark, &b::cbox([x1 - x0, 0.02, L - 2.0 * COPE], [sx * (x0 + x1) * 0.5, y - 0.035, 0.0]));
    }
    // The ridge: slate-grey pieces saddling the top.
    let n = (run / 0.46).round().max(1.0) as u32;
    let y0 = top - 0.12 * p.tan() + 0.03;
    let poly = [[-0.12, y0], [0.12, y0], [0.03, top + 0.06], [0.0, top + 0.07], [-0.03, top + 0.06]];
    for i in 0..n {
        let (z0, z1) = (run * 0.5 - run * i as f32 / n as f32 - 0.006, run * 0.5 - run * (i + 1) as f32 / n as f32 + 0.006);
        let m = b::extrude_axes(&poly, z1, z0, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        geo::merge(&mut k.slate[1 + (i as usize % 2) * 2], &m);
    }
}

/// The brick stack on the ridge at the back, with two oversailing courses.
fn chimney(k: &mut Kit, seed: u32) {
    let (zc, y0) = (-L * 0.5 + 0.4, ridge() - 0.52);
    for j in 0..20u32 {
        let h = 0.385 + 0.022 * j.saturating_sub(17) as f32;
        let s = 2.0 * h / 0.665;
        let faces = [
            Frame::wall([-h, y0, zc + h], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            Frame::wall([h, y0, zc + h], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
            Frame::wall([h, y0, zc - h], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            Frame::wall([-h, y0, zc - h], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]),
        ];
        for (fi, f) in faces.iter().enumerate() {
            let even: &[[f32; 2]] = &[[0.0, 0.215], [0.225, 0.44], [0.45, 0.665]];
            let odd: &[[f32; 2]] = &[[0.0, 0.1025], [0.1125, 0.3275], [0.3375, 0.5525], [0.5625, 0.665]];
            for (bi, u) in (if (j as usize + fi).is_multiple_of(2) { even } else { odd }).iter().enumerate() {
                let id = j * 64 + fi as u32 * 8 + bi as u32;
                let poly = rect([u[0] * s, u[1] * s], [j as f32 * 0.075 + 0.005, (j + 1) as f32 * 0.075 - 0.005]);
                let cut = Cut { front: sh::range(seed, id, 1, 0.0, 0.003), back: -0.009, bev: 0.004, relief: 0.0, sides: false };
                stone(&mut k.brick[(sh::rnd(seed, id, 2) * 3.0) as usize % 3], f, &poly, cut, seed.wrapping_add(id));
            }
        }
        geo::merge(&mut k.mortar, &b::cbox([2.0 * h - 0.014, 0.075, 2.0 * h - 0.014], [0.0, y0 + (j as f32 + 0.5) * 0.075, zc]));
    }
    block(&mut k.mortar, [0.8, 0.05, 0.8], 0.0, [0.0, y0 + 1.5, zc]);
}

fn lin(rgb: [u8; 3]) -> [f32; 3] {
    rgb.map(srgb_to_linear)
}

/// The honey limestone in the colour `rgb` (sRGB): the catalogue's
/// limestone drawn granular, its grains `grain` across (0..1 of the recipe's
/// range: coarse enough to show on a wall across a yard) in lighter and
/// browner shades, so a hewn face reads rough.
fn limestone(rgb: [u8; 3], grain: f32, seed: u32) -> Surface {
    let c = lin(rgb);
    presets::ROCK_LIMESTONE.variant(0).tint(c).set_colour(1, [c[0] * 0.76, c[1] * 0.71, c[2] * 0.65]).number(3, grain).number(7, 0.0).seed(seed)
}

/// The walling stone's surface in tone `i` (0..6): honey limestone, grey
/// where weathered, darker where damp.
pub fn stone_surface(i: usize, seed: u32) -> Surface {
    const TONES: [[u8; 3]; 6] = [[200, 162, 112], [190, 148, 98], [208, 176, 130], [182, 144, 100], [184, 166, 140], [158, 134, 106]];
    limestone(TONES[i.min(5)], 0.37, seed.wrapping_add(i as u32))
}

/// The gatehouse built to `seed` ([`SEED`] by default) at mesh density
/// `dens` (1: the High tier).
pub fn parts(seed: u32, dens: f32) -> Vec<Part> {
    let mut k = Kit::default();
    let fine = dens.clamp(0.4, 1.0);
    let (hw, hl) = (W * 0.5, L * 0.5);
    gable_wall(&mut k, &Frame::wall([-hw, 0.0, hl], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), seed, fine);
    gable_wall(&mut k, &Frame::wall([hw, 0.0, -hl], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]), seed ^ 0x5bd1, fine);
    side_wall(&mut k, &Frame::wall([hw, 0.0, hl], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), [0.305 * L, 0.7 * L], seed ^ 0x1234, fine);
    side_wall(&mut k, &Frame::wall([-hw, 0.0, -hl], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]), [0.3 * L, 0.64 * L], seed ^ 0x4321, fine);
    passage(&mut k, seed ^ 0x777);
    quoins(&mut k, seed);
    apex(&mut k, seed);
    roof(&mut k, seed ^ 0x2222);
    chimney(&mut k, seed ^ 0x3333);
    let mut out = Vec::new();
    let mut add = |m: Mesh, s: Surface| {
        if !m.indices.is_empty() {
            out.push(Part::surfaced(m, s));
        }
    };
    for (i, m) in k.stone.into_iter().enumerate() {
        add(m, stone_surface(i, seed));
    }
    for (i, (m, c)) in k.dress.into_iter().zip([[204, 172, 126], [196, 162, 114], [192, 166, 128]]).enumerate() {
        add(m, limestone(c, 0.45, seed.wrapping_add(10 + i as u32)));
    }
    add(k.mortar, limestone([200, 182, 152], 0.45, seed));
    for (i, (m, c)) in k.slate.into_iter().zip([[105, 102, 106], [111, 108, 110], [101, 98, 104], [118, 112, 113]]).enumerate() {
        add(m, presets::ROCK_SLATE.tint(lin(c)).number(5, 0.0).seed(seed.wrapping_add(20 + i as u32)));
    }
    for (i, (m, c)) in k.brick.into_iter().zip([[108, 50, 35], [92, 41, 30], [118, 62, 43]]).enumerate() {
        add(m, presets::ROCK_SANDSTONE_RED.tint(lin(c)).number(4, 0.0).seed(seed.wrapping_add(30 + i as u32)));
    }
    for (i, (m, c)) in k.pave.into_iter().zip([[138, 122, 108], [118, 106, 96], [150, 134, 120]]).enumerate() {
        add(m, limestone(c, 0.37, seed.wrapping_add(40 + i as u32)));
    }
    add(k.dark, presets::ROCK_BASALT.tint(lin([50, 42, 36])).seed(seed));
    for (i, (m, c)) in k.deep.into_iter().zip([[91, 77, 64], [82, 68, 56], [98, 85, 72]]).enumerate() {
        add(m, limestone(c, 0.37, seed.wrapping_add(50 + i as u32)));
    }
    add(k.deep_mortar, limestone([80, 68, 55], 0.45, seed.wrapping_add(53)));
    add(k.deep_pave, limestone([118, 103, 90], 0.37, seed.wrapping_add(54)));
    for (i, (m, c)) in k.cope.into_iter().zip([[182, 162, 130], [170, 154, 128]]).enumerate() {
        add(m, limestone(c, 0.45, seed.wrapping_add(60 + i as u32)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gatehouse_is_whole_and_within_the_budget() {
        let parts = parts(SEED, 1.0);
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        assert!((20_000..100_000).contains(&tris), "{tris} triangles");
        for p in &parts {
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|i| (*i as usize) < p.mesh.vertices.len()));
        }
        let top = parts.iter().flat_map(|p| p.mesh.vertices.iter()).map(|v| v[1]).fold(0.0f32, f32::max);
        assert!(top > ridge() + 0.8 && top < ridge() + 1.3, "the stack's top at {top}");
        assert_ne!(parts, super::parts(SEED + 1, 1.0), "another seed, another wall");
    }
}
