//! Bicycles, Gothic Hand-Drawn (vehicles-bicycles; Evani.commons column
//! 163): a wrought-iron cruiser built as a piece of Gothic ironwork, as its
//! reference draws one. Front at +x, the chain on the +z side, the wheels
//! on the ground at y = 0.
//!
//! The machine is set out first and built second: the two axles, the
//! bottom bracket, the seat tube, the steering axis with its crown and
//! head tube are solved from the wheel radius and the frame size (`Plan`),
//! and every part runs between those points, so the parts always meet.
//!
//! The frame is a step-through: a seat tube, an upper tube that leaves the
//! head tube and sweeps down in an S to the seat tube, and a lower tube
//! under it to the bottom bracket. Between the two runs open tracery: two
//! foiled rings (quatrefoils) in the gusset behind the head tube, then an
//! arcade of cusped pointed arches standing on the lower tube. Twin seat
//! stays and chain stays hold the rear wheel, with a foiled ring and a
//! cusped brace between the seat tube and the stays. The head tube is
//! eight-sided, with a glowing lancet light on each forward face between
//! moulded collars. Spikes (finials) stand on the upper tube.
//!
//! Each wheel is a balloon tyre with a raised herringbone tread, a
//! box-section rim, wire spokes laced in leading and trailing pairs to the
//! two flanges of a turned hub, and on each end of the hub a star with a
//! glowing quatrefoil. Over each wheel sits a mudguard with rolled edges,
//! a ridge, engraved scrolls, a small spired tabernacle with lancet lights
//! and a spike before and behind it, a boss with a light and a spike on
//! each end, and wire stays to the axle.
//!
//! The front assembly (fork crown and diamond-section blades, wheel,
//! mudguard, stem, the diamond boss with its quatrefoil and spikes, the
//! swept-back bar with cross-hatched grips and ball-ended brake levers)
//! turns about the steering axis by `steer`. The drive is a toothed
//! chainwheel pierced like a rose window, tapered cranks, block pedals
//! with small arcades, a chain of separate links, a sprocket, and a chain
//! guard: a plate with a moulded rim, a blind arcade, a diamond boss with
//! a light and a ring round the chainwheel. The saddle is a sprung leather
//! one: a shaped top with rivets and embossed lines over two coil springs
//! and wire rails.
//!
//! The style is in the shapes and the tones: turned and faceted forms the
//! engine's ink outline finds, the iron laid in three near tones of one
//! cold blue-grey (recesses, bodies, mouldings) with pale rubbed strokes
//! along the lit side of every tube as real, thin geometry, near-black
//! rubber and leather, and lights of pale ice blue. In a game without the
//! recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The points-first layout follows how
//! parametric bicycles are usually set out (wheelbase, chainstay, bottom
//! bracket drop, head angle, rake); the wheel follows a laced wheel
//! (alternate flanges, leading and trailing spokes); the tracery follows
//! bar tracery (pointed arches, foils meeting in cusps). The flat bar the
//! tracery is drawn with, and the iron's wash (the catalogue's layered
//! concrete surface, tinted), follow the streetlight's and the concrete
//! road's (Evani.commons columns 162 and 150).

use evani_procedural::build as b;
use evani_procedural::geo::{self, Mesh, MeshBuilder};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the tyre's outer radius (m), the seat tube's length (m),
/// the spokes of one wheel and the degrees the front wheel is turned (to
/// its left, away from the chain side).
pub const WHEEL: f32 = 0.34;
pub const FRAME: f32 = 0.5;
pub const SPOKES: f32 = 24.0;
pub const STEER: f32 = 7.0;
/// The iron's colour (linear) and the lights' glow.
pub const COLOR: V3 = [0.07, 0.074, 0.09];
pub const LIGHT: V3 = [0.5, 0.78, 0.96];
/// The ink of pen strokes, the tyres' rubber and the saddle's leather.
const INK: V3 = [0.008, 0.009, 0.014];
const RUBBER: V3 = [0.032, 0.034, 0.042];
const LEATHER: V3 = [0.045, 0.047, 0.058];
/// The iron's three tones over its colour (recesses, bodies, mouldings),
/// the pale rubbed strokes and the tread's ribs over the rubber.
const TONES: [f32; 3] = [0.5, 1.0, 1.7];
const RUBBED: f32 = 4.0;
const TREAD: f32 = 2.2;
/// How far a pen stroke stands off its surface (m).
const LIFT: f32 = 0.002;
const X: V3 = [1.0, 0.0, 0.0];
const UP: V3 = [0.0, 1.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
/// The seat tube's and the steering axis's lean (degrees from level), the
/// fork's offset (m) and the cranks' length (m).
const SEAT_ANGLE: f32 = 68.0;
const HEAD_ANGLE: f32 = 68.0;
const RAKE: f32 = 0.05;
const CRANK: f32 = 0.165;
/// Half the width between a wheel's dropouts (m).
const DROP: f32 = 0.056;
/// Where the chain runs across the frame (m from its middle).
const CHAIN_Z: f32 = 0.05;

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

fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
}

/// `a` at length one (up when it has no length).
fn unit(a: V3) -> V3 {
    let l = len(a);
    if l > 1e-9 { mul(a, 1.0 / l) } else { UP }
}

fn mix(a: V3, c: V3, t: f32) -> V3 {
    add(a, mul(sub(c, a), t))
}

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn mean(pts: &[V3]) -> V3 {
    let n = pts.len().max(1) as f32;
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n)
}

/// The side view's point `p` at `z` across.
fn at(p: P2, z: f32) -> V3 {
    [p[0], p[1], z]
}

/// The side view's point `d` along the direction `dir` from `p`.
fn along(p: P2, dir: P2, d: f32) -> P2 {
    [p[0] + dir[0] * d, p[1] + dir[1] * d]
}

fn mix2(a: P2, c: P2, t: f32) -> P2 {
    [a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t]
}

fn dist2(a: P2, c: P2) -> f32 {
    ((a[0] - c[0]).powi(2) + (a[1] - c[1]).powi(2)).sqrt()
}

/// A curve's steps at mesh density `d`.
fn steps(n: u32, d: f32) -> u32 {
    ((n as f32 * d).round() as u32).max(3)
}

/// A point of the cubic curve through `c`'s ends, drawn towards its two
/// middle points.
fn bez_at(c: &[P2; 4], t: f32) -> P2 {
    let s = 1.0 - t;
    std::array::from_fn(|k| s * s * s * c[0][k] + 3.0 * s * s * t * c[1][k] + 3.0 * s * t * t * c[2][k] + t * t * t * c[3][k])
}

fn bez(c: &[P2; 4], n: u32) -> Vec<P2> {
    (0..=n).map(|i| bez_at(c, i as f32 / n as f32)).collect()
}

/// A smooth curve through `c` (Catmull-Rom), `per` steps a span.
fn spline(c: &[V3], per: u32) -> Vec<V3> {
    let n = c.len();
    if n < 3 {
        return c.to_vec();
    }
    let get = |i: isize| c[i.clamp(0, n as isize - 1) as usize];
    let mut out = Vec::with_capacity((n - 1) * per as usize + 1);
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        for s in 0..per {
            let t = s as f32 / per as f32;
            out.push(std::array::from_fn(|k| 0.5 * (2.0 * p1[k] + (p2[k] - p0[k]) * t + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t * t + (3.0 * p1[k] - p0[k] - 3.0 * p2[k] + p3[k]) * t * t * t)));
        }
    }
    out.push(c[n - 1]);
    out
}

/// The meshes the bicycle is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: pen strokes.
    ink: MeshBuilder,
    /// The iron: recesses, bodies, mouldings.
    dark: MeshBuilder,
    mid: MeshBuilder,
    lit: MeshBuilder,
    /// Pale rubbed strokes.
    rub: MeshBuilder,
    /// Tyres and grips, the ribs of their tread, the saddle's leather.
    rubber: MeshBuilder,
    tread: MeshBuilder,
    leather: MeshBuilder,
    /// The glowing lights.
    glass: MeshBuilder,
    /// The mesh density.
    d: f32,
}

impl Kit {
    fn all(&mut self) -> [&mut MeshBuilder; 9] {
        [&mut self.ink, &mut self.dark, &mut self.mid, &mut self.lit, &mut self.rub, &mut self.rubber, &mut self.tread, &mut self.leather, &mut self.glass]
    }

    /// Everything turned by `angle` round the axis through `o` along
    /// `axis`, then moved by `shift`.
    fn turn(&mut self, o: V3, axis: V3, angle: f32, shift: V3) {
        let a = unit(axis);
        let (c, s) = (angle.cos(), angle.sin());
        let rot = |v: V3| add(add(mul(v, c), mul(cross(a, v), s)), mul(a, dot(a, v) * (1.0 - c)));
        for m in self.all() {
            for v in &mut m.mesh.vertices {
                let p = add(add(o, rot(sub([v[0], v[1], v[2]], o))), shift);
                let n = rot([v[3], v[4], v[5]]);
                *v = [p[0], p[1], p[2], n[0], n[1], n[2]];
            }
        }
    }

    /// Lays everything of `other` into this kit.
    fn take(&mut self, mut other: Kit) {
        for (into, from) in self.all().into_iter().zip(other.all()) {
            geo::merge(&mut into.mesh, &from.mesh);
        }
    }
}

/// How a skin is shaded: smooth all over, in bands (hard edges between its
/// columns, smooth along them) or in flat facets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shade {
    Smooth,
    Bands,
    Flat,
}

/// A quad's two triangles, leaving out one with no area.
fn quad(m: &mut MeshBuilder, q: [u32; 4]) {
    for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
        let p = |i: u32| m.mesh.vertices.get(i as usize).map_or([0.0; 3], |v| [v[0], v[1], v[2]]);
        let (a, c, e) = (p(t[0]), p(t[1]), p(t[2]));
        if len(cross(sub(c, a), sub(e, a))) > 1e-12 {
            m.tri(t[0], t[1], t[2]);
        }
    }
}

/// The normal of a flat polygon (Newell's sum; either way round).
fn newell(pts: &[V3]) -> V3 {
    let mut n = [0.0f32; 3];
    for (i, p) in pts.iter().enumerate() {
        let q = pts[(i + 1) % pts.len()];
        n[0] += (p[1] - q[1]) * (p[2] + q[2]);
        n[1] += (p[2] - q[2]) * (p[0] + q[0]);
        n[2] += (p[0] - q[0]) * (p[1] + q[1]);
    }
    n
}

/// A flat polygon (a fan from its first point), its normal away from
/// `inside`.
fn face(m: &mut MeshBuilder, pts: &[V3], inside: V3) {
    if pts.len() < 3 {
        return;
    }
    let mut n = unit(newell(pts));
    if dot(n, sub(mean(pts), inside)) < 0.0 {
        n = mul(n, -1.0);
    }
    let base = m.vertex(pts[0], n);
    for p in &pts[1..] {
        m.vertex(*p, n);
    }
    for i in 1..pts.len() as u32 - 1 {
        quad(m, [base, base + i, base + i + 1, base + i + 1]);
    }
}

/// A skin over a grid of points: `rows` of as many points each. `loops`
/// says whether the rows and the columns close on themselves. Its normals
/// point away from `centre(row, column)` (towards it with `inward`).
fn skin(m: &mut MeshBuilder, rows: &[Vec<V3>], centre: &dyn Fn(usize, usize) -> V3, loops: [bool; 2], shade: Shade, inward: bool) {
    let (nr, nc) = (rows.len(), rows.first().map_or(0, Vec::len));
    if nr < 2 || nc < 2 || rows.iter().any(|r| r.len() != nc) {
        return;
    }
    let [lr, lc] = loops;
    let wrap = |i: isize, n: usize, l: bool| -> usize { if l { i.rem_euclid(n as isize) as usize } else { i.clamp(0, n as isize - 1) as usize } };
    let get = |i: isize, j: isize| rows[wrap(i, nr, lr)][wrap(j, nc, lc)];
    let sign = if inward { -1.0 } else { 1.0 };
    let out = |n: V3, p: V3, c: V3| -> V3 {
        let away = sub(p, c);
        let n = if len(n) > 1e-12 { unit(n) } else { unit(away) };
        if dot(n, away) * sign < 0.0 { mul(n, -1.0) } else { n }
    };
    let (er, ec) = (if lr { nr } else { nr - 1 }, if lc { nc } else { nc - 1 });
    match shade {
        Shade::Smooth => {
            let base = m.mesh.vertices.len() as u32;
            for (i, row) in rows.iter().enumerate() {
                for (j, p) in row.iter().enumerate() {
                    let (ii, jj) = (i as isize, j as isize);
                    let n = cross(sub(get(ii, jj + 1), get(ii, jj - 1)), sub(get(ii + 1, jj), get(ii - 1, jj)));
                    m.vertex(*p, out(n, *p, centre(i, j)));
                }
            }
            let id = |a: usize, c: usize| base + (a * nc + c) as u32;
            for i in 0..er {
                for j in 0..ec {
                    let (i1, j1) = ((i + 1) % nr, (j + 1) % nc);
                    quad(m, [id(i, j), id(i, j1), id(i1, j1), id(i1, j)]);
                }
            }
        }
        Shade::Bands => {
            for j in 0..ec {
                let j1 = (j + 1) % nc;
                let mid = |i: isize| {
                    let r = wrap(i, nr, lr);
                    mix(rows[r][j], rows[r][j1], 0.5)
                };
                let base = m.mesh.vertices.len() as u32;
                for (i, row) in rows.iter().enumerate() {
                    let ii = i as isize;
                    let n = cross(sub(row[j1], row[j]), sub(mid(ii + 1), mid(ii - 1)));
                    let n = out(n, mid(ii), mix(centre(i, j), centre(i, j1), 0.5));
                    m.vertex(row[j], n);
                    m.vertex(row[j1], n);
                }
                for i in 0..er {
                    let (p, q) = (base + (i * 2) as u32, base + (((i + 1) % nr) * 2) as u32);
                    quad(m, [p, p + 1, q + 1, q]);
                }
            }
        }
        Shade::Flat => {
            for i in 0..er {
                for j in 0..ec {
                    let (i1, j1) = ((i + 1) % nr, (j + 1) % nc);
                    let q = [rows[i][j], rows[i][j1], rows[i1][j1], rows[i1][j]];
                    let c = mean(&[centre(i, j), centre(i, j1), centre(i1, j1), centre(i1, j)]);
                    let n = out(newell(&q), mean(&q), c);
                    let base = m.mesh.vertices.len() as u32;
                    for p in q {
                        m.vertex(p, n);
                    }
                    quad(m, [base, base + 1, base + 2, base + 3]);
                }
            }
        }
    }
}

/// Two unit directions square to `axis` and to each other. For an axis in
/// the side view's plane the second is across the frame (±z).
fn basis(axis: V3) -> (V3, V3) {
    let a = unit(axis);
    let e1 = unit(cross(if a[2].abs() < 0.9 { Z } else { X }, a));
    (e1, cross(a, e1))
}

/// A tube along `path`: `r(t)` gives its two half-widths (along `hint` and
/// square to it) at t from 0 to 1, `sides` round; with `sides` of 4 its
/// corners lie along `hint` and square to it.
fn pipe(m: &mut MeshBuilder, path: &[V3], r: &dyn Fn(f32) -> P2, sides: u32, hint: V3, shade: Shade, caps: bool) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let tangent = |i: usize| unit(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
    let mut e1 = hint;
    let mut rows = Vec::with_capacity(n);
    for (i, p) in path.iter().enumerate() {
        let t = tangent(i);
        let flat = sub(e1, mul(t, dot(e1, t)));
        e1 = if len(flat) > 1e-6 { unit(flat) } else { basis(t).0 };
        let e2 = cross(t, e1);
        let rr = r(i as f32 / (n - 1) as f32);
        let (ra, rb) = (rr[0].max(1e-4), rr[1].max(1e-4));
        rows.push((0..sides).map(|k| {
            let a = k as f32 / sides as f32 * sh::TAU;
            add(*p, add(mul(e1, ra * a.cos()), mul(e2, rb * a.sin())))
        }).collect::<Vec<V3>>());
    }
    skin(m, &rows, &|i, _| path[i], [false, true], shade, false);
    if caps {
        face(m, &rows[0], add(path[0], tangent(0)));
        face(m, &rows[n - 1], sub(path[n - 1], tangent(n - 1)));
    }
}

/// A round tube of one radius.
fn rod(m: &mut MeshBuilder, path: &[V3], r: f32, sides: u32) {
    pipe(m, path, &|_| [r, r], sides, Z, Shade::Smooth, true);
}

/// A profile (radius, distance along the axis; walked up the outside)
/// turned round the axis through `o` along `axis` in `sides` steps, the
/// first corner at `phase`: round with hard edges where the profile turns,
/// or (`flat`) in flat sides. A radius of 0 is a point.
fn turn(m: &mut MeshBuilder, o: V3, axis: V3, prof: &[P2], sides: u32, phase: f32, flat: bool) {
    let a = unit(axis);
    let (e1, e2) = basis(a);
    let dir = |ang: f32| add(mul(e1, ang.cos()), mul(e2, ang.sin()));
    let step = sh::TAU / sides as f32;
    let cosd = (step * 0.5).cos();
    for w in prof.windows(2) {
        let (dr, dh) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        if dr.abs() < 1e-7 && dh.abs() < 1e-7 {
            continue;
        }
        let pt = |p: P2, ang: f32| add(o, add(mul(a, p[1]), mul(dir(ang), p[0].max(0.0))));
        for k in 0..sides {
            let (a0, a1) = (phase + k as f32 * step, phase + (k + 1) as f32 * step);
            let base = m.mesh.vertices.len() as u32;
            if flat {
                let n = unit(add(mul(dir((a0 + a1) * 0.5), dh), mul(a, -dr * cosd)));
                for p in [pt(w[0], a0), pt(w[0], a1), pt(w[1], a1), pt(w[1], a0)] {
                    m.vertex(p, n);
                }
            } else {
                let nn = |ang: f32| unit(add(mul(dir(ang), dh), mul(a, -dr)));
                m.vertex(pt(w[0], a0), nn(a0));
                m.vertex(pt(w[0], a1), nn(a1));
                m.vertex(pt(w[1], a1), nn(a1));
                m.vertex(pt(w[1], a0), nn(a0));
            }
            quad(m, [base, base + 1, base + 2, base + 3]);
        }
    }
}

/// A flat bar along `pts`, lying in the plane whose normal is `n`: `w(t)`
/// wide across (t: 0 at its start to 1 at its end), from `d[0]` to `d[1]`
/// along `n`. Smooth along its length, hard along its four arrises;
/// `closed` joins its end to its start.
fn bar(m: &mut MeshBuilder, pts: &[V3], n: V3, w: &dyn Fn(f32) -> f32, d: P2, closed: bool) {
    let k = pts.len();
    if k < 2 {
        return;
    }
    let total: f32 = pts.windows(2).map(|s| len(sub(s[1], s[0]))).sum::<f32>().max(1e-6);
    let base = m.mesh.vertices.len() as u32;
    let mut run = 0.0f32;
    let mut ends = [[[0.0f32; 3]; 4]; 2];
    for i in 0..k {
        let (prev, next) = if closed { (pts[(i + k - 1) % k], pts[(i + 1) % k]) } else { (pts[i.saturating_sub(1)], pts[(i + 1).min(k - 1)]) };
        if i > 0 {
            run += len(sub(pts[i], pts[i - 1]));
        }
        let s = unit(cross(n, sub(next, prev)));
        // A mitre: the bar keeps its width round a turn.
        let mitre = if closed || (i > 0 && i + 1 < k) { 1.0 / dot(s, unit(cross(n, sub(next, pts[i])))).clamp(0.6, 1.0) } else { 1.0 };
        let hw = w(run / total).max(0.0) * 0.5 * mitre;
        let (lo, hi) = (add(pts[i], mul(n, d[0])), add(pts[i], mul(n, d[1])));
        let (a, c, e, f) = (sub(lo, mul(s, hw)), add(lo, mul(s, hw)), add(hi, mul(s, hw)), sub(hi, mul(s, hw)));
        let (back, left) = (mul(n, -1.0), mul(s, -1.0));
        for (p, nn) in [(f, n), (e, n), (c, s), (e, s), (a, left), (f, left), (a, back), (c, back)] {
            m.vertex(p, nn);
        }
        if i == 0 {
            ends[0] = [a, c, e, f];
        }
        if i == k - 1 {
            ends[1] = [a, c, e, f];
        }
    }
    let segs = if closed { k } else { k - 1 };
    for i in 0..segs as u32 {
        let (p, q) = (base + i * 8, base + ((i + 1) % k as u32) * 8);
        for f in 0..4 {
            quad(m, [p + f * 2, p + f * 2 + 1, q + f * 2 + 1, q + f * 2]);
        }
    }
    if !closed {
        for (e, toward) in [(ends[0], sub(pts[0], pts[1])), (ends[1], sub(pts[k - 1], pts[k - 2]))] {
            if len(sub(e[1], e[0])) > 1e-4 {
                face(m, &e, sub(mean(&e), toward));
            }
        }
    }
}

/// A bar of one width.
fn strip(m: &mut MeshBuilder, pts: &[V3], n: V3, w: f32, d: P2, closed: bool) {
    bar(m, pts, n, &|_| w, d, closed);
}

/// A ribbon lying on a surface: along `pts`, `w(t)` wide, facing the
/// surface's own normals `nrm` (a pen or brush stroke).
fn ribbon(m: &mut MeshBuilder, pts: &[V3], nrm: &[V3], w: &dyn Fn(f32) -> f32) {
    let k = pts.len().min(nrm.len());
    if k < 2 {
        return;
    }
    let base = m.mesh.vertices.len() as u32;
    for i in 0..k {
        let t = sub(pts[(i + 1).min(k - 1)], pts[i.saturating_sub(1)]);
        let s = unit(cross(nrm[i], t));
        let hw = w(i as f32 / (k - 1) as f32).max(0.0) * 0.5;
        m.vertex(sub(pts[i], mul(s, hw)), nrm[i]);
        m.vertex(add(pts[i], mul(s, hw)), nrm[i]);
    }
    for i in 0..(k - 1) as u32 {
        quad(m, [base + i * 2, base + i * 2 + 1, base + i * 2 + 3, base + i * 2 + 2]);
    }
}

/// A flat plate: the outline `poly` (u, v) on the frame `ax` at `o`, from
/// `w[0]` to `w[1]` along the frame's third axis.
fn plate(m: &mut MeshBuilder, o: V3, ax: [V3; 3], poly: &[P2], w: P2) {
    let mut p = b::extrude_axes(poly, w[0].min(w[1]), w[0].max(w[1]), ax);
    geo::transform(&mut p, [1.0; 3], o);
    geo::merge(&mut m.mesh, &p);
}

/// A flat ring between two outlines of as many points (the outer one
/// first), from `w[0]` to `w[1]` along the frame's third axis.
fn annulus(m: &mut MeshBuilder, o: V3, ax: [V3; 3], outer: &[P2], inner: &[P2], w: P2) {
    let k = outer.len().min(inner.len());
    let pt = |p: P2, h: f32| add(o, add(add(mul(ax[0], p[0]), mul(ax[1], p[1])), mul(ax[2], h)));
    let mid = |h: f32| add(o, mul(ax[2], h));
    let (lo, hi) = (w[0].min(w[1]), w[0].max(w[1]));
    let half = (lo + hi) * 0.5;
    for i in 0..k {
        let j = (i + 1) % k;
        // Its two faces, its outer wall and its inner one.
        face(m, &[pt(outer[i], hi), pt(outer[j], hi), pt(inner[j], hi), pt(inner[i], hi)], mid(half));
        face(m, &[pt(outer[i], lo), pt(outer[j], lo), pt(inner[j], lo), pt(inner[i], lo)], mid(half));
        face(m, &[pt(outer[i], lo), pt(outer[j], lo), pt(outer[j], hi), pt(outer[i], hi)], mid(half));
        let ring_mid = pt(mix2(mix2(outer[i], outer[j], 0.5), mix2(inner[i], inner[j], 0.5), 0.5), half);
        face(m, &[pt(inner[i], lo), pt(inner[j], lo), pt(inner[j], hi), pt(inner[i], hi)], ring_mid);
    }
}

/// Points along an arc round `c` from angle `a0` to `a1`.
fn arc(c: P2, r: f32, a0: f32, a1: f32, n: u32) -> Vec<P2> {
    (0..=n).map(|i| {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    }).collect()
}

/// A pointed arch `w` wide springing from v = 0: two arcs of radius
/// `k`·`w` struck from the springing line (1: equilateral, more: a lancet),
/// from its left foot over its point to its right foot. With it, its rise.
fn pointed(w: f32, k: f32, n: u32) -> (Vec<P2>, f32) {
    let r = (k * w).max(w * 0.501);
    let cx = r - w * 0.5;
    let top = (-cx / r).clamp(-1.0, 1.0).acos();
    let mut pts = arc([cx, 0.0], r, sh::PI, top, n);
    let right: Vec<P2> = pts.iter().rev().skip(1).map(|p| [-p[0], p[1]]).collect();
    pts.extend(right);
    (pts, r * top.sin())
}

/// A quatrefoil's outline in a circle of radius `r` round `c`: four lobes
/// meeting in four cusps (a closed loop, counter-clockwise).
fn quatrefoil(c: P2, r: f32, n: u32) -> Vec<P2> {
    let (off, lobe) = (0.55 * r, 0.4 * r);
    // Where two neighbouring lobes cross, on the diagonal between them.
    let t = (off - (2.0 * lobe * lobe - off * off).max(0.0).sqrt()) * 0.5;
    let half = t.atan2(t - off);
    let mut out = Vec::new();
    for q in 0..4 {
        let turn = q as f32 * sh::PI * 0.5;
        let (cs, sn) = (turn.cos(), turn.sin());
        for i in 0..n {
            let a = -half + 2.0 * half * i as f32 / n as f32;
            let p = [off + lobe * a.cos(), lobe * a.sin()];
            out.push([c[0] + p[0] * cs - p[1] * sn, c[1] + p[0] * sn + p[1] * cs]);
        }
    }
    out
}

/// A light: a glowing quatrefoil of radius `r` in a moulded ring, on the
/// frame `ax` at `o`.
fn gem(k: &mut Kit, o: V3, ax: [V3; 3], r: f32) {
    plate(&mut k.glass, o, ax, &quatrefoil([0.0, 0.0], r, steps(6, k.d)), [0.0, 0.003]);
    let ring: Vec<V3> = arc([0.0, 0.0], 1.3 * r, 0.0, sh::TAU, 16).iter().take(16).map(|p| add(o, add(mul(ax[0], p[0]), mul(ax[1], p[1])))).collect();
    strip(&mut k.lit, &ring, ax[2], 0.34 * r, [0.0, 0.0045], true);
}

/// A lancet light: a glowing pointed panel `w` wide and `h` high to its
/// springing, in a moulded frame, on the frame `ax` at `o` (its sill's
/// middle).
fn lancet(k: &mut Kit, o: V3, ax: [V3; 3], w: f32, h: f32) {
    let (curve, _) = pointed(w, 1.15, steps(5, k.d));
    let mut poly: Vec<P2> = vec![[-w * 0.5, 0.0], [w * 0.5, 0.0]];
    poly.extend(curve.iter().rev().map(|p| [p[0], p[1] + h]));
    plate(&mut k.glass, o, ax, &poly, [0.0, 0.0025]);
    let pts: Vec<V3> = poly.iter().map(|p| add(o, add(mul(ax[0], p[0]), mul(ax[1], p[1])))).collect();
    strip(&mut k.lit, &pts, ax[2], 0.22 * w, [0.0, 0.0045], true);
}

/// A finial: a moulded foot and a four-sided spike, `h` long from `c`
/// along `dir`.
fn spike(m: &mut MeshBuilder, c: V3, dir: V3, h: f32) {
    let w = h * 0.1;
    let prof = [[w, 0.0], [w, 0.08 * h], [1.75 * w, 0.12 * h], [1.75 * w, 0.18 * h], [0.9 * w, 0.24 * h], [1.4 * w, 0.3 * h], [1.4 * w, 0.34 * h], [0.8 * w, 0.4 * h], [0.0, h]];
    turn(m, c, dir, &prof, 4, sh::PI * 0.25, true);
}

/// A small dome (a rivet's head) of radius `r` on `c`, facing `n`.
fn stud(m: &mut MeshBuilder, c: V3, n: V3, r: f32) {
    turn(m, c, n, &[[r, 0.0], [0.86 * r, 0.45 * r], [0.5 * r, 0.8 * r], [0.0, 0.92 * r]], 6, 0.0, false);
}

/// Pale rubbed strokes along a tube: broken dashes on its upper side, to
/// either side of its top, `r(t)` off its middle line.
fn rubbed(k: &mut Kit, path: &[V3], r: &dyn Fn(f32) -> f32, seed: u32, id: u32) {
    let n = path.len();
    if n < 3 {
        return;
    }
    for (line, lean) in [(0u32, 0.62f32), (1, -0.62)] {
        let mut i = 0usize;
        let mut dash = 0u32;
        while i + 2 < n {
            let rn = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x5bd1, id * 4096 + line * 512 + dash, c, a, e);
            let (skip, run) = (rn(1, 0.0, 2.6) as usize, 3 + rn(2, 0.0, 6.0) as usize);
            let (from, to) = ((i + skip).min(n - 1), (i + skip + run).min(n - 1));
            if to > from + 1 {
                let mut pts = Vec::new();
                let mut nrm = Vec::new();
                for q in from..=to {
                    let t = unit(sub(path[(q + 1).min(n - 1)], path[q.saturating_sub(1)]));
                    let flat = sub(UP, mul(t, t[1]));
                    let up = if len(flat) > 0.05 { unit(flat) } else { X };
                    let d = unit(add(mul(up, 0.78), mul(cross(t, up), lean)));
                    pts.push(add(path[q], mul(d, r(q as f32 / (n - 1) as f32) + LIFT)));
                    nrm.push(d);
                }
                let wide = rn(3, 0.0045, 0.008) * (r(0.5) / 0.0165).clamp(0.45, 1.2);
                ribbon(&mut k.rub, &pts, &nrm, &|t| wide * (t * sh::PI).sin().max(0.0).sqrt());
            }
            i = to + 1;
            dash += 1;
        }
    }
}

/// Where everything is: the side view's points the parts run between,
/// solved from the wheel radius and the frame size.
struct Plan {
    /// The tyre's outer radius and what the wheel's own parts are scaled by.
    r: f32,
    ks: f32,
    /// The seat tube's length.
    f: f32,
    /// The rear and front axles and the bottom bracket.
    ar: P2,
    af: P2,
    bb: P2,
    /// Up the seat tube, up the steering axis and square to it forwards.
    us: P2,
    u: P2,
    n: P2,
    /// The steering axis's point by the front axle, the fork's crown, the
    /// head tube's foot and top and its length.
    p0: P2,
    crown: P2,
    hb: P2,
    ht: P2,
    hl: f32,
    /// The seat tube's top, the seat stays' start on it and the stem's top
    /// (the bar's middle).
    st: P2,
    sc: P2,
    bar: P2,
    /// The upper and lower tubes' curves and the seat stays'.
    upper: [P2; 4],
    lower: [P2; 4],
    stay: [P2; 4],
}

impl Plan {
    fn new(r: f32, f: f32) -> Self {
        let r = r.max(0.1);
        let wb = 0.56 + 2.0 * r;
        let (ar, af) = ([-wb * 0.5, r], [wb * 0.5, r]);
        let bb = [ar[0] + r + 0.115, r - 0.05];
        let (sa, ha) = (SEAT_ANGLE.to_radians(), HEAD_ANGLE.to_radians());
        let (us, u, n) = ([-sa.cos(), sa.sin()], [-ha.cos(), ha.sin()], [ha.sin(), ha.cos()]);
        let p0 = along(af, n, -RAKE);
        let crown = along(p0, u, r + 0.065);
        let hb = along(crown, u, 0.02);
        let hl = 0.12 + 0.2 * f;
        let ht = along(hb, u, hl);
        let (st, sc, s1) = (along(bb, us, f), along(bb, us, 0.86 * f), along(bb, us, 0.38 * f));
        let bar = along(ht, u, 0.13);
        // The upper tube: off the head tube's back near its top, down in
        // an S and level into the seat tube.
        let a = along(along(ht, u, -0.05), n, -0.02);
        let l = dist2(a, s1);
        let upper = [a, [a[0] - 0.28 * l, a[1] - 0.21 * l], [s1[0] + 0.4 * l, s1[1]], s1];
        // The lower tube: off its back near its foot, under the upper
        // tube and into the bottom bracket.
        let a = along(along(hb, u, 0.035), n, -0.02);
        let e = [bb[0] + 0.02, bb[1] + 0.025];
        let l = dist2(a, e);
        let lower = [a, [a[0] - 0.225 * l, a[1] - 0.198 * l], [e[0] + 0.32 * l, e[1] + 0.24 * l], e];
        // The seat stays: from the seat tube back and down to the axle,
        // bowed out over the wheel.
        let l = dist2(sc, ar);
        let stay = [sc, [sc[0] - 0.36 * l, sc[1] + 0.02 * l], [ar[0] + 0.1 * l, ar[1] + 0.3 * l], ar];
        Self { r, ks: r / WHEEL, f, ar, af, bb, us, u, n, p0, crown, hb, ht, hl, st, sc, bar, upper, lower, stay }
    }

    /// The point between the lower tube (`v` 0) and the upper one (`v` 1)
    /// at `t` along them.
    fn between(&self, t: f32, v: f32) -> P2 {
        mix2(bez_at(&self.lower, t), bez_at(&self.upper, t), v)
    }
}

/// The level direction at `a` round a wheel (0: forwards, a quarter turn:
/// up).
fn spin(a: f32) -> V3 {
    [a.cos(), a.sin(), 0.0]
}

/// A wheel round the axle at `c`: tyre and tread, rim, spokes, hub and
/// the star and light on each of its ends.
fn wheel(k: &mut Kit, g: &Plan, c: V3, spokes: u32) {
    let (r, ks) = (g.r, g.ks);
    let tr = 0.027 * ks;
    let n = steps(56, k.d).max(12);
    let ang = |i: u32| i as f32 / n as f32 * sh::TAU;
    // The tyre: a fat ring, a little wider than it is deep.
    let ns = steps(12, k.d).max(6);
    let cen: Vec<V3> = (0..n).map(|i| add(c, mul(spin(ang(i)), r - tr))).collect();
    let rows: Vec<Vec<V3>> = (0..n).map(|i| {
        let e = spin(ang(i));
        (0..ns).map(|j| {
            let s = j as f32 / ns as f32 * sh::TAU;
            add(cen[i as usize], add(mul(e, tr * s.cos()), mul(Z, tr * 1.04 * s.sin())))
        }).collect()
    }).collect();
    skin(&mut k.rubber, &rows, &|i, _| cen[i], [true, true], Shade::Smooth, false);
    // The tread: raised ribs over the crown, slanting one way and the
    // other in turn.
    let nt = steps(64, k.d).max(12);
    for i in 0..nt {
        let a0 = i as f32 / nt as f32 * sh::TAU;
        let lean = if i % 2 == 0 { 0.034 } else { -0.034 };
        let path: Vec<V3> = (0..=4).map(|q| {
            let s = -1.05 + 0.525 * q as f32;
            let e = spin(a0 + lean * s);
            add(c, add(mul(e, r - tr + (tr + 0.0006) * s.cos()), mul(Z, (tr * 1.04 + 0.0006) * s.sin())))
        }).collect();
        pipe(&mut k.tread, &path, &|_| [0.0024 * ks, 0.0024 * ks], 4, spin(a0), Shade::Flat, false);
    }
    // The rim: a six-sided box section under the tyre.
    let rr = r - 2.0 * tr - 0.002 * ks;
    let section: [P2; 6] = [[0.006, -0.012], [0.006, 0.012], [-0.003, 0.0135], [-0.012, 0.007], [-0.012, -0.007], [-0.003, -0.0135]];
    let rcen: Vec<V3> = (0..n).map(|i| add(c, mul(spin(ang(i)), rr - 0.003 * ks))).collect();
    let rows: Vec<Vec<V3>> = (0..n).map(|i| {
        let e = spin(ang(i));
        section.iter().map(|p| add(c, add(mul(e, rr + p[0] * ks), mul(Z, p[1] * ks)))).collect()
    }).collect();
    skin(&mut k.lit, &rows, &|i, _| rcen[i], [true, true], Shade::Bands, false);
    // The hub: a turned barrel with two flanges, its axle's ends beyond
    // the dropouts.
    let hub: [P2; 17] = [
        [0.0, -0.07], [0.007, -0.07], [0.007, -DROP], [0.013, -DROP], [0.013, -0.04], [0.03, -0.037], [0.03, -0.032], [0.015, -0.027], [0.012, 0.0],
        [0.015, 0.027], [0.03, 0.032], [0.03, 0.037], [0.013, 0.04], [0.013, DROP], [0.007, DROP], [0.007, 0.07], [0.0, 0.07],
    ];
    turn(&mut k.mid, c, Z, &hub, steps(12, k.d).max(6), 0.0, false);
    // The spokes: to the two flanges in turn, in leading and trailing
    // pairs, a nipple where each meets the rim.
    let ra = rr - 0.011 * ks;
    for i in 0..spokes {
        let a = i as f32 / spokes as f32 * sh::TAU;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lead = if (i / 2) % 2 == 0 { 0.55 } else { -0.55 };
        let at_hub = add(c, add(mul(spin(a + lead), 0.027), mul(Z, side * 0.0345)));
        let at_rim = add(c, add(mul(spin(a), ra), mul(Z, side * 0.003)));
        pipe(&mut k.lit, &[at_hub, at_rim], &|_| [0.0019, 0.0019], 4, Z, Shade::Flat, false);
        let back = unit(sub(at_hub, at_rim));
        pipe(&mut k.mid, &[add(at_rim, mul(back, 0.014)), sub(at_rim, mul(back, 0.004))], &|_| [0.0036, 0.0036], 5, Z, Shade::Flat, false);
    }
    // On each end of the hub: an eight-pointed star, a boss and a light.
    for s in [-1.0f32, 1.0] {
        let out = mul(Z, s);
        plate(&mut k.mid, add(c, mul(out, 0.07)), [X, UP, out], &b::star(8, 0.064 * ks, 0.4), [0.0, 0.005]);
        turn(&mut k.lit, add(c, mul(out, 0.075)), out, &[[0.031, 0.0], [0.031, 0.004], [0.025, 0.008], [0.0, 0.008]], steps(12, k.d).max(6), 0.0, false);
        gem(k, add(c, mul(out, 0.083)), [X, UP, out], 0.017);
    }
}

/// A mudguard over the wheel at `c`, from `span[0]` round to `span[1]`
/// (radians from forwards, over the top), with its crest at `crest`.
fn mudguard(k: &mut Kit, g: &Plan, c: V3, span: P2, crest: f32, seed: u32, id: u32) {
    let r = g.r;
    let rc = r + 0.02;
    let n = steps(40, k.d).max(8);
    let ang = |i: u32| span[0] + (span[1] - span[0]) * i as f32 / n as f32;
    let cen: Vec<V3> = (0..=n).map(|i| add(c, mul(spin(ang(i)), rc))).collect();
    // The shell: a shallow channel, its outside and its inside.
    let outer: [P2; 6] = [[-0.02, -0.037], [0.004, -0.037], [0.012, -0.027], [0.012, 0.027], [0.004, 0.037], [-0.02, 0.037]];
    let inner: [P2; 6] = [[-0.02, -0.033], [0.002, -0.033], [0.008, -0.025], [0.008, 0.025], [0.002, 0.033], [-0.02, 0.033]];
    let shell = |sec: &[P2; 6]| -> Vec<Vec<V3>> { (0..=n).map(|i| sec.iter().map(|p| add(c, add(mul(spin(ang(i)), rc + p[0]), mul(Z, p[1])))).collect()).collect() };
    let (so, si) = (shell(&outer), shell(&inner));
    skin(&mut k.mid, &so, &|i, _| cen[i], [false, false], Shade::Bands, false);
    skin(&mut k.dark, &si, &|i, _| cen[i], [false, false], Shade::Bands, true);
    // Its two ends closed, a rolled bead along each edge and a ridge
    // along its back.
    for (row, e) in [(0usize, span[0]), (n as usize, span[1])] {
        let lip: Vec<V3> = so[row].iter().chain(si[row].iter().rev()).copied().collect();
        let toward = mul([-e.sin(), e.cos(), 0.0], if row == 0 { 1.0 } else { -1.0 });
        face(&mut k.mid, &lip[..6], add(mean(&lip), toward));
        strip(&mut k.lit, &so[row], toward, 0.006, [-0.006, 0.0], false);
    }
    for z in [-0.035f32, 0.035] {
        let bead: Vec<V3> = (0..=n).map(|i| add(c, add(mul(spin(ang(i)), rc - 0.02), mul(Z, z)))).collect();
        rod(&mut k.lit, &bead, 0.0036, 5);
    }
    let ridge: Vec<V3> = (0..=n).map(|i| add(c, mul(spin(ang(i)), rc + 0.0125))).collect();
    pipe(&mut k.lit, &ridge, &|_| [0.0032, 0.0045], 4, Z, Shade::Bands, true);
    // Engraved scrolls on its two sides: pale S-strokes, a few of them
    // dark.
    let count = (26.0 * k.d * (span[1] - span[0]) / 3.0) as u32;
    for s in [-1.0f32, 1.0] {
        let out = mul(Z, s);
        for q in 0..count {
            let rn = |ch: u32, a: f32, e: f32| sh::range(seed ^ 0x3c6e, id * 8192 + q + if s > 0.0 { 4096 } else { 0 }, ch, a, e);
            let a0 = span[0] + (span[1] - span[0]) * (q as f32 + 0.2 + rn(1, 0.0, 0.5)) / count as f32;
            let (reach, flip) = (rn(2, 0.05, 0.085), if q % 2 == 0 { 1.0 } else { -1.0 });
            let pts: Vec<V3> = (0..=6).map(|i| {
                let t = i as f32 / 6.0;
                let rise = 0.5 + 0.5 * flip * (t * sh::PI - sh::PI * 0.5).sin();
                add(c, add(mul(spin(a0 + reach * t), r + 0.004 + 0.016 * rise), mul(out, 0.037 + LIFT)))
            }).collect();
            let wide = rn(3, 0.0028, 0.0045);
            let into = if rn(4, 0.0, 1.0) < 0.72 { &mut k.rub } else { &mut k.ink };
            ribbon(into, &pts, &[out; 7], &|t| wide * (t * sh::PI).sin().max(0.0).sqrt());
        }
    }
    // The crest: a four-sided tabernacle with a spire, a lancet light on
    // each face and a spike before and behind it.
    let (er, et) = (spin(crest), [-crest.sin(), crest.cos(), 0.0]);
    let foot = add(c, mul(er, rc + 0.011));
    let tower: [P2; 9] = [[0.031, -0.003], [0.031, 0.006], [0.0235, 0.012], [0.0235, 0.046], [0.029, 0.05], [0.029, 0.056], [0.015, 0.068], [0.008, 0.09], [0.0, 0.15]];
    turn(&mut k.mid, foot, er, &tower, 4, sh::PI * 0.25, true);
    let flat = 0.0235 * std::f32::consts::FRAC_1_SQRT_2;
    for (across, out) in [(et, Z), (mul(et, -1.0), mul(Z, -1.0)), (Z, mul(et, -1.0)), (mul(Z, -1.0), et)] {
        lancet(k, add(foot, add(mul(er, 0.016), mul(out, flat))), [across, er, out], 0.017, 0.014);
    }
    for side in [-1.0f32, 1.0] {
        let a = crest + side * 0.052 / rc;
        spike(&mut k.mid, add(c, mul(spin(a), rc + 0.011)), unit(add(spin(a), mul(et, side * 0.25))), 0.06);
    }
    // Each end: a spike carrying on round, a diamond boss with a light on
    // either side, and a wire stay to the axle on either side.
    for (e, way) in [(span[0], -1.0f32), (span[1], 1.0)] {
        let te = mul([-e.sin(), e.cos(), 0.0], way);
        spike(&mut k.mid, add(c, mul(spin(e), rc - 0.004)), unit(add(te, mul(spin(e), 0.22))), 0.075);
        let ea = e - way * 0.075;
        let (er, et) = (spin(ea), [-ea.sin(), ea.cos(), 0.0]);
        for s in [-1.0f32, 1.0] {
            let out = mul(Z, s);
            let o = add(c, add(mul(er, r + 0.004), mul(out, 0.037)));
            plate(&mut k.lit, o, [et, er, out], &[[0.0, 0.03], [0.019, 0.0], [0.0, -0.022], [-0.019, 0.0]], [0.0, 0.004]);
            gem(k, add(o, mul(out, 0.004)), [et, er, out], 0.008);
            let stay = [add(c, mul(out, DROP + 0.005)), add(c, add(mul(spin(ea + way * 0.06), r + 0.001), mul(out, 0.0385)))];
            rod(&mut k.lit, &stay, 0.003, 5);
        }
    }
}

/// The frame: head tube, the two swept tubes and the tracery between
/// them, seat tube, stays, bottom bracket and finials.
fn frame(k: &mut Kit, g: &Plan, seed: u32) {
    let n = steps(28, k.d).max(8);
    let side = |pts: &[P2]| -> Vec<V3> { pts.iter().map(|p| at(*p, 0.0)).collect() };
    let (upper, lower) = (side(&bez(&g.upper, n)), side(&bez(&g.lower, n)));
    let (ru, rl, rs) = (0.0165f32, 0.018f32, 0.0165f32);
    rod(&mut k.mid, &upper, ru, steps(10, k.d).max(6));
    rod(&mut k.mid, &lower, rl, steps(10, k.d).max(6));
    rubbed(k, &upper, &|_| ru, seed, 1);
    rubbed(k, &lower, &|_| rl, seed, 2);
    // The seat tube, its collar and the seat post in it.
    let seat: Vec<V3> = (0..=8).map(|i| at(mix2(g.bb, g.st, i as f32 / 8.0), 0.0)).collect();
    rod(&mut k.mid, &seat, rs, steps(10, k.d).max(6));
    rubbed(k, &seat, &|_| rs, seed, 3);
    let us = at(g.us, 0.0);
    turn(&mut k.lit, at(g.st, 0.0), us, &[[rs, -0.03], [0.0235, -0.026], [0.0235, -0.012], [0.02, -0.008], [0.0235, -0.004], [0.0235, 0.002], [0.013, 0.006]], steps(12, k.d).max(6), 0.0, false);
    rod(&mut k.lit, &[at(g.st, 0.0), at(along(g.st, g.us, 0.1), 0.0)], 0.0125, steps(10, k.d).max(6));
    // Moulded collars where the tubes meet the head tube and the seat
    // tube.
    let ring = |m: &mut MeshBuilder, pts: &[V3], i: usize, r: f32, d: f32| {
        let t = unit(sub(pts[(i + 1).min(pts.len() - 1)], pts[i.saturating_sub(1)]));
        turn(m, pts[i], t, &[[r, -0.009], [r + 0.006, -0.006], [r + 0.006, 0.006], [r, 0.009]], steps(12, d).max(6), 0.0, false);
    };
    let d = k.d;
    ring(&mut k.lit, &upper, 1, ru, d);
    ring(&mut k.lit, &lower, 1, rl, d);
    ring(&mut k.lit, &upper, n as usize - 1, ru, d);
    // The bottom bracket's shell and the lug the seat stays spring from.
    let shell: [P2; 8] = [[0.0, -0.047], [0.021, -0.047], [0.021, -0.041], [0.031, -0.039], [0.031, 0.039], [0.021, 0.041], [0.021, 0.047], [0.0, 0.047]];
    turn(&mut k.mid, at(g.bb, 0.0), Z, &shell, steps(12, k.d).max(6), 0.0, false);
    turn(&mut k.mid, at(g.sc, 0.0), Z, &[[0.0, -0.05], [0.008, -0.047], [0.011, -0.042], [0.007, -0.039], [0.013, -0.036], [0.013, 0.036], [0.007, 0.039], [0.011, 0.042], [0.008, 0.047], [0.0, 0.05]], steps(10, k.d).max(6), 0.0, false);
    // The stays, a pair to either side of the wheel, and the dropouts
    // they meet in.
    let stay = bez(&g.stay, steps(18, k.d).max(6));
    for s in [-1.0f32, 1.0] {
        let m = stay.len() - 1;
        let seat_stay: Vec<V3> = stay.iter().enumerate().map(|(i, p)| {
            let t = i as f32 / m as f32;
            at(*p, s * (0.034 + (DROP - 0.034) * (1.0 - (1.0 - t).powi(4))))
        }).collect();
        pipe(&mut k.mid, &seat_stay, &|t| [0.0095 - 0.0025 * t, 0.0095 - 0.0025 * t], steps(8, k.d).max(5), Z, Shade::Smooth, true);
        rubbed(k, &seat_stay, &|t| 0.0095 - 0.0025 * t, seed, if s > 0.0 { 4 } else { 5 });
        let chain_stay: Vec<V3> = (0..=6).map(|i| {
            let t = i as f32 / 6.0;
            at(mix2([g.bb[0] - 0.02, g.bb[1]], g.ar, t), s * (0.04 + (DROP - 0.04) * t))
        }).collect();
        pipe(&mut k.mid, &chain_stay, &|t| [0.011 - 0.003 * t, 0.011 - 0.003 * t], steps(8, k.d).max(5), Z, Shade::Smooth, true);
        let out = mul(Z, s);
        plate(&mut k.lit, at(g.ar, s * (DROP - 0.004)), [X, UP, out], &[[0.03, 0.0], [0.0, 0.026], [-0.034, 0.0], [0.0, -0.024]], [0.0, 0.008]);
    }
    // The head tube: eight-sided, a moulded collar at its foot and top, a
    // lancet light on each of its five forward faces.
    let (u, fwd) = (at(g.u, 0.0), at(g.n, 0.0));
    let (hb, hr) = (at(g.hb, 0.0), 0.027f32);
    turn(&mut k.mid, hb, u, &[[hr, 0.0], [hr, g.hl]], 8, sh::PI / 8.0, true);
    let round = steps(14, k.d).max(8);
    turn(&mut k.lit, hb, u, &[[0.02, -0.006], [0.034, -0.004], [0.034, 0.006], [0.029, 0.011], [0.034, 0.015], [0.034, 0.019], [hr, 0.024]], round, 0.0, false);
    turn(&mut k.lit, hb, u, &[[hr, g.hl - 0.024], [0.034, g.hl - 0.019], [0.034, g.hl - 0.015], [0.029, g.hl - 0.011], [0.034, g.hl - 0.006], [0.034, g.hl + 0.004], [0.02, g.hl + 0.006]], round, 0.0, false);
    let (e1, e2) = basis(u);
    let front = if dot(e1, fwd) > 0.0 { 1.0 } else { -1.0 };
    for q in -2i32..=2 {
        let a = q as f32 * sh::PI * 0.25;
        let out = add(mul(e1, front * a.cos()), mul(e2, a.sin()));
        let o = add(hb, add(mul(u, 0.034), mul(out, hr * (sh::PI / 8.0).cos())));
        let (w, h) = (0.0125, (g.hl - 0.068 - 0.014).max(0.02));
        lancet(k, o, [cross(u, out), u, out], w, h);
        // Its mullion.
        strip(&mut k.mid, &[add(o, mul(out, 0.0025)), add(o, add(mul(u, h + 0.004), mul(out, 0.0025)))], out, 0.0022, [0.0, 0.002], false);
    }
    // The tracery between the two tubes. First the gusset behind the
    // head tube: two foiled rings, the nearer one the larger.
    let plane = |pts: &[P2]| -> Vec<V3> { pts.iter().map(|p| at(*p, 0.0)).collect() };
    let thick = [-0.006f32, 0.006];
    let foiled = |k: &mut Kit, c: P2, r: f32, turn_by: f32| {
        let m = steps(22, k.d).max(8);
        let circle: Vec<P2> = arc(c, r, 0.0, sh::TAU, m).into_iter().take(m as usize).collect();
        strip(&mut k.mid, &plane(&circle), Z, 0.009, thick, true);
        let foil: Vec<P2> = quatrefoil([0.0, 0.0], r - 0.003, steps(7, k.d)).iter().map(|p| {
            let (cs, sn) = (turn_by.cos(), turn_by.sin());
            [c[0] + p[0] * cs - p[1] * sn, c[1] + p[0] * sn + p[1] * cs]
        }).collect();
        strip(&mut k.lit, &plane(&foil), Z, 0.0055, [-0.0045, 0.0045], true);
    };
    let gap = |t: f32| dist2(bez_at(&g.upper, t), bez_at(&g.lower, t));
    let r1 = 0.5 * (gap(0.1) - ru - rl) + 0.004;
    foiled(k, g.between(0.1, 0.5), r1, 0.4);
    let r2 = (0.5 * (gap(0.27) - ru - rl) + 0.004).min(0.036);
    foiled(k, g.between(0.27, 0.42), r2, 0.1);
    // A drop hanging under the gusset.
    let under = bez_at(&g.lower, 0.2);
    spike(&mut k.mid, at([under[0] + 0.004, under[1] - rl + 0.003], 0.0), [0.25, -0.97, 0.0], 0.045);
    // Then the arcade: cusped pointed arches standing on the lower tube,
    // their points in the upper one.
    let bays = 7u32;
    let (t0, t1) = (0.36f32, 0.965f32);
    let dt = (t1 - t0) / bays as f32;
    let (curve, rise) = pointed(1.0, 1.0, steps(8, k.d).max(4));
    for i in 0..bays {
        let tm = t0 + (i as f32 + 0.5) * dt;
        let map = |p: P2| g.between(tm + p[0] * dt, 0.09 + p[1] / rise * 0.82);
        let pts: Vec<P2> = curve.iter().map(|p| map(*p)).collect();
        strip(&mut k.mid, &plane(&pts), Z, 0.0085, thick, false);
        // A cusp on each haunch: two foils meeting in a point.
        for sx in [-1.0f32, 1.0] {
            let on_arch = |deg: f32| -> P2 { [sx * (deg.to_radians().cos() - 0.5), deg.to_radians().sin()] };
            let (a, tip, e) = (on_arch(47.0), [sx * 0.2, rise * 0.4], on_arch(6.0));
            let (c1, c2) = ([sx * 0.37, rise * 0.65], [sx * 0.41, rise * 0.22]);
            let m = steps(5, k.d).max(3);
            let curve2 = |p0: P2, c: P2, p1: P2, skip: u32| -> Vec<P2> {
                (skip..=m).map(|q| {
                    let t = q as f32 / m as f32;
                    let s = 1.0 - t;
                    [s * s * p0[0] + 2.0 * s * t * c[0] + t * t * p1[0], s * s * p0[1] + 2.0 * s * t * c[1] + t * t * p1[1]]
                }).collect()
            };
            let mut foil = curve2(a, c1, tip, 0);
            foil.extend(curve2(tip, c2, e, 1));
            let pts: Vec<P2> = foil.iter().map(|p| map(*p)).collect();
            bar(&mut k.lit, &plane(&pts), Z, &|t| 0.0068 - 0.0036 * (1.0 - (2.0 * t - 1.0).abs()), [-0.0045, 0.0045], false);
        }
        // A small ring in each spandrel between two arches.
        if i + 1 < bays {
            let c = g.between(tm + 0.5 * dt, 0.74);
            let m = steps(12, k.d).max(6);
            let eye: Vec<P2> = arc(c, 0.0105, 0.0, sh::TAU, m).into_iter().take(m as usize).collect();
            strip(&mut k.lit, &plane(&eye), Z, 0.004, [-0.004, 0.004], true);
        }
    }
    // Behind the seat tube: a foiled ring and a cusped brace between it
    // and the stays.
    let stay_at = |t: f32| bez_at(&g.stay, t);
    let (q1, q2) = (along(g.sc, g.us, -0.26 * g.f), stay_at(0.3));
    let r3 = (0.5 * (dist2(q1, q2) - rs - 0.009) + 0.003).clamp(0.012, 0.05);
    foiled(k, mix2(q1, q2, 0.5), r3, 0.6);
    let (b0, b1) = (along(g.sc, g.us, -0.56 * g.f), stay_at(0.56));
    let knee = mix2(mix2(b0, b1, 0.5), mix2(q1, q2, 0.5), 0.55);
    let brace: Vec<P2> = (0..=10).map(|i| {
        let t = i as f32 / 10.0;
        let s = 1.0 - t;
        [s * s * b0[0] + 2.0 * s * t * knee[0] + t * t * b1[0], s * s * b0[1] + 2.0 * s * t * knee[1] + t * t * b1[1]]
    }).collect();
    strip(&mut k.mid, &plane(&brace), Z, 0.0085, thick, false);
    let tip = mix2(brace[5], mix2(b0, b1, 0.5), 0.6);
    bar(&mut k.lit, &plane(&[brace[4], tip, brace[6]]), Z, &|t| 0.003 + 0.004 * (1.0 - (2.0 * t - 1.0).abs()), [-0.0045, 0.0045], false);
    // Finials: a spike on the upper tube behind the head tube and one
    // where it comes into the seat tube.
    for t in [0.14f32, 0.9] {
        let p = bez_at(&g.upper, t);
        spike(&mut k.mid, at([p[0], p[1] + ru - 0.004], 0.0), UP, 0.085);
    }
}

/// The saddle on its post: a shaped leather top with rivets and embossed
/// lines over two coil springs and wire rails.
fn saddle(k: &mut Kit, g: &Plan) {
    let top = along(g.st, g.us, 0.1);
    let (x0, x1, y0) = (top[0] - 0.165, top[0] + 0.15, top[1] + 0.06);
    // Its half-width, its crown's height and its skirt's depth along it
    // (0 at the back, 1 at the nose).
    let wide = |s: f32| -> f32 {
        let body = 0.113 + (0.029 - 0.113) * ((s - 0.18) / 0.62).clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * ((s - 0.18) / 0.62).clamp(0.0, 1.0));
        let back = if s < 0.14 { (1.0 - (1.0 - s / 0.14).powi(2)).max(0.0).sqrt() } else { 1.0 };
        let nose = if s > 0.93 { (1.0 - ((s - 0.93) / 0.07).powi(2)).max(0.0).sqrt() } else { 1.0 };
        (body * back * nose).max(0.004)
    };
    let high = |s: f32| 0.03 + 0.016 * (1.0 - s).powi(2) + 0.006 * s * s;
    let deep = |s: f32| 0.034 * (1.0 - 0.45 * s);
    let surf = |s: f32, a: f32| -> V3 {
        let (cs, sn) = (a.cos(), a.sin());
        let y = if sn >= 0.0 { high(s) * sn.powf(0.6) } else { -deep(s) * (-sn).powf(0.4) };
        [x0 + (x1 - x0) * s, y0 + y, wide(s) * cs * if sn >= 0.0 { 1.0 } else { 0.9 }]
    };
    let (ns, na) = (steps(22, k.d).max(8), steps(16, k.d).max(8));
    let rows: Vec<Vec<V3>> = (0..=ns).map(|i| (0..na).map(|j| surf(i as f32 / ns as f32, j as f32 / na as f32 * sh::TAU)).collect()).collect();
    let cen = |i: usize| -> V3 { [x0 + (x1 - x0) * i as f32 / ns as f32, y0, 0.0] };
    skin(&mut k.leather, &rows, &|i, _| cen(i), [false, true], Shade::Smooth, false);
    face(&mut k.leather, &rows[0], add(cen(0), X));
    face(&mut k.leather, &rows[ns as usize], sub(cen(ns as usize), X));
    // Embossed lines along its top to either side, and rivets round its
    // back and on its nose.
    for a in [0.95f32, sh::PI - 0.95] {
        for (from, to) in [(0.1f32, 0.44f32), (0.5, 0.84)] {
            let pts: Vec<V3> = (0..=8).map(|i| surf(from + (to - from) * i as f32 / 8.0, a)).collect();
            let nrm: Vec<V3> = pts.iter().map(|p| unit(sub(*p, [p[0], y0 - 0.02, 0.0]))).collect();
            let lifted: Vec<V3> = pts.iter().zip(&nrm).map(|(p, n)| add(*p, mul(*n, LIFT))).collect();
            ribbon(&mut k.rub, &lifted, &nrm, &|t| 0.005 * (t * sh::PI).sin().max(0.0).sqrt());
        }
    }
    for (s, a) in [(0.05f32, 0.0f32), (0.05, sh::PI), (0.16, -0.12), (0.16, sh::PI + 0.12), (0.34, -0.12), (0.34, sh::PI + 0.12), (0.9, -0.1), (0.9, sh::PI + 0.1)] {
        let p = surf(s, a - if a > 1.0 { -0.22 } else { 0.22 });
        stud(&mut k.lit, p, unit(sub(p, [p[0], y0 - 0.01, 0.0])), 0.0062);
    }
    // Two coil springs under its back, a cross bar under them, two rails
    // forward to the nose and the clamp on the post.
    let sx = x0 + 0.04;
    let (lo, hi) = (y0 - 0.068, y0 - 0.02);
    for z in [-0.062f32, 0.062] {
        let m = steps(44, k.d).max(16);
        let coil: Vec<V3> = (0..=m).map(|i| {
            let t = i as f32 / m as f32;
            let a = t * 4.5 * sh::TAU;
            [sx + 0.0155 * a.cos(), lo + (hi - lo) * t, z + 0.0155 * a.sin()]
        }).collect();
        rod(&mut k.lit, &coil, 0.0036, 5);
        let rail = spline(&[[sx, lo, z], [top[0] - 0.03, top[1] + 0.004, z * 0.4], [top[0] + 0.04, top[1] + 0.006, z * 0.36], [x1 - 0.03, y0 - 0.012, z * 0.16]], 5);
        rod(&mut k.mid, &rail, 0.004, 5);
    }
    rod(&mut k.mid, &[[sx, lo, -0.078], [sx, lo, 0.078]], 0.0045, 6);
    turn(&mut k.mid, at([top[0] + 0.004, top[1] + 0.004], 0.0), Z, &[[0.0, -0.03], [0.012, -0.03], [0.017, -0.024], [0.017, 0.024], [0.012, 0.03], [0.0, 0.03]], steps(10, k.d).max(6), 0.0, false);
}

/// The chain's path: round the chainwheel at `o1` and the sprocket at
/// `o2`, a closed line of points about `step` apart.
fn chain_path(o1: P2, r1: f32, o2: P2, r2: f32, step: f32) -> Vec<P2> {
    let d = dist2(o1, o2).max(r1 + r2 + 1e-3);
    let psi = (o2[1] - o1[1]).atan2(o2[0] - o1[0]);
    let beta = ((r1 - r2) / d).clamp(-1.0, 1.0).acos();
    let on = |o: P2, r: f32, a: f32| [o[0] + r * a.cos(), o[1] + r * a.sin()];
    let mut out = Vec::new();
    let line = |a: P2, c: P2, out: &mut Vec<P2>| {
        let m = (dist2(a, c) / step).ceil().max(1.0) as u32;
        for i in 0..m {
            out.push(mix2(a, c, i as f32 / m as f32));
        }
    };
    let round = |o: P2, r: f32, a0: f32, sweep: f32, out: &mut Vec<P2>| {
        let m = (r * sweep.abs() / step).ceil().max(1.0) as u32;
        for i in 0..m {
            out.push(on(o, r, a0 + sweep * i as f32 / m as f32));
        }
    };
    line(on(o1, r1, psi + beta), on(o2, r2, psi + beta), &mut out);
    round(o2, r2, psi + beta, -2.0 * beta, &mut out);
    line(on(o2, r2, psi - beta), on(o1, r1, psi - beta), &mut out);
    round(o1, r1, psi - beta, -(sh::TAU - 2.0 * beta), &mut out);
    out
}

/// The drive: chainwheel, cranks, pedals, chain, sprocket and chain guard.
fn drive(k: &mut Kit, g: &Plan) {
    let (bb, ar) = (g.bb, g.ar);
    let zc = CHAIN_Z;
    // The chainwheel: a toothed ring pierced like a rose window, six
    // rings round a boss.
    let teeth = b::gear(36, 0.1, 0.007);
    let inner: Vec<P2> = teeth.iter().map(|p| {
        let l = (p[0] * p[0] + p[1] * p[1]).sqrt().max(1e-6);
        [p[0] / l * 0.083, p[1] / l * 0.083]
    }).collect();
    annulus(&mut k.lit, at(bb, zc), [X, UP, Z], &teeth, &inner, [-0.0028, 0.0028]);
    let plane = |pts: &[P2], z: f32| -> Vec<V3> { pts.iter().map(|p| at(*p, z)).collect() };
    for i in 0..6 {
        let a = i as f32 / 6.0 * sh::TAU + 0.26;
        let c = [bb[0] + 0.0553 * a.cos(), bb[1] + 0.0553 * a.sin()];
        let m = steps(16, k.d).max(8);
        let ring: Vec<P2> = arc(c, 0.0262, 0.0, sh::TAU, m).into_iter().take(m as usize).collect();
        strip(&mut k.mid, &plane(&ring, zc), Z, 0.0062, [-0.004, 0.004], true);
    }
    turn(&mut k.lit, at(bb, 0.0), Z, &[[0.03, zc - 0.006], [0.03, zc + 0.006], [0.022, zc + 0.012], [0.022, zc + 0.024], [0.012, zc + 0.038], [0.0, zc + 0.038]], steps(12, k.d).max(6), 0.0, false);
    turn(&mut k.lit, at(bb, 0.0), mul(Z, -1.0), &[[0.022, 0.047], [0.022, 0.07], [0.012, 0.088], [0.0, 0.088]], steps(12, k.d).max(6), 0.0, false);
    // The cranks, tapering to the pedals, the chain side's down and
    // forwards; and the pedals, level: a dark block in an iron frame with
    // a small arcade on each long face.
    let ca = (-62.0f32).to_radians();
    for s in [1.0f32, -1.0] {
        let dir = [s * ca.cos(), s * ca.sin()];
        let pa = along(bb, dir, CRANK);
        let (z0, z1) = (s * (zc + 0.02), s * (zc + 0.032));
        let out = mul(Z, s);
        bar(&mut k.mid, &plane(&[bb, pa], 0.0), out, &|t| 0.034 - 0.012 * t, [z0.abs(), z1.abs()], false);
        turn(&mut k.lit, at(pa, 0.0), out, &[[0.015, z0.abs() - 0.002], [0.015, z1.abs() + 0.003], [0.008, z1.abs() + 0.006], [0.0, z1.abs() + 0.006]], steps(10, k.d).max(6), 0.0, false);
        let (zp, half) = (z1.abs() + 0.05, 0.036f32);
        rod(&mut k.mid, &[at(pa, z1), at(pa, s * (zp + half))], 0.0055, 6);
        let c = at(pa, s * zp);
        geo::merge(&mut k.rubber.mesh, &b::cbox([0.088, 0.02, 2.0 * half - 0.01], c));
        for z in [-half, half] {
            geo::merge(&mut k.mid.mesh, &b::cbox([0.1, 0.028, 0.007], add(c, [0.0, 0.0, z])));
        }
        for x in [-0.047f32, 0.047] {
            geo::merge(&mut k.mid.mesh, &b::cbox([0.007, 0.028, 2.0 * half + 0.007], add(c, [x, 0.0, 0.0])));
        }
        // The arcades, on the two long faces.
        let (curve, _) = pointed(0.022, 1.0, steps(4, k.d).max(3));
        for z in [-half - 0.0035, half + 0.0035] {
            let face_out = mul(Z, z.signum());
            for q in -1i32..=1 {
                let pts: Vec<V3> = curve.iter().map(|p| add(c, [q as f32 * 0.028 + p[0], p[1] - 0.011, z])).collect();
                strip(&mut k.lit, &pts, face_out, 0.0035, [0.0, 0.002], false);
            }
        }
    }
    // The sprocket and the chain: separate links, the wide and the narrow
    // in turn.
    let cog = b::gear(16, 0.038, 0.006);
    let hole: Vec<P2> = cog.iter().map(|p| {
        let l = (p[0] * p[0] + p[1] * p[1]).sqrt().max(1e-6);
        [p[0] / l * 0.02, p[1] / l * 0.02]
    }).collect();
    annulus(&mut k.lit, at(ar, zc), [X, UP, Z], &cog, &hole, [-0.0025, 0.0025]);
    let pitch = 0.0127f32;
    let path = chain_path(bb, 0.0975, ar, 0.0355, pitch);
    let m = path.len();
    for i in 0..m {
        let (p, q) = (path[i], path[(i + 1) % m]);
        let (a, c) = (mix2(p, q, 0.06), mix2(p, q, 0.94));
        if i % 2 == 0 {
            strip(&mut k.mid, &[at(a, 0.0), at(c, 0.0)], Z, 0.0085, [zc - 0.0048, zc + 0.0048], false);
        } else {
            strip(&mut k.lit, &[at(a, 0.0), at(c, 0.0)], Z, 0.0062, [zc - 0.0026, zc + 0.0026], false);
        }
    }
    // The chain guard: a plate over the chain's upper run with a moulded
    // rim, a blind arcade, a diamond boss with a light, a barbed tail and
    // a ring round the chainwheel.
    let zg = zc + 0.011;
    let aim = [ar[0], ar[1] + 0.02];
    let run = dist2(bb, aim);
    let e = [(aim[0] - bb[0]) / run, (aim[1] - bb[1]) / run];
    let f = [e[1], -e[0]];
    let f = if f[1] < 0.0 { [-f[0], -f[1]] } else { f };
    let loc = |a: f32, c: f32| -> P2 { [bb[0] + e[0] * a + f[0] * c, bb[1] + e[1] * a + f[1] * c] };
    let (rg, la) = (0.119f32, run - 0.074);
    let body: [P2; 5] = [loc(0.02, rg - 0.003), loc(la, 0.05), loc(la + 0.034, 0.018), loc(la, -0.012), loc(rg * 0.9, 0.012)];
    plate(&mut k.dark, at([0.0, 0.0], zg), [X, UP, Z], &body, [0.0, 0.003]);
    strip(&mut k.lit, &plane(&body, zg + 0.003), Z, 0.009, [0.0, 0.006], true);
    let mr = steps(40, k.d).max(16);
    let ring: Vec<P2> = arc(bb, rg - 0.007, 0.0, sh::TAU, mr).into_iter().take(mr as usize).collect();
    strip(&mut k.lit, &plane(&ring, zg), Z, 0.014, [0.0, 0.009], true);
    let inner_ring: Vec<P2> = arc(bb, rg - 0.02, 0.0, sh::TAU, mr).into_iter().take(mr as usize).collect();
    strip(&mut k.mid, &plane(&inner_ring, zg), Z, 0.006, [0.001, 0.006], true);
    let low = |a: f32| 0.012 + (-0.012 - 0.012) * ((a - rg * 0.9) / (la - rg * 0.9)).clamp(0.0, 1.0);
    let high = |a: f32| (rg - 0.003) + (0.05 - (rg - 0.003)) * ((a - 0.02) / (la - 0.02)).clamp(0.0, 1.0);
    let (a0, a1, bays) = (rg + 0.014, la - 0.01, 5u32);
    let wide = (a1 - a0) / bays as f32;
    let (curve, rise) = pointed(1.0, 1.0, steps(6, k.d).max(3));
    for i in 0..bays {
        let am = a0 + (i as f32 + 0.5) * wide;
        let (lo, hi) = (low(am) + 0.008, high(am) - 0.012);
        if i == bays / 2 {
            // The boss: a diamond with a light in it.
            let (o, h) = (loc(am, (lo + hi) * 0.5), (hi - lo) * 0.56);
            let frame_ax = [at(e, 0.0), at(f, 0.0), Z];
            plate(&mut k.mid, at(o, zg + 0.003), frame_ax, &[[0.0, h], [wide * 0.5, 0.0], [0.0, -h], [-wide * 0.5, 0.0]], [0.0, 0.005]);
            gem(k, at(o, zg + 0.008), frame_ax, (h * 0.55).min(wide * 0.3));
            continue;
        }
        let pts: Vec<P2> = curve.iter().map(|p| loc(am + p[0] * wide * 0.86, lo + p[1] / rise * (hi - lo) * 0.92)).collect();
        strip(&mut k.lit, &plane(&pts, zg + 0.003), Z, 0.007, [0.0, 0.005], false);
        for sx in [-1.0f32, 1.0] {
            let map = |p: P2| loc(am + p[0] * wide * 0.86, lo + p[1] / rise * (hi - lo) * 0.92);
            bar(&mut k.lit, &plane(&[map([sx * 0.36, rise * 0.55]), map([sx * 0.12, rise * 0.34])], zg + 0.003), Z, &|t| 0.005 * (1.0 - 0.7 * t), [0.0, 0.0035], false);
        }
    }
    spike(&mut k.mid, at(loc(la + 0.026, 0.018), zg + 0.004), at(e, 0.0), 0.045);
}

/// The front assembly, straight ahead: fork, wheel, mudguard, stem, the
/// boss on it, the bar with its grips and brake levers.
fn front(k: &mut Kit, g: &Plan, spokes: u32, seed: u32) {
    let (u, fwd) = (at(g.u, 0.0), at(g.n, 0.0));
    let (crown, af) = (at(g.crown, 0.0), at(g.af, 0.0));
    wheel(k, g, af, spokes);
    mudguard(k, g, af, [0.5, 3.42], 1.36, seed, 2);
    // The steerer between crown and head tube, and the crown: a turned
    // bar across the fork with a knob on each end.
    turn(&mut k.mid, crown, u, &[[0.021, -0.004], [0.021, 0.02]], steps(10, k.d).max(6), 0.0, false);
    let cr: [P2; 13] = [
        [0.0, -0.074], [0.01, -0.07], [0.014, -0.064], [0.009, -0.06], [0.019, -0.056], [0.019, -0.04], [0.027, -0.03], [0.027, 0.03], [0.019, 0.04], [0.019, 0.056], [0.009, 0.06], [0.014, 0.064],
        [0.01, 0.07],
    ];
    turn(&mut k.mid, crown, Z, &cr, 8, sh::PI / 8.0, true);
    turn(&mut k.mid, crown, Z, &[[0.01, 0.07], [0.0, 0.074]], 8, sh::PI / 8.0, true);
    // The blades: diamond in section, tapering, raked forwards to the
    // dropouts.
    for s in [-1.0f32, 1.0] {
        let (a, e) = (add(crown, mul(Z, s * 0.05)), add(af, mul(Z, s * DROP)));
        let c1 = add(a, mul(u, -0.2 * (g.r / WHEEL)));
        let c2 = add(e, mul(u, 0.13 * (g.r / WHEEL)));
        let m = steps(16, k.d).max(6);
        let blade: Vec<V3> = (0..=m).map(|i| {
            let t = i as f32 / m as f32;
            let q = 1.0 - t;
            add(add(mul(a, q * q * q), mul(c1, 3.0 * q * q * t)), add(mul(c2, 3.0 * q * t * t), mul(e, t * t * t)))
        }).collect();
        pipe(&mut k.mid, &blade, &|t| [0.025 - 0.012 * t, 0.013 - 0.005 * t], 4, fwd, Shade::Bands, true);
        rubbed(k, &blade, &|t| 0.014 - 0.006 * t, seed, if s > 0.0 { 8 } else { 9 });
        let out = mul(Z, s);
        plate(&mut k.lit, add(af, mul(out, DROP - 0.004)), [X, UP, out], &[[0.026, 0.0], [0.0, 0.03], [-0.026, 0.0], [0.0, -0.022]], [0.0, 0.008]);
    }
    // The stem: turned rings over the head tube and a post up to the bar.
    let ht = at(g.ht, 0.0);
    let post = dist2(g.ht, g.bar);
    turn(&mut k.lit, ht, u, &[[0.022, 0.006], [0.031, 0.009], [0.031, 0.017], [0.024, 0.021], [0.024, 0.027], [0.029, 0.03], [0.029, 0.036], [0.0155, 0.041]], steps(14, k.d).max(8), 0.0, false);
    turn(&mut k.mid, ht, u, &[[0.0155, 0.041], [0.0155, post]], steps(10, k.d).max(6), 0.0, false);
    // The bar's clamp, and on its front a diamond boss with a light, a
    // spike above and below it and a small one to either side.
    let top = at(g.bar, 0.0);
    turn(&mut k.mid, top, Z, &[[0.0, -0.034], [0.019, -0.034], [0.019, -0.029], [0.0245, -0.025], [0.0245, 0.025], [0.019, 0.029], [0.019, 0.034], [0.0, 0.034]], steps(12, k.d).max(6), 0.0, false);
    let o = add(top, mul(fwd, 0.0235));
    let frame_ax = [mul(Z, -1.0), u, fwd];
    let diamond: [P2; 4] = [[0.0, 0.056], [0.037, 0.0], [0.0, -0.05], [-0.037, 0.0]];
    plate(&mut k.mid, o, frame_ax, &diamond, [0.0, 0.007]);
    let rim: Vec<V3> = diamond.iter().map(|p| add(o, add(mul(frame_ax[0], p[0] * 0.86), mul(u, p[1] * 0.86)))).collect();
    strip(&mut k.lit, &rim, fwd, 0.0055, [0.007, 0.0105], true);
    gem(k, add(o, mul(fwd, 0.007)), frame_ax, 0.0155);
    spike(&mut k.mid, add(top, mul(u, 0.05)), u, 0.07);
    spike(&mut k.mid, add(top, mul(u, -0.044)), mul(u, -1.0), 0.04);
    for s in [-1.0f32, 1.0] {
        spike(&mut k.mid, add(top, add(mul(Z, s * 0.03), mul(u, 0.02))), unit(add(u, mul(Z, s * 0.18))), 0.045);
    }
    // The bar: out from the clamp, up, and swept back to the grips.
    let shape: [[f32; 3]; 8] = [[0.0, 0.0, 0.0], [0.05, 0.0, 0.0], [0.12, 0.012, 0.04], [0.2, 0.01, 0.082], [0.27, -0.012, 0.09], [0.32, -0.05, 0.088], [0.35, -0.1, 0.082], [0.366, -0.152, 0.078]];
    for s in [-1.0f32, 1.0] {
        let pts: Vec<V3> = shape.iter().map(|p| add(top, add(add(mul(Z, s * p[0]), mul(fwd, p[1])), mul(u, p[2])))).collect();
        let path = spline(&pts, steps(6, k.d).max(3));
        let rb = 0.0115f32;
        pipe(&mut k.mid, &path, &|_| [rb, rb], steps(10, k.d).max(6), u, Shade::Smooth, true);
        rubbed(k, &path, &|_| rb, seed, if s > 0.0 { 10 } else { 11 });
        // The grip: the bar's last stretch in rubber, cross-hatched, a
        // collar at its start and a flanged cap on its end.
        let m = path.len();
        let from = m - 1 - 2 * steps(6, k.d).max(3) as usize;
        let grip = &path[from..];
        let rgp = 0.0172f32;
        pipe(&mut k.rubber, grip, &|_| [rgp, rgp], steps(10, k.d).max(6), u, Shade::Smooth, true);
        let (end, back) = (path[m - 1], unit(sub(path[m - 1], path[m - 2])));
        let start_dir = unit(sub(path[from + 1], path[from]));
        turn(&mut k.lit, path[from], start_dir, &[[rb, -0.012], [0.021, -0.009], [0.021, 0.0], [rgp, 0.004]], steps(12, k.d).max(6), 0.0, false);
        turn(&mut k.lit, end, back, &[[rgp, -0.004], [0.0215, -0.001], [0.0215, 0.005], [0.012, 0.01], [0.0, 0.011]], steps(12, k.d).max(6), 0.0, false);
        let gl = grip.len();
        for wind in [-1.0f32, 1.0] {
            for q in 0..5u32 {
                let mut hp = Vec::new();
                let mut hn = Vec::new();
                for (i, p) in grip.iter().enumerate().skip(1).take(gl.saturating_sub(2)) {
                    let t = unit(sub(grip[(i + 1).min(gl - 1)], grip[i - 1]));
                    let e1 = unit(sub(u, mul(t, dot(u, t))));
                    let e2 = cross(t, e1);
                    let a = q as f32 / 5.0 * sh::TAU + wind * i as f32 / (gl - 1) as f32 * sh::TAU * 0.9;
                    let dir = add(mul(e1, a.cos()), mul(e2, a.sin()));
                    hp.push(add(*p, mul(dir, rgp + LIFT * 0.6)));
                    hn.push(dir);
                }
                ribbon(&mut k.tread, &hp, &hn, &|_| 0.0026);
            }
        }
        // The brake lever: a clamp inboard of the grip and a blade
        // curving out under it to a ball.
        let at_clamp = path[from - 1];
        turn(&mut k.lit, at_clamp, start_dir, &[[rb, -0.008], [0.0165, -0.006], [0.0165, 0.006], [rb, 0.008]], steps(10, k.d).max(6), 0.0, false);
        let pivot = add(at_clamp, add(mul(u, -0.02), mul(fwd, 0.014)));
        turn(&mut k.mid, add(pivot, mul(u, 0.012)), mul(u, -1.0), &[[0.008, 0.0], [0.01, 0.006], [0.01, 0.016], [0.006, 0.022], [0.0, 0.022]], 6, 0.0, true);
        let lever = spline(
            &[
                pivot,
                add(pivot, add(mul(start_dir, 0.03), add(mul(u, -0.014), mul(fwd, 0.012)))),
                add(pivot, add(mul(start_dir, 0.07), add(mul(u, -0.026), mul(fwd, 0.014)))),
                add(pivot, add(mul(start_dir, 0.11), add(mul(u, -0.028), mul(fwd, 0.008)))),
                add(pivot, add(mul(start_dir, 0.138), add(mul(u, -0.02), mul(fwd, 0.0)))),
            ],
            steps(4, k.d).max(2),
        );
        pipe(&mut k.lit, &lever, &|t| [0.0062 - 0.002 * t, 0.0045 - 0.001 * t], 6, u, Shade::Smooth, true);
        if let Some(tip) = lever.last() {
            geo::merge(&mut k.lit.mesh, &evani_procedural::craft::ball([0.0068; 3], *tip));
        }
    }
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// The iron in the tone `rgb`: the catalogue's layered concrete surface,
/// aged and tinted to a dark cold grey, so it draws as a matt wash with a
/// soft mottle and a fine grain (the streetlight's iron, column 162, after
/// the concrete road's cast surface, column 150).
fn iron(rgb: V3, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.7, rgb[1] * 0.71, rgb[2] * 0.74])
        .set_colour(2, [rgb[0] * 1.45, rgb[1] * 1.45, rgb[2] * 1.43])
        .number(0, 0.9)
        .number(1, 0.35)
        .number(2, 0.3)
        .number(5, 0.3)
        .number(6, 0.45)
        .number(7, 0.1)
        .number(8, 1.0)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.6)
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let g = Plan::new(v.f("wheel"), v.f("frame").max(0.2));
    let spokes = (v.f("spokes").round() as u32).clamp(6, 40) / 2 * 2;
    let (base_rgb, light) = (v.color("color"), v.color("light"));
    let mut k = Kit { d, ..Kit::default() };
    frame(&mut k, &g, seed);
    wheel(&mut k, &g, at(g.ar, 0.0), spokes);
    mudguard(&mut k, &g, at(g.ar, 0.0), [0.32, 2.97], 1.72, seed, 1);
    drive(&mut k, &g);
    saddle(&mut k, &g);
    // The front assembly is built straight ahead, turned about the
    // steering axis and set back down on the ground (a turned wheel on a
    // leaning axis would otherwise sink or lift a few millimetres).
    let mut f = Kit { d, ..Kit::default() };
    front(&mut f, &g, spokes, seed);
    let (p0, axis) = (at(g.p0, 0.0), at(g.u, 0.0));
    f.turn(p0, axis, v.f("steer").clamp(-60.0, 60.0).to_radians(), [0.0; 3]);
    let low = f.rubber.mesh.vertices.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    if low.is_finite() && low < 1.0 {
        f.turn(p0, axis, 0.0, [0.0, -low, 0.0]);
    }
    k.take(f);
    let glow = presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, light).number(0, 1.4 / 8.0).seed(seed ^ 0x9);
    let mut parts = vec![
        Part::new(done(k.ink), INK).material("stone"),
        Part::surfaced(done(k.dark), iron(tint(base_rgb, TONES[0]), seed ^ 0x4)),
        Part::surfaced(done(k.mid), iron(tint(base_rgb, TONES[1]), seed ^ 0x5)),
        Part::surfaced(done(k.lit), iron(tint(base_rgb, TONES[2]), seed ^ 0x6)),
        Part::new(done(k.rub), tint(base_rgb, RUBBED)).material("stone"),
        Part::surfaced(done(k.rubber), iron(RUBBER, seed ^ 0x7)),
        Part::new(done(k.tread), tint(RUBBER, TREAD)).material("stone"),
        Part::surfaced(done(k.leather), iron(LEATHER, seed ^ 0x8)),
        Part::surfaced(done(k.glass), glow),
    ];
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
        let Some(a) = reg.get("vehicles-bicycles") else { panic!("the asset is not in this build") };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        match a.generate(&v, u64::from(seed), evani_procedural::REALISM) {
            Output::Parts(p) => p,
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

    /// The bicycle stays inside Evani.commons' budget (100,000 triangles
    /// at High) with room to spare, Low draws no more, it stands on the
    /// ground, every part is sound and the painted parts carry their
    /// materials.
    #[test]
    fn the_bicycle_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("vehicles-bicycles: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 20_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), 9, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 6, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= -1e-4), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1].abs() < 1e-3, "its tyres' foot is at {}", lo[1]);
        // A bicycle's size: about two metres long, about a metre to the
        // bar, the bar its widest part.
        assert!(hi[0] - lo[0] > 1.8 && hi[0] - lo[0] < 2.2, "{} long", hi[0] - lo[0]);
        assert!(hi[1] > 1.0 && hi[1] < 1.25, "{} high", hi[1]);
        assert!(hi[2] - lo[2] > 0.5 && hi[2] - lo[2] < 0.9, "{} wide", hi[2] - lo[2]);
    }

    /// The same seed makes the same bicycle; another seed moves only its
    /// pen work, never its shape.
    #[test]
    fn the_seed_moves_the_pen_work_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Parts 1 to 3 are the iron, 5 the rubber, 7 the leather, 8 the
        // lights: the shape.
        for i in [1usize, 2, 3, 5, 6, 7, 8] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        assert_ne!(a[4].mesh, other[4].mesh, "the rubbed strokes did not move");
        assert_eq!(bounds(&a).0[1], bounds(&other).0[1]);
    }

    /// The wheel radius sizes the wheels and moves the frame with them;
    /// the frame size lifts the saddle; the steer turns the front wheel
    /// and leaves the back of the machine alone.
    #[test]
    fn wheel_frame_and_steer_do_what_they_say() {
        let base = made(&[], 1, 1.0);
        let small = made(&[("wheel", 0.28)], 1, 1.0);
        let (lo, _) = bounds(&small);
        assert!(lo[1].abs() < 1e-3, "the small wheels' foot is at {}", lo[1]);
        assert!(bounds(&small).1[0] - lo[0] < bounds(&base).1[0] - bounds(&base).0[0] - 0.15, "the small bicycle is no shorter");
        // The leather is the saddle: a bigger frame carries it higher.
        let top = |p: &[Part]| p[7].mesh.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        let tall = made(&[("frame", 0.6)], 1, 1.0);
        assert!((top(&tall) - top(&base) - 0.1 * SEAT_ANGLE.to_radians().sin()).abs() < 0.01, "the saddle rose {}", top(&tall) - top(&base));
        // Straight ahead the rubber (tyres, grips, pedals) is the same to
        // either side; turned, the front tyre leaves the frame's plane.
        let wide = |p: &[Part]| {
            let z: Vec<f32> = p[5].mesh.vertices.iter().filter(|v| v[0] > 0.3 && v[1] < 0.6).map(|v| v[2]).collect();
            (z.iter().copied().fold(f32::MAX, f32::min), z.iter().copied().fold(f32::MIN, f32::max))
        };
        let (l0, h0) = wide(&made(&[("steer", 0.0)], 1, 1.0));
        assert!((l0 + h0).abs() < 1e-3 && h0 < 0.03, "straight ahead the front tyre spans {l0} to {h0}");
        let (l1, h1) = wide(&made(&[("steer", 20.0)], 1, 1.0));
        assert!(h1 - l1 > 0.15, "turned, the front tyre spans {l1} to {h1}");
        // The rear tyre never moves.
        let rear = |p: &[Part]| p[5].mesh.vertices.iter().filter(|v| v[0] < -0.3 && v[1] < 0.7).map(|v| v[2].abs()).fold(0.0f32, f32::max);
        assert!(rear(&base) < 0.03, "the rear tyre is {} wide", rear(&base));
    }

    /// The lights glow: their part is the glow material in the light's
    /// colour, and there are lights on both wheels' hubs, the chain guard,
    /// the head tube and the mudguards.
    #[test]
    fn the_lights_glow() {
        let parts = made(&[("steer", 0.0)], 1, 1.0);
        let glass = &parts[8];
        assert!(glass.surface.is_some(), "the lights are not painted");
        let near = |x: f32, y: f32, r: f32| glass.mesh.vertices.iter().any(|v| ((v[0] - x).powi(2) + (v[1] - y).powi(2)).sqrt() < r);
        let g = Plan::new(WHEEL, FRAME);
        assert!(near(g.ar[0], g.ar[1], 0.03) && near(g.af[0], g.af[1], 0.03), "no light on a hub");
        assert!(near(g.bar[0], g.bar[1], 0.06), "no light on the stem");
        let head = mix2(g.hb, g.ht, 0.5);
        assert!(near(head[0], head[1], 0.09), "no light on the head tube");
        assert!(glass.mesh.vertices.iter().any(|v| v[1] > g.r * 2.0 + 0.03 && v[0] < g.ar[0] + 0.1), "no light on the rear mudguard's crest");
    }

    /// The shapes the tracery is drawn from: a pointed arch comes to its
    /// point on its middle line, a quatrefoil has four cusps nearer its
    /// middle than its lobes; and the chain is a closed loop of links one
    /// pitch apart.
    #[test]
    fn arches_point_foils_cusp_and_the_chain_closes() {
        let (pts, rise) = pointed(1.0, 1.0, 12);
        assert!((rise - 0.866).abs() < 1e-3, "an equilateral arch rises {rise}");
        assert!(pts[12][0].abs() < 1e-5 && (pts[12][1] - rise).abs() < 1e-5, "its point is at {:?}", pts[12]);
        let foil = quatrefoil([0.0, 0.0], 1.0, 16);
        assert_eq!(foil.len(), 64);
        let far = |p: &P2| (p[0] * p[0] + p[1] * p[1]).sqrt();
        let (near, wide) = (foil.iter().map(far).fold(f32::MAX, f32::min), foil.iter().map(far).fold(0.0, f32::max));
        assert!(near > 0.2 && near < 0.4 && wide > 0.9 && wide <= 1.0, "cusps at {near}, lobes to {wide}");
        let g = Plan::new(WHEEL, FRAME);
        let path = chain_path(g.bb, 0.0975, g.ar, 0.0355, 0.0127);
        assert!(path.len() > 80 && path.len() < 130, "{} links", path.len());
        for i in 0..path.len() {
            let l = dist2(path[i], path[(i + 1) % path.len()]);
            assert!(l > 0.006 && l < 0.0135, "link {i} is {l} long");
        }
    }
}
