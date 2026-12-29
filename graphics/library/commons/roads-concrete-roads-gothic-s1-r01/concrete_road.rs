//! Concrete roads, Gothic Hand-Drawn (roads-concrete-roads; Evani.commons
//! column 150): a jointed concrete road as its reference draws one, seen by
//! a player standing on it. The road runs straight from its near end and
//! then bends gently to the right. Its carriageway is two lanes of cast
//! slabs (a sawn joint across every `slab` metres and one down the middle),
//! each slab its own top with a pale worn arris round it, standing over a
//! dark joint bed so every joint is a real groove that reads as an ink
//! line. The slabs' mottle is geometry too: each top is cut along the
//! contours of a seeded field into four flat tones (damp stain, dark,
//! mid, pale), streaked along the road, darker along the joints and
//! shifted a little from slab to slab as separate pours are. Cracks
//! (corner breaks, wandering edge cracks with a branch, a few across a
//! whole slab) are thin dark strips on the tops.
//!
//! Either side: a shallow, damp gutter with cast drain gratings (a dark
//! pit under raised bars in a frame), a kerb of separate chamfered stones
//! (pale tops over dark faces, each a little off level), and a verge: a
//! bank rising from the kerb (higher on the left) in two dark tones, with
//! tufts of long grass in dark, mid and pale blades thickest along the
//! kerb, faceted boulders with pale tops, pale bell flowers and fallen
//! leaves blown onto the road. `verge` 0 leaves the road, gutters and kerbs
//! alone (a road laid through a town).
//!
//! The style is in the shapes and the tones: flat two-tone faces (a pale
//! top over a dark side), dark ink grooves and strips, and a cold
//! blue-grey palette taken from the one `color`.
//!
//! Written fresh for Evani.Dev. The cross-section carried along a line in
//! its own frames is the usual road-tool idea (three.js ExtrudeGeometry,
//! spline road generators); the joints follow how jointed plain concrete
//! pavement is laid (a sawn transverse joint every 4.5 to 5 m, a
//! longitudinal joint between lanes) and its cracks how such slabs fail
//! (corner breaks, transverse cracks).

use evani_procedural::geo::{self, Mesh, MeshBuilder, merge, normalize};
use evani_procedural::{Output, Part, Values, detail, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: carriageway width, length, slab length, how far the far
/// end swings right, and each verge's width (m).
pub const WIDTH: f32 = 7.0;
pub const LENGTH: f32 = 90.0;
pub const SLAB: f32 = 5.0;
pub const CURVE: f32 = 26.0;
pub const VERGE: f32 = 6.0;
/// The concrete's mid tone (linear): a cold blue-grey.
pub const COLOR: V3 = [0.118, 0.128, 0.16];
/// The ink of the joints, cracks and pits (linear).
const INK: V3 = [0.008, 0.009, 0.014];
/// The verge's two ground tones and the grass's three (linear).
const EARTH: [V3; 2] = [[0.024, 0.027, 0.036], [0.042, 0.046, 0.06]];
const GRASS: [V3; 3] = [[0.02, 0.023, 0.031], [0.075, 0.083, 0.105], [0.2, 0.218, 0.26]];
/// The bell flowers' pale blue and the fallen leaves' pale grey (linear).
const BELL: V3 = [0.2, 0.47, 1.0];
const LEAF: V3 = [0.33, 0.35, 0.4];
/// The slab tops' height over the ground (the highest: each slab has
/// settled up to `FAULT` lower, so a joint shows the next slab's dark edge),
/// the joints' width and depth, the worn arris round each slab and the
/// tops' grid at High (m).
pub const TOP: f32 = 0.14;
const FAULT: f32 = 0.022;
const JOINT: f32 = 0.06;
const JOINT_DEEP: f32 = 0.03;
const ARRIS: f32 = 0.016;
const CELL: f32 = 0.24;
/// The gutter's width and dip, and the kerb's width, upstand and stone
/// length (m).
const GUTTER: f32 = 0.34;
const DIP: f32 = 0.05;
const KERB: f32 = 0.26;
const KERB_UP: f32 = 0.15;
const KERB_LEN: f32 = 0.92;
/// The share of the road's length that runs straight before the bend.
pub const STRAIGHT: f32 = 0.28;
/// The tones' edges on the mottle field: under the first a damp stain,
/// then dark, mid and, over the last, pale.
const EDGES: [f32; 3] = [-0.5, -0.14, 0.3];
const UP: V3 = [0.0, 1.0, 0.0];

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// The road's centre line, sampled every half metre: the distance along
/// it, the point (x, z) and the horizontal across it (to the right).
struct Line {
    s: Vec<f32>,
    p: Vec<P2>,
    r: Vec<P2>,
}

impl Line {
    /// Along x, centred on the origin, straight for [`STRAIGHT`] of its
    /// length and then swinging `curve` metres to the right (+z).
    fn new(length: f32, curve: f32) -> Self {
        let n = ((length / 0.5).ceil() as usize).clamp(8, 400);
        let pos = |t: f32| {
            let k = ((t - STRAIGHT) / (1.0 - STRAIGHT)).max(0.0);
            [(t - 0.5) * length, curve * k * k]
        };
        let (mut s, mut p, mut r) = (Vec::with_capacity(n + 1), Vec::<P2>::with_capacity(n + 1), Vec::with_capacity(n + 1));
        let mut run = 0.0;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let q = pos(t);
            if let Some(last) = p.last() {
                run += (q[0] - last[0]).hypot(q[1] - last[1]);
            }
            let (a, b) = (pos(t - 0.5 / n as f32), pos(t + 0.5 / n as f32));
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dz).max(1e-6);
            s.push(run);
            p.push(q);
            r.push([-dz / l, dx / l]);
        }
        Self { s, p, r }
    }

    fn total(&self) -> f32 {
        self.s.last().copied().unwrap_or(0.0)
    }

    /// The point `s` metres along, `across` metres to the right, `y` up.
    fn at(&self, s: f32, across: f32, y: f32) -> V3 {
        let s = s.clamp(0.0, self.total());
        let b = self.s.partition_point(|x| *x <= s).clamp(1, self.s.len() - 1);
        let a = b - 1;
        let k = ((s - self.s[a]) / (self.s[b] - self.s[a]).max(1e-6)).clamp(0.0, 1.0);
        let (rx, rz) = (lerp(self.r[a][0], self.r[b][0], k), lerp(self.r[a][1], self.r[b][1], k));
        let l = rx.hypot(rz).max(1e-6);
        [lerp(self.p[a][0], self.p[b][0], k) + rx / l * across, y, lerp(self.p[a][1], self.p[b][1], k) + rz / l * across]
    }

    /// The heading at `s` (the yaw for [`sh::place`]).
    fn yaw(&self, s: f32) -> f32 {
        let (a, b) = (self.at(s - 0.3, 0.0, 0.0), self.at(s + 0.3, 0.0, 0.0));
        (-(b[2] - a[2])).atan2(b[0] - a[0])
    }
}

/// A flat face through `pts` (a convex outline), facing away from `inside`.
fn face(b: &mut MeshBuilder, pts: &[V3], inside: V3) {
    if pts.len() < 3 {
        return;
    }
    let mut n = normalize(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])));
    if dot(n, sub(pts[0], inside)) < 0.0 {
        n = [-n[0], -n[1], -n[2]];
    }
    let base = b.vertex(pts[0], n);
    for p in &pts[1..] {
        b.vertex(*p, n);
    }
    for i in 1..pts.len() as u32 - 1 {
        b.tri(base, base + i, base + i + 1);
    }
}

/// A flat face through `pts`, facing up.
fn flat(b: &mut MeshBuilder, pts: &[V3]) {
    if pts.len() < 3 {
        return;
    }
    let base = b.vertex(pts[0], UP);
    for p in &pts[1..] {
        b.vertex(*p, UP);
    }
    for i in 1..pts.len() as u32 - 1 {
        b.tri(base, base + i, base + i + 1);
    }
}

/// A length of a section carried along the line from `s0` to `s1`: the
/// open outline `prof` (metres out from the centre line, up), on the side
/// `side` (1 right, -1 left), its two ends lifted by `lift`, its ends
/// capped. The faces listed in `tops` go to `top`, the rest and the caps
/// to `rest`.
#[allow(clippy::too_many_arguments)]
fn length_of(line: &Line, side: f32, s0: f32, s1: f32, prof: &[P2], lift: [f32; 2], tops: &[usize], top: &mut MeshBuilder, rest: &mut MeshBuilder) {
    let a: Vec<V3> = prof.iter().map(|p| line.at(s0, side * p[0], p[1] + lift[0])).collect();
    let c: Vec<V3> = prof.iter().map(|p| line.at(s1, side * p[0], p[1] + lift[1])).collect();
    let n = (a.len() + c.len()) as f32;
    let mut mid = [0.0; 3];
    for p in a.iter().chain(&c) {
        mid = [mid[0] + p[0] / n, mid[1] + p[1] / n, mid[2] + p[2] / n];
    }
    for i in 0..prof.len().saturating_sub(1) {
        let b = if tops.contains(&i) { &mut *top } else { &mut *rest };
        face(b, &[a[i], a[i + 1], c[i + 1], c[i]], mid);
    }
    face(rest, &a, mid);
    face(rest, &c, mid);
}

/// The part of the outline `poly` (points with the field's value) on one
/// side of the level `t`: at or over it (`over`), or under it.
fn cut(poly: &[(P2, f32)], t: f32, over: bool) -> Vec<(P2, f32)> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ia, ib) = ((a.1 >= t) == over, (b.1 >= t) == over);
        if ia {
            out.push(a);
        }
        if ia != ib {
            let k = (t - a.1) / (b.1 - a.1);
            out.push(([lerp(a.0[0], b.0[0], k), lerp(a.0[1], b.0[1], k)], t));
        }
    }
    out
}

/// The tone a field value falls in.
fn tone(f: f32) -> usize {
    EDGES.iter().filter(|e| f >= **e).count()
}

/// One slab: where it lies (along, across), its top's height and its place
/// in the grid.
#[derive(Clone, Copy)]
struct Slab {
    s: P2,
    x: P2,
    y: f32,
    id: u32,
}

/// The slabs' mottle at a point of slab `k`: broad patches streaked along
/// the road, a finer breakup, the slab's own shift and the damp along its
/// joints.
fn mottle(s: f32, x: f32, k: &Slab, seed: u32) -> f32 {
    // Bent a little first, so the patches' outlines wander as drawn ones do.
    let (ws, wx) = (s + 0.7 * noise::fbm(s * 0.45, x * 0.45, seed ^ 0x77e1, 2, 2.0, 0.5), x + 0.5 * noise::fbm(s * 0.45 + 13.0, x * 0.45 - 7.0, seed ^ 0x1b3d, 2, 2.0, 0.5));
    let broad = noise::fbm(ws * 0.2, wx * 0.5, seed ^ 0x51ab, 3, 2.0, 0.5);
    let fine = noise::fbm(ws * 0.8 + 31.0, wx * 1.3, seed ^ 0x9e37, 2, 1.9, 0.5);
    let edge = (s - k.s[0]).min(k.s[1] - s).min(x - k.x[0]).min(k.x[1] - x).max(0.0);
    let damp = (-edge / 0.2).exp() * (0.2 + 0.5 * noise::value2(s * 0.8, x * 0.8, seed ^ 0x2f1));
    broad * 1.5 + fine * 1.05 + sh::range(seed, k.id, 11, -0.22, 0.22) - damp
}

/// A slab's top, cut into its tones, its worn arris and its dark sides
/// down into the joints.
fn slab_top(line: &Line, k: &Slab, seed: u32, cell: f32, tones: &mut [MeshBuilder; 4], arris: &mut MeshBuilder, sides: &mut MeshBuilder) {
    let (s0, s1, x0, x1) = (k.s[0] + ARRIS, k.s[1] - ARRIS, k.x[0] + ARRIS, k.x[1] - ARRIS);
    if s1 <= s0 || x1 <= x0 {
        return;
    }
    // The arris: a narrow chamfer down to the joint on all four sides.
    let (lo, hi, bed) = (k.y - 0.008, k.y, TOP - FAULT - JOINT_DEEP);
    let outer = [[k.s[0], k.x[0]], [k.s[1], k.x[0]], [k.s[1], k.x[1]], [k.s[0], k.x[1]]];
    let inner = [[s0, x0], [s1, x0], [s1, x1], [s0, x1]];
    let mid = line.at((s0 + s1) * 0.5, (x0 + x1) * 0.5, k.y - 1.0);
    for i in 0..4 {
        let j = (i + 1) % 4;
        // Along the road the chamfer follows the line in short steps.
        let steps = if i % 2 == 0 { ((s1 - s0) / 1.0).ceil().max(1.0) as usize } else { 1 };
        for q in 0..steps {
            let (t0, t1) = (q as f32 / steps as f32, (q + 1) as f32 / steps as f32);
            let at = |c: &[P2; 4], t: f32, y: f32| line.at(lerp(c[i][0], c[j][0], t), lerp(c[i][1], c[j][1], t), y);
            face(arris, &[at(&outer, t0, lo), at(&outer, t1, lo), at(&inner, t1, hi), at(&inner, t0, hi)], mid);
            face(sides, &[at(&outer, t0, bed), at(&outer, t1, bed), at(&outer, t1, lo), at(&outer, t0, lo)], mid);
        }
    }
    // The top: a grid, each cell cut along the tones' edges.
    let (ns, nx) = (((s1 - s0) / cell).ceil().max(1.0) as usize, ((x1 - x0) / cell).ceil().max(1.0) as usize);
    let node = |i: usize, j: usize| {
        let (s, x) = (lerp(s0, s1, i as f32 / ns as f32), lerp(x0, x1, j as f32 / nx as f32));
        ([s, x], mottle(s, x, k, seed))
    };
    let grid: Vec<(P2, f32)> = (0..=ns).flat_map(|i| (0..=nx).map(move |j| (i, j))).map(|(i, j)| node(i, j)).collect();
    let g = |i: usize, j: usize| grid[i * (nx + 1) + j];
    let put = |b: &mut MeshBuilder, poly: &[(P2, f32)]| {
        let pts: Vec<V3> = poly.iter().map(|p| line.at(p.0[0], p.0[1], k.y)).collect();
        flat(b, &pts);
    };
    for i in 0..ns {
        // Cells of one tone side by side across the slab are one face (a
        // point across the road is straight between its neighbours, so
        // the faces still meet exactly).
        let mut run: Option<(usize, usize)> = None;
        for j in 0..nx {
            let q = [g(i, j), g(i + 1, j), g(i + 1, j + 1), g(i, j + 1)];
            let t = [tone(q[0].1), tone(q[1].1), tone(q[2].1), tone(q[3].1)];
            let whole = t.iter().all(|v| *v == t[0]);
            if let Some((from, was)) = run
                && (!whole || was != t[0])
            {
                put(&mut tones[was], &[g(i, from), g(i + 1, from), g(i + 1, j), g(i, j)]);
                run = None;
            }
            if whole {
                run = run.or(Some((j, t[0])));
                if j + 1 == nx
                    && let Some((from, was)) = run
                {
                    put(&mut tones[was], &[g(i, from), g(i + 1, from), g(i + 1, nx), g(i, nx)]);
                }
                continue;
            }
            // A cell the tones' edges cross: each tone's share of it, cut
            // where the edges cross the cell's sides.
            for (n, b) in tones.iter_mut().enumerate() {
                let mut poly = q.to_vec();
                if n > 0 {
                    poly = cut(&poly, EDGES[n - 1], true);
                }
                if n < EDGES.len() {
                    poly = cut(&poly, EDGES[n], false);
                }
                if poly.len() >= 3 {
                    put(b, &poly);
                }
            }
        }
    }
}

/// A crack drawn along `pts` (along, across) on a slab's top at `top`: a
/// thin strip `w` wide, tapering to its far end (`pinch`: to both ends).
fn crack(b: &mut MeshBuilder, line: &Line, pts: &[P2], top: f32, w: f32, pinch: bool) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let y = top + 0.003;
    let base = b.mesh.vertices.len() as u32;
    for i in 0..n {
        let (a, c) = (pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)]);
        let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
        let l = dx.hypot(dy).max(1e-6);
        let t = i as f32 / (n - 1) as f32;
        let k = if pinch { 0.3 + 0.7 * (t * sh::PI).sin() } else { 1.0 - 0.8 * t };
        let h = 0.5 * w * k;
        b.vertex(line.at(pts[i][0] - dy / l * h, pts[i][1] + dx / l * h, y), UP);
        b.vertex(line.at(pts[i][0] + dy / l * h, pts[i][1] - dx / l * h, y), UP);
    }
    for i in 0..n as u32 - 1 {
        let a = base + i * 2;
        b.quad(a, a + 1, a + 3, a + 2);
    }
}

/// A slab's cracks: a corner break, wandering edge cracks (one may
/// branch), now and then one across the whole slab.
fn cracks(b: &mut MeshBuilder, line: &Line, k: &Slab, seed: u32) {
    let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0xc4a7, k.id, n, a, c);
    let (s0, s1, x0, x1) = (k.s[0] + ARRIS, k.s[1] - ARRIS, k.x[0] + ARRIS, k.x[1] - ARRIS);
    let inside = |p: P2| p[0] >= s0 && p[0] <= s1 && p[1] >= x0 && p[1] <= x1;
    let clamp = |p: P2| [p[0].clamp(s0, s1), p[1].clamp(x0, x1)];
    // A corner break: from one edge round a corner to the next edge.
    if r(1, 0.0, 1.0) < 0.34 {
        let (cs, cx) = (if r(2, 0.0, 1.0) < 0.5 { s0 } else { s1 }, if r(3, 0.0, 1.0) < 0.5 { x0 } else { x1 });
        let (ds, dx) = (if cs == s0 { 1.0 } else { -1.0 }, if cx == x0 { 1.0 } else { -1.0 });
        let (a, c) = (r(4, 0.5, 1.5), r(5, 0.45, 1.3));
        let pts: Vec<P2> = (0..=9u32)
            .map(|i| {
                let t = i as f32 / 9.0;
                let bow = (t * sh::PI).sin() * 0.14;
                let jit = if i == 0 || i == 9 { 0.0 } else { r(20 + i, -0.035, 0.035) };
                clamp([cs + ds * (a * (1.0 - t) + bow * a + jit), cx + dx * (c * t + bow * c + jit)])
            })
            .collect();
        crack(b, line, &pts, k.y, 0.022, true);
    }
    // Wandering cracks in from an edge.
    let walks = if r(6, 0.0, 1.0) < 0.62 { 1 + u32::from(r(7, 0.0, 1.0) < 0.3) } else { 0 };
    for w in 0..walks {
        let o = 40 + w * 60;
        let along_edge = r(o, 0.0, 1.0) < 0.6;
        // Start on an edge, heading in.
        let (mut p, mut head) = if along_edge {
            let top = r(o + 1, 0.0, 1.0) < 0.5;
            ([r(o + 2, s0 + 0.4, s1 - 0.4), if top { x0 } else { x1 }], if top { sh::PI * 0.5 } else { -sh::PI * 0.5 })
        } else {
            let near = r(o + 1, 0.0, 1.0) < 0.5;
            ([if near { s0 } else { s1 }, r(o + 2, x0 + 0.3, x1 - 0.3)], if near { 0.0 } else { sh::PI })
        };
        let home = head + r(o + 3, -0.6, 0.6);
        let steps = r(o + 4, 7.0, 26.0) as u32;
        let fork = r(o + 5, 2.0, steps as f32);
        let mut pts = vec![p];
        let mut branch = Vec::new();
        for i in 0..steps {
            head += r(o + 10 + i, -0.5, 0.5) + (home - head) * 0.25;
            p = [p[0] + head.cos() * 0.13, p[1] + head.sin() * 0.13];
            if !inside(p) {
                pts.push(clamp(p));
                break;
            }
            pts.push(p);
            if i == fork as u32 && r(o + 6, 0.0, 1.0) < 0.5 {
                let mut h = head + if r(o + 7, 0.0, 1.0) < 0.5 { 0.9 } else { -0.9 };
                let mut q = p;
                branch.push(q);
                for j in 0..r(o + 8, 4.0, 10.0) as u32 {
                    h += r(o + 40 + j, -0.4, 0.4);
                    q = [q[0] + h.cos() * 0.11, q[1] + h.sin() * 0.11];
                    if !inside(q) {
                        break;
                    }
                    branch.push(q);
                }
            }
        }
        crack(b, line, &pts, k.y, 0.026, false);
        crack(b, line, &branch, k.y, 0.015, false);
    }
    // A crack across the whole slab.
    if r(8, 0.0, 1.0) < 0.13 {
        let at = r(9, 0.3, 0.7);
        let pts: Vec<P2> = (0..=14u32)
            .map(|i| {
                let t = i as f32 / 14.0;
                clamp([lerp(s0, s1, at) + r(100 + i, -0.07, 0.07) + (t - 0.5) * r(10, -0.8, 0.8), lerp(x0, x1, t)])
            })
            .collect();
        crack(b, line, &pts, k.y, 0.02, true);
    }
}

/// A ribbon along the whole line through the outline `prof` (metres to the
/// right, up), facing up.
fn ribbon(line: &Line, prof: &[P2], step: f32) -> Mesh {
    let n = (line.total() / step).ceil().max(1.0) as usize;
    let mut b = MeshBuilder::new();
    for i in 0..=n {
        let s = line.total() * i as f32 / n as f32;
        for p in prof {
            b.vertex(line.at(s, p[0], p[1]), UP);
        }
    }
    let w = prof.len() as u32;
    for i in 0..n as u32 {
        for j in 0..w - 1 {
            let a = i * w + j;
            b.quad(a, a + 1, a + w + 1, a + w);
        }
    }
    let mut m = b.finish();
    sh::fix_winding(&mut m);
    geo::smooth_normals(&mut m);
    m
}

/// A verge's ground height `u` metres out from the kerb's back at `s`.
fn bank(s: f32, u: f32, side: f32, width: f32, seed: u32) -> f32 {
    let t = (u / width.max(0.1)).clamp(0.0, 1.0);
    let rise = if side < 0.0 { 1.7 } else { 1.0 };
    let n = noise::fbm(s * 0.11 + side * 40.0, u * 0.22, seed ^ 0xb4, 3, 2.0, 0.5);
    let lump = noise::fbm(s * 0.7, u * 0.7 + side * 9.0, seed ^ 0x77, 2, 2.0, 0.5);
    TOP - DIP + KERB_UP - 0.04 + rise * t * t * (3.0 - 2.0 * t) * (0.75 + 1.1 * n).max(0.2) + 0.1 * lump * (u / 0.6).min(1.0)
}

/// What stands on one verge: its ground in two tones, the grass in three,
/// the boulders' sides and tops, the bell flowers.
#[derive(Default)]
struct Verge {
    earth: [Mesh; 2],
    grass: [MeshBuilder; 3],
    rock: [Mesh; 2],
    bells: MeshBuilder,
}

/// A grass blade: one triangle from a narrow foot to a leaning tip, seen
/// from both sides, shaded as the ground it grows from.
fn blade(b: &mut MeshBuilder, foot: V3, yaw: f32, w: f32, h: f32, lean: f32) {
    let (c, s) = (yaw.cos(), yaw.sin());
    let tip = [foot[0] + s * lean, foot[1] + h, foot[2] + c * lean];
    let (l, r) = ([foot[0] - c * w, foot[1], foot[2] + s * w], [foot[0] + c * w, foot[1], foot[2] - s * w]);
    let n = normalize([s * 0.4, 1.6, c * 0.4]);
    let a = b.vertex(l, n);
    b.vertex(r, n);
    b.vertex(tip, n);
    b.tri(a, a + 1, a + 2);
    b.tri(a, a + 2, a + 1);
}

fn verge(line: &Line, side: f32, from: f32, width: f32, d: f32, seed: u32, out: &mut Verge) {
    let total = line.total();
    let seed = seed ^ if side < 0.0 { 0x1e57 } else { 0x7a11 };
    // The ground: a grid finer towards the kerb.
    let us: Vec<f32> = [0.0, 0.04, 0.1, 0.19, 0.3, 0.44, 0.62, 0.8, 1.0].iter().map(|t| t * width).collect();
    let n = (total / (1.0 / d.max(0.25))).ceil().max(1.0) as usize;
    let mut b = MeshBuilder::new();
    for i in 0..=n {
        let s = total * i as f32 / n as f32;
        for u in &us {
            b.vertex(line.at(s, side * (from + u), bank(s, *u, side, width, seed)), UP);
        }
    }
    let w = us.len() as u32;
    for i in 0..n as u32 {
        for j in 0..w - 1 {
            let a = i * w + j;
            b.quad(a, a + 1, a + w + 1, a + w);
        }
    }
    let mut ground = b.finish();
    sh::fix_winding(&mut ground);
    geo::smooth_normals(&mut ground);
    let split = detail::split_by(&ground, 2, |c, _| usize::from(noise::fbm(c[0] * 0.5, c[2] * 0.5, seed ^ 0x3d, 3, 2.0, 0.5) > 0.05));
    for (m, part) in out.earth.iter_mut().zip(&split) {
        merge(m, part);
    }
    // Tufts of long grass, thickest and longest along the kerb.
    let tufts = (total * width * 2.0 * d) as u32;
    for i in 0..tufts {
        let r = |k: u32, a: f32, c: f32| sh::range(seed, i, k, a, c);
        let (s, t) = (r(1, 0.0, total), r(2, 0.0, 1.0));
        let u = width * t * t * t;
        let near = 1.0 - (u / 1.0).min(1.0);
        let foot = line.at(s, side * (from + u), bank(s, u, side, width, seed) - 0.02);
        let tall = r(3, 0.16, 0.36) + near * r(4, 0.1, 0.36);
        let blades = 5 + ((r(5, 0.0, 2.0) + near * 2.5) as u32);
        for k in 0..blades {
            let q = |j: u32, a: f32, c: f32| sh::range(seed ^ 0x6b, i * 16 + k, j, a, c);
            let yaw = q(1, 0.0, sh::TAU);
            let h = tall * q(2, 0.6, 1.15);
            let at = [foot[0] + q(3, -0.09, 0.09), foot[1], foot[2] + q(4, -0.09, 0.09)];
            let which = q(5, 0.0, 1.0);
            let g = if which < 0.34 { 0 } else if which < 0.8 { 1 } else { 2 };
            blade(&mut out.grass[g], at, yaw, q(6, 0.012, 0.028), h, h * q(7, 0.2, 0.85));
        }
    }
    // Boulders sunk into the bank, their upward faces pale.
    let rocks = (total / 8.0).ceil() as u32;
    for i in 0..rocks {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x40c, i, k, a, c);
        let (s, u, size) = (r(1, 0.0, total), r(2, 0.7, (width * 0.75).max(0.8)), r(3, 0.5, 1.7));
        if u + size * 0.5 > width {
            continue;
        }
        let m = sh::rock([size, size * r(4, 0.45, 0.7), size * r(5, 0.7, 1.0)], seed.wrapping_add(i * 31), 0.7, true);
        let at = line.at(s, side * (from + u), bank(s, u, side, width, seed) - size * 0.14);
        let placed = sh::place(&m, 1.0, r(6, 0.0, sh::TAU), 0.0, at);
        let split = detail::split_by(&placed, 2, |_, n| usize::from(n[1] > 0.5));
        for (m, part) in out.rock.iter_mut().zip(&split) {
            merge(m, part);
        }
    }
    // Bell flowers near the kerb: an arching stem and two or three bells.
    let flowers = (total / 5.0).ceil() as u32;
    for i in 0..flowers {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xbe11, i, k, a, c);
        let (s, u) = (r(1, 0.0, total), r(2, 0.15, (width * 0.4).max(0.2)));
        let foot = line.at(s, side * (from + u), bank(s, u, side, width, seed));
        let (yaw, h) = (r(3, 0.0, sh::TAU), r(4, 0.22, 0.4));
        blade(&mut out.grass[1], foot, yaw, 0.008, h, h * 0.35);
        for k in 0..2 + u32::from(r(5, 0.0, 1.0) < 0.5) {
            let t = 1.0 - k as f32 * 0.22;
            let (c, sn) = (yaw.cos(), yaw.sin());
            let top = [foot[0] + sn * h * 0.35 * t * t + sn * 0.03, foot[1] + h * t, foot[2] + c * h * 0.35 * t * t + c * 0.03];
            let (rad, drop) = (0.032, 0.075);
            let rim: Vec<V3> = (0..4).map(|q| {
                let a = q as f32 * sh::PI * 0.5 + yaw;
                [top[0] + a.cos() * rad, top[1] - drop, top[2] + a.sin() * rad]
            }).collect();
            let inside = [top[0], top[1] - drop, top[2]];
            for q in 0..4 {
                face(&mut out.bells, &[top, rim[q], rim[(q + 1) % 4]], inside);
            }
        }
    }
}

fn done(b: MeshBuilder) -> Mesh {
    let mut m = b.finish();
    sh::fix_winding(&mut m);
    m
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let (width, slab, vw) = (v.f("width").max(1.0), v.f("slab").max(1.0), v.f("verge").max(0.0));
    let line = Line::new(v.f("length").max(3.0), v.f("curve"));
    let total = line.total();
    let hw = width * 0.5;
    let base = v.color("color");

    // The slabs: two lanes of them, a joint between and across.
    let rows = (total / slab).round().max(1.0) as u32;
    let mut tones: [MeshBuilder; 4] = Default::default();
    let (mut arris, mut ink, mut fleck) = (MeshBuilder::new(), MeshBuilder::new(), MeshBuilder::new());
    // Each slab has settled a little by itself.
    let settled = |id: u32| TOP - sh::range(seed ^ 0x5e77, id, 1, 0.0, FAULT);
    for i in 0..rows {
        for j in 0..2u32 {
            let s = [total * i as f32 / rows as f32 + JOINT * 0.5, total * (i + 1) as f32 / rows as f32 - JOINT * 0.5];
            let x = if j == 0 { [-hw, -JOINT * 0.5] } else { [JOINT * 0.5, hw] };
            let id = i * 2 + j;
            let k = Slab { s, x, y: settled(id), id };
            slab_top(&line, &k, seed, CELL / d, &mut tones, &mut arris, &mut ink);
            cracks(&mut ink, &line, &k, seed);
            // Pen hatching: short dark strokes, all much the same way, in the
            // slab's darker patches, and a few pale flecks in its palest.
            let (s0, s1, x0, x1) = (k.s[0] + 0.12, k.s[1] - 0.12, k.x[0] + 0.12, k.x[1] - 0.12);
            for q in 0..((s1 - s0) * (x1 - x0) * 5.5 * d).max(0.0) as u32 {
                let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x4a7c, id * 4096 + q, n, a, c);
                let (cs, cx) = (r(1, s0, s1), r(2, x0, x1));
                let f = mottle(cs, cx, &k, seed);
                let (a, l) = (0.55 + r(3, -0.3, 0.3), r(4, 0.03, 0.085));
                let ends = [[cs - a.cos() * l, cx - a.sin() * l], [cs, cx], [cs + a.cos() * l, cx + a.sin() * l]];
                if f < EDGES[1] {
                    crack(&mut ink, &line, &ends, k.y, r(5, 0.008, 0.016), true);
                } else if f > EDGES[2] && r(6, 0.0, 1.0) < 0.6 {
                    crack(&mut fleck, &line, &ends, k.y, r(5, 0.01, 0.02), true);
                }
            }
        }
    }
    // The joint bed under the slabs: what shows in every joint.
    let bed = ribbon(&line, &[[-hw - 0.02, TOP - FAULT - JOINT_DEEP], [hw + 0.02, TOP - FAULT - JOINT_DEEP]], 1.0);

    // The gutters, their gratings, and the kerbs.
    let mut gutter = Mesh::default();
    let (mut kerb_side, mut grate) = (MeshBuilder::new(), MeshBuilder::new());
    let mut kerb_top = [MeshBuilder::new(), MeshBuilder::new()];
    let stones = (total / KERB_LEN).round().max(1.0) as u32;
    for side in [-1.0f32, 1.0] {
        let dip = TOP - DIP;
        merge(&mut gutter, &ribbon(&line, &[[side * hw, TOP - FAULT - 0.012], [side * (hw + GUTTER * 0.55), dip], [side * (hw + GUTTER + 0.01), dip + 0.008]], 1.0));
        // A grating every 13 m or so, the two sides out of step.
        let mut s = if side < 0.0 { 3.6 } else { 9.4 };
        while s + 0.7 < total {
            let (u0, u1) = (hw + 0.05, hw + GUTTER - 0.04);
            let pit = [line.at(s, side * u0, dip + 0.004), line.at(s + 0.62, side * u0, dip + 0.004), line.at(s + 0.62, side * u1, dip + 0.004), line.at(s, side * u1, dip + 0.004)];
            flat(&mut ink, &pit);
            // The frame's two long sides and the bars across.
            for (a, c) in [(u0 - 0.025, u0), (u1, u1 + 0.025)] {
                length_of(&line, side, s - 0.025, s + 0.645, &[[a, dip], [a, dip + 0.02], [c, dip + 0.02], [c, dip]], [0.0; 2], &[1], &mut grate, &mut kerb_side);
            }
            for q in 0..8 {
                let at = s - 0.025 + q as f32 * 0.0925;
                length_of(&line, side, at, at + 0.03, &[[u0, dip], [u0, dip + 0.02], [u1, dip + 0.02], [u1, dip]], [0.0; 2], &[1], &mut grate, &mut kerb_side);
            }
            s += 13.0;
        }
        // The kerb: separate stones, the road side chamfered.
        let (u0, u1, foot, head) = (hw + GUTTER, hw + GUTTER + KERB, dip - 0.01, dip + KERB_UP);
        for i in 0..stones {
            let id = i * 2 + u32::from(side > 0.0);
            let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x8e2b, id, k, a, c);
            let (s0, s1) = (total * i as f32 / stones as f32 + 0.011, total * (i + 1) as f32 / stones as f32 - 0.011);
            let prof = [[u0, foot], [u0, head - 0.035], [u0 + 0.035, head], [u1, head], [u1, foot]];
            let top = &mut kerb_top[usize::from(r(1, 0.0, 1.0) < 0.4)];
            length_of(&line, side, s0, s1, &prof, [r(2, -0.012, 0.012), r(3, -0.012, 0.012)], &[1, 2], top, &mut kerb_side);
        }
    }

    // The verges.
    let mut vg = Verge::default();
    let mut leaves = Mesh::default();
    if vw > 0.05 {
        for side in [-1.0f32, 1.0] {
            verge(&line, side, hw + GUTTER + KERB - 0.01, vw, d, seed, &mut vg);
        }
        // Fallen leaves blown onto the road, most of them towards the kerbs.
        let leaf = sh::leaf(0.11, 0.06);
        for i in 0..(total * 0.7 * d) as u32 {
            let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x1eaf, i, k, a, c);
            let t = r(2, 0.0, 1.0);
            let (s, x) = (r(1, 0.0, total), (if r(3, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 }) * (hw + GUTTER * 0.6) * (1.0 - t * t * 0.9));
            let row = ((s / total * rows as f32) as u32).min(rows - 1);
            let y = if x.abs() > hw { TOP - DIP + 0.012 } else { settled(row * 2 + u32::from(x > 0.0)) + 0.005 };
            merge(&mut leaves, &sh::place(&leaf, r(4, 0.7, 1.3), line.yaw(s) + r(5, 0.0, sh::TAU), 0.0, line.at(s, x, y)));
        }
    }

    let [t0, t1, t2, t3] = tones;
    let [k0, k1] = kerb_top;
    let [g0, g1, g2] = vg.grass;
    let [e0, e1] = vg.earth;
    let [r0, r1] = vg.rock;
    let mut parts = vec![
        Part::new(bed, INK),
        Part::new(done(ink), INK),
        Part::new(done(t0), tint(base, 0.44)),
        Part::new(done(t1), tint(base, 0.7)),
        Part::new(done(t2), base),
        Part::new(done(t3), tint(base, 1.5)),
        Part::new(done(arris), tint(base, 1.55)),
        Part::new(done(fleck), tint(base, 1.9)),
        Part::new(gutter, tint(base, 0.5)),
        Part::new(done(grate), tint(base, 1.25)),
        Part::new(done(kerb_side), tint(base, 0.36)),
        Part::new(done(k0), tint(base, 1.3)),
        Part::new(done(k1), tint(base, 1.75)),
        Part::new(e0, EARTH[0]),
        Part::new(e1, EARTH[1]),
        Part::new(done(g0), GRASS[0]),
        Part::new(done(g1), GRASS[1]),
        Part::new(done(g2), GRASS[2]),
        Part::new(r0, tint(base, 0.36)),
        Part::new(r1, tint(base, 1.5)),
        Part::new(done(vg.bells), BELL),
        Part::new(leaves, LEAF),
    ];
    parts.retain(|p| !p.mesh.indices.is_empty());
    Output::Parts(parts)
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

    /// The road stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more than High, it stands on
    /// the ground, every tone of the slabs is there, and the road alone
    /// (no verges) draws less.
    #[test]
    fn concrete_road_stays_in_budget_and_on_the_ground() {
        let reg = crate::registry();
        let Some(a) = reg.get("roads-concrete-roads") else { return };
        let specs = evani_procedural::Registry::specs(a);
        let high = a.generate(&Values::defaults(&specs), 1, evani_procedural::REALISM);
        let low = a.generate(&Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier("low")), 1, evani_procedural::REALISM);
        let (th, tl) = (count(&high), count(&low));
        println!("roads-concrete-roads: {th} triangles at High, {tl} at Low");
        let Output::Parts(parts) = high else { panic!("parts expected") };
        for (i, p) in parts.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}", p.mesh.indices.len() / 3, p.color);
        }
        assert!(th > 30_000 && th < 96_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(parts.len(), 22, "a part is empty");
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
        }
        // The slabs' four tones (parts 2 to 5) each cover a fair share.
        let area = |m: &Mesh| -> f32 {
            m.indices.as_chunks::<3>().0.iter().map(|t| {
                let p = |i: u32| { let v = m.vertices[i as usize]; [v[0], v[1], v[2]] };
                let c = cross(sub(p(t[1]), p(t[0])), sub(p(t[2]), p(t[0])));
                0.5 * dot(c, c).sqrt()
            }).sum()
        };
        let shares: Vec<f32> = parts[2..6].iter().map(|p| area(&p.mesh)).collect();
        let whole: f32 = shares.iter().sum();
        println!("  slab tones' shares: {:?}", shares.iter().map(|a| a / whole).collect::<Vec<_>>());
        assert!((whole - WIDTH * LENGTH).abs() < WIDTH * LENGTH * 0.06, "the tops cover {whole} m2");
        assert!(shares.iter().all(|a| a / whole > 0.06), "a tone is nearly missing: {shares:?}");
        let mut bare = Values::defaults(&specs);
        bare.set("verge", evani_procedural::Value::F32(0.0));
        let tb = count(&a.generate(&bare, 1, evani_procedural::REALISM));
        assert!(tb > 0 && tb < th, "the road alone {tb}");
    }

    /// The line runs its length, straight at first and then to the right.
    #[test]
    fn the_line_bends_right() {
        let l = Line::new(90.0, 16.0);
        assert!(l.total() > 90.0 && l.total() < 96.0, "{}", l.total());
        let (a, b, c) = (l.at(0.0, 0.0, 0.0), l.at(20.0, 0.0, 0.0), l.at(l.total(), 0.0, 0.0));
        assert!(a[2].abs() < 1e-3 && b[2].abs() < 1e-3, "straight at first");
        assert!((c[2] - 16.0).abs() < 0.05, "ends {} m to the right", c[2]);
        // Across is to the right of the heading (+z when heading +x).
        assert!(l.at(5.0, 1.0, 0.0)[2] > 0.99);
    }

    /// The tones' cuts share every triangle out exactly.
    #[test]
    fn the_cuts_share_a_triangle_out() {
        let tri = [([0.0, 0.0], -0.9), ([1.0, 0.0], 0.1), ([0.0, 1.0], 0.8)];
        let area = |p: &[(P2, f32)]| -> f32 {
            (0..p.len()).map(|i| {
                let (a, b) = (p[i].0, p[(i + 1) % p.len()].0);
                0.5 * (a[0] * b[1] - a[1] * b[0])
            }).sum::<f32>().abs()
        };
        let mut sum = 0.0;
        for n in 0..=EDGES.len() {
            let mut poly = tri.to_vec();
            if n > 0 {
                poly = cut(&poly, EDGES[n - 1], true);
            }
            if n < EDGES.len() {
                poly = cut(&poly, EDGES[n], false);
            }
            assert!(poly.len() >= 3, "tone {n} is missing");
            sum += area(&poly);
        }
        assert!((sum - 0.5).abs() < 1e-5, "{sum}");
    }
}
