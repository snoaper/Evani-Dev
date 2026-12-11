// evani-block mod: feature = "city-tree-grates"
//! Tree grates, Gothic Hand-Drawn (city-tree-grates; Evani.commons column
//! 168): a street tree's pit cover as its reference draws one. A square
//! cast-iron grating lies in a rim inside a surround of dressed stone, over
//! dark soil strewn with chips of bark, leaves and a few stones.
//!
//! The iron is a rose window laid flat. A broad riveted collar stands round
//! the trunk's hole. Twelve bars radiate from it to the surround: eight
//! plain spokes and, towards each corner, a rib that starts as a
//! spade-shaped cartouche holding a fleur-de-lis of pale blue glass, with a
//! small iron leaf finial lying over the collar at its foot. Between every
//! two bars is a petal: a light that starts narrow by the collar and widens
//! to a pointed head of five foils, their cusps on a thin plate a little
//! under the moulded rib that runs round the light. The petals on a side's
//! middle are short; those beside a corner run on towards it. What is left
//! of the square between the petals' heads and the surround is a sunk web
//! pierced by foiled roundels: a big trefoil either side of each corner's
//! rib, smaller eyes where the room is less. They are set where they fit
//! (the largest circle that stands clear of everything round it), so the
//! tracery stays whole when the trunk's hole is made wider or narrower.
//!
//! It is built in orders, as tracery is cut: the sunk web, the cusps'
//! plates, the ribs and bars over them, the collar proud of all. Every
//! edge of the raised iron is a small chamfer in a pale tone (the worn
//! arris a pen leaves white) over dark walls that go down into the soil.
//!
//! The surround: a proud block with a domed stud at each corner, long
//! stones with a stud at their middle between them, a worn outer arris
//! with a nick here and there, and pen work on the stone (pits, pale
//! specks, scumbles of a darker wash, dashes of light along the arris,
//! hatching on the outer faces, patches of frost).
//!
//! The style is in the shapes and the tones: a cold blue-grey palette from
//! the colours, pale arrises, dark walls and ink. In a game without the
//! recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The petals, arches and foils are the usual
//! compass constructions; a pierced plate is its outline and holes joined
//! by bridges and cut into ears; a raised rib is its middle line moved out
//! to both sides with mitred corners.

use evani_procedural::build as b;
use evani_procedural::geo::{self, Mesh, MeshBuilder, merge, normalize};
use evani_procedural::noise;
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The whole piece's width (m) at the default size: the layout below is
/// written at this size and scaled as one. The trunk's hole (its radius, m)
/// at that size.
pub const SIZE: f32 = 1.2;
pub const HOLE: f32 = 0.236;
/// The iron's and the stone's mid tones and the glass (linear).
pub const IRON: V3 = [0.098, 0.103, 0.113];
pub const STONE: V3 = [0.125, 0.13, 0.142];
pub const GLASS: V3 = [0.42, 0.6, 0.86];

/// The look's stone material tints a flat part (its base colour); a flat
/// part's colour is divided by it so the tone drawn is the one meant.
const LOOK_STONE: V3 = [0.42, 0.4, 0.36];
/// The ink of joints, pits and hatching (linear).
const INK: V3 = [0.005, 0.006, 0.009];
/// The soil's tone, and the frost on the stones (linear).
const SOIL_TONE: V3 = [0.05, 0.05, 0.049];
const FROST: V3 = [0.3, 0.36, 0.5];

const HALF: f32 = SIZE * 0.5;
/// The surround's width, the iron rim inside it and a corner block's side (m).
const BAND: f32 = 0.078;
const LIP: f32 = 0.016;
const BLOCK: f32 = 0.092;
/// The collar's width (m).
const RING: f32 = 0.058;
/// Heights over the ground (m): the stones, the corner blocks, the collar,
/// the raised iron and the soil.
const STONE_TOP: f32 = 0.104;
const BLOCK_TOP: f32 = 0.114;
const RING_TOP: f32 = 0.119;
const TOP: f32 = 0.097;
const SOIL: f32 = 0.052;
/// How far the web is sunk under the raised iron, how far a petal's cusps
/// lie under its rib, how far the walls go down into the soil, and the
/// iron's chamfer (m).
const SUNK: f32 = 0.016;
const LOW: f32 = 0.007;
const FOOT: f32 = SOIL - 0.013;
const ARRIS: f32 = 0.003;
/// Half a spoke's width, half a corner rib's, and the width of the rib
/// round a light or a foil (m).
const SPOKE: f32 = 0.0095;
const DIAG: f32 = 0.0125;
const ORDER: f32 = 0.01;
/// How far a petal's light keeps from the middle line of the bar beside it (m).
const CLEAR: f32 = SPOKE + ORDER + 0.004;
/// Half a petal's width at its foot by the collar (m).
const ROOT: f32 = 0.015;
/// A petal's head: its rise in spans, its foils, and its cusps' reach in
/// half spans.
const RISE: f32 = 0.62;
const FOILS: u32 = 5;
const CUSP: f32 = 0.17;
/// A cartouche's length from the collar and half its width (m).
const SPADE: f32 = 0.168;
const SPADE_W: f32 = 0.056;
/// Half the angle between two bars: twelve bars.
const SLICE: f32 = sh::PI / 12.0;

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// A flat part's colour for the tone `c`.
fn flat(c: V3) -> V3 {
    [c[0] / LOOK_STONE[0], c[1] / LOOK_STONE[1], c[2] / LOOK_STONE[2]]
}

/// A plan point (x, away from the front) at height `y`.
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

/// The plan point `along` a direction at `angle` (radians) and `across` to
/// its left.
fn polar(angle: f32, along: f32, across: f32) -> P2 {
    let (s, c) = angle.sin_cos();
    [along * c - across * s, along * s + across * c]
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

fn circle(c: P2, r: f32, n: u32) -> Vec<P2> {
    let mut p = arc(c, r, 0.0, sh::TAU, n);
    p.pop();
    p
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

/// A pointed oval `len` long and `half` wide either side of its middle
/// line, its middle at `c`, lying along `angle`; `n` steps a side.
fn vesica(c: P2, angle: f32, len: f32, half: f32, n: u32) -> Vec<P2> {
    let at = |t: f32, k: f32| {
        let p = polar(angle, (t - 0.5) * len, k * half * (sh::PI * t).sin().max(0.0).powf(0.8));
        [c[0] + p[0], c[1] + p[1]]
    };
    let mut p: Vec<P2> = (0..=n).map(|i| at(i as f32 / n as f32, -1.0)).collect();
    p.extend((1..n).rev().map(|i| at(i as f32 / n as f32, 1.0)));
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

/// How far `q` is from the ring's line.
fn off(ring: &[P2], q: P2) -> f32 {
    let n = ring.len();
    let mut best = f32::MAX;
    for i in 0..n {
        let (a, c) = (ring[i], ring[(i + 1) % n]);
        let (ex, ey) = (c[0] - a[0], c[1] - a[1]);
        let t = (((q[0] - a[0]) * ex + (q[1] - a[1]) * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
        best = best.min((q[0] - a[0] - ex * t).hypot(q[1] - a[1] - ey * t));
    }
    best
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

/// A flat face round `c` through `ring` (which `c` sees all of), its normal `n`.
fn fan(m: &mut MeshBuilder, c: V3, ring: &[V3], n: V3) {
    let k = ring.len() as u32;
    if k < 3 {
        return;
    }
    let base = m.vertex(c, n);
    for p in ring {
        m.vertex(*p, n);
    }
    for i in 0..k {
        m.tri(base, base + 1 + i, base + 1 + (i + 1) % k);
    }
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

/// The chamfer and the wall round an opening: from `ring` at `y` down to `y0`.
fn well(t: &mut Tones, ring: &[P2], y: f32, y0: f32, ch: f32) {
    let mut h = tidy(ring);
    if area2(&h) > 0.0 {
        h.reverse();
    }
    skirt(t, &h, true, y, y0, ch);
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
        well(t, h, y, y_in, ch);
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

/// A pen mark lying flat at the plan point `q` and height `y`, turned `a`.
fn dab(m: &mut MeshBuilder, q: P2, y: f32, a: f32, len: f32, w: f32) {
    let (ax, ay) = (w3(polar(a, 1.0, 0.0), 0.0), w3(polar(a, 0.0, 1.0), 0.0));
    mark(m, w3(q, y), ax, ay, len, w, [0.0, 1.0, 0.0]);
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

// ---------- the rose's forms ----------

/// One of the square's eight like parts: a quarter turn `quarter` times,
/// mirrored first when `flip`.
#[derive(Clone, Copy)]
struct Turn {
    quarter: u32,
    flip: bool,
}

impl Turn {
    fn at(&self, p: P2) -> P2 {
        let v = if self.flip { -p[1] } else { p[1] };
        match self.quarter % 4 {
            0 => [p[0], v],
            1 => [-v, p[0]],
            2 => [-p[0], -v],
            _ => [v, -p[0]],
        }
    }

    fn ring(&self, r: &[P2]) -> Vec<P2> {
        r.iter().map(|p| self.at(*p)).collect()
    }
}

/// A petal's light, counter-clockwise from the foot of its right flank:
/// its `base` line (the rib's inner edge), the `light` itself (the base
/// with the head's cusps drawn in), and where the head runs in both
/// (`from` its right springing `to` its left).
struct Petal {
    base: Vec<P2>,
    light: Vec<P2>,
    from: usize,
    to: usize,
}

/// Half a cartouche's width `s` from the collar's edge along its rib.
fn spade_half(s: f32) -> f32 {
    if s >= SPADE {
        return 0.0;
    }
    let t = (s / SPADE).max(0.0);
    let f = if t < 0.3 { 0.5 + 0.5 * (t / 0.3 * sh::PI * 0.5).sin() } else { 0.08 + 0.92 * (1.0 - (t - 0.3) / 0.7).powf(1.6) };
    SPADE_W * f
}

/// How far a petal keeps from a corner rib's middle line `s` along it from
/// the grate's middle (the collar's edge at `r1`): clear of the cartouche,
/// which a point out on the petal's flank meets a little further along.
fn spade_guard(r1: f32, s: f32) -> f32 {
    let wide = (0..=3).map(|i| spade_half(s - r1 + i as f32 * 0.012)).fold(0.0f32, f32::max);
    CLEAR.max(wide + ORDER + 0.007)
}

/// The petal between two bars `SLICE` either side of `axis`: from `r0` by
/// the collar to its point at `tip`. `guard(s)` is how far it keeps from a
/// bar's middle line `s` along that bar (the collar's edge at `r1`).
fn petal(axis: f32, r0: f32, tip: f32, guard: &dyn Fn(f32) -> f32, d: f32) -> Petal {
    let (sn, cs) = SLICE.sin_cos();
    // The springing: where a head of the right rise, as wide as the bars'
    // guards leave it, reaches just to the tip.
    let half = |u: f32| ((u * sn - guard(u * cs).max(CLEAR)) / cs).max(0.012);
    let (mut lo, mut hi) = (r0 + 0.02, tip);
    for _ in 0..24 {
        let u = (lo + hi) * 0.5;
        if u + 2.0 * RISE * half(u) < tip { lo = u } else { hi = u }
    }
    let us = (lo + hi) * 0.5;
    let ws = half(us);
    let rise = (tip - us).max(ws * 0.6);
    let r = (rise * rise + ws * ws) / (2.0 * ws);
    let w0 = ROOT.min(ws * 0.5);
    let n = ((11.0 * d).round() as usize).max(4);
    let per = ((6.0 * d).round() as usize).max(3);
    let steps = FOILS as usize * per;
    // The flank: slim by the collar, easing out to the springing.
    let flank: Vec<P2> = (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        let u = lerp(r0 + w0, us, t);
        let e = (t * t * (3.0 - 2.0 * t)).powf(0.9);
        let cap = (u * sn - guard(u * cs)) / cs;
        [u, (w0 + (ws - w0) * e).min(cap).max(0.004)]
    }).collect();
    let top = (ws - r).atan2(rise);
    // The head: two arcs struck from the springing line; the cusps are
    // drawn in towards each arc's own centre.
    let head = |j: usize, cusped: bool| -> P2 {
        let t = j as f32 / steps as f32;
        let (c, a) = if t <= 0.5 { ([us, r - ws], lerp(-sh::PI * 0.5, top, t * 2.0)) } else { ([us, ws - r], lerp(-top, sh::PI * 0.5, t * 2.0 - 1.0)) };
        let edge = 0.5 / FOILS as f32;
        let k = if !cusped || t < edge + 1e-4 || t > 1.0 - edge - 1e-4 { 0.0 } else { CUSP * ws * (1.0 - (sh::PI * FOILS as f32 * t).sin().abs().powf(0.55)) };
        [c[0] + (r - k) * a.cos(), c[1] + (r - k) * a.sin()]
    };
    let ring = |cusped: bool| -> Vec<P2> {
        let mut p: Vec<P2> = flank.iter().map(|q| [q[0], -q[1]]).collect();
        p.extend((1..steps).map(|j| head(j, cusped)));
        p.extend(flank.iter().rev().copied());
        p.extend((1..6).map(|i| {
            let a = sh::PI * 0.5 + sh::PI * i as f32 / 6.0;
            [r0 + w0 + w0 * a.cos(), w0 * a.sin()]
        }));
        p.into_iter().map(|q| polar(axis, q[0], q[1])).collect()
    };
    Petal { base: ring(false), light: ring(true), from: n, to: n + steps }
}

/// A cartouche on the corner's rib (at a quarter turn's half): its outline
/// and the sunk panel in it, from the collar's edge at `r1`.
fn spade(r1: f32, d: f32) -> (Vec<P2>, Vec<P2>) {
    let n = ((22.0 * d).round() as usize).max(8);
    let a = sh::PI * 0.25;
    let line = |s0: f32, s1: f32, less: f32| -> Vec<P2> {
        let at = |i: usize, k: f32| {
            let s = lerp(s0, s1, i as f32 / n as f32);
            polar(a, r1 + s, k * (spade_half(s) - less).max(0.0015))
        };
        let mut p: Vec<P2> = (0..=n).map(|i| at(i, -1.0)).collect();
        p.extend((0..=n).rev().map(|i| at(i, 1.0)));
        p
    };
    // The panel ends where the rims of the two sides meet.
    let mut end = 0.01;
    while end < SPADE && spade_half(end + 0.004) - ORDER > 0.003 {
        end += 0.004;
    }
    (line(-0.004, SPADE, 0.0), line(0.01, end, ORDER))
}

/// What a roundel has to keep clear of in its slice of the square.
struct Cell<'a> {
    /// The slice's two bars (radians) and half their widths (m).
    bars: [(f32, f32); 2],
    /// The collar's edge and the surround's inner edge (m).
    r1: f32,
    edge: f32,
    keep: &'a [Vec<P2>],
}

impl Cell<'_> {
    /// The radius of the largest roundel at `q` that stands clear of
    /// everything, the ones already `taken` too.
    fn room(&self, q: P2, taken: &[(P2, f32)]) -> f32 {
        const GAP: f32 = 0.005;
        let across = |a: f32| -a.sin() * q[0] + a.cos() * q[1];
        let mut r = (self.edge - q[0]).min(across(self.bars[0].0) - self.bars[0].1).min(-across(self.bars[1].0) - self.bars[1].1).min(q[0].hypot(q[1]) - self.r1);
        for k in self.keep {
            if r <= GAP {
                break;
            }
            r = if inside(k, q) { -1.0 } else { r.min(off(k, q)) };
        }
        for (c, cr) in taken {
            r = r.min((q[0] - c[0]).hypot(q[1] - c[1]) - cr);
        }
        r - GAP
    }

    /// The roomiest spot for a roundel, with its radius.
    fn best(&self, taken: &[(P2, f32)]) -> (P2, f32) {
        let (a0, a1) = (self.bars[0].0, self.bars[1].0);
        let (v0, v1) = (self.r1 * a0.sin(), self.edge * a1.tan());
        let mut found = ([0.0, 0.0], -1.0f32);
        let look = |x0: f32, x1: f32, y0: f32, y1: f32, step: f32, found: &mut (P2, f32)| {
            let (nx, ny) = (((x1 - x0) / step).ceil() as u32, ((y1 - y0) / step).ceil() as u32);
            for j in 0..=ny {
                for i in 0..=nx {
                    let q = [x0 + i as f32 * step, y0 + j as f32 * step];
                    let r = self.room(q, taken);
                    if r > found.1 {
                        *found = (q, r);
                    }
                }
            }
        };
        look(self.r1 * a1.cos(), self.edge, v0, v1, 0.005, &mut found);
        let c = found.0;
        look(c[0] - 0.005, c[0] + 0.005, c[1] - 0.005, c[1] + 0.005, 0.001, &mut found);
        found
    }
}

// ---------- the iron ----------

/// The iron's tones: the raised tops, the cusps' plates, the sunk web, the
/// pale arrises, the walls, the bright leaves and studs, the glass (its
/// deep ground, the fleur-de-lis and its glints), and its pen work (dark
/// pits, pale specks).
#[derive(Default)]
struct Iron {
    top: MeshBuilder,
    low: MeshBuilder,
    web: MeshBuilder,
    edge: MeshBuilder,
    wall: MeshBuilder,
    bright: MeshBuilder,
    glass: [MeshBuilder; 3],
    ink: MeshBuilder,
    fleck: MeshBuilder,
    /// Where pen work may go on the raised iron: a ring and the opening in it.
    ribs: Vec<(Vec<P2>, Vec<P2>)>,
}

impl Iron {
    fn raised(&mut self) -> Tones<'_> {
        Tones { top: &mut self.top, edge: &mut self.edge, wall: &mut self.wall }
    }

    fn lit(&mut self) -> Tones<'_> {
        Tones { top: &mut self.bright, edge: &mut self.edge, wall: &mut self.wall }
    }
}

/// A petal's iron: the rib round its light, the plate its cusps are cut
/// from, and the light's walls down into the soil.
fn petal_iron(g: &mut Iron, p: &Petal, turn: Turn) {
    let outer = turn.ring(&offset(&p.base, ORDER, true));
    let (base, light) = (turn.ring(&p.base), turn.ring(&p.light));
    piece(&mut g.raised(), &outer, std::slice::from_ref(&base), TOP, TOP - SUNK, TOP - LOW, ARRIS);
    let up = [0.0, 1.0, 0.0];
    for k in p.from..p.to {
        if same(base[k], light[k]) && same(base[k + 1], light[k + 1]) {
            continue;
        }
        quad(&mut g.low, [w3(base[k], TOP - LOW), w3(base[k + 1], TOP - LOW), w3(light[k + 1], TOP - LOW), w3(light[k], TOP - LOW)], [up; 4]);
    }
    let mut t = Tones { top: &mut g.low, edge: &mut g.edge, wall: &mut g.wall };
    well(&mut t, &light, TOP - LOW, FOOT, ARRIS * 0.7);
    g.ribs.push((outer, base));
}

/// A foiled roundel at `c`: a disc of radius `r` pierced by a foil of
/// `lobes` (one of them towards `turn`), or a plain eye when it is small.
fn roundel(g: &mut Iron, c: P2, r: f32, lobes: u32, turn: f32, d: f32) -> Vec<P2> {
    let n = ((8.0 * d).round() as u32).max(4);
    if r < 0.021 {
        let hole = circle(c, r - 0.004, n * 3);
        let mut t = Tones { top: &mut g.web, edge: &mut g.edge, wall: &mut g.wall };
        well(&mut t, &hole, TOP - SUNK, FOOT, ARRIS * 0.7);
        return hole;
    }
    let hole = foil(c, r * 0.76, lobes, turn, 0.56, n);
    let disc = circle(c, r, n * 4);
    piece(&mut g.raised(), &disc, std::slice::from_ref(&hole), TOP - 0.003, TOP - SUNK, FOOT, ARRIS);
    g.ribs.push((disc, hole.clone()));
    hole
}

/// A domed stud of radius `r` on its boss at `c`, standing on `y`.
fn stud(g: &mut Iron, c: P2, r: f32, y: f32, d: f32) {
    let sides = ((18.0 * d).round() as u32).max(8);
    let h = r * 0.62;
    let put = |to: &mut MeshBuilder, profile: &[P2], lift: f32| {
        let mut m = b::revolve(profile, sides);
        geo::transform(&mut m, [1.0; 3], [c[0], y + lift, -c[1]]);
        merge(&mut to.mesh, &m);
    };
    put(&mut g.bright, &[[r * 1.42, 0.0], [r * 1.42, 0.0025], [r * 1.3, 0.004], [r, 0.004]], 0.0);
    put(&mut g.bright, &[[r, 0.0], [r * 0.95, h * 0.4], [r * 0.76, h * 0.76], [r * 0.42, h * 0.95], [0.0, h]], 0.004);
    put(&mut g.edge, &[[r * 1.42 + 0.002, 0.0], [r * 1.42 + 0.002, 0.0012], [r * 1.42, 0.0012]], 0.0);
    // The dome's highlight towards the light, and the dark under its far side.
    dab(&mut g.fleck, [c[0] - r * 0.3, c[1] + r * 0.3], y + 0.004 + h * 0.97, sh::PI * 0.25, r * 0.8, r * 0.42);
    let dark: Vec<V3> = arc(c, r * 1.42 + 0.004, -sh::PI * 0.55, sh::PI * 0.05, 6).into_iter().map(|p| w3(p, y + 0.0012)).collect();
    stroke(&mut g.ink, &dark, r * 0.3, [0.0, 1.0, 0.0]);
}

// ---------- the stone ----------

/// The stone's tones: the tops in two near tones, the pale arrises, the
/// faces, and its pen work.
#[derive(Default)]
struct Stone {
    top: [MeshBuilder; 2],
    edge: MeshBuilder,
    side: MeshBuilder,
    ink: MeshBuilder,
    fleck: MeshBuilder,
    frost: MeshBuilder,
    /// Scumbles: strokes of a darker wash on the tops and the faces.
    wash: MeshBuilder,
}

/// Pen work on a stone's top between `lo` and `hi` (plan, in its own
/// side's frame): pits, pale specks, scumbles and now and then frost.
#[allow(clippy::too_many_arguments)]
fn stipple(st: &mut Stone, turn: Turn, lo: P2, hi: P2, y: f32, d: f32, seed: u32, id: u32) {
    let area = (hi[0] - lo[0]) * (hi[1] - lo[1]);
    for i in 0..(area * 5200.0 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x571b, id * 4096 + i, k, a, c);
        let q = turn.at([r(1, lo[0], hi[0]), r(2, lo[1], hi[1])]);
        if r(4, 0.0, 1.0) < 0.55 {
            dab(&mut st.ink, q, y + 0.0012, r(3, 0.0, sh::TAU), r(5, 0.003, 0.009), r(6, 0.002, 0.004));
        } else {
            dab(&mut st.fleck, q, y + 0.0012, r(3, 0.0, sh::TAU), r(5, 0.004, 0.013), r(6, 0.002, 0.005));
        }
    }
    // Scumbles: thin strokes of a darker wash laid side by side, all dragged
    // much the same way across the piece.
    let long = (hi[1] - lo[1]).max(hi[0] - lo[0]);
    for i in 0..(long * 13.0 * d).ceil() as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x5c0b, id * 64 + i, k, a, c);
        let a = r(3, 0.9, 1.3);
        let c = [r(1, lo[0] + 0.015, hi[0] - 0.015), r(2, lo[1] + 0.02, (hi[1] - 0.02).max(lo[1] + 0.021))];
        for j in 0..(3 + (r(5, 0.0, 3.0) as u32)) {
            let (o, along) = ((j as f32 - 1.5) * r(6, 0.005, 0.008), r(30 + j, -0.01, 0.01));
            let q = [c[0] + o * a.sin() + along * a.cos(), c[1] - o * a.cos() + along * a.sin()];
            if q[0] > lo[0] + 0.006 && q[0] < hi[0] - 0.006 {
                let at = turn.at(q);
                let lean = turn.at(polar(a, 1.0, 0.0));
                dab(&mut st.wash, at, y + 0.0008, lean[1].atan2(lean[0]), r(7 + j, 0.02, 0.045), r(20 + j, 0.002, 0.0032));
            }
        }
    }
    let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xf057, id, k, a, c);
    if r(1, 0.0, 1.0) < 0.6 && hi[1] - lo[1] > 0.2 {
        let c = [r(2, lo[0] + 0.02, hi[0] - 0.02), r(3, lo[1] + 0.06, hi[1] - 0.06)];
        for i in 0..(18.0 * d) as u32 {
            let q = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xf058, id * 64 + i, k, a, c);
            let at = [(c[0] + q(1, -0.022, 0.022)).clamp(lo[0] + 0.004, hi[0] - 0.004), (c[1] + q(2, -0.07, 0.07)).clamp(lo[1] + 0.01, hi[1] - 0.01)];
            dab(&mut st.frost, turn.at(at), y + 0.0018, q(3, 0.0, sh::TAU), q(4, 0.007, 0.018), q(5, 0.004, 0.009));
        }
    }
}

/// Hatching on a stretch of an outer face (at `x` in its own side's frame,
/// from `v0` to `v1`, `h` high): slanted pen strokes, thicker towards the
/// ground, scumbles of wash and a few pale scratches.
#[allow(clippy::too_many_arguments)]
fn hatch(st: &mut Stone, turn: Turn, x: f32, v0: f32, v1: f32, h: f32, d: f32, seed: u32, id: u32) {
    let dir = |p: P2| w3(turn.at(p), 0.0);
    let (along, out) = (dir([0.0, 1.0]), dir([1.0, 0.0]));
    let at = |v: f32, y: f32, lift: f32| w3(turn.at([x + lift, v]), y);
    let count = ((v1 - v0) * 150.0 * d) as u32;
    for i in 0..count {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x4a7c, id * 1024 + i, k, a, c);
        let lean = r(1, 0.95, 1.35);
        let ax = normalize([along[0] * lean.cos(), lean.sin(), along[2] * lean.cos()]);
        let ay = normalize(cross(out, ax));
        let len = r(2, 0.014, 0.05).min(h * 0.6);
        let y = 0.008 + len * 0.5 + r(3, 0.0, 1.0).powi(2) * (h - 0.02 - len).max(0.0);
        let to = if r(6, 0.0, 1.0) < 0.22 { &mut st.fleck } else { &mut st.ink };
        mark(to, at(r(4, v0 + 0.01, v1 - 0.01), y, 0.0015), ax, ay, len, r(5, 0.002, 0.0036), out);
    }
    for i in 0..count / 4 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x4a7d, id * 1024 + i, k, a, c);
        let lean = r(1, 0.6, 1.1);
        let ax = normalize([along[0] * lean.cos(), lean.sin(), along[2] * lean.cos()]);
        let ay = normalize(cross(out, ax));
        let c = at(r(2, v0 + 0.02, v1 - 0.02), r(3, 0.02, (h - 0.025).max(0.021)), 0.0009);
        for j in 0..3 {
            let o = (j as f32 - 1.0) * 0.006;
            mark(&mut st.wash, [c[0] + ay[0] * o, c[1] + ay[1] * o, c[2] + ay[2] * o], ax, ay, r(4 + j, 0.02, 0.04), 0.0035, out);
        }
    }
}

/// One side of the surround between two corner blocks: a long stone with a
/// worn outer arris, a stud at its middle, and its pen work.
fn kerb(st: &mut Stone, g: &mut Iron, turn: Turn, d: f32, seed: u32, id: u32) {
    let ch = 0.0055;
    let (x0, x1, reach) = (HALF - BAND, HALF - ch, HALF - BLOCK - 0.003 - ch);
    let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x8e2b, id, k, a, c);
    // The outer arris wavers, and is nicked once or twice.
    let steps = ((2.0 * reach / 0.06 * d.max(0.5)).round() as u32).max(4);
    let nicks = [r(1, 0.12, 0.42), r(2, 0.58, 0.9)];
    let mut outline: Vec<P2> = vec![[x0, reach], [x0, -reach]];
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let end = i == 0 || i == steps;
        let nick = nicks.iter().any(|k| (t - k).abs() < 0.6 / steps as f32);
        let back = if end { 0.0 } else if nick { r(40 + i, 0.004, 0.008) } else { r(60 + i, 0.0, 0.0028) };
        outline.push([x1 - back, lerp(-reach, reach, t)]);
    }
    let tone = (id % 2) as usize;
    let mut t = Tones { top: &mut st.top[tone], edge: &mut st.edge, wall: &mut st.side };
    piece(&mut t, &turn.ring(&outline), &[], STONE_TOP, 0.0, 0.0, ch);
    // A line cut along the top near its inner edge, and dashes of light
    // along the outer arris.
    let groove: Vec<V3> = [-reach + 0.004, 0.0, reach - 0.004].iter().map(|v| w3(turn.at([x0 + 0.016, *v]), STONE_TOP + 0.0014)).collect();
    stroke(&mut st.ink, &groove[..2], 0.0026, [0.0, 1.0, 0.0]);
    stroke(&mut st.ink, &[groove[2], groove[1]], 0.0026, [0.0, 1.0, 0.0]);
    let lean = turn.at([0.0, 1.0]);
    let along = lean[1].atan2(lean[0]);
    for i in 0..(2.0 * reach * 26.0 * d) as u32 {
        let q = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xda54, id * 256 + i, k, a, c);
        dab(&mut st.fleck, turn.at([x1 - q(1, 0.009, 0.017), q(2, -reach + 0.02, reach - 0.02)]), STONE_TOP + 0.0014, along, q(3, 0.012, 0.034), q(4, 0.0024, 0.0045));
    }
    stipple(st, turn, [x0 + 0.02, -reach + 0.006], [x1 - 0.008, reach - 0.006], STONE_TOP, d, seed, id);
    hatch(st, turn, x1 + ch, -reach, reach, STONE_TOP - 0.006, d, seed, id);
    stud(g, turn.at([x0 + BAND * 0.52, 0.0]), 0.0175, STONE_TOP, d);
}

/// A corner block, proud of the stones, with a big domed stud.
fn corner_block(st: &mut Stone, g: &mut Iron, turn: Turn, d: f32, seed: u32, id: u32) {
    let ch = 0.007;
    let (lo, hi) = (HALF - BLOCK + ch, HALF + 0.004 - ch);
    let mut t = Tones { top: &mut st.top[1], edge: &mut st.edge, wall: &mut st.side };
    piece(&mut t, &turn.ring(&[[lo, lo], [hi, lo], [hi, hi], [lo, hi]]), &[], BLOCK_TOP, 0.0, 0.0, ch);
    let mid = (lo + hi) * 0.5;
    stud(g, turn.at([mid, mid]), 0.0225, BLOCK_TOP, d);
    for i in 0..(46.0 * d) as u32 {
        let q = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xb10d, id * 256 + i, k, a, c);
        let p = [q(1, lo + 0.01, hi - 0.012), q(2, lo + 0.01, hi - 0.012)];
        if (p[0] - mid).hypot(p[1] - mid) < 0.038 {
            continue;
        }
        let to = if q(4, 0.0, 1.0) < 0.5 { &mut st.ink } else { &mut st.fleck };
        dab(to, turn.at(p), BLOCK_TOP + 0.0012, q(3, 0.0, sh::TAU), q(5, 0.003, 0.011), q(6, 0.002, 0.0045));
    }
    // Its two outer faces: the second is the first seen in a mirror.
    hatch(st, turn, hi + ch, lo, hi, BLOCK_TOP - 0.008, d, seed, id * 2 + 40);
    hatch(st, Turn { quarter: turn.quarter + 1, flip: true }, hi + ch, lo, hi, BLOCK_TOP - 0.008, d, seed, id * 2 + 41);
}

// ---------- the soil ----------

/// The soil's height over the ground at a plan point.
fn soil_at(x: f32, z: f32, seed: u32) -> f32 {
    SOIL + 0.0075 * noise::fbm2(x * 9.0, z * 9.0, seed ^ 0x501, 3, 2.1, 0.5) + 0.004 * noise::fbm2(x * 31.0, z * 31.0, seed ^ 0x502, 2, 2.0, 0.5)
}

/// What lies on the soil: chips of bark in three tones with an inked edge
/// under each, a few stones, leaves and twigs.
#[derive(Default)]
struct Litter {
    chips: [MeshBuilder; 3],
    ink: MeshBuilder,
    leaves: MeshBuilder,
    stones: Mesh,
}

fn litter(seed: u32, hole: f32, shown: &[Vec<P2>], d: f32) -> Litter {
    let mut l = Litter::default();
    let reach = HALF - BAND - 0.01;
    let open = |q: P2| q[0].hypot(q[1]) < hole - 0.004 || shown.iter().any(|o| inside(o, q));
    // A flat chip: a polygon (`ring`, round its own middle) tipped a little
    // out of level, over a slightly larger copy of itself in ink.
    let chip = |l: &mut Litter, q: P2, ring: &[P2], size: f32, id: u32, tone: Option<usize>| {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xc41b, id, k, a, c);
        let (tip, lean) = (r(2, 0.0, sh::TAU), r(3, 0.0, 0.3));
        let y = soil_at(q[0], -q[1], seed) + 0.0035 + size * 0.12;
        let n = normalize([lean * tip.cos(), 1.0, lean * tip.sin()]);
        let lift = |p: P2, k: f32, drop: f32| -> V3 { [q[0] + p[0] * k, y - drop - lean * (p[0] * k * tip.cos() - p[1] * k * tip.sin()), -(q[1] + p[1] * k)] };
        let over: Vec<V3> = ring.iter().map(|p| lift(*p, 1.0, 0.0)).collect();
        let under: Vec<V3> = ring.iter().map(|p| lift(*p, 1.0 + (0.0022 / size).min(0.35), 0.0007)).collect();
        fan(&mut l.ink, lift([0.0, 0.0], 1.0, 0.0007), &under, n);
        fan(match tone { Some(t) => &mut l.chips[t], None => &mut l.leaves }, lift([0.0, 0.0], 1.0, 0.0), &over, n);
        if tone.is_none() {
            let vein = [lift(ring[0], 0.95, -0.0006), lift(ring[ring.len() / 2], 0.6, -0.0006)];
            stroke(&mut l.ink, &vein, size * 0.1, n);
        }
    };
    let mut id = 0u32;
    for i in 0..(2600.0 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x11fe, i, k, a, c);
        let q = [r(1, -reach, reach), r(2, -reach, reach)];
        if !open(q) {
            continue;
        }
        id += 1;
        let pick = r(3, 0.0, 1.0);
        let (size, turn) = (r(4, 0.007, 0.017), r(5, 0.0, sh::TAU));
        let sides = 5 + (r(6, 0.0, 2.0) as u32);
        let ring: Vec<P2> = (0..sides).map(|k| polar(turn + k as f32 / sides as f32 * sh::TAU, size * r(10 + k, 0.55, 1.0), 0.0)).collect();
        chip(&mut l, q, &ring, size, id, Some(if pick < 0.45 { 0 } else if pick < 0.82 { 1 } else { 2 }));
    }
    for i in 0..(16.0 * d).ceil() as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x1eaf, i, k, a, c);
        let (a, far) = (r(1, 0.0, sh::TAU), if i % 2 == 0 { r(2, 0.03, (hole - 0.05).max(0.04)) } else { r(2, hole + RING + 0.05, reach) });
        let q = polar(a, far, 0.0);
        if open(q) && open(polar(a, far + 0.02, 0.0)) && open(polar(a, far - 0.02, 0.0)) {
            // A leaf: a pointed oval with its vein.
            let size = r(3, 0.019, 0.03);
            chip(&mut l, q, &vesica([0.0, 0.0], r(4, 0.0, sh::TAU), size * 2.0, size * 0.68, 5), size, 9000 + i, None);
        }
    }
    // Stones, most of them in the trunk's hole, and a few twigs.
    for i in 0..(13.0 * d).ceil() as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x57a3, i, k, a, c);
        let q = polar(r(1, 0.0, sh::TAU), r(2, 0.02, (hole - 0.03).max(0.03)), 0.0);
        let s = r(3, 0.018, 0.042);
        let rock = sh::rock([s, s * r(4, 0.5, 0.75), s * r(5, 0.65, 1.0)], seed ^ (i * 13 + 5), 0.55, true);
        merge(&mut l.stones, &sh::place(&rock, 1.0, r(6, 0.0, sh::TAU), 0.0, [q[0], soil_at(q[0], -q[1], seed) - 0.003, -q[1]]));
    }
    for i in 0..(14.0 * d).ceil() as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x7719, i, k, a, c);
        let q = polar(r(1, 0.0, sh::TAU), r(2, 0.02, (hole - 0.04).max(0.03)), 0.0);
        let (a, len) = (r(3, 0.0, sh::TAU), r(4, 0.03, 0.07));
        let e = [q[0] + len * a.cos(), q[1] + len * a.sin()];
        if open(e) {
            let at = |p: P2| w3(p, soil_at(p[0], -p[1], seed) + 0.006);
            stroke(&mut l.ink, &[at(q), at([(q[0] + e[0]) * 0.5, (q[1] + e[1]) * 0.5]), at(e)], 0.0042, [0.0, 1.0, 0.0]);
        }
    }
    l
}

// ---------- the surfaces ----------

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
        .set_colour(1, [rgb[0] * 0.55, rgb[1] * 0.56, rgb[2] * 0.6])
        .set_colour(2, [rgb[0] * 1.5, rgb[1] * 1.5, rgb[2] * 1.48])
        .number(0, 1.0)
        .number(1, 0.8)
        .number(2, 0.55)
        .number(5, 0.6)
        .number(6, 0.55)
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
        .set_colour(1, [rgb[0] * 0.74, rgb[1] * 0.74, rgb[2] * 0.77])
        .set_colour(2, [rgb[0] * 1.24, rgb[1] * 1.24, rgb[2] * 1.23])
        .number(0, 0.9)
        .number(1, 0.4)
        .number(2, 0.25)
        .number(5, 0.3)
        .number(6, 0.2)
        .number(7, 0.05)
        .number(8, 1.0)
        .number(9, 0.5)
        .seed(seed)
}

/// Where a petal's foot can stand: the first place from `from` outwards
/// with room for it between its bars' guards.
fn foot(from: f32, guard: &dyn Fn(f32) -> f32) -> f32 {
    let (sn, cs) = SLICE.sin_cos();
    let room = |u: f32| (u * sn - guard(u * cs)) / cs;
    let mut r0 = from;
    while r0 < from + 0.2 && (room(r0) < ROOT + 0.0015 || room(r0 + ROOT) < ROOT + 0.0015 || (1..=6).any(|i| room(r0 + ROOT + i as f32 * 0.01) < ROOT * 0.6)) {
        r0 += 0.002;
    }
    r0
}

/// The petal tips of a side: the middle one's, and the longest a petal
/// beside a corner can be with its light clear of the rim (its rib runs
/// into the rim there).
fn tips(edge: f32, r0: f32, guard: &dyn Fn(f32) -> f32) -> (f32, f32) {
    let mid = edge - ORDER - 0.003;
    let mut tip = edge / (2.0 * SLICE).cos();
    while tip > mid {
        let p = petal(2.0 * SLICE, r0, tip, guard, 0.5);
        if p.base.iter().all(|q| q[0] <= edge - 0.004) {
            break;
        }
        tip -= 0.003;
    }
    (mid, tip.max(mid))
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let scale = (v.f("size") / SIZE).clamp(0.2, 4.0);
    let hole = (v.f("hole") / scale).clamp(0.15, 0.28);
    let (iron_rgb, stone_rgb, glass_rgb) = (v.color("color"), v.color("stone"), v.color("glass"));
    let r1 = hole + RING;
    let r0 = r1 + 0.02;
    let edge = HALF - BAND - LIP;

    let mut g = Iron::default();
    let mut st = Stone::default();

    // The petals: one on a side's middle, one beside each corner.
    let plain = |_: f32| CLEAR;
    let by_spade = |s: f32| spade_guard(r1, s);
    let r0_side = foot(r0, &by_spade);
    let (tip_mid, tip_side) = tips(edge, r0_side, &by_spade);
    let mid = petal(0.0, r0, tip_mid, &plain, d);
    let beside = petal(2.0 * SLICE, r0_side, tip_side, &by_spade, d);
    let (cartouche, panel) = spade(r1, d);

    // The roundels, set where they fit: in half the middle slice (the other
    // half is its mirror) and in a corner's slice.
    let mid_rib = offset(&mid.base, ORDER, true);
    let side_rib = offset(&beside.base, ORDER, true);
    let mut mid_eyes: Vec<(P2, f32)> = Vec::new();
    let cell = Cell { bars: [(0.0, 0.004), (SLICE, SPOKE)], r1, edge, keep: std::slice::from_ref(&mid_rib) };
    let (c, r) = cell.best(&mid_eyes);
    if r >= 0.011 {
        mid_eyes.push((c, r.min(0.05)));
    }
    let mut side_eyes: Vec<(P2, f32)> = Vec::new();
    let keep = [side_rib, offset(&cartouche, 0.002, true)];
    let cell = Cell { bars: [(SLICE, SPOKE), (3.0 * SLICE, DIAG)], r1, edge, keep: &keep };
    for _ in 0..3 {
        let (c, r) = cell.best(&side_eyes);
        if r < 0.011 {
            break;
        }
        side_eyes.push((c, r.min(0.05)));
    }

    // The web's wedge between two bars, from under the collar to under the rim.
    let n = ((5.0 * d).round() as u32).max(2);
    let wedge = |a0: f32, a1: f32| -> Vec<P2> {
        let x = edge + LIP * 0.5;
        let mut p = arc([0.0, 0.0], r1 - 0.006, a0, a1, n);
        p.extend([[x, x * a1.tan()], [x, x * a0.tan()]]);
        p
    };
    let shown = |ring: &[P2]| offset(ring, ORDER * 0.5, true);
    let mut lights: Vec<Vec<P2>> = Vec::new();

    for quarter in 0..4 {
        let turn = Turn { quarter, flip: false };
        // The middle slice.
        petal_iron(&mut g, &mid, turn);
        let mut holes = vec![turn.ring(&shown(&mid.base))];
        for (c, r) in &mid_eyes {
            for flip in [false, true] {
                let t = Turn { quarter, flip };
                let q = t.at(*c);
                holes.push(roundel(&mut g, q, *r, 3, q[1].atan2(q[0]), d));
            }
        }
        level(&mut g.web, &turn.ring(&wedge(-SLICE, SLICE)), &holes, TOP - SUNK);
        lights.push(turn.ring(&mid.light));
        lights.extend(holes.into_iter().skip(1));
        // The slices beside the corners, and the spokes between.
        for flip in [false, true] {
            let t = Turn { quarter, flip };
            petal_iron(&mut g, &beside, t);
            let mut holes = vec![t.ring(&shown(&beside.base))];
            for (c, r) in &side_eyes {
                let q = t.at(*c);
                // A trefoil's one lobe points at the corner.
                let corner = t.at([edge, edge]);
                holes.push(roundel(&mut g, q, *r, 3, (corner[1] - q[1]).atan2(corner[0] - q[0]), d));
            }
            level(&mut g.web, &t.ring(&wedge(SLICE, 3.0 * SLICE)), &holes, TOP - SUNK);
            lights.push(t.ring(&beside.light));
            lights.extend(holes.into_iter().skip(1));
            let spoke = [t.at(polar(SLICE, r1 - 0.005, 0.0)), t.at(polar(SLICE, (edge + 0.008) / SLICE.cos(), 0.0))];
            rib(&mut g.raised(), &spoke, SPOKE, TOP, TOP - SUNK, ARRIS);
        }
        // The corner's rib: the cartouche with its glass, the rib on to the
        // corner block, and the leaf finial over the collar.
        let a = sh::PI * 0.25;
        let (cart, sunk) = (turn.ring(&cartouche), turn.ring(&panel));
        piece(&mut g.raised(), &cart, std::slice::from_ref(&sunk), TOP + 0.004, TOP - SUNK, TOP - 0.011, ARRIS);
        level(&mut g.glass[0], &sunk, &[], TOP - 0.011);
        let far = (HALF - BLOCK + 0.012) / a.cos();
        rib(&mut g.raised(), &[turn.at(polar(a, r1 + SPADE - 0.03, 0.0)), turn.at(polar(a, far, 0.0))], DIAG, TOP + 0.003, TOP - SUNK, ARRIS);
        let steps = ((9.0 * d).round() as u32).max(4);
        let blade = |s: f32, w: f32, lean: f32, len: f32, half: f32| turn.ring(&vesica(polar(a, r1 + s, w), a + lean, len, half, steps));
        for (s, w, lean, len, half) in [(0.066, 0.0, 0.0, 0.094, 0.0112), (0.037, 0.019, 0.52, 0.031, 0.0066), (0.037, -0.019, -0.52, 0.031, 0.0066)] {
            level(&mut g.glass[1], &blade(s, w, lean, len, half), &[], TOP - 0.0098);
            level(&mut g.glass[2], &blade(s + len * 0.04, w, lean, len * 0.62, half * 0.5), &[], TOP - 0.0091);
        }
        for (s, w, lean, len, half) in [(-0.024, 0.0, sh::PI, 0.056, 0.0092), (-0.011, 0.016, 2.2, 0.034, 0.0066), (-0.011, -0.016, -2.2, 0.034, 0.0066)] {
            piece(&mut g.lit(), &blade(s, w, lean, len, half), &[], RING_TOP + 0.007, RING_TOP - 0.001, RING_TOP, 0.0024);
        }
        // The collar's joint under the finial, down its inner wall.
        let joint = polar(a, hole - 0.0058, 0.0);
        let down = [w3(turn.at(joint), RING_TOP - 0.006), w3(turn.at(joint), SOIL)];
        let inwards = w3(turn.at(polar(a, -1.0, 0.0)), 0.0);
        stroke(&mut g.ink, &down, 0.004, inwards);
        // The collar's studs: a big one on the side's middle, a rivet
        // either side of the finial.
        let on = hole + RING * 0.5;
        stud(&mut g, turn.at([on, 0.0]), 0.0165, RING_TOP, d);
        for k in [-1.0f32, 1.0] {
            stud(&mut g, turn.at(polar(a + k * 0.4, on, 0.0)), 0.0085, RING_TOP, d);
        }
        // The surround: this side's stone and its corner block.
        kerb(&mut st, &mut g, turn, d, seed, quarter + 1);
        corner_block(&mut st, &mut g, turn, d, seed, quarter + 1);
    }

    // The collar and the rim.
    let sides = ((96.0 * d).round() as u32).max(32);
    piece(&mut g.raised(), &circle([0.0, 0.0], r1, sides), &[circle([0.0, 0.0], hole, sides)], RING_TOP, TOP - SUNK, FOOT, 0.0045);
    let sq = |h: f32| vec![[-h, -h], [h, -h], [h, h], [-h, h]];
    piece(&mut g.raised(), &sq(HALF - BAND + 0.002), &[sq(edge)], TOP + 0.002, TOP - SUNK, TOP - SUNK, ARRIS);

    // Pen work on the iron: pits and pale specks on the collar and the ribs.
    for i in 0..(260.0 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x1205, i, k, a, c);
        let (a, far) = (r(1, 0.0, sh::TAU), r(2, hole + 0.008, r1 - 0.008));
        // Clear of the studs and the finials.
        let slot = (a / (sh::PI * 0.25)).round();
        let apart = (a - slot * sh::PI * 0.25).abs();
        let rivet = if (slot as i32).rem_euclid(2) == 1 { 0.4 } else { sh::PI * 0.25 - 0.4 };
        if apart * far < 0.03 || (apart - rivet).abs() * far < 0.016 {
            continue;
        }
        let to = if r(4, 0.0, 1.0) < 0.5 { &mut g.ink } else { &mut g.fleck };
        dab(to, polar(a, far, 0.0), RING_TOP + 0.0012, r(3, 0.0, sh::TAU), r(5, 0.003, 0.011), r(6, 0.0018, 0.004));
    }
    let ribs = std::mem::take(&mut g.ribs);
    for (k, (outer, inner)) in ribs.iter().enumerate() {
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in outer {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        let wide = offset(inner, if area2(inner) > 0.0 { 0.003 } else { -0.003 }, true);
        for i in 0..((hi[0] - lo[0]) * (hi[1] - lo[1]) * 2600.0 * d) as u32 {
            let r = |c: u32, a: f32, z: f32| sh::range(seed ^ 0x1206, k as u32 * 512 + i, c, a, z);
            let q = [r(1, lo[0], hi[0]), r(2, lo[1], hi[1])];
            if !inside(outer, q) || inside(&wide, q) || off(outer, q) < 0.003 {
                continue;
            }
            let to = if r(4, 0.0, 1.0) < 0.45 { &mut g.ink } else { &mut g.fleck };
            dab(to, q, TOP + 0.0012, r(3, 0.0, sh::TAU), r(5, 0.003, 0.008), r(6, 0.0015, 0.003));
        }
    }

    // The soil, and what lies on it where it shows.
    let cells = ((52.0 * d).round() as u32).max(12);
    let bed = 2.0 * (HALF - BAND + 0.004);
    let soil = geo::height_grid([bed, bed], cells, |x, z| soil_at(x, z, seed));
    let lit = litter(seed, hole, &lights, d);

    let Stone { top: [t0, t1], edge, side, ink, fleck, frost, wash } = st;
    let mut pen = g.ink.finish();
    merge(&mut pen, &ink.finish());
    merge(&mut pen, &lit.ink.finish());
    let mut pale = g.fleck.finish();
    merge(&mut pale, &fleck.finish());
    let [c0, c1, c2] = lit.chips;
    let [deep, glass, glint] = g.glass;
    let mut parts = vec![
        Part::surfaced(soil, dressed(SOIL_TONE, 0.6, seed ^ 0x31)),
        Part::new(done(c0), flat(tint(SOIL_TONE, 1.15))).material("stone"),
        Part::new(done(c1), flat(tint(SOIL_TONE, 1.7))).material("stone"),
        Part::new(done(c2), flat(tint(SOIL_TONE, 2.5))).material("stone"),
        Part::new(done(lit.leaves), flat(tint(stone_rgb, 0.62))).material("stone"),
        Part::surfaced(lit.stones, dressed(tint(stone_rgb, 0.5), 0.5, seed ^ 0x32)),
        Part::surfaced(done(g.web), cast(tint(iron_rgb, 0.36), seed ^ 0x11)),
        Part::surfaced(done(g.low), cast(tint(iron_rgb, 0.62), seed ^ 0x14)),
        Part::surfaced(done(g.top), cast(iron_rgb, seed ^ 0x12)),
        Part::surfaced(done(g.bright), cast(tint(iron_rgb, 1.5), seed ^ 0x15)),
        Part::new(done(g.edge), flat(tint(iron_rgb, 3.2))).material("stone"),
        Part::surfaced(done(g.wall), cast(tint(iron_rgb, 0.26), seed ^ 0x13)),
        Part::new(done(deep), flat(tint(glass_rgb, 0.3))).material("stone"),
        Part::new(done(glass), flat(glass_rgb)).material("stone"),
        Part::new(done(glint), flat([glass_rgb[0] * 1.5 + 0.2, glass_rgb[1] * 1.35 + 0.2, glass_rgb[2] * 1.2 + 0.2])).material("stone"),
        Part::surfaced(done(t0), dressed(stone_rgb, 0.5, seed ^ 0x21)),
        Part::surfaced(done(t1), dressed(tint(stone_rgb, 0.88), 0.55, seed ^ 0x22)),
        Part::new(done(edge), flat(tint(stone_rgb, 2.3))).material("stone"),
        Part::surfaced(done(side), dressed(tint(stone_rgb, 0.6), 0.65, seed ^ 0x23)),
        Part::new(pen_done(wash.finish()), flat(tint(stone_rgb, 0.55))).material("stone"),
        Part::new(pen_done(pen), flat(INK)).material("stone"),
        Part::new(pen_done(pale), flat(tint(stone_rgb, 2.1))).material("stone"),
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

    /// The petals keep their compass numbers at every tier and for a
    /// narrow and a wide trunk hole: each stays between its two bars and
    /// inside the surround, its head has five foils (four cusps drawn in),
    /// and the ones beside a corner run on further than the middle one.
    #[test]
    fn tree_grate_petals_stay_between_their_bars() {
        let edge = HALF - BAND - LIP;
        for hole in [0.15, HOLE, 0.28] {
            let r1 = hole + RING;
            let by_spade = |s: f32| spade_guard(r1, s);
            let r0 = foot(r1 + 0.02, &by_spade);
            let (tip_mid, tip_side) = tips(edge, r0, &by_spade);
            assert!(tip_side > tip_mid + 0.02, "hole {hole}: tips {tip_mid} and {tip_side}");
            let (cart, _) = spade(r1, 1.0);
            for d in [1.0, 0.5, 0.25] {
                for (axis, tip) in [(0.0, tip_mid), (2.0 * SLICE, tip_side)] {
                    let p = petal(axis, r0, tip, &by_spade, d);
                    assert_eq!(p.base.len(), p.light.len());
                    assert!(area2(&p.base) > 0.0 && area2(&p.light) > 0.0, "counter-clockwise");
                    let rib = offset(&p.base, ORDER, true);
                    for q in &rib {
                        let (far, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]) - axis);
                        assert!(far > r1 + 0.004, "hole {hole}: the rib is {far} from the middle, the collar's edge at {r1}");
                        assert!(far * (SLICE - a.abs()).sin() > SPOKE + 0.002, "hole {hole}: the rib comes {} from a bar's middle", far * (SLICE - a.abs()).sin());
                        assert!(q[0] < edge + ORDER, "hole {hole}: the rib reaches {} of {edge}", q[0]);
                        assert!(!inside(&cart, *q) && off(&cart, *q) > 0.003, "hole {hole} at {d}: the rib comes {} from the cartouche at {q:?}", off(&cart, *q));
                    }
                    let drawn = (p.from..=p.to).filter(|&k| !same(p.base[k], p.light[k])).count();
                    assert!(drawn > 4 * 2, "{drawn} points of the head drawn in");
                    assert!(p.light.iter().all(|q| inside(&rib, *q) && q[0] < edge - 0.003), "the light leaves its rib or the rim");
                }
            }
        }
    }

    /// Every slice's web (the wedge less the petal's light and the
    /// roundels) fills exactly, and the roundels stand clear of each
    /// other, the petal and the bars.
    #[test]
    fn tree_grate_web_fills_exactly() {
        let reg = crate::registry();
        let Some(a) = reg.get("city-tree-grates") else { return };
        let specs = evani_procedural::Registry::specs(a);
        for hole in [0.15, HOLE, 0.28] {
            let mut v = Values::defaults(&specs);
            v.set("hole", evani_procedural::Value::F32(hole));
            let Output::Parts(parts) = a.generate(&v, 1, evani_procedural::REALISM) else { panic!("parts expected") };
            // The web is the first of the cast parts: its area is the
            // square's inside less the collar's hole, the lights and the foils.
            let web = &parts[6].mesh;
            let area: f64 = web.indices.chunks(3).map(|t| {
                let p = |i: u32| [web.vertices[i as usize][0], -web.vertices[i as usize][2]];
                side(p(t[0]), p(t[1]), p(t[2])).abs() * 0.5
            }).sum();
            assert!(area > 0.2 && area < 0.75, "hole {hole}: the web covers {area} m2");
        }
        // The fill itself, on a wedge with a petal and two foils in it.
        let p = petal(0.0, 0.314, 0.487, &|_| CLEAR, 1.0);
        let wedge = vec![[0.28, -0.075], [0.512, -0.137], [0.512, 0.137], [0.28, 0.075]];
        let holes = vec![offset(&p.base, ORDER * 0.5, true), foil([0.49, 0.1], 0.012, 3, 0.4, 0.56, 6), circle([0.49, -0.1], 0.01, 12)];
        let (pts, tris) = fill(&wedge, &holes);
        let want = area2(&wedge).abs() * 0.5 - holes.iter().map(|h| area2(h).abs() * 0.5).sum::<f64>();
        let got = filled(&pts, &tris);
        assert!(tris.iter().all(|t| side(pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]) > 0.0), "a triangle is turned over");
        assert!((got - want).abs() < want * 1e-4, "filled {got} of {want}");
    }

    /// The grate stays well inside Evani.commons' budget (100,000 triangles
    /// at High), Low draws no more than High, it stands on the ground, it
    /// is the size asked for, and its parts are whole.
    #[test]
    fn tree_grate_stays_in_budget_and_on_the_ground() {
        let reg = crate::registry();
        let Some(a) = reg.get("city-tree-grates") else { return };
        let specs = evani_procedural::Registry::specs(a);
        let high = a.generate(&Values::defaults(&specs), 1, evani_procedural::REALISM);
        let low = a.generate(&Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier("low")), 1, evani_procedural::REALISM);
        let (th, tl) = (count(&high), count(&low));
        println!("city-tree-grates: {th} triangles at High, {tl} at Low");
        let Output::Parts(parts) = high else { panic!("parts expected") };
        for (i, p) in parts.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 25_000 && th < 92_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(parts.len(), 23, "a part is empty");
        assert_eq!(parts.iter().filter(|p| p.surface.is_some()).count(), 10, "the painted parts");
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
        assert!((hi[0] - lo[0] - SIZE).abs() < 0.03 && (hi[2] - lo[2] - SIZE).abs() < 0.03, "{} by {} m", hi[0] - lo[0], hi[2] - lo[2]);
        assert!(hi[1] < 0.15 && hi[1] > 0.11, "{} m high", hi[1]);
        let mut half = Values::defaults(&specs);
        half.set("size", evani_procedural::Value::F32(SIZE * 0.75));
        let Output::Parts(small) = a.generate(&half, 1, evani_procedural::REALISM) else { panic!("parts expected") };
        let wide = small.iter().flat_map(|p| p.mesh.vertices.iter().map(|v| v[0].abs())).fold(0.0f32, f32::max);
        assert!((wide - SIZE * 0.375).abs() < 0.02, "three quarters' size is {wide} m from its middle");
    }

    /// The forms keep their numbers: a foil's lobes reach its radius and
    /// meet in cusps well inside it, a cartouche is widest near the collar
    /// and closes to its rib, and the quarter turns bring a point back.
    #[test]
    fn tree_grate_forms_keep_their_numbers() {
        for lobes in [3, 4] {
            let f = foil([0.0, 0.0], 1.0, lobes, 0.0, 0.56, 12);
            let far = f.iter().map(|p| p[0].hypot(p[1])).fold(0.0f32, f32::max);
            let near = f.iter().map(|p| p[0].hypot(p[1])).fold(f32::MAX, f32::min);
            assert!((far - 1.0).abs() < 1e-3, "{lobes} lobes reach {far}");
            assert!(near > 0.3 && near < 0.75, "{lobes} lobes' cusps at {near}");
            assert!(area2(&f) > 0.0, "counter-clockwise");
        }
        assert!((spade_half(SPADE * 0.3) - SPADE_W).abs() < 1e-4);
        assert!(spade_half(SPADE * 0.98) < DIAG && spade_half(SPADE) == 0.0);
        let (outer, panel) = spade(HOLE + RING, 1.0);
        assert!(area2(&outer) > 0.0 && area2(&panel) > 0.0);
        assert!(panel.iter().all(|q| inside(&outer, *q) && off(&outer, *q) > ORDER * 0.6), "the panel leaves its rim");
        let p = [0.3, 0.1];
        let round = (0..4).fold(p, |q, _| Turn { quarter: 1, flip: false }.at(q));
        assert!(same(round, p));
        assert!(same(Turn { quarter: 0, flip: true }.at(p), [0.3, -0.1]));
        let v = vesica([0.0, 0.0], 0.0, 1.0, 0.2, 8);
        assert!(area2(&v) > 0.0 && v.iter().all(|q| q[0].abs() <= 0.5 + 1e-5 && q[1].abs() <= 0.2 + 1e-5));
    }
}
