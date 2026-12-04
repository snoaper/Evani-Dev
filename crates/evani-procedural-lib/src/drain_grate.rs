//! Drainage grates, Gothic Hand-Drawn (city-drainage-grates; Evani.commons
//! column 167): a gutter drain as its reference draws one. A cast-iron
//! grating of two lift-out panels lies in an iron rim inside a surround of
//! kerb stones, over a dark, wet pit.
//!
//! The iron is Gothic tracery laid flat. The large panel is an arcade of
//! six bays, each a pointed arch over two lancet lights (the lights are the
//! slots the water falls through: cusped heads, a small pierced quatrefoil
//! between them); the two middle bays stand under one tall pointed arch
//! with a big foiled roundel in its head; either side a long rib sweeps up
//! from the frame's end to that arch over two bays that step up towards
//! the middle, with foiled roundels in the spandrels under it, and over it
//! a solid head plate up to the frame, pierced by one more foil in each top
//! corner. The small panel is one pointed arch over two bays and a
//! roundel. Each panel has a flat frame with a domed rivet on a boss in
//! every corner.
//!
//! It is built in layers, as tracery is cut in orders: a sunk web (pierced
//! by every light and foil), each arcade's plate a little over it and in
//! its dark tone, then the ribs (one round every light and foil, one along
//! every bay's arch) and the roundels, the head plate, the long ribs a
//! little over those, and the frame. Every edge of the raised iron is a
//! small chamfer in a pale tone (the worn, bright arris a pen leaves
//! white), over dark walls.
//!
//! The surround: a block at each corner, proud of the rest, with a sunk
//! trefoil on its top, a moulding line and a concave quarter round towards
//! the grating; between them long kerb stones, each its own piece over a
//! dark bed (their joints are ink lines, some of them skewed breaks), a
//! worn chamfer that wavers along the outer arris, here and there a corner
//! knocked off, their tops in two near tones. Pen work on the stone: pits
//! and pale specks on the tops, thin scumbles of a darker wash dragged one
//! way, cracks that run in from an edge and on down the outer face,
//! hatching on the faces, patches of pale frost. In the pit: black water
//! with pale blue glints under the lights, and a thin line of the same
//! blue where the wet shows between stone and rim. A few crumbs of stone
//! lie on the ground by the front.
//!
//! `surround` 0 leaves the grating and its rim alone (set in a road). The
//! style is in the shapes and the tones: a cold blue-grey palette from the
//! two colours, pale arrises, dark walls and ink. In a game without the
//! recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The arches and foils are the usual compass
//! constructions (a pointed arch is two arcs struck from the springing
//! line, a foil is equal lobes round a centre that meet in cusps, a
//! two-light bay puts its roundel between the sub-arches and the main
//! arch); a pierced plate is its outline and holes joined by bridges and
//! cut into ears, the usual way to triangulate a polygon with holes.

use evani_procedural::build as b;
use evani_procedural::geo::{self, Mesh, MeshBuilder, merge, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The whole piece's length and depth (m) at the default size: the layout
/// below is written at this size and scaled as one.
pub const LENGTH: f32 = 2.35;
pub const DEPTH: f32 = 1.36;
/// The stones' height over the ground and the grating's top (m).
pub const STONE_TOP: f32 = 0.17;
pub const IRON_TOP: f32 = 0.138;
/// The iron's and the stone's mid tones (linear): a cold blue-grey.
pub const IRON: V3 = [0.125, 0.128, 0.152];
pub const STONE: V3 = [0.2, 0.205, 0.236];

/// The look's stone material tints a flat part (its base colour); a flat
/// part's colour is divided by it so the tone drawn is the one meant.
const LOOK_STONE: V3 = [0.42, 0.4, 0.36];
/// The ink of joints, cracks, pits and hatching, and the pit (linear).
const INK: V3 = [0.006, 0.007, 0.011];
const PIT: V3 = [0.003, 0.004, 0.007];
/// The pit's water where it catches the light: dim and bright (linear).
const WATER: [V3; 2] = [[0.03, 0.07, 0.15], [0.3, 0.62, 1.25]];
/// The frost on the stones (linear).
const FROST: V3 = [0.34, 0.41, 0.58];

/// Half the surround's length and depth, the stones' width and the corner
/// radius of the opening they leave (m).
const HX: f32 = LENGTH * 0.5;
const HZ: f32 = DEPTH * 0.5;
const BAND: f32 = 0.21;
const ROUND: f32 = 0.1;
/// The gap between stone and rim, the rim's width, the gap round a panel,
/// a panel's frame and the corner blocks' size (m).
const GAP: f32 = 0.01;
const RIM: f32 = 0.026;
const SLIT: f32 = 0.007;
const FRAME: f32 = 0.046;
const BLOCK: f32 = 0.29;
/// How far the web is sunk under the raised iron, the plate's thickness,
/// and the iron's and the stone's chamfers (m).
const SUNK: f32 = 0.018;
const PLATE: f32 = 0.056;
const ARRIS: f32 = 0.003;
/// How far the head plate (the solid iron over the long ribs) lies under
/// the frame (m).
const HEAD: f32 = 0.004;
/// How far an arcade's plate lies under its ribs, and how wide the rib
/// round a light or a foil is (m).
const LOW: f32 = 0.01;
const ORDER: f32 = 0.008;
const BEVEL: f32 = 0.03;
/// A bay of the large panel, the middle arch's rib and a mullion (m).
const BAY: f32 = 0.2;
const RIB: f32 = 0.022;
const MULLION: f32 = 0.022;

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// A flat part's colour for the tone `c`.
fn flat(c: V3) -> V3 {
    [c[0] / LOOK_STONE[0], c[1] / LOOK_STONE[1], c[2] / LOOK_STONE[2]]
}

/// A plan point (along, away from the front) at height `y`.
fn w3(p: P2, y: f32) -> V3 {
    [p[0], y, -p[1]]
}

fn lerp(a: f32, c: f32, t: f32) -> f32 {
    a + (c - a) * t
}

fn sub(a: V3, c: V3) -> V3 {
    [a[0] - c[0], a[1] - c[1], a[2] - c[2]]
}

fn cross(a: V3, c: V3) -> V3 {
    [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]]
}

fn dot(a: V3, c: V3) -> f32 {
    a[0] * c[0] + a[1] * c[1] + a[2] * c[2]
}

// ---------- flat geometry: rings, offsets, a pierced plate ----------

/// Twice a ring's area: positive when it runs counter-clockwise.
fn area2(p: &[P2]) -> f64 {
    let n = p.len();
    (0..n).map(|i| {
        let (a, c) = (p[i], p[(i + 1) % n]);
        a[0] as f64 * c[1] as f64 - c[0] as f64 * a[1] as f64
    }).sum()
}

/// Which side of the line from `a` to `c` the point `q` is on (positive: left).
fn side(a: P2, c: P2, q: P2) -> f64 {
    (c[0] as f64 - a[0] as f64) * (q[1] as f64 - a[1] as f64) - (c[1] as f64 - a[1] as f64) * (q[0] as f64 - a[0] as f64)
}

fn same(a: P2, c: P2) -> bool {
    (a[0] - c[0]).abs() < 1e-6 && (a[1] - c[1]).abs() < 1e-6
}

/// The ring without points that repeat the one before them.
fn tidy(p: &[P2]) -> Vec<P2> {
    let mut out: Vec<P2> = Vec::with_capacity(p.len());
    for q in p {
        if out.last().is_none_or(|l| !same(*l, *q)) {
            out.push(*q);
        }
    }
    while out.len() > 1 && same(out[0], out[out.len() - 1]) {
        out.pop();
    }
    out
}

/// The line moved `d` to the right of its direction of travel, its corners
/// mitred (a ring when `closed`).
fn offset(line: &[P2], d: f32, closed: bool) -> Vec<P2> {
    let n = line.len();
    let dir = |a: P2, c: P2| {
        let (x, y) = (c[0] - a[0], c[1] - a[1]);
        let l = x.hypot(y).max(1e-9);
        [x / l, y / l]
    };
    (0..n).map(|i| {
        let p = line[i];
        let prev = if i > 0 { Some(line[i - 1]) } else if closed { Some(line[n - 1]) } else { None };
        let next = if i + 1 < n { Some(line[i + 1]) } else if closed { Some(line[0]) } else { None };
        let (d0, d1) = match (prev, next) {
            (Some(a), Some(c)) => (dir(a, p), dir(p, c)),
            (Some(a), None) => (dir(a, p), dir(a, p)),
            (None, Some(c)) => (dir(p, c), dir(p, c)),
            _ => ([1.0, 0.0], [1.0, 0.0]),
        };
        let (n0, n1) = ([d0[1], -d0[0]], [d1[1], -d1[0]]);
        let m = [n0[0] + n1[0], n0[1] + n1[1]];
        let l = m[0].hypot(m[1]);
        if l < 1e-5 {
            return [p[0] + n0[0] * d, p[1] + n0[1] * d];
        }
        let m = [m[0] / l, m[1] / l];
        let k = d / (m[0] * n1[0] + m[1] * n1[1]).max(0.45);
        [p[0] + m[0] * k, p[1] + m[1] * k]
    }).collect()
}

/// Whether the segments `a c` and `p q` meet (touching counts).
fn meet(a: P2, c: P2, p: P2, q: P2) -> bool {
    const E: f64 = 1e-12;
    let (d1, d2, d3, d4) = (side(p, q, a), side(p, q, c), side(a, c, p), side(a, c, q));
    if ((d1 > E && d2 < -E) || (d1 < -E && d2 > E)) && ((d3 > E && d4 < -E) || (d3 < -E && d4 > E)) {
        return true;
    }
    let on = |a: P2, c: P2, q: P2, s: f64| {
        s.abs() <= E && q[0] >= a[0].min(c[0]) - 1e-7 && q[0] <= a[0].max(c[0]) + 1e-7 && q[1] >= a[1].min(c[1]) - 1e-7 && q[1] <= a[1].max(c[1]) + 1e-7
    };
    on(p, q, a, d1) || on(p, q, c, d2) || on(a, c, p, d3) || on(a, c, q, d4)
}

/// Whether `q` lies inside the corner of `ring` (its material on its left)
/// at point `i`: a bridge from there to `q` starts through the material.
fn in_corner(ring: &[P2], i: usize, q: P2) -> bool {
    const E: f64 = 1e-12;
    let n = ring.len();
    let (a, m, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
    if side(a, m, c) >= 0.0 { side(a, m, q) > E && side(m, c, q) > E } else { side(a, m, q) > E || side(m, c, q) > E }
}

/// `ring` with `hole` joined to it by a bridge: from the hole's rightmost
/// point to the nearest point of the ring it can see (past the ring's own
/// edges, the hole's and those of the holes still `open`).
fn bridged(ring: &[P2], hole: &[P2], open: &[Vec<P2>]) -> Vec<P2> {
    let m = (0..hole.len()).max_by(|&i, &j| hole[i][0].total_cmp(&hole[j][0])).unwrap_or(0);
    let from = hole[m];
    let mut order: Vec<usize> = (0..ring.len()).collect();
    let far = |i: usize| (ring[i][0] - from[0]).powi(2) + (ring[i][1] - from[1]).powi(2);
    order.sort_by(|&i, &j| far(i).total_cmp(&far(j)));
    let blocked = |to: P2, edges: &[P2]| {
        let n = edges.len();
        (0..n).any(|i| {
            let (a, c) = (edges[i], edges[(i + 1) % n]);
            !(same(a, from) || same(c, from) || same(a, to) || same(c, to)) && meet(from, to, a, c)
        })
    };
    let seen = |&i: &usize| {
        let to = ring[i];
        in_corner(ring, i, from) && in_corner(hole, m, to) && !blocked(to, ring) && !blocked(to, hole) && !open.iter().any(|h| blocked(to, h))
    };
    let p = order.iter().copied().find(seen).unwrap_or(order.first().copied().unwrap_or(0));
    let mut out = Vec::with_capacity(ring.len() + hole.len() + 2);
    out.extend_from_slice(&ring[..=p]);
    out.extend_from_slice(&hole[m..]);
    out.extend_from_slice(&hole[..=m]);
    out.extend_from_slice(&ring[p..]);
    out
}

/// The triangles that fill `outline` less its `holes` (none of them
/// touching another or the outline): the points they index, and the
/// triangles, counter-clockwise.
fn fill(outline: &[P2], holes: &[Vec<P2>]) -> (Vec<P2>, Vec<[u32; 3]>) {
    const E: f64 = 1e-12;
    let mut ring = tidy(outline);
    if area2(&ring) < 0.0 {
        ring.reverse();
    }
    let mut hs: Vec<Vec<P2>> = holes.iter().map(|h| {
        let mut h = tidy(h);
        if area2(&h) > 0.0 {
            h.reverse();
        }
        h
    }).filter(|h| h.len() > 2).collect();
    // The rightmost hole first: its bridge then has no other hole to pass.
    let right = |h: &Vec<P2>| h.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
    hs.sort_by(|a, c| right(c).total_cmp(&right(a)));
    for (i, h) in hs.iter().enumerate() {
        ring = bridged(&ring, h, &hs[i + 1..]);
    }
    let mut idx: Vec<usize> = (0..ring.len()).collect();
    let mut tris = Vec::with_capacity(ring.len());
    let (mut i, mut stall) = (0usize, 0usize);
    while idx.len() > 3 && stall <= idx.len() {
        let m = idx.len();
        i %= m;
        let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
        let (a, c, d) = (ring[ia], ring[ib], ring[ic]);
        let turn = side(a, c, d);
        if turn.abs() <= E {
            // A point on the line between its neighbours: nothing to cut.
            idx.remove(i);
            stall = 0;
            continue;
        }
        let ear = turn > 0.0 && !idx.iter().any(|&k| {
            let q = ring[k];
            !(same(q, a) || same(q, c) || same(q, d)) && side(a, c, q) >= -E && side(c, d, q) >= -E && side(d, a, q) >= -E
        });
        if ear {
            tris.push([ia as u32, ib as u32, ic as u32]);
            idx.remove(i);
            stall = 0;
            i = i.saturating_sub(1);
        } else {
            i += 1;
            stall += 1;
        }
    }
    if idx.len() == 3 && side(ring[idx[0]], ring[idx[1]], ring[idx[2]]) > E {
        tris.push([idx[0] as u32, idx[1] as u32, idx[2] as u32]);
    }
    (ring, tris)
}

/// Points on the arc round `c` from angle `a0` to `a1` (radians): `n` steps.
fn arc(c: P2, r: f32, a0: f32, a1: f32, n: u32) -> Vec<P2> {
    (0..=n).map(|i| {
        let a = lerp(a0, a1, i as f32 / n as f32);
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    }).collect()
}

/// A pointed arch from its left springing (`x0`, `vs`) over its point to
/// its right springing (`x1`, `vs`): two arcs of radius `q` spans struck
/// from the springing line, `n` steps each.
fn pointed(x0: f32, x1: f32, vs: f32, q: f32, n: u32) -> Vec<P2> {
    let span = x1 - x0;
    let r = q.max(0.5) * span;
    let top = ((r - span * 0.5) / r).clamp(-1.0, 1.0).acos();
    let mut p = arc([x0 + r, vs], r, sh::PI, sh::PI - top, n);
    p.pop();
    p.extend(arc([x1 - r, vs], r, top, 0.0, n));
    p
}

/// How high a pointed arch of `span` and radius `q` spans rises.
fn rise(span: f32, q: f32) -> f32 {
    let r = q.max(0.5) * span;
    (r * r - (r - span * 0.5).powi(2)).max(0.0).sqrt()
}

/// A foil: `lobes` equal lobes round `c` reaching `r` from it, the first
/// at `turn` (radians), meeting in cusps; `n` steps a lobe. The lobes'
/// centres sit `set` of `r` from the middle.
fn foil(c: P2, r: f32, lobes: u32, turn: f32, set: f32, n: u32) -> Vec<P2> {
    let half = sh::PI / lobes as f32;
    let dl = (set * r).min(r / (1.0 + half.sin()) * 0.995);
    let rl = r - dl;
    // Where two neighbours cross, seen from a lobe's own centre.
    let rho = dl * half.cos() + (rl * rl - (dl * half.sin()).powi(2)).max(0.0).sqrt();
    let open = (rho * half.sin()).atan2(rho * half.cos() - dl);
    let mut p = Vec::with_capacity((lobes * n) as usize);
    for k in 0..lobes {
        let a = turn + k as f32 * 2.0 * half;
        let lobe = arc([c[0] + dl * a.cos(), c[1] + dl * a.sin()], rl, a - open, a + open, n);
        p.extend_from_slice(&lobe[..lobe.len() - 1]);
    }
    p
}

fn circle(c: P2, r: f32, n: u32) -> Vec<P2> {
    let mut p = arc(c, r, 0.0, sh::TAU, n);
    p.pop();
    p
}

/// A rectangle with rounded corners (their radii: bottom left, bottom
/// right, top right, top left), counter-clockwise; `n` steps a corner.
fn rounded(x0: f32, v0: f32, x1: f32, v1: f32, r: [f32; 4], n: u32) -> Vec<P2> {
    let q = sh::PI * 0.5;
    let mut p = Vec::new();
    for (c, k, a) in [([x0 + r[0], v0 + r[0]], 0, 2.0 * q), ([x1 - r[1], v0 + r[1]], 1, 3.0 * q), ([x1 - r[2], v1 - r[2]], 2, 0.0), ([x0 + r[3], v1 - r[3]], 3, q)] {
        if r[k] < 1e-4 {
            p.push(c);
        } else {
            p.extend(arc(c, r[k], a, a + q, n));
        }
    }
    p
}

/// Whether `q` is inside the ring.
fn inside(ring: &[P2], q: P2) -> bool {
    let n = ring.len();
    let mut hit = false;
    for i in 0..n {
        let (a, c) = (ring[i], ring[(i + 1) % n]);
        if (a[1] > q[1]) != (c[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (c[1] - a[1]) * (c[0] - a[0]) {
            hit = !hit;
        }
    }
    hit
}

// ---------- raised geometry: tops, chamfers, walls ----------

/// Where a piece's faces go: its top, its chamfered arrises and its walls.
struct Tones<'a> {
    top: &'a mut MeshBuilder,
    edge: &'a mut MeshBuilder,
    wall: &'a mut MeshBuilder,
}

fn quad(m: &mut MeshBuilder, p: [V3; 4], n: [V3; 4]) {
    let i = m.vertex(p[0], n[0]);
    m.vertex(p[1], n[1]);
    m.vertex(p[2], n[2]);
    m.vertex(p[3], n[3]);
    m.quad(i, i + 1, i + 2, i + 3);
}

/// A flat face through `pts` (convex), its normal `n`.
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

/// A flat face through `pts`, facing away from `from`.
fn face_from(m: &mut MeshBuilder, pts: &[V3], from: V3) {
    if pts.len() < 3 {
        return;
    }
    let mut n = normalize(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])));
    if dot(n, sub(pts[0], from)) < 0.0 {
        n = [-n[0], -n[1], -n[2]];
    }
    face(m, pts, n);
}

/// The filled outline as a level face at `y`.
fn level(m: &mut MeshBuilder, outline: &[P2], holes: &[Vec<P2>], y: f32) {
    let (pts, tris) = fill(outline, holes);
    let base = m.mesh.vertices.len() as u32;
    for p in &pts {
        m.vertex(w3(*p, y), [0.0, 1.0, 0.0]);
    }
    for t in &tris {
        m.tri(base + t[0], base + t[1], base + t[2]);
    }
}

/// The chamfer and the wall along a line that has its material on its
/// left: from the arris at `y` out and down by `ch`, then down to `y0`.
/// Gentle bends are shaded round, corners stay sharp.
fn skirt(t: &mut Tones, line: &[P2], closed: bool, y: f32, y0: f32, ch: f32) {
    let n = line.len();
    if n < 2 {
        return;
    }
    let out = offset(line, ch, closed);
    let right = |a: P2, c: P2| {
        let (x, v) = (c[0] - a[0], c[1] - a[1]);
        let l = x.hypot(v).max(1e-9);
        [v / l, -x / l]
    };
    let edges = if closed { n } else { n - 1 };
    let at = |i: usize| right(line[i % n], line[(i + 1) % n]);
    // A point's own normal: its two edges' when they nearly agree.
    let own = |i: usize, e: P2| {
        let other = if !closed && (i == 0 || i == n - 1) {
            e
        } else {
            let (a, c) = (at((i + n - 1) % n), at(i % n));
            if a[0] * c[0] + a[1] * c[1] > 0.85 { [a[0] + c[0], a[1] + c[1]] } else { e }
        };
        let l = other[0].hypot(other[1]).max(1e-9);
        [other[0] / l, other[1] / l]
    };
    for i in 0..edges {
        let j = (i + 1) % n;
        if same(line[i], line[j]) {
            continue;
        }
        let e = at(i);
        let (ni, nj) = (own(i, e), own(j, e));
        let slope = |k: P2| normalize([k[0], 1.0, -k[1]]);
        quad(t.edge, [w3(line[i], y), w3(line[j], y), w3(out[j], y - ch), w3(out[i], y - ch)], [slope(ni), slope(nj), slope(nj), slope(ni)]);
        if y0 < y - ch - 1e-5 {
            let flat = |k: P2| [k[0], 0.0, -k[1]];
            quad(t.wall, [w3(out[i], y - ch), w3(out[j], y - ch), w3(out[j], y0), w3(out[i], y0)], [flat(ni), flat(nj), flat(nj), flat(ni)]);
        }
    }
}

/// A flat piece: `outline` less `holes` raised to `y`, every edge
/// chamfered by `ch`; its walls go down to `y_out` round the outline and to
/// `y_in` in the holes.
fn piece(t: &mut Tones, outline: &[P2], holes: &[Vec<P2>], y: f32, y_out: f32, y_in: f32, ch: f32) {
    let mut o = tidy(outline);
    if area2(&o) < 0.0 {
        o.reverse();
    }
    level(t.top, &o, holes, y);
    skirt(t, &o, true, y, y_out, ch);
    for h in holes {
        let mut h = tidy(h);
        if area2(&h) > 0.0 {
            h.reverse();
        }
        skirt(t, &h, true, y, y_in, ch);
    }
}

/// A rib `half` wide either side of `line`, its top at `y`, chamfered, its
/// walls down to `y0`, its ends closed.
fn rib(t: &mut Tones, line: &[P2], half: f32, y: f32, y0: f32, ch: f32) {
    let line = tidy(line);
    if line.len() < 2 {
        return;
    }
    let (r, mut l) = (offset(&line, half, false), offset(&line, -half, false));
    for i in 0..line.len() - 1 {
        let up = [0.0, 1.0, 0.0];
        quad(t.top, [w3(l[i], y), w3(r[i], y), w3(r[i + 1], y), w3(l[i + 1], y)], [up; 4]);
    }
    for (a, c) in [(l[0], r[0]), (r[line.len() - 1], l[line.len() - 1])] {
        let n = [c[1] - a[1], 0.0, c[0] - a[0]];
        quad(t.wall, [w3(a, y), w3(c, y), w3(c, y0), w3(a, y0)], [normalize(n); 4]);
    }
    skirt(t, &r, false, y, y0, ch);
    l.reverse();
    skirt(t, &l, false, y, y0, ch);
}

// ---------- pen work ----------

/// A pen mark: a thin pointed stroke at `c` along `ax`, `len` long and `w`
/// wide across `ay`, facing `n`.
fn mark(m: &mut MeshBuilder, c: V3, ax: V3, ay: V3, len: f32, w: f32, n: V3) {
    let p = |a: f32, c2: f32| [c[0] + ax[0] * a + ay[0] * c2, c[1] + ax[1] * a + ay[1] * c2, c[2] + ax[2] * a + ay[2] * c2];
    face(m, &[p(-len * 0.5, 0.0), p(0.0, -w * 0.5), p(len * 0.5, 0.0), p(0.0, w * 0.5)], n);
}

/// A drawn line through `pts` on a face whose normal is `n`: `w` wide at
/// its start, thinning to a point.
fn stroke(m: &mut MeshBuilder, pts: &[V3], w: f32, n: V3) {
    let k = pts.len();
    for i in 0..k.saturating_sub(1) {
        let (a, c) = (pts[i], pts[i + 1]);
        let across = normalize(cross(n, sub(c, a)));
        let (wa, wc) = (w * (1.0 - i as f32 / (k - 1) as f32).max(0.12), w * (1.0 - (i + 1) as f32 / (k - 1) as f32).max(0.12));
        let p = |q: V3, h: f32| [q[0] + across[0] * h, q[1] + across[1] * h, q[2] + across[2] * h];
        face(m, &[p(a, -wa * 0.5), p(c, -wc * 0.5), p(c, wc * 0.5), p(a, wa * 0.5)], n);
    }
}

// ---------- the iron ----------

/// The iron's tones: the raised tops, the sunk web, the pale arrises, the
/// walls, and its pen work (dark pits, pale specks).
#[derive(Default)]
struct Iron {
    top: MeshBuilder,
    web: MeshBuilder,
    edge: MeshBuilder,
    wall: MeshBuilder,
    ink: MeshBuilder,
    fleck: MeshBuilder,
}

impl Iron {
    fn raised(&mut self) -> Tones<'_> {
        Tones { top: &mut self.top, edge: &mut self.edge, wall: &mut self.wall }
    }

    /// Moves everything by (`x`, `v`) in plan and adds it to `to`.
    fn moved_into(self, to: &mut Iron, x: f32, v: f32) {
        for (from, to) in [(self.top, &mut to.top), (self.web, &mut to.web), (self.edge, &mut to.edge), (self.wall, &mut to.wall), (self.ink, &mut to.ink), (self.fleck, &mut to.fleck)] {
            let mut m = from.finish();
            geo::transform(&mut m, [1.0; 3], [x, 0.0, -v]);
            merge(&mut to.mesh, &m);
        }
    }
}

/// A lancet light, counter-clockwise: from its foot at `vf` straight up to
/// the springing at `vs`, then a pointed head, `cusped` with a cusp on
/// either side.
fn light(x0: f32, x1: f32, vf: f32, vs: f32, n: u32, cusped: bool) -> Vec<P2> {
    let w = x1 - x0;
    let (r, cut, cusp) = (1.25 * w, (w * 0.16).min(0.008), if cusped { w * 0.2 } else { 0.0 });
    let top = ((r - w * 0.5) / r).acos();
    // How far a flank is drawn in at `t` of the way up it: the cusp, a
    // thorn with hollow sides.
    let (at, reach) = (0.42f32, 0.17f32);
    let drawn = |t: f32| cusp * (1.0 - (t - at).abs() / reach).max(0.0).powi(2);
    // The flank's steps, with the thorn's own points among them.
    let thorn = [at - reach, at - reach * 0.55, at - reach * 0.25, at, at + reach * 0.25, at + reach * 0.55, at + reach];
    let mut ts: Vec<f32> = (0..=n).map(|i| i as f32 / n as f32).filter(|t| !cusped || thorn.iter().all(|k| (t - k).abs() > 0.03)).collect();
    if cusped {
        ts.extend(thorn);
    }
    ts.sort_by(f32::total_cmp);
    let mut p = vec![[x0 + cut, vf], [x1 - cut, vf], [x1, vf + cut]];
    for t in &ts {
        let a = t * top;
        p.push([x1 - r + r * a.cos() - drawn(*t), vs + r * a.sin()]);
    }
    for t in ts.iter().rev().skip(1) {
        let a = sh::PI - t * top;
        p.push([x0 + r + r * a.cos() + drawn(*t), vs + r * a.sin()]);
    }
    p.push([x0, vf + cut]);
    p
}

/// One bay of an arcade: where it starts, its width and its springing.
#[derive(Clone, Copy)]
struct Bay {
    x: f32,
    w: f32,
    vs: f32,
}

/// The radius of a bay's arch, in spans.
const BAY_ARCH: f32 = 0.9;
/// A light's foot over the frame (m).
const FOOT: f32 = 0.03;

/// What stands on a panel's field: the holes through it (the web is
/// pierced by them too) and the outlines of what is raised over the web.
#[derive(Default)]
struct Field {
    holes: Vec<Vec<P2>>,
    raised: Vec<Vec<P2>>,
    /// The head plate: solid iron a little under the raised iron.
    plates: Vec<Vec<P2>>,
    /// The arcades' plates: sunk under their ribs.
    low: Vec<Vec<P2>>,
}

/// An arcade in two orders: a plate sunk a little (every bay a pointed arch
/// over two cusped lights and a small pierced quatrefoil), and standing on
/// it a rib round every light and foil and one along every bay's arch.
fn arcade(g: &mut Iron, bays: &[Bay], mullion: f32, y: f32, d: f32, field: &mut Field) {
    let n = ((10.0 * d).round() as u32).max(5);
    let low = y - LOW;
    let (Some(first), Some(last)) = (bays.first(), bays.last()) else { return };
    let mut outline: Vec<P2> = vec![[first.x, 0.0], [first.x, first.vs]];
    let mut own: Vec<Vec<P2>> = Vec::new();
    let mut rings: Vec<Vec<P2>> = Vec::new();
    for (i, k) in bays.iter().enumerate() {
        outline.extend(pointed(k.x, k.x + k.w, k.vs, BAY_ARCH, n + 2));
        if let Some(next) = bays.get(i + 1) {
            let low = k.vs.min(next.vs);
            outline.extend([[k.x + k.w, low], [next.x, low], [next.x, next.vs]]);
        }
        let lw = (k.w - 3.0 * mullion) * 0.5;
        for x in [k.x + mullion, k.x + 2.0 * mullion + lw] {
            rings.push(light(x - ORDER, x + lw + ORDER, FOOT - ORDER, k.vs, n, false));
            own.push(light(x, x + lw, FOOT, k.vs, n, true));
        }
        let (c, r, steps) = ([k.x + k.w * 0.5, k.vs + rise(k.w, BAY_ARCH) * 0.66], k.w * 0.13, (n * 3 / 5).max(3));
        rings.push(circle(c, r + ORDER, steps * 4));
        own.push(foil(c, r, 4, 0.0, 0.58, steps));
    }
    outline.push([last.x + last.w, 0.0]);
    // The plate, in the web's tone.
    let mut plate = Tones { top: &mut g.web, edge: &mut g.edge, wall: &mut g.wall };
    piece(&mut plate, &outline, &own, low, y - SUNK, y - PLATE, ARRIS);
    // The ribs: round every light and foil, and along every bay's arch.
    for (ring, hole) in rings.iter().zip(&own) {
        piece(&mut g.raised(), ring, std::slice::from_ref(hole), y, low, y - PLATE, ARRIS);
    }
    for k in bays {
        let e = ORDER * 0.8;
        let (x0, x1) = (k.x + e, k.x + k.w - e);
        let mut line = vec![[x0, 0.0]];
        line.extend(pointed(x0, x1, k.vs, (BAY_ARCH * k.w - e) / (x1 - x0), n + 2));
        line.push([x1, 0.0]);
        rib(&mut g.raised(), &line, e, y, low, ARRIS);
    }
    field.holes.extend(own);
    field.raised.extend(rings);
    field.low.push(outline);
}

/// A foiled roundel: a disc at `y` pierced by a quatrefoil.
fn roundel(g: &mut Iron, c: P2, r: f32, y: f32, d: f32, field: &mut Field) -> Vec<P2> {
    let n = ((9.0 * d).round() as u32).max(4);
    let hole = foil(c, r * 0.8, 4, 0.0, 0.58, n);
    let disc = circle(c, r, n * 4);
    piece(&mut g.raised(), &disc, std::slice::from_ref(&hole), y, y - SUNK, y - PLATE, ARRIS);
    field.holes.push(hole.clone());
    field.raised.push(disc);
    hole
}

/// A domed rivet on its boss at `c`.
fn rivet(g: &mut Iron, c: P2, y: f32, d: f32) {
    let sides = ((16.0 * d).round() as u32).max(8);
    let y = y + 0.0015;
    piece(&mut g.raised(), &circle(c, 0.03, sides), &[], y, y - SUNK, y, ARRIS);
    let (r, h) = (0.019f32, 0.011f32);
    let mut dome = b::revolve(&[[r, 0.0], [r * 0.93, h * 0.42], [r * 0.7, h * 0.78], [r * 0.36, h * 0.96], [0.0, h]], sides);
    geo::transform(&mut dome, [1.0; 3], [c[0], y, -c[1]]);
    merge(&mut g.top.mesh, &dome);
    let mut collar = b::revolve(&[[r + 0.004, 0.0], [r + 0.004, 0.002], [r, 0.002]], sides);
    geo::transform(&mut collar, [1.0; 3], [c[0], y, -c[1]]);
    merge(&mut g.edge.mesh, &collar);
    // The dome's highlight: a pale touch towards the light.
    mark(&mut g.fleck, [c[0] - r * 0.3, y + h * 0.93, -c[1] - r * 0.3], [0.7, 0.0, 0.7], [0.7, 0.0, -0.7], r * 0.7, r * 0.4, [0.0, 1.0, 0.0]);
}

/// A panel's frame, web and pen work, with what stands on it left to the
/// caller: `w` by `h` (m), its lower left corner at the origin, its
/// corners' radii as [`rounded`] takes them. `tracery` is called with the
/// field's size to raise the tracery and say what it raised and pierced.
#[allow(clippy::too_many_arguments)]
fn panel(g: &mut Iron, w: f32, h: f32, radii: [f32; 4], y: f32, d: f32, seed: u32, tracery: impl FnOnce(&mut Iron, f32, f32, &mut Field)) {
    let n = ((6.0 * d).round() as u32).max(3);
    let outline = rounded(0.0, 0.0, w, h, radii, n);
    let (fw, fh) = (w - 2.0 * FRAME, h - 2.0 * FRAME);
    let inner = vec![[FRAME, FRAME], [w - FRAME, FRAME], [w - FRAME, h - FRAME], [FRAME, h - FRAME]];
    piece(&mut g.raised(), &outline, std::slice::from_ref(&inner), y, y - PLATE, y - SUNK, ARRIS);
    let mut on = Iron::default();
    let mut field = Field::default();
    tracery(&mut on, fw, fh, &mut field);
    level(&mut on.web, &[[0.0, 0.0], [fw, 0.0], [fw, fh], [0.0, fh]], &field.holes, y - SUNK);
    on.moved_into(g, FRAME, FRAME);
    for c in [[0.04, 0.04], [w - 0.04, 0.04], [w - 0.04, h - 0.04], [0.04, h - 0.04]] {
        rivet(g, c, y, d);
    }
    // Pen work: pits and pale specks on the frame, the tracery and the
    // web, clear of every opening's edge.
    let up = [0.0, 1.0, 0.0];
    let wide: Vec<Vec<P2>> = field.holes.iter().map(|o| offset(o, if area2(o) > 0.0 { 0.005 } else { -0.005 }, true)).collect();
    for i in 0..(w * h * 420.0 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x1205, i, k, a, c);
        let q = [r(1, 0.012, w - 0.012), r(2, 0.012, h - 0.012)];
        let f = [q[0] - FRAME, q[1] - FRAME];
        let framed = f[0] < 0.004 || f[1] < 0.004 || f[0] > fw - 0.004 || f[1] > fh - 0.004;
        if !inside(&outline, q) || (!framed && wide.iter().chain(&field.holes).any(|o| inside(o, f))) {
            continue;
        }
        let high = framed || field.raised.iter().any(|o| inside(o, f));
        let top = if high {
            y
        } else if field.plates.iter().any(|o| inside(o, f)) {
            y - HEAD
        } else if field.low.iter().any(|o| inside(o, f)) {
            y - LOW
        } else {
            y - SUNK
        };
        let (a, at) = (r(3, 0.0, sh::TAU), w3(q, top + 0.0012));
        let (ax, ay) = ([a.cos(), 0.0, a.sin()], [-a.sin(), 0.0, a.cos()]);
        if r(4, 0.0, 1.0) < 0.6 {
            mark(&mut g.ink, at, ax, ay, r(5, 0.003, 0.008), r(6, 0.0015, 0.003), up);
        } else {
            mark(&mut g.fleck, at, ax, ay, r(5, 0.003, 0.009), r(6, 0.0015, 0.003), up);
        }
    }
}

/// The large panel's tracery on a field `fw` by `fh`.
fn large(g: &mut Iron, fw: f32, fh: f32, y: f32, d: f32, field: &mut Field) {
    let n = ((14.0 * d).round() as u32).max(6);
    let k = fh / 0.762;
    let pier = (fw - 6.0 * BAY) * 0.5;
    let vs = [0.34 * k, 0.41 * k, 0.44 * k];
    let bays: Vec<Bay> = (0..6).map(|i| {
        let x = i as f32 * BAY + if i >= 4 { 2.0 * pier } else if i >= 2 { pier } else { 0.0 };
        Bay { x, w: BAY, vs: vs[[0, 1, 2, 2, 1, 0][i]] }
    }).collect();
    arcade(g, &bays, MULLION, y, d, field);
    // The middle arch over the two middle bays: its jambs stand on the
    // frame, its point runs up over it.
    let (x0, x1, spring) = (2.0 * BAY, fw - 2.0 * BAY, 0.37 * k);
    let q = 0.95;
    let r = q * (x1 - x0);
    let half = pier.min(RIB) * 0.5;
    let mut line = vec![[x0 + half, 0.0]];
    line.extend(pointed(x0 + half, x1 - half, spring, (r - half) / (x1 - x0 - 2.0 * half), n + 4));
    line.push([x1 - half, 0.0]);
    rib(&mut g.raised(), &line, half, y + 0.004, y - SUNK, ARRIS);
    let mid = fw * 0.5;
    roundel(g, [mid, 0.655 * k], 0.076, y, d, field);
    let (mut sweeps, mut pierced): (Vec<Vec<P2>>, Vec<Vec<P2>>) = (Vec::new(), Vec::new());
    // Either side: the long rib that sweeps up from the frame's end to the
    // middle arch, and the roundels under and over it.
    for flip in [false, true] {
        let at = |p: P2| if flip { [fw - p[0], p[1]] } else { p };
        // Struck to clear the two roundels under it (bays of 0.2 m).
        let c = [0.4624, 0.1286 * k];
        let rs = c[0].hypot(0.47 * k - c[1]);
        let a0 = (0.47 * k - c[1]).atan2(-c[0]);
        let mut a1 = a0;
        for i in 0..=240 {
            a1 = lerp(a0, sh::PI * 0.25, i as f32 / 240.0);
            let p = [c[0] + rs * a1.cos(), c[1] + rs * a1.sin()];
            if (p[0] - x0 - r).hypot(p[1] - spring) <= r - half {
                break;
            }
        }
        let sweep: Vec<P2> = arc(c, rs, a0, a1, n + 6).into_iter().map(at).collect();
        rib(&mut g.raised(), &sweep, 0.011, y + 0.002, y - SUNK, ARRIS);
        roundel(g, at([0.2, 0.56 * k]), 0.05, y, d, field);
        roundel(g, at([0.385, 0.615 * k]), 0.05, y, d, field);
        pierced.push(roundel(g, at([0.1, 0.685 * k]), 0.045, y, d, field));
        sweeps.push(sweep);
    }
    // The head plate: solid iron over the long ribs and the middle arch,
    // up to the frame (and a little under it), pierced by the corner foils.
    if let [left, right] = &sweeps[..]
        && let (Some(from), Some(join), Some(to)) = (left.first(), left.last(), right.first())
    {
        let under = 0.004;
        let mut head: Vec<P2> = vec![[-under, fh + under], [-under, from[1]]];
        head.extend(left.iter().copied());
        head.extend(line.iter().filter(|p| p[1] > join[1] + 1e-4).copied());
        head.extend(right.iter().rev().copied());
        head.extend([[fw + under, to[1]], [fw + under, fh + under]]);
        piece(&mut g.raised(), &head, &pierced, y - HEAD, y - SUNK, y - PLATE, ARRIS);
        field.plates.push(head);
    }
}

/// The small panel's tracery: one pointed arch over two bays and a roundel.
fn small(g: &mut Iron, fw: f32, fh: f32, y: f32, d: f32, field: &mut Field) {
    let n = ((14.0 * d).round() as u32).max(6);
    let k = fh / 0.762;
    let half = 0.009;
    let w = (fw - 4.0 * half) * 0.5;
    let bays = [Bay { x: 2.0 * half, w, vs: 0.36 * k }, Bay { x: 2.0 * half + w, w, vs: 0.36 * k }];
    arcade(g, &bays, MULLION, y, d, field);
    let (q, spring) = (0.95, 0.39 * k);
    let r = q * fw;
    let mut line = vec![[half, 0.0]];
    line.extend(pointed(half, fw - half, spring, (r - half) / (fw - 2.0 * half), n + 4));
    line.push([fw - half, 0.0]);
    rib(&mut g.raised(), &line, half, y + 0.004, y - SUNK, ARRIS);
    roundel(g, [fw * 0.5, 0.585 * k], fw * 0.17, y, d, field);
}

// ---------- the stone ----------

/// The stone's tones: the tops in two near tones, the pale arrises and
/// chips, the faces, the sunk carvings, and its pen work.
#[derive(Default)]
struct Stone {
    top: [MeshBuilder; 2],
    edge: MeshBuilder,
    side: MeshBuilder,
    sunk: MeshBuilder,
    ink: MeshBuilder,
    fleck: MeshBuilder,
    frost: MeshBuilder,
    /// Scumbles: strokes of a darker wash on the tops and the faces.
    wash: MeshBuilder,
}

/// A section across a kerb stone: where it is along the stone at its inner
/// and its outer face (a skewed end is a break), and its outer chamfer.
#[derive(Clone, Copy)]
struct Cut {
    s_in: f32,
    s_out: f32,
    bevel: f32,
}

/// A side of the surround: where its stones' inner face starts, which way
/// it runs and which way is out (plan, unit).
#[derive(Clone, Copy)]
struct Run {
    from: P2,
    along: P2,
    out: P2,
}

impl Run {
    fn at(&self, s: f32, o: f32, y: f32) -> V3 {
        w3([self.from[0] + self.along[0] * s + self.out[0] * o, self.from[1] + self.along[1] * s + self.out[1] * o], y)
    }

    fn plan(&self, s: f32, o: f32) -> P2 {
        [self.from[0] + self.along[0] * s + self.out[0] * o, self.from[1] + self.along[1] * s + self.out[1] * o]
    }

    fn dirs(&self) -> (V3, V3) {
        (w3(self.along, 0.0), w3(self.out, 0.0))
    }
}

/// One kerb stone lofted through its `cuts`: an inner face, a small inner
/// chamfer, the top, the outer chamfer (wider where it is chipped) and the
/// outer face, with both ends closed.
fn kerb_stone(st: &mut Stone, tone: usize, run: &Run, cuts: &[Cut], h: f32) {
    let ci = 0.008;
    let section = |c: &Cut| {
        let prof = [[0.0, 0.02], [0.0, h - ci], [ci, h], [BAND - c.bevel, h], [BAND, h - c.bevel], [BAND, 0.0]];
        prof.map(|p| run.at(lerp(c.s_in, c.s_out, p[0] / BAND), p[0], p[1]))
    };
    let (Some(a), Some(z)) = (cuts.first(), cuts.last()) else { return };
    let heart = run.at((a.s_in + z.s_out) * 0.5, BAND * 0.5, h * 0.5);
    for pair in cuts.windows(2) {
        let (p, q) = (section(&pair[0]), section(&pair[1]));
        for e in 0..5 {
            let to = match e {
                0 | 4 => &mut st.side,
                1 | 3 => &mut st.edge,
                _ => &mut st.top[tone],
            };
            face_from(to, &[p[e], q[e], q[e + 1]], heart);
            face_from(to, &[p[e], q[e + 1], p[e + 1]], heart);
        }
    }
    for c in [a, z] {
        face_from(&mut st.side, &section(c), heart);
    }
}

/// A crack on a stone's top from `s` on its outer edge, wandering inwards,
/// then down its chamfer and outer face.
fn crack(st: &mut Stone, run: &Run, s: f32, h: f32, reach: f32, seed: u32, id: u32) {
    let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xc4ac, id, k, a, c);
    let steps = 6;
    let mut drift = 0.0;
    let top: Vec<V3> = (0..=steps).map(|i| {
        let t = i as f32 / steps as f32;
        drift += r(10 + i, -0.022, 0.022);
        run.at(s + if i == 0 { 0.0 } else { drift }, (BAND - BEVEL) * (1.0 - t * reach), h + 0.0015)
    }).collect();
    stroke(&mut st.ink, &top, r(1, 0.005, 0.008), [0.0, 1.0, 0.0]);
    // A branch part of the way in.
    let turn = if r(3, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
    let fork: Vec<V3> = (0..4).map(|i| {
        let t = i as f32;
        let p = run.plan(s + drift * 0.3 + turn * 0.02 * t, (BAND - BEVEL) * (1.0 - reach / 3.0) - 0.012 * t);
        w3(p, h + 0.0015)
    }).collect();
    stroke(&mut st.ink, &fork, 0.004, [0.0, 1.0, 0.0]);
    let (_, out) = run.dirs();
    let slope = normalize([out[0], 1.0, out[2]]);
    let lift = |p: V3, n: V3| [p[0] + n[0] * 0.0015, p[1] + n[1] * 0.0015, p[2] + n[2] * 0.0015];
    stroke(&mut st.ink, &[lift(run.at(s, BAND - BEVEL, h), slope), lift(run.at(s + 0.004, BAND, h - BEVEL), slope)], 0.007, slope);
    let mut wander = 0.004;
    let down: Vec<V3> = (0..=4).map(|i| {
        let t = i as f32 / 4.0;
        wander += r(20 + i, -0.012, 0.012);
        lift(run.at(s + wander, BAND, (h - BEVEL) * (1.0 - t * r(2, 0.5, 0.95))), out)
    }).collect();
    stroke(&mut st.ink, &down, 0.006, out);
}

/// Hatching on a stretch of a stone's outer face: slanted pen strokes,
/// thicker towards the ground.
#[allow(clippy::too_many_arguments)]
fn hatch(st: &mut Stone, run: &Run, s0: f32, s1: f32, h: f32, count: u32, seed: u32, id: u32) {
    let (along, out) = run.dirs();
    for i in 0..count {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x4a7c, id * 1024 + i, k, a, c);
        let lean = r(1, 0.95, 1.3);
        let ax = normalize([along[0] * lean.cos(), lean.sin(), along[2] * lean.cos()]);
        let ay = normalize(cross(out, ax));
        let len = r(2, 0.02, 0.09);
        let y = 0.012 + len * 0.5 + r(3, 0.0, 1.0).powi(2) * (h - BEVEL - 0.03 - len).max(0.0);
        let c = run.at(r(4, s0 + 0.02, s1 - 0.02), BAND + 0.0015, y);
        // Now and then a pale scratch among the pen strokes.
        let to = if r(6, 0.0, 1.0) < 0.2 { &mut st.fleck } else { &mut st.ink };
        mark(to, c, ax, ay, len, r(5, 0.0022, 0.004), out);
    }
    // Scumbles on the face: short strokes of wash, side by side.
    for i in 0..count / 3 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x4a7d, id * 1024 + i, k, a, c);
        let lean = r(1, 0.5, 1.0);
        let ax = normalize([along[0] * lean.cos(), lean.sin(), along[2] * lean.cos()]);
        let ay = normalize(cross(out, ax));
        let c = run.at(r(2, s0 + 0.03, s1 - 0.03), BAND + 0.0009, r(3, 0.03, (h - BEVEL - 0.03).max(0.04)));
        for j in 0..3 {
            let o = (j as f32 - 1.0) * 0.007;
            mark(&mut st.wash, [c[0] + ay[0] * o, c[1] + ay[1] * o, c[2] + ay[2] * o], ax, ay, r(4 + j, 0.025, 0.05), 0.004, out);
        }
    }
}

/// Pen work on a stretch of a stone's top: pits, pale specks, and now and
/// then a patch of frost.
#[allow(clippy::too_many_arguments)]
fn stipple(st: &mut Stone, run: &Run, s0: f32, s1: f32, h: f32, d: f32, seed: u32, id: u32) {
    let up = [0.0, 1.0, 0.0];
    let (lo, hi) = (0.014, BAND - BEVEL - 0.006);
    let turned = |a: f32| ([a.cos(), 0.0, a.sin()], [-a.sin(), 0.0, a.cos()]);
    for i in 0..((s1 - s0) * 380.0 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x571b, id * 4096 + i, k, a, c);
        let at = run.at(r(1, s0 + 0.012, s1 - 0.012), r(2, lo, hi), h + 0.0012);
        let (ax, ay) = turned(r(3, 0.0, sh::TAU));
        if r(4, 0.0, 1.0) < 0.62 {
            mark(&mut st.ink, at, ax, ay, r(5, 0.003, 0.009), r(6, 0.002, 0.004), up);
        } else {
            mark(&mut st.fleck, at, ax, ay, r(5, 0.004, 0.012), r(6, 0.002, 0.005), up);
        }
    }
    // Scumbles: thin strokes of a darker wash laid side by side, all dragged
    // much the same way across the piece.
    for i in 0..((s1 - s0) * 11.0 * d).ceil() as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x5c0b, id * 64 + i, k, a, c);
        let a = r(3, 0.2, 0.5);
        let (ax, ay) = ([a.cos(), 0.0, a.sin()], [-a.sin(), 0.0, a.cos()]);
        let c = run.at(r(1, s0 + 0.04, s1 - 0.04), r(2, lo + 0.035, hi - 0.035), h + 0.0008);
        for j in 0..(3 + (r(5, 0.0, 3.0) as u32)) {
            let (o, along) = ((j as f32 - 1.5) * r(6, 0.005, 0.008), r(30 + j, -0.012, 0.012));
            let at = [c[0] + ay[0] * o + ax[0] * along, c[1], c[2] + ay[2] * o + ax[2] * along];
            mark(&mut st.wash, at, ax, ay, r(7 + j, 0.03, 0.06), r(20 + j, 0.002, 0.0032), up);
        }
    }
    let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xf057, id, k, a, c);
    if r(1, 0.0, 1.0) < 0.45 && s1 - s0 > 0.2 {
        let c = [r(2, s0 + 0.08, s1 - 0.08), r(3, lo + 0.03, hi - 0.03)];
        for i in 0..(16.0 * d) as u32 {
            let q = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xf058, id * 64 + i, k, a, c);
            let (ax, ay) = turned(q(3, 0.0, sh::TAU));
            let at = run.at((c[0] + q(1, -0.07, 0.07)).clamp(s0 + 0.01, s1 - 0.01), (c[1] + q(2, -0.035, 0.035)).clamp(lo, hi), h + 0.0018);
            mark(&mut st.frost, at, ax, ay, q(4, 0.008, 0.02), q(5, 0.005, 0.011), up);
        }
    }
}

/// One side of the surround between two corner blocks: `len` of kerb
/// stones from `run`'s start, broken at `joints` (shares of its length).
fn kerb(st: &mut Stone, run: &Run, len: f32, joints: &[f32], d: f32, seed: u32, id: u32) {
    let ends: Vec<f32> = std::iter::once(0.0).chain(joints.iter().map(|j| j * len)).chain(std::iter::once(len)).collect();
    let stones = ends.len() - 1;
    for i in 0..stones {
        let sid = id * 16 + i as u32;
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x8e2b, sid, k, a, c);
        // A joint between two stones is a narrow gap, most of them skewed
        // (a break); the ends by the corner blocks are square.
        let skew = |j: usize| if j == 0 || j == stones { 0.0 } else { sh::range(seed ^ 0x51e3, id * 16 + j as u32, 1, -0.03, 0.03) };
        let (s0, s1) = (ends[i] + 0.005, ends[i + 1] - 0.005);
        let (k0, k1) = (skew(i), skew(i + 1));
        let h = STONE_TOP + r(1, -0.006, 0.005);
        // A worn outer arris: its chamfer wavers along the stone, and now
        // and then a corner is knocked off at an end.
        let steps = (((s1 - s0) / 0.09).round() as u32).max(2);
        let knocked = [r(30, 0.0, 1.0) < 0.45, r(31, 0.0, 1.0) < 0.45];
        let cuts: Vec<Cut> = (0..=steps).map(|j| {
            let t = j as f32 / steps as f32;
            let end = j == 0 || j == steps;
            let (k, s) = (lerp(k0, k1, t), lerp(s0, s1, t) + if end { 0.0 } else { r(50 + j, -0.02, 0.02) });
            let off = (j == 0 && knocked[0]) || (j == steps && knocked[1]);
            let bevel = if off { r(40 + j, 0.05, 0.07) } else { BEVEL * r(60 + j, 0.7, 1.2) };
            Cut { s_in: s - k, s_out: s + k, bevel }
        }).collect();
        let tone = usize::from(r(2, 0.0, 1.0) < 0.45);
        kerb_stone(st, tone, run, &cuts, h);
        // The pen work keeps clear of a knocked-off corner.
        let clear = |off: bool| if off { 0.1 } else { 0.0 };
        let (a, z) = (s0 + k0.abs() + clear(knocked[0]), s1 - k1.abs() - clear(knocked[1]));
        stipple(st, run, a, z, h, d, seed, sid);
        hatch(st, run, a, z, h, ((z - a) * 84.0 * d) as u32, seed, sid);
        if r(3, 0.0, 1.0) < 0.7 && z - a > 0.3 {
            crack(st, run, lerp(a, z, r(4, 0.25, 0.75)), h, r(5, 0.5, 1.0), seed, sid);
        }
    }
}

/// A corner block in the corner (`sx`, `sz`: which one, each 1 or -1 in
/// plan): proud of the kerb stones, a concave quarter round towards the
/// grating with a moulding line round it, and a sunk trefoil on its top.
fn corner_block(st: &mut Stone, sx: f32, sv: f32, d: f32, seed: u32, id: u32) {
    let n = ((8.0 * d).round() as u32).max(4);
    let (ch, h) = (0.018, STONE_TOP + 0.026);
    let (ox, ov) = (HX - BAND, HZ - BAND);
    // In the block's own corner frame: x and v grow outwards from the
    // opening's corner.
    let at = |p: P2| [sx * (ox + p[0]), sv * (ov + p[1])];
    let (lo, hi) = (BAND - BLOCK + ch, BAND + 0.006 - ch);
    // The quarter round is struck from the opening's own corner centre.
    let c = [-ROUND, -ROUND];
    let r = ROUND + ch;
    let a0 = ((lo - c[1]) / r).asin();
    let a1 = ((lo - c[0]) / r).acos();
    let mut outline: Vec<P2> = arc(c, r, a0, a1, n);
    outline.extend([[lo, hi], [hi, hi], [hi, lo]]);
    let outline: Vec<P2> = outline.into_iter().map(at).collect();
    let (mid, deep) = ((ch + hi) * 0.5 + 0.008, 0.022);
    let carve = foil(at([mid, mid]), 0.07, 3, (sv * 1.0).atan2(sx * 1.0), 0.5, n + 2);
    let tone = usize::from(sh::rnd(seed ^ 0xb10c, id, 1) < 0.5);
    let mut t = Tones { top: &mut st.top[tone], edge: &mut st.edge, wall: &mut st.side };
    piece(&mut t, &outline, std::slice::from_ref(&carve), h, 0.0, h - deep, ch);
    level(&mut st.sunk, &carve, &[], h - deep);
    // The moulding line round the quarter round: an inked groove.
    let groove: Vec<V3> = arc(c, r + 0.03, a0, a1, n + 2).into_iter().map(|p| w3(at(p), h + 0.0015)).collect();
    let mut both = groove.clone();
    both.reverse();
    stroke(&mut st.ink, &groove[groove.len() / 2..], 0.005, [0.0, 1.0, 0.0]);
    stroke(&mut st.ink, &both[both.len() / 2..], 0.005, [0.0, 1.0, 0.0]);
    // Pen work on its top and its two outer faces.
    let clear = offset(&carve, if area2(&carve) > 0.0 { 0.008 } else { -0.008 }, true);
    let up = [0.0, 1.0, 0.0];
    for i in 0..(60.0 * d) as u32 {
        let q = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xb10d, id * 256 + i, k, a, c);
        let p = at([q(1, lo + 0.01, hi - 0.01), q(2, lo + 0.01, hi - 0.01)]);
        if !inside(&outline, p) || inside(&clear, p) || inside(&carve, p) {
            continue;
        }
        let a = q(3, 0.0, sh::TAU);
        let to = if q(4, 0.0, 1.0) < 0.62 { &mut st.ink } else { &mut st.fleck };
        mark(to, w3(p, h + 0.0012), [a.cos(), 0.0, a.sin()], [-a.sin(), 0.0, a.cos()], q(5, 0.003, 0.01), q(6, 0.002, 0.004), up);
    }
    let edge = hi + ch + 0.0015;
    for (side_id, along, out) in [(0u32, [sx, 0.0], [0.0, sv]), (1, [0.0, sv], [sx, 0.0])] {
        let (al, on) = (w3(along, 0.0), w3(out, 0.0));
        for i in 0..(20.0 * d) as u32 {
            let q = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xb10e, id * 512 + side_id * 64 + i, k, a, c);
            let lean = q(1, 0.95, 1.3);
            let ax = normalize([al[0] * lean.cos(), lean.sin(), al[2] * lean.cos()]);
            let len = q(2, 0.02, 0.09);
            let y = 0.012 + len * 0.5 + q(3, 0.0, 1.0).powi(2) * (h - ch - 0.03 - len).max(0.0);
            let s = q(4, lo + 0.02, hi - 0.02);
            let p = if side_id == 0 { at([s, edge]) } else { at([edge, s]) };
            mark(&mut st.ink, w3(p, y), ax, normalize(cross(on, ax)), len, q(5, 0.0022, 0.004), on);
        }
    }
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// The stone in the tone `rgb`: the catalogue's layered concrete, aged and
/// exposed, as a pen and a wash draw dressed stone: a fine mottle and a
/// sandy grain, pores, and soft cloudy patches, `dark` of them dark.
fn dressed(rgb: V3, dark: f32, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.72, rgb[1] * 0.73, rgb[2] * 0.76])
        .set_colour(2, [rgb[0] * 1.24, rgb[1] * 1.24, rgb[2] * 1.23])
        .number(0, 1.0)
        .number(1, 0.7)
        .number(2, 0.5)
        .number(5, 0.6)
        .number(6, 0.5)
        .number(7, 0.3)
        .number(8, 1.0)
        .number(9, dark)
        .seed(seed)
}

/// The cast iron in the tone `rgb`: the same recipe, finer and plainer (a
/// sand-cast skin: a faint mottle, hardly a pore).
fn cast(rgb: V3, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 1)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.8, rgb[1] * 0.8, rgb[2] * 0.83])
        .set_colour(2, [rgb[0] * 1.16, rgb[1] * 1.16, rgb[2] * 1.15])
        .number(0, 0.9)
        .number(1, 0.25)
        .number(2, 0.2)
        .number(5, 0.25)
        .number(6, 0.15)
        .number(7, 0.05)
        .number(8, 1.0)
        .number(9, 0.5)
        .seed(seed)
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let scale = (v.f("length") / LENGTH).clamp(0.2, 4.0);
    let surround = v.f("surround") >= 0.5;
    let (iron_rgb, stone_rgb) = (v.color("color"), v.color("stone"));
    let n = ((8.0 * d).round() as u32).max(4);

    // The opening the stones leave, the rim in it and the two panels.
    let (ox, ov) = (HX - BAND, HZ - BAND);
    let mut iron = Iron::default();
    let rim_out = rounded(-ox + GAP, -ov + GAP, ox - GAP, ov - GAP, [ROUND - GAP; 4], n);
    let rim_in = rounded(-ox + GAP + RIM, -ov + GAP + RIM, ox - GAP - RIM, ov - GAP - RIM, [ROUND - GAP - RIM; 4], n);
    piece(&mut iron.raised(), &rim_out, std::slice::from_ref(&rim_in), IRON_TOP + 0.004, 0.02, IRON_TOP - PLATE, ARRIS);
    let (px, pv) = (ox - GAP - RIM - SLIT, ov - GAP - RIM - SLIT);
    let (h, big, tight) = (2.0 * pv, ROUND - GAP - RIM - SLIT, 0.012);
    let wide = 6.0 * BAY + 2.0 * RIB + 2.0 * FRAME;
    let narrow = 2.0 * px - SLIT - wide;
    let mut left = Iron::default();
    panel(&mut left, wide, h, [big, tight, tight, big], IRON_TOP, d, seed, |g, fw, fh, field| large(g, fw, fh, IRON_TOP, d, field));
    left.moved_into(&mut iron, -px, -pv);
    let mut right = Iron::default();
    panel(&mut right, narrow, h, [tight, big, big, tight], IRON_TOP, d, seed ^ 0x77, |g, fw, fh, field| small(g, fw, fh, IRON_TOP, d, field));
    right.moved_into(&mut iron, px - narrow, -pv);

    // The pit: black water, and a few glints of it under the lights' feet.
    let mut pit = MeshBuilder::new();
    let mut water = [MeshBuilder::new(), MeshBuilder::new()];
    let up = [0.0, 1.0, 0.0];
    let deep = IRON_TOP - 0.1;
    level(&mut pit, &rim_out, &[], deep);
    for i in 0..(260.0 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x3a7e, i, k, a, c);
        let t = r(2, 0.0, 1.0);
        let at = w3([r(1, -px + 0.05, px - 0.05), -pv + FRAME + 0.1 + t * t * 0.25], deep + 0.003);
        let a = r(3, -0.5, 0.5);
        let to = &mut water[usize::from(r(4, 0.0, 1.0) < 0.35)];
        mark(to, at, [a.cos(), 0.0, a.sin()], [-a.sin(), 0.0, a.cos()], r(5, 0.02, 0.06), r(6, 0.006, 0.013), up);
    }
    // The wet between stone and rim: a thin pale line along the back and
    // the right.
    let mut wet = MeshBuilder::new();
    let y = IRON_TOP - 0.012;
    let line = |a: P2, c: P2, m: &mut MeshBuilder| {
        let across = if (a[0] - c[0]).abs() > (a[1] - c[1]).abs() { [0.0, GAP * 0.5] } else { [GAP * 0.5, 0.0] };
        face(m, &[w3([a[0] - across[0], a[1] - across[1]], y), w3([c[0] - across[0], c[1] - across[1]], y), w3([c[0] + across[0], c[1] + across[1]], y), w3([a[0] + across[0], a[1] + across[1]], y)], up);
    };
    if surround {
    line([-ox + ROUND + 0.1, ov - GAP * 0.5], [ox - ROUND, ov - GAP * 0.5], &mut wet);
    line([ox - GAP * 0.5, -ov + ROUND], [ox - GAP * 0.5, ov - ROUND], &mut wet);
    line([-ox + GAP * 0.5, -ov + ROUND + 0.05], [-ox + GAP * 0.5, ov - ROUND - 0.2], &mut wet);
    }

    // The surround: a block in each corner and kerb stones between them
    // over a dark bed.
    let mut st = Stone::default();
    let mut bed = MeshBuilder::new();
    let mut crumbs = Mesh::default();
    if surround {
        let (lx, lv) = (2.0 * (HX - BLOCK), 2.0 * (HZ - BLOCK));
        let runs = [
            (Run { from: [-HX + BLOCK, -ov], along: [1.0, 0.0], out: [0.0, -1.0] }, lx, vec![0.3, 0.62]),
            (Run { from: [ox, -HZ + BLOCK], along: [0.0, 1.0], out: [1.0, 0.0] }, lv, vec![]),
            (Run { from: [HX - BLOCK, ov], along: [-1.0, 0.0], out: [0.0, 1.0] }, lx, vec![0.2, 0.53, 0.8]),
            (Run { from: [-ox, HZ - BLOCK], along: [0.0, -1.0], out: [-1.0, 0.0] }, lv, vec![0.62]),
        ];
        for (i, (run, len, joints)) in runs.iter().enumerate() {
            kerb(&mut st, run, *len, joints, d, seed, i as u32 + 1);
        }
        for (i, (sx, sv)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
            corner_block(&mut st, sx, sv, d, seed, i as u32 + 1);
        }
        // The bed: what shows, dark, in every joint.
        let mut none = MeshBuilder::new();
        let mut walls = MeshBuilder::new();
        let mut t = Tones { top: &mut bed, edge: &mut none, wall: &mut walls };
        let inner = rounded(-ox - 0.012, -ov - 0.012, ox + 0.012, ov + 0.012, [ROUND; 4], n);
        piece(&mut t, &[[-HX + 0.05, -HZ + 0.05], [HX - 0.05, -HZ + 0.05], [HX - 0.05, HZ - 0.05], [-HX + 0.05, HZ - 0.05]], std::slice::from_ref(&inner), 0.06, 0.0, 0.0, 0.0005);
        merge(&mut bed.mesh, &walls.finish());
        // Crumbs of stone on the ground by the front.
        for i in 0..(9.0 * d).ceil() as u32 {
            let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xc2b5, i, k, a, c);
            let s = r(1, 0.012, 0.034);
            let rock = sh::rock([s, s * r(2, 0.45, 0.7), s * r(3, 0.6, 1.0)], seed ^ (i * 7 + 3), 0.6, true);
            let x = if i % 3 == 0 { r(4, 0.1, 0.9) } else { r(4, -1.15, -0.5) };
            merge(&mut crumbs, &sh::place(&rock, 1.0, r(5, 0.0, sh::TAU), 0.0, [x, 0.0, HZ + r(6, 0.03, 0.2)]));
        }
    }

    let Stone { top: [t0, t1], edge, side, sunk, ink, fleck, frost, wash } = st;
    let mut pen = iron.ink.finish();
    merge(&mut pen, &ink.finish());
    let mut pale = iron.fleck.finish();
    merge(&mut pale, &fleck.finish());
    let [dim, bright] = water;
    let mut parts = vec![
        Part::new(done(pit), flat(PIT)).material("stone"),
        Part::new(done(dim), flat(WATER[0])).material("stone"),
        Part::new(done(bright), flat(WATER[1])).material("stone"),
        Part::new(done(wet), flat(tint(WATER[1], 0.5))).material("stone"),
        Part::surfaced(done(iron.web), cast(tint(iron_rgb, 0.42), seed ^ 0x11)),
        Part::surfaced(done(iron.top), cast(iron_rgb, seed ^ 0x12)),
        Part::new(done(iron.edge), flat(tint(iron_rgb, 2.9))).material("stone"),
        Part::surfaced(done(iron.wall), cast(tint(iron_rgb, 0.3), seed ^ 0x13)),
        Part::new(done(bed), flat(INK)).material("stone"),
        Part::surfaced(done(t0), dressed(stone_rgb, 0.45, seed ^ 0x21)),
        Part::surfaced(done(t1), dressed(tint(stone_rgb, 0.84), 0.55, seed ^ 0x22)),
        Part::new(done(edge), flat(tint(stone_rgb, 1.9))).material("stone"),
        Part::surfaced(done(side), dressed(tint(stone_rgb, 0.7), 0.65, seed ^ 0x23)),
        Part::surfaced(done(sunk), dressed(tint(stone_rgb, 0.3), 0.7, seed ^ 0x24)),
        Part::surfaced(crumbs, dressed(tint(stone_rgb, 0.8), 0.5, seed ^ 0x25)),
        Part::new(pen_done(wash.finish()), flat(tint(stone_rgb, 0.7))).material("stone"),
        Part::new(pen_done(pen), flat(INK)).material("stone"),
        Part::new(pen_done(pale), flat(tint(stone_rgb, 1.85))).material("stone"),
        Part::new(done(frost), flat(FROST)).material("stone"),
    ];
    for p in &mut parts {
        geo::transform(&mut p.mesh, [scale; 3], [0.0; 3]);
    }
    parts.retain(|p| !p.mesh.indices.is_empty());
    Output::Parts(parts)
}

fn pen_done(mut m: Mesh) -> Mesh {
    sh::fix_winding(&mut m);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(o: &Output) -> usize {
        match o {
            Output::Mesh(m) => m.indices.len() / 3,
            Output::Parts(p) => p.iter().map(|x| x.mesh.indices.len() / 3).sum(),
            Output::Module => 0,
        }
    }

    fn filled(pts: &[P2], tris: &[[u32; 3]]) -> f64 {
        tris.iter().map(|t| side(pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]) * 0.5).sum()
    }

    /// A pierced plate is filled exactly: the triangles' area is the
    /// outline's less the holes', none of them turned over.
    #[test]
    fn drain_grate_fill_matches_its_outline_less_its_holes() {
        let outline = rounded(0.0, 0.0, 1.0, 0.6, [0.05, 0.0, 0.08, 0.02], 5);
        let mut holes: Vec<Vec<P2>> = Vec::new();
        for i in 0..6 {
            let x = 0.06 + i as f32 * 0.15;
            holes.push(light(x, x + 0.05, 0.04, 0.3, 10, i % 2 == 0));
            holes.push(foil([x + 0.03, 0.48], 0.03, if i % 2 == 0 { 4 } else { 3 }, 0.3 * i as f32, 0.55, 6));
        }
        holes.push(circle([0.93, 0.2], 0.04, 12));
        let (pts, tris) = fill(&outline, &holes);
        let want = area2(&outline).abs() * 0.5 - holes.iter().map(|h| area2(h).abs() * 0.5).sum::<f64>();
        let got = filled(&pts, &tris);
        assert!(tris.iter().all(|t| side(pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]) > 0.0), "a triangle is turned over");
        assert!((got - want).abs() < want * 1e-4, "filled {got} of {want}");
    }

    /// The two panels' own plates (the arcade and the web under it) fill
    /// exactly too, at every tier.
    #[test]
    fn drain_grate_tracery_fills_exactly() {
        for d in [1.0, 0.5, 0.25] {
            for big in [true, false] {
                let (fw, fh) = if big { (6.0 * BAY + 2.0 * RIB, 0.762) } else { (0.41, 0.762) };
                let (mut g, mut field) = (Iron::default(), Field::default());
                if big { large(&mut g, fw, fh, 0.1, d, &mut field) } else { small(&mut g, fw, fh, 0.1, d, &mut field) };
                let holes = field.holes;
                let field = [[0.0, 0.0], [fw, 0.0], [fw, fh], [0.0, fh]];
                let (pts, tris) = fill(&field, &holes);
                let want = (fw * fh) as f64 - holes.iter().map(|h| area2(h).abs() * 0.5).sum::<f64>();
                let got = filled(&pts, &tris);
                assert!((got - want).abs() < want * 1e-4, "big {big} at {d}: the web fills {got} of {want}");
                // Every hole stands clear of the others and of the field's edge.
                for (i, h) in holes.iter().enumerate() {
                    assert!(h.iter().all(|p| p[0] > 0.004 && p[0] < fw - 0.004 && p[1] > 0.004 && p[1] < fh - 0.004), "hole {i} at the edge");
                    for o in &holes[i + 1..] {
                        assert!(!h.iter().any(|p| inside(o, *p)) && !o.iter().any(|p| inside(h, *p)), "big {big}: holes {i} overlap");
                    }
                }
            }
        }
    }

    /// The grate stays well inside Evani.commons' budget (100,000 triangles
    /// at High), Low draws no more than High, it stands on the ground, it
    /// is the size asked for, its parts are whole, and the grating alone
    /// (no surround) draws less.
    #[test]
    fn drain_grate_stays_in_budget_and_on_the_ground() {
        let reg = crate::registry();
        let Some(a) = reg.get("city-drainage-grates") else { return };
        let specs = evani_procedural::Registry::specs(a);
        let high = a.generate(&Values::defaults(&specs), 1, evani_procedural::REALISM);
        let low = a.generate(&Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier("low")), 1, evani_procedural::REALISM);
        let (th, tl) = (count(&high), count(&low));
        println!("city-drainage-grates: {th} triangles at High, {tl} at Low");
        let Output::Parts(parts) = high else { panic!("parts expected") };
        for (i, p) in parts.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 15_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(parts.len(), 19, "a part is empty");
        assert_eq!(parts.iter().filter(|p| p.surface.is_some()).count(), 8, "the painted parts");
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= -1e-5), "under the ground");
            for v in &p.mesh.vertices {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
        }
        // The stones, not the crumbs on the ground before them, give the size.
        assert!((hi[0] - lo[0] - LENGTH).abs() < 0.08, "{} m long", hi[0] - lo[0]);
        assert!(hi[1] < 0.26 && hi[1] > 0.15, "{} m high", hi[1]);
        let mut bare = Values::defaults(&specs);
        bare.set("surround", evani_procedural::Value::F32(0.0));
        let tb = count(&a.generate(&bare, 1, evani_procedural::REALISM));
        assert!(tb > 5_000 && tb < th, "the grating alone {tb}");
        let mut half = Values::defaults(&specs);
        half.set("length", evani_procedural::Value::F32(LENGTH * 0.5));
        let Output::Parts(small) = a.generate(&half, 1, evani_procedural::REALISM) else { panic!("parts expected") };
        let wide = small.iter().flat_map(|p| p.mesh.vertices.iter().map(|v| v[0].abs())).fold(0.0f32, f32::max);
        assert!((wide - LENGTH * 0.25).abs() < 0.03, "half size is {wide} m from its middle");
    }

    /// The forms keep their compass numbers: an equilateral arch rises
    /// 0.866 of its span, and a foil's lobes reach its radius and meet in
    /// cusps well inside it.
    #[test]
    fn drain_grate_forms_keep_their_numbers() {
        assert!((rise(1.0, 1.0) - 0.866).abs() < 1e-3);
        let arch = pointed(0.0, 1.0, 0.0, 1.0, 8);
        assert_eq!(arch.len(), 17);
        assert!((arch[8][0] - 0.5).abs() < 1e-4 && (arch[8][1] - 0.866).abs() < 1e-3, "{:?}", arch[8]);
        for lobes in [3, 4] {
            let f = foil([0.0, 0.0], 1.0, lobes, 0.0, 0.58, 12);
            let far = f.iter().map(|p| p[0].hypot(p[1])).fold(0.0f32, f32::max);
            let near = f.iter().map(|p| p[0].hypot(p[1])).fold(f32::MAX, f32::min);
            assert!((far - 1.0).abs() < 1e-3, "{lobes} lobes reach {far}");
            assert!(near > 0.3 && near < 0.75, "{lobes} lobes' cusps at {near}");
            assert!(area2(&f) > 0.0, "counter-clockwise");
        }
        let l = light(0.0, 0.05, 0.03, 0.3, 10, true);
        assert!(area2(&l) > 0.0 && l.iter().all(|p| p[0] >= -1e-6 && p[0] <= 0.05 + 1e-6));
    }
}
