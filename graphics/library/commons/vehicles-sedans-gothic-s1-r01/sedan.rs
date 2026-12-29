//! Sedans, Gothic Hand-Drawn (vehicles-sedans; Evani.commons column 184):
//! a tall black four-door saloon of the nineteen-thirties built as a piece
//! of Gothic ironwork, as its reference draws one. Front at +x, the wheels
//! on the ground at y = 0, the car's middle on z = 0.
//!
//! The car is set out first and built second: the two axles, the sill, the
//! belt line, the window heads and the roof's crown, the grille's face, the
//! windshield's foot and the three pillars behind it are solved from the
//! length, the roof height and the wheel radius (`Plan`), and every part
//! runs between those points, so the parts always meet.
//!
//! The hull is one loft of squared cross-sections (superellipses): a long
//! narrow hood with a crowned top, widening at the cowl into the cabin's
//! lower body, rounded off at the tail. On it sit a silvered moulding along
//! the hood's edge and the belt, a ridge down the hood, a frieze of blind
//! pointed arches along the top of the hood's sides and another along the
//! sill, the door shut lines, moulded door panels, handles and hinges.
//! Above the belt the greenhouse is open framing: raked windshield pillars,
//! the door pillars and a broad rear corner pillar, each side window under a
//! four-centred (Tudor) arched head in a silvered frame, the windshield two
//! bar-traceried lights (each two pointed sub-arches on a colonnette with a
//! quatrefoil above them under the main head). Through it the cabin shows:
//! a dashboard, a steering wheel and two benches of pleated rolls.
//!
//! The roof is a domed slab on a deep fascia, with silvered ribs, a cresting
//! of small hanging points under its edge and a tall spire on each corner.
//! The front is a pointed Gothic arch for a grille: a broad silvered
//! surround, two lancets of organ-pipe bars with foils in their heads, a
//! rose of a ring and a quatrefoil under the point, crockets up its arch and
//! a spire on top; to either side a carriage lamp (a turned column, a
//! six-sided lantern of glowing panes under pointed heads, a spired cap
//! with pinnacles), and a smaller one on each rear corner. The bumper is a
//! deep bar with square ends and a diamond plaque bearing a quatrefoil.
//!
//! The wings are separate, as on a car of the period: each a crowned
//! channel with a rolled, silvered lip, swept round its wheel along a
//! smooth curve, the front ones down into the running boards; a crest rib
//! along each, a row of small hanging cusps from the lip over the wheel and
//! a dark quatrefoil boss on the forward slope. The wheels are fat tyres
//! with a chevron tread on dark dished discs, each disc with four raised
//! petals edged in silver round a turned hub cap with a point.
//!
//! The style is in the shapes and the tones: squared and faceted forms the
//! engine's ink outline finds, the paint laid in three near tones of one
//! cold blue-black (recesses, panels) and a neutral silver for every moulding,
//! frame and tracery bar, pale rubbed strokes on the hood, roof, wings and
//! door panels as real, thin geometry, near-black
//! rubber and leather, and lamps of pale ice blue. In a game without the
//! recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The points-first layout and many of the
//! small builders (the flat bar, the turned profile, the pointed arch, the
//! quatrefoil, the pen dashes) follow the Gothic bicycle's (column 163); the
//! hull follows lofting through authored cross-sections; the proportions
//! follow the period's sedans (separate wings joined by running boards, a
//! long hood, a tall cabin); the tracery follows bar tracery (lights under
//! a pointed head, divided by a mullion, foils in the spandrels).

use evani_procedural::build as b;
use evani_procedural::geo::{self, Mesh, MeshBuilder};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the car's length (m), the height of the roof's crown (m)
/// and the tyre's outer radius (m).
pub const LENGTH: f32 = 4.9;
pub const ROOF: f32 = 1.92;
pub const WHEEL: f32 = 0.39;
/// The paint's colour (linear) and the lamps' glow.
pub const COLOR: V3 = [0.058, 0.06, 0.072];
pub const LIGHT: V3 = [0.5, 0.8, 0.96];
/// The ink of pen strokes, the tyres' rubber and the benches' leather.
const INK: V3 = [0.008, 0.009, 0.014];
const RUBBER: V3 = [0.03, 0.032, 0.04];
const LEATHER: V3 = [0.042, 0.044, 0.056];
/// The paint's tones over its colour (recesses, panels), the silver of the
/// mouldings and tracery, the pale rubbed strokes and the tread's ribs over
/// the rubber.
const TONES: [f32; 2] = [0.55, 1.0];
const SILVER: V3 = [0.27, 0.27, 0.28];
const RUBBED: f32 = 6.5;
const TREAD: f32 = 1.9;
/// How far a pen stroke stands off its surface (m).
const LIFT: f32 = 0.003;
/// How square the hull's cross-section is (a superellipse's power).
const HULL_N: f32 = 7.0;
const X: V3 = [1.0, 0.0, 0.0];
const UP: V3 = [0.0, 1.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];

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

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn mean(pts: &[V3]) -> V3 {
    let n = pts.len().max(1) as f32;
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n)
}

fn lerp(a: f32, c: f32, t: f32) -> f32 {
    a + (c - a) * t
}

/// 0 below 0, 1 above 1, an eased step between.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A superellipse's coordinate: `c` (a cosine or sine) to the power 2/`n`,
/// keeping its sign.
fn se(c: f32, n: f32) -> f32 {
    c.signum() * c.abs().powf(2.0 / n)
}

/// A curve's steps at mesh density `d`.
fn steps(n: u32, d: f32) -> u32 {
    ((n as f32 * d).round() as u32).max(3)
}

/// A smooth curve through the side view's points `c` (Catmull-Rom), `per`
/// steps a span.
fn spline(c: &[P2], per: u32) -> Vec<P2> {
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

/// The meshes the car is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: shut lines and pen strokes.
    ink: MeshBuilder,
    /// The paint: recesses, panels, the silvered mouldings and tracery.
    dark: MeshBuilder,
    body: MeshBuilder,
    trim: MeshBuilder,
    /// Pale rubbed strokes.
    rub: MeshBuilder,
    /// The tyres, the ribs of their tread and the running boards', the
    /// benches' leather.
    rubber: MeshBuilder,
    tread: MeshBuilder,
    leather: MeshBuilder,
    /// The glowing lamps.
    glass: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How a skin is shaded: smooth all over or in flat facets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shade {
    Smooth,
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
/// point away from `centre(row, column)`.
fn skin(m: &mut MeshBuilder, rows: &[Vec<V3>], centre: &dyn Fn(usize, usize) -> V3, loops: [bool; 2], shade: Shade) {
    let (nr, nc) = (rows.len(), rows.first().map_or(0, Vec::len));
    if nr < 2 || nc < 2 || rows.iter().any(|r| r.len() != nc) {
        return;
    }
    let [lr, lc] = loops;
    let wrap = |i: isize, n: usize, l: bool| -> usize { if l { i.rem_euclid(n as isize) as usize } else { i.clamp(0, n as isize - 1) as usize } };
    let get = |i: isize, j: isize| rows[wrap(i, nr, lr)][wrap(j, nc, lc)];
    let out = |n: V3, p: V3, c: V3| -> V3 {
        let away = sub(p, c);
        let n = if len(n) > 1e-12 { unit(n) } else { unit(away) };
        if dot(n, away) < 0.0 { mul(n, -1.0) } else { n }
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

/// Two unit directions square to `axis` and to each other.
fn basis(axis: V3) -> (V3, V3) {
    let a = unit(axis);
    let e1 = unit(cross(if a[2].abs() < 0.9 { Z } else { X }, a));
    (e1, cross(a, e1))
}

/// A tube along `path`: `r(t)` gives its two half-widths (along `hint` and
/// square to it) at t from 0 to 1, `sides` round.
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
    skin(m, &rows, &|i, _| path[i], [false, true], shade);
    if caps {
        face(m, &rows[0], add(path[0], tangent(0)));
        face(m, &rows[n - 1], sub(path[n - 1], tangent(n - 1)));
    }
}

/// A round rod of one radius.
fn rod(m: &mut MeshBuilder, path: &[V3], r: f32, sides: u32) {
    pipe(m, path, &|_| [r, r], sides, Z, Shade::Smooth, true);
}

/// A profile (radius, distance along the axis; walked up the outside)
/// turned round the axis through `o` along `axis` in `sides` steps, the
/// first corner at `phase`: round, or (`flat`) in flat sides.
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

/// Broken pen dashes along `path` (lying on a surface whose normals are
/// `nrm`), about `w` wide, cut by the seed.
fn dashes(m: &mut MeshBuilder, path: &[V3], nrm: &[V3], w: f32, seed: u32, id: u32) {
    let n = path.len().min(nrm.len());
    let mut i = 0usize;
    let mut dash = 0u32;
    while i + 2 < n {
        let rn = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x5bd1, id * 4096 + dash, c, a, e);
        let (skip, run) = (rn(1, 0.0, 2.6) as usize, 3 + rn(2, 0.0, 6.0) as usize);
        let (from, to) = ((i + skip).min(n - 1), (i + skip + run).min(n - 1));
        if to > from + 1 {
            let pts: Vec<V3> = (from..=to).map(|q| add(path[q], mul(nrm[q], LIFT))).collect();
            let wide = w * rn(3, 0.6, 1.25);
            ribbon(m, &pts, &nrm[from..=to], &|t| wide * (t * sh::PI).sin().max(0.0).sqrt());
        }
        i = to + 1;
        dash += 1;
    }
}

/// A flat plate: the outline `poly` (u, v) on the frame `ax` at `o`, from
/// `w[0]` to `w[1]` along the frame's third axis.
fn plate(m: &mut MeshBuilder, o: V3, ax: [V3; 3], poly: &[P2], w: P2) {
    let mut p = b::extrude_axes(poly, w[0].min(w[1]), w[0].max(w[1]), ax);
    geo::transform(&mut p, [1.0; 3], o);
    geo::merge(&mut m.mesh, &p);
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

/// A four-centred (Tudor) arch `w` wide rising `h` from v = 0: a tight arc
/// at each foot, then a broad one to a point on its middle line; from its
/// left foot over its point to its right foot.
fn depressed(w: f32, h: f32, n: u32) -> Vec<P2> {
    let a = w * 0.5;
    let h = h.clamp(0.1 * a, 0.95 * a);
    let r1 = 0.35 * a.min(1.4 * h);
    let aa = a - r1;
    // How far the tight arc turns before the broad one takes over: the
    // least turn that strikes the broad arc from the far side of the
    // middle, so it still rises where it meets its fellow in a point.
    let solve = |phi: f32| {
        let (cs, sn) = (phi.cos(), phi.sin());
        let den = 2.0 * (aa * cs - h * sn + r1);
        let dd = if den > 1e-3 { (aa * aa + h * h - r1 * r1) / den } else { -1.0 };
        let c2 = [-aa + dd * cs, -dd * sn];
        (dd, c2, (h - c2[1]).atan2(-c2[0]))
    };
    let found = (0..=40).map(|i| 0.7 + 0.02 * i as f32).find(|&phi| {
        let (dd, c2, top) = solve(phi);
        dd > 0.0 && c2[0] >= 0.06 * a && top > sh::PI * 0.5 && top < sh::PI - phi
    });
    let Some(phi) = found else {
        // A flattened round arch instead.
        return arc([0.0, 0.0], a, sh::PI, 0.0, n).into_iter().map(|p| [p[0], p[1] * h / a]).collect();
    };
    let (dd, c2, top) = solve(phi);
    let n1 = (n / 3).max(2);
    let mut pts = arc([-aa, 0.0], r1, sh::PI, sh::PI - phi, n1);
    pts.pop();
    pts.extend(arc(c2, r1 + dd, sh::PI - phi, top, n.saturating_sub(n1).max(2)));
    if let Some(last) = pts.last_mut() {
        *last = [0.0, h];
    }
    let right: Vec<P2> = pts.iter().rev().skip(1).map(|p| [-p[0], p[1]]).collect();
    pts.extend(right);
    pts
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

/// A finial: a moulded foot, a faceted knop and an eight-sided spike, `h`
/// long from `c` along `dir`.
fn finial(m: &mut MeshBuilder, c: V3, dir: V3, h: f32) {
    let w = h * 0.075;
    let prof = [
        [1.6 * w, 0.0], [1.6 * w, 0.05 * h], [1.1 * w, 0.08 * h], [1.1 * w, 0.15 * h], [1.8 * w, 0.19 * h], [1.8 * w, 0.23 * h], [1.0 * w, 0.27 * h],
        [1.6 * w, 0.32 * h], [1.6 * w, 0.36 * h], [0.75 * w, 0.42 * h], [0.0, h],
    ];
    turn(m, c, dir, &prof, 8, sh::PI / 8.0, true);
}

/// A small dome (a rivet's or a hinge pin's head) of radius `r` on `c`,
/// facing `n`.
fn stud(m: &mut MeshBuilder, c: V3, n: V3, r: f32) {
    turn(m, c, n, &[[r, 0.0], [0.86 * r, 0.45 * r], [0.5 * r, 0.8 * r], [0.0, 0.92 * r]], 6, 0.0, false);
}

/// A rounded rectangle from `lo` to `hi` (u, v), corners of radius `r`, as
/// a closed loop.
fn rounded(lo: P2, hi: P2, r: f32) -> Vec<P2> {
    let r = r.min((hi[0] - lo[0]) * 0.5).min((hi[1] - lo[1]) * 0.5).max(0.0);
    let q = sh::PI * 0.5;
    let mut out = arc([hi[0] - r, lo[1] + r], r, -q, 0.0, 3);
    out.extend(arc([hi[0] - r, hi[1] - r], r, 0.0, q, 3));
    out.extend(arc([lo[0] + r, hi[1] - r], r, q, 2.0 * q, 3));
    out.extend(arc([lo[0] + r, lo[1] + r], r, 2.0 * q, 3.0 * q, 3));
    out
}

/// Where everything is: the side view's heights and stations the parts run
/// between, solved from the length, the roof height and the wheel radius.
struct Plan {
    /// The tyre's outer radius, the rim's radius and how far the tyres'
    /// middle planes stand off the car's middle.
    r: f32,
    rim: f32,
    tz: f32,
    /// The front and rear axles.
    xf: f32,
    xr: f32,
    /// The hull's foot (the sill), the running boards' top, the belt line,
    /// the window heads (the roof's foot) and the roof's crown.
    y0: f32,
    rb: f32,
    yb: f32,
    yr: f32,
    top: f32,
    /// The grille's face, the windshield's foot and its top, the door
    /// pillar, the quarter pillar, the rear wall and the tail.
    xg: f32,
    xa: f32,
    xp: f32,
    xb: f32,
    xq: f32,
    xw: f32,
    xc: f32,
    /// The cabin's half-width and the greenhouse's side planes.
    cw: f32,
    zg: f32,
    /// The grille's width, its foot and where its arch springs.
    gw: f32,
    gb: f32,
    gs: f32,
}

impl Plan {
    fn new(length: f32, roof: f32, wheel: f32) -> Plan {
        let r = wheel.clamp(0.25, 0.55);
        let wb = (length - 1.55).max(2.0);
        let (xf, xr) = (wb * 0.5, -wb * 0.5);
        let y0 = r * 1.1 + 0.01;
        let top = roof.max(y0 + 1.0);
        let yr = top - 0.22;
        let yb = y0 + (yr - y0) * 0.56;
        let xg = xf + 0.36;
        let xa = xg - 0.43 * wb;
        let xc = xr - 0.32;
        let xw = xc + 0.16;
        let cab = xa - xw;
        let xb = xa - 0.42 * cab;
        let cw = 0.8;
        Plan { r, rim: r * 0.58, tz: 0.76, xf, xr, y0, rb: y0 - 0.02, yb, yr, top, xg, xa, xp: xa - 0.09, xb, xq: xb - 0.33 * cab, xw, xc, cw, zg: cw - 0.035, gw: 0.62, gb: y0 + 0.06, gs: yb - 0.24 }
    }
}

/// The hull's half-width, its top and the hood's crown at `x`: the hood
/// forward of the cowl, the cabin's lower body behind it, the tail rounded
/// in plan.
fn hull(g: &Plan, x: f32) -> (f32, f32, f32) {
    let t = ((g.xg - x) / (g.xg - g.xa)).clamp(0.0, 1.0);
    let c = smooth((g.xa + 0.22 - x) / 0.34);
    let w = lerp(0.5 + 0.08 * t, g.cw, c);
    let top = lerp(g.yb - 0.01 + 0.04 * t, g.yb, c);
    let e = ((g.xw - x) / (g.xw - g.xc)).clamp(0.0, 0.985);
    (w * (1.0 - e.powi(4)).powf(0.25), top, 0.03 * (1.0 - c))
}

/// How far the hull's side stands off the middle at `x`, at the height `y`.
fn side_z(g: &Plan, x: f32, y: f32) -> f32 {
    let (w, top, _) = hull(g, x);
    let (yc, hh) = ((g.y0 + top) * 0.5, ((top - g.y0) * 0.5).max(1e-3));
    let q = ((y - yc) / hh).abs().min(1.0);
    w * (1.0 - q.powf(HULL_N)).max(0.0).powf(1.0 / HULL_N)
}

/// The point on the hull's side `s` at (`x`, `y`), `lift` off it.
fn on_side(g: &Plan, s: f32, x: f32, y: f32, lift: f32) -> V3 {
    [x, y, s * (side_z(g, x, y) + lift)]
}

/// The hull: one loft of squared sections from the grille back to the tail.
fn hull_skin(k: &mut Kit, g: &Plan) {
    let n = steps(64, k.d).max(16) as usize;
    let m = steps(40, k.d).max(12);
    let (x0, x1) = (g.xg, g.xc + 0.002);
    let mut rows = Vec::with_capacity(n + 1);
    let mut cen = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let x = lerp(x0, x1, i as f32 / n as f32);
        let (w, top, crown) = hull(g, x);
        let (yc, hh) = ((g.y0 + top) * 0.5, (top - g.y0) * 0.5);
        rows.push((0..m).map(|j| {
            let a = j as f32 / m as f32 * sh::TAU;
            let (z, yy) = (w * se(a.cos(), HULL_N), hh * se(a.sin(), HULL_N));
            let lift = crown * (yy / hh).max(0.0).powi(8) * (1.0 - (z / w).powi(2));
            [x, yc + yy + lift, z]
        }).collect::<Vec<V3>>());
        cen.push([x, yc, 0.0]);
    }
    skin(&mut k.body, &rows, &|i, _| cen[i], [false, true], Shade::Smooth);
    face(&mut k.body, &rows[0], sub(cen[0], X));
    face(&mut k.body, &rows[n], add(cen[n], X));
}

/// What the hull carries on the side `s`: the silvered line along the
/// hood's edge and the belt, the friezes, the shut lines, the door panels,
/// the handles and hinges, and the pen's strokes on the hood.
fn sides(k: &mut Kit, g: &Plan, s: f32, seed: u32) {
    let nz = mul(Z, s);
    let d = k.d;
    // The silvered line from the grille along the hood's edge, over the
    // cowl and down the belt to the tail.
    let nb = steps(70, d) as usize;
    let line: Vec<V3> = (0..=nb).map(|i| {
        let x = lerp(g.xg + 0.01, g.xc + 0.01, i as f32 / nb as f32);
        let (_, top, _) = hull(g, x);
        on_side(g, s, x, top - 0.045, 0.004)
    }).collect();
    pipe(&mut k.trim, &line, &|_| [0.016, 0.011], 6, UP, Shade::Smooth, true);
    // A frieze of blind pointed arches along the top of the hood's side, and
    // another along the sill.
    let frieze = |k: &mut Kit, x0: f32, x1: f32, low: &dyn Fn(f32) -> f32| {
        let aw = 0.13;
        let count = ((x0 - x1) / aw).floor().max(1.0) as u32;
        let step = (x0 - x1) / count as f32;
        let (curve, rise) = pointed(step - 0.012, 0.75, steps(6, d).max(3));
        for q in 0..count {
            let xm = x0 - step * (q as f32 + 0.5);
            let y = low(xm);
            let mut path = vec![on_side(g, s, xm + step * 0.5 - 0.006, y + 0.005, 0.003)];
            path.extend(curve.iter().map(|p| on_side(g, s, xm - p[0], y + 0.02 + p[1], 0.003)));
            path.push(on_side(g, s, xm - step * 0.5 + 0.006, y + 0.005, 0.003));
            strip(&mut k.trim, &path, nz, 0.011, [0.0, 0.006], false);
            // A foil in each spandrel.
            stud(&mut k.trim, on_side(g, s, xm + step * 0.5, y + 0.035 + rise, 0.002), nz, 0.011);
        }
        for top in [false, true] {
            let rail: Vec<V3> = (0..=count * 2).map(|i| {
                let x = lerp(x0, x1, i as f32 / (count * 2) as f32);
                on_side(g, s, x, low(x) + if top { 0.045 + rise } else { 0.0 }, 0.003)
            }).collect();
            strip(&mut k.trim, &rail, nz, 0.014, [0.0, 0.007], false);
        }
    };
    frieze(k, g.xg - 0.06, g.xa + 0.3, &|x| hull(g, x).1 - 0.2);
    frieze(k, g.xf - 1.12, g.xr + 0.96, &|_| g.y0 + 0.035);
    // The shut lines of the two doors.
    let ytop = g.yb - 0.075;
    for x in [g.xa - 0.04, g.xb, g.xq] {
        let cut: Vec<V3> = (0..=8).map(|i| on_side(g, s, x, lerp(g.y0 + 0.175, ytop, i as f32 / 8.0), 0.0015)).collect();
        strip(&mut k.ink, &cut, nz, 0.008, [0.0, 0.003], false);
    }
    let foot: Vec<V3> = (0..=12).map(|i| on_side(g, s, lerp(g.xa - 0.04, g.xq, i as f32 / 12.0), g.y0 + 0.175, 0.0015)).collect();
    strip(&mut k.ink, &foot, nz, 0.008, [0.0, 0.003], false);
    // Moulded panels: the two doors and the rear quarter above its wing.
    let side_id = if s > 0.0 { 8 } else { 0 };
    for (pi, (x0, x1, y0)) in [(g.xb + 0.075, g.xa - 0.11, g.y0 + 0.22), (g.xq + 0.075, g.xb - 0.075, g.y0 + 0.22), (g.xw + 0.1, g.xq - 0.07, g.r * 2.0 + 0.04)].into_iter().enumerate() {
        if x1 - x0 < 0.15 || ytop - 0.05 - y0 < 0.1 {
            continue;
        }
        let ring: Vec<V3> = rounded([x0, y0], [x1, ytop - 0.05], 0.045).iter().map(|p| on_side(g, s, p[0], p[1], 0.003)).collect();
        strip(&mut k.trim, &ring, nz, 0.014, [0.0, 0.007], true);
        // Pale rubbed scratches across the panel's upper part.
        for q in 0..5u32 {
            let rn = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x2c3, (pi as u32 + side_id) * 16 + q, c, a, e);
            let (u, v) = (rn(1, x0 + 0.05, x1 - 0.15), rn(2, lerp(y0, ytop, 0.45), ytop - 0.12));
            let pts: Vec<V3> = (0..4).map(|i| on_side(g, s, u + 0.035 * i as f32, v + 0.02 * i as f32, LIFT + 0.004)).collect();
            let wide = rn(3, 0.005, 0.009);
            ribbon(&mut k.rub, &pts, &[nz; 4], &|t| wide * (t * sh::PI).sin().max(0.0).sqrt());
        }
    }
    // Handles and hinges.
    for (x, back) in [(g.xb + 0.13, 1.0f32), (g.xb - 0.13, -1.0)] {
        let y = g.yb - 0.15;
        let grip = [on_side(g, s, x - 0.06 * back, y, 0.028), on_side(g, s, x + 0.05 * back, y, 0.028)];
        rod(&mut k.trim, &grip, 0.009, 6);
        for gx in [x - 0.05 * back, x + 0.04 * back] {
            rod(&mut k.trim, &[on_side(g, s, gx, y, 0.0), on_side(g, s, gx, y, 0.03)], 0.007, 5);
        }
        stud(&mut k.trim, on_side(g, s, x - 0.09 * back, y, 0.002), nz, 0.014);
    }
    for x in [g.xa - 0.02, g.xb - 0.02] {
        for y in [g.y0 + 0.32, g.yb - 0.2] {
            stud(&mut k.trim, on_side(g, s, x, y, 0.0), nz, 0.02);
        }
    }
    // Pale rubbed strokes along the hood's top, each side of its ridge.
    let nh = steps(40, d) as usize;
    for (q, zf) in [0.42f32, 0.72].into_iter().enumerate() {
        let path: Vec<V3> = (0..=nh).map(|i| {
            let x = lerp(g.xg - 0.04, g.xa + 0.24, i as f32 / nh as f32);
            let (w, top, crown) = hull(g, x);
            let z = s * w * zf;
            [x, top + crown * (1.0 - zf * zf), z]
        }).collect();
        dashes(&mut k.rub, &path, &vec![UP; path.len()], 0.012, seed, 10 + q as u32 + side_id);
    }
}

/// The ridge down the middle of the hood.
fn ridge(k: &mut Kit, g: &Plan) {
    let n = steps(24, k.d) as usize;
    let path: Vec<V3> = (0..=n).map(|i| {
        let x = lerp(g.xg + 0.02, g.xa + 0.1, i as f32 / n as f32);
        let (_, top, crown) = hull(g, x);
        [x, top + crown + 0.003, 0.0]
    }).collect();
    pipe(&mut k.trim, &path, &|_| [0.009, 0.02], 6, UP, Shade::Smooth, true);
}

/// The greenhouse: the pillars, the window heads and their frames, the
/// windshield's tracery and the rear wall.
fn greenhouse(k: &mut Kit, g: &Plan) {
    let d = k.d;
    let foot = g.yb - 0.1;
    let head = g.yr + 0.01;
    // The windshield pillar's back edge at the height `y`.
    let a_back = |y: f32| lerp(g.xa - 0.035, g.xp - 0.04, ((y - foot) / (head - foot)).clamp(0.0, 1.0));
    for s in [-1.0f32, 1.0] {
        let zz = |w: f32| s * (g.zg + w);
        let nz = mul(Z, s);
        let pillars: [[P2; 4]; 4] = [
            [[g.xa + 0.04, foot], [g.xa - 0.035, foot], [g.xp - 0.04, head], [g.xp + 0.04, head]],
            [[g.xb + 0.04, foot], [g.xb - 0.04, foot], [g.xb - 0.04, head], [g.xb + 0.04, head]],
            [[g.xq + 0.035, foot], [g.xq - 0.035, foot], [g.xq - 0.035, head], [g.xq + 0.035, head]],
            [[g.xw + 0.11, foot], [g.xw - 0.005, foot], [g.xw - 0.005, head], [g.xw + 0.11, head]],
        ];
        for p in &pillars {
            plate(&mut k.body, [0.0; 3], [X, UP, Z], p, [zz(-0.03), zz(0.03)]);
        }
        // The side windows (front edge, back edge), each under a Tudor head.
        let windows = [(None, g.xb + 0.04), (Some(g.xb - 0.04), g.xq + 0.035), (Some(g.xq - 0.035), g.xw + 0.11)];
        for (front, back) in windows {
            let rise = 0.15;
            let ys = g.yr - 0.035 - rise;
            let fx = front.unwrap_or_else(|| a_back(ys));
            let w = fx - back;
            if w < 0.12 {
                continue;
            }
            let arch = depressed(w, rise.min(w * 0.4), steps(14, d).max(6));
            let xm = (fx + back) * 0.5;
            // The spandrels: the wall above the head, up into the roof.
            let mut poly: Vec<P2> = vec![[back, ys], [back, head], [fx, head], [fx, ys]];
            poly.extend(arch.iter().rev().skip(1).take(arch.len().saturating_sub(2)).map(|p| [xm + p[0], ys + p[1]]));
            plate(&mut k.body, [0.0; 3], [X, UP, Z], &poly, [zz(-0.02), zz(0.02)]);
            // The silvered frame: up the back jamb, over the head, down the
            // front one.
            let mut frame = vec![[back, g.yb - 0.03, zz(0.03)]];
            frame.extend(arch.iter().map(|p| [xm + p[0], ys + p[1], zz(0.03)]));
            let fx_low = front.unwrap_or_else(|| a_back(g.yb - 0.03));
            frame.push([fx_low, g.yb - 0.03, zz(0.03)]);
            strip(&mut k.trim, &frame, nz, 0.024, [0.0, 0.008], false);
        }
    }
    // The windshield: two lights, each two pointed sub-arches on a
    // colonnette and a quatrefoil under a Tudor head, in a raked frame.
    let v = unit([g.xp - g.xa, g.yr - g.yb, 0.0]);
    let n = [v[1], -v[0], 0.0];
    let hl = len([g.xp - g.xa, g.yr - g.yb, 0.0]);
    let o = [g.xa, g.yb, 0.0];
    let at = |u: f32, vv: f32, w: f32| add(o, add(add(mul(Z, u), mul(v, vv)), mul(n, w)));
    let ax = [Z, v, n];
    plate(&mut k.body, o, ax, &[[-0.03, -0.1], [0.03, -0.1], [0.03, hl + 0.01], [-0.03, hl + 0.01]], [-0.025, 0.025]);
    let pw = g.zg - 0.06;
    let rise = 0.17;
    let vs = hl - 0.035 - rise;
    let vss = vs - 0.12;
    for s in [-1.0f32, 1.0] {
        let uc = s * (0.03 + pw * 0.5);
        let arch = depressed(pw, rise, steps(16, d).max(6));
        let mut poly: Vec<P2> = vec![[uc - pw * 0.5, vs], [uc - pw * 0.5, hl + 0.01], [uc + pw * 0.5, hl + 0.01], [uc + pw * 0.5, vs]];
        poly.extend(arch.iter().rev().skip(1).take(arch.len().saturating_sub(2)).map(|p| [uc + p[0], vs + p[1]]));
        plate(&mut k.body, o, ax, &poly, [-0.02, 0.02]);
        let mut frame = vec![at(uc - pw * 0.5, 0.0, 0.02)];
        frame.extend(arch.iter().map(|p| at(uc + p[0], vs + p[1], 0.02)));
        frame.push(at(uc + pw * 0.5, 0.0, 0.02));
        strip(&mut k.trim, &frame, n, 0.022, [0.0, 0.008], false);
        rod(&mut k.trim, &[at(uc, -0.02, 0.0), at(uc, vss, 0.0)], 0.011, 6);
        let sw = pw * 0.5 - 0.02;
        let (sub_arch, _) = pointed(sw, 0.62, steps(8, d).max(4));
        for side in [-1.0f32, 1.0] {
            let ui = uc + side * pw * 0.25;
            let path: Vec<V3> = sub_arch.iter().map(|p| at(ui + p[0], vss + p[1], 0.0)).collect();
            strip(&mut k.trim, &path, n, 0.018, [-0.008, 0.008], false);
        }
        let foil: Vec<V3> = quatrefoil([uc, vss + 0.2], 0.055, steps(6, d).max(3)).iter().map(|p| at(p[0], p[1], 0.0)).collect();
        strip(&mut k.trim, &foil, n, 0.012, [-0.006, 0.006], true);
    }
    // The rear wall, with a small lancet in it.
    let wz = g.zg + 0.03;
    plate(&mut k.body, [g.xw, 0.0, 0.0], [Z, UP, X], &[[-wz, foot], [wz, foot], [wz, head], [-wz, head]], [-0.03, 0.0]);
    let (lc, _) = pointed(0.46, 0.8, steps(10, d).max(4));
    let mut lancet: Vec<P2> = vec![[-0.23, g.yb + 0.04], [0.23, g.yb + 0.04]];
    lancet.extend(lc.iter().rev().map(|p| [p[0], g.yb + 0.24 + p[1]]));
    plate(&mut k.dark, [g.xw - 0.03, 0.0, 0.0], [Z, UP, X], &lancet, [-0.006, 0.0]);
    let ring: Vec<V3> = lancet.iter().map(|p| [g.xw - 0.036, p[1], p[0]]).collect();
    strip(&mut k.trim, &ring, mul(X, -1.0), 0.02, [0.0, 0.008], true);
}

/// The roof: a domed slab on a deep fascia, silvered ribs and edge, a
/// cresting of hanging points under the edge and a spire on each corner.
fn roof(k: &mut Kit, g: &Plan, seed: u32) {
    let d = k.d;
    let (front, back) = (g.xp + 0.07, g.xw - 0.05);
    let (xm, hl, hw) = ((front + back) * 0.5, (front - back) * 0.5, g.cw + 0.04);
    let fascia = 0.065;
    let base = g.yr + fascia;
    let rise = (g.top - base).max(0.02);
    let np = steps(72, d).max(16) as usize;
    let rim: Vec<P2> = (0..np).map(|i| {
        let a = i as f32 / np as f32 * sh::TAU;
        [xm + hl * se(a.cos(), 6.0), hw * se(a.sin(), 6.0)]
    }).collect();
    let dome = |sc: f32| base + rise * (1.0 - sc.max(0.0).powf(2.5));
    let lo: Vec<V3> = rim.iter().map(|p| [p[0], g.yr, p[1]]).collect();
    let hi: Vec<V3> = rim.iter().map(|p| [p[0], base, p[1]]).collect();
    skin(&mut k.body, &[lo.clone(), hi.clone()], &|_, _| [xm, g.yr + fascia * 0.5, 0.0], [false, true], Shade::Smooth);
    face(&mut k.dark, &lo, [xm, g.yr + 1.0, 0.0]);
    let nk = steps(9, d).max(3);
    let rings: Vec<Vec<V3>> = (0..=nk).map(|q| {
        let sc = 1.0 - q as f32 / nk as f32;
        rim.iter().map(|p| [xm + (p[0] - xm) * sc, dome(sc), p[1] * sc]).collect()
    }).collect();
    skin(&mut k.body, &rings, &|_, _| [xm, g.yr - 2.0, 0.0], [false, true], Shade::Smooth);
    // Silvered edges along the fascia's top and foot.
    for (y, r) in [(base, 0.014f32), (g.yr + 0.008, 0.01)] {
        let mut edge: Vec<V3> = rim.iter().map(|p| {
            let out = unit([p[0] - xm, 0.0, p[1]]);
            add([p[0], y, p[1]], mul(out, 0.004))
        }).collect();
        edge.push(edge[0]);
        rod(&mut k.trim, &edge, r, 6);
    }
    // The dome's ribs, front to back.
    let scale_at = |x: f32, z: f32| (((x - xm).abs() / hl).powi(6) + (z.abs() / hw).powi(6)).powf(1.0 / 6.0);
    let nr = steps(36, d) as usize;
    for z in [-0.42f32, 0.0, 0.42] {
        let path: Vec<V3> = (0..=nr).filter_map(|i| {
            let x = lerp(front, back, i as f32 / nr as f32);
            let sc = scale_at(x, z);
            (sc < 0.97).then(|| [x, dome(sc) + 0.006, z])
        }).collect();
        rod(&mut k.trim, &path, 0.011, 5);
    }
    // Pale rubbed strokes on the dome's crown.
    for (q, z) in [-0.62f32, -0.22, 0.22, 0.62].into_iter().enumerate() {
        let path: Vec<V3> = (0..=nr).filter_map(|i| {
            let x = lerp(front, back, i as f32 / nr as f32);
            let sc = scale_at(x, z);
            (sc < 0.86).then(|| [x, dome(sc), z])
        }).collect();
        dashes(&mut k.rub, &path, &vec![UP; path.len()], 0.014, seed, 30 + q as u32);
    }
    // The cresting: small points hanging from the fascia's foot.
    for i in (0..np).step_by(2) {
        let (p, q, r) = (rim[(i + np - 1) % np], rim[i], rim[(i + 1) % np]);
        let t = unit([r[0] - p[0], 0.0, r[1] - p[1]]);
        let mut out = [t[2], 0.0, -t[0]];
        if dot(out, [q[0] - xm, 0.0, q[1]]) < 0.0 {
            out = mul(out, -1.0);
        }
        plate(&mut k.body, add([q[0], g.yr + 0.002, q[1]], mul(out, 0.004)), [t, UP, out], &[[-0.017, 0.0], [0.017, 0.0], [0.0, -0.036]], [-0.004, 0.004]);
    }
    // A spire on each corner.
    for a in [0.25f32, 0.75, 1.25, 1.75] {
        let a = a * sh::PI;
        let (x, z) = (xm + 0.93 * hl * se(a.cos(), 6.0), 0.93 * hw * se(a.sin(), 6.0));
        finial(&mut k.trim, [x, dome(0.93) - 0.01, z], UP, 0.36);
    }
}

/// The grille: a pointed arch in a broad silvered surround, two lancets of
/// organ-pipe bars with foils in their heads, a rose under the point,
/// crockets up the arch and a spire on top.
fn grille(k: &mut Kit, g: &Plan) {
    let d = k.d;
    let ax = [Z, UP, X];
    let o = [g.xg, 0.0, 0.0];
    let at = |u: f32, v: f32, w: f32| -> V3 { [g.xg + w, v, u] };
    let kk = 0.85;
    let n = steps(16, d).max(6);
    let (_, rise) = pointed(g.gw, kk, n);
    let outline = |e: f32| -> Vec<P2> {
        let (c, _) = pointed(g.gw + 2.0 * e, kk, n);
        let mut p = vec![[-(g.gw * 0.5 + e), g.gb - e], [g.gw * 0.5 + e, g.gb - e]];
        p.extend(c.iter().rev().map(|q| [q[0], q[1] + g.gs]));
        p
    };
    let ring3 = |e: f32| -> Vec<V3> { outline(e).iter().map(|p| at(p[0], p[1], 0.0)).collect() };
    // The dark radiator behind the tracery.
    plate(&mut k.dark, o, ax, &outline(0.0), [-0.03, 0.004]);
    // The surround: a broad silvered moulding outside a narrow dark one.
    bar(&mut k.trim, &ring3(0.045), X, &|_| 0.075, [-0.01, 0.075], true);
    bar(&mut k.body, &ring3(0.0), X, &|_| 0.022, [-0.01, 0.085], true);
    // The mullion and the two lancets it divides the opening into.
    let lw = g.gw * 0.5 - 0.035;
    let lspring = g.gs - 0.05;
    strip(&mut k.trim, &[at(0.0, g.gb, 0.0), at(0.0, lspring + 0.03, 0.0)], X, 0.03, [-0.02, 0.05], false);
    for side in [-1.0f32, 1.0] {
        let uc = side * (g.gw * 0.25 + 0.0075);
        let (lc, lrise) = pointed(lw, 1.0, steps(10, d).max(4));
        let mut path = vec![at(uc - lw * 0.5, g.gb, 0.0)];
        path.extend(lc.iter().map(|q| at(uc + q[0], lspring + q[1], 0.0)));
        path.push(at(uc + lw * 0.5, g.gb, 0.0));
        strip(&mut k.trim, &path, X, 0.02, [-0.02, 0.04], false);
        let foil: Vec<V3> = quatrefoil([uc, lspring + lrise * 0.42], lw * 0.2, steps(6, d).max(3)).iter().map(|q| at(q[0], q[1], 0.0)).collect();
        strip(&mut k.trim, &foil, X, 0.012, [-0.01, 0.03], true);
        for q in [-1.0f32, 0.0, 1.0] {
            let u = uc + q * lw * 0.26;
            pipe(&mut k.trim, &[at(u, g.gb, 0.005), at(u, lspring - 0.01, 0.005)], &|_| [0.012, 0.012], 6, X, Shade::Smooth, true);
        }
    }
    strip(&mut k.trim, &[at(-g.gw * 0.5, g.gb + 0.16, 0.0), at(g.gw * 0.5, g.gb + 0.16, 0.0)], X, 0.022, [-0.015, 0.035], false);
    // The rose under the point: a ring round a quatrefoil.
    let rc = [0.0, g.gs + rise * 0.5];
    let rr = (rise * 0.27).min(g.gw * 0.2);
    let ring: Vec<V3> = arc(rc, rr, 0.0, sh::TAU, 24).iter().take(24).map(|q| at(q[0], q[1], 0.0)).collect();
    strip(&mut k.trim, &ring, X, 0.018, [-0.015, 0.04], true);
    let foil: Vec<V3> = quatrefoil(rc, rr * 0.8, steps(8, d).max(3)).iter().map(|q| at(q[0], q[1], 0.0)).collect();
    strip(&mut k.trim, &foil, X, 0.012, [-0.01, 0.03], true);
    // Crockets up the arch's back, and the spire on its point.
    let e = 0.0825;
    let (outer, orise) = pointed(g.gw + 2.0 * e, kk, 12);
    for i in [3usize, 6, 9, 15, 18, 21] {
        let Some(p) = outer.get(i) else { continue };
        let dir = unit([0.0, p[1] * 0.7 + 0.1, p[0]]);
        finial(&mut k.trim, at(p[0], g.gs + p[1], 0.035), dir, 0.075);
    }
    finial(&mut k.trim, at(0.0, g.gs + orise - 0.01, 0.035), UP, 0.32);
}

/// A carriage lamp: a turned column `stem` high from `c`, a six-sided
/// lantern of glowing panes under pointed heads between silvered posts, a
/// spired cap with pinnacles; everything scaled by `sc`.
fn lantern(k: &mut Kit, c: V3, sc: f32, stem: f32) {
    let d = k.d;
    let col = [
        [0.03 * sc, 0.0], [0.026 * sc, stem * 0.55], [0.045 * sc, stem * 0.62], [0.045 * sc, stem * 0.7], [0.028 * sc, stem * 0.78], [0.028 * sc, stem * 0.86],
        [0.08 * sc, stem], [0.085 * sc, stem], [0.085 * sc, stem + 0.02 * sc], [0.0, stem + 0.02 * sc],
    ];
    turn(&mut k.trim, c, UP, &col, 8, sh::PI / 8.0, true);
    let base = add(c, [0.0, stem + 0.02 * sc, 0.0]);
    let (gr, gh) = (0.065 * sc, 0.2 * sc);
    turn(&mut k.glass, base, UP, &[[gr, 0.0], [gr, gh], [0.0, gh]], 6, 0.0, true);
    let (e1, e2) = basis(UP);
    let dir = |a: f32| add(mul(e1, a.cos()), mul(e2, a.sin()));
    let sixth = sh::TAU / 6.0;
    let (head, _) = pointed(gr * 0.8, 1.0, steps(5, d).max(3));
    for i in 0..6 {
        let a = i as f32 * sixth;
        let post = add(base, mul(dir(a), gr * 1.02));
        rod(&mut k.trim, &[post, add(post, [0.0, gh, 0.0])], 0.008 * sc, 5);
        // A pointed head across the pane.
        let (f, t) = (dir(a + sixth * 0.5), dir(a + sixth * 0.5 + sh::PI * 0.5));
        let mid = add(base, mul(f, gr * (sixth * 0.5).cos() + 0.002));
        let path: Vec<V3> = head.iter().map(|p| add(mid, add(mul(t, p[0]), [0.0, gh * 0.62 + p[1], 0.0]))).collect();
        strip(&mut k.trim, &path, f, 0.008 * sc, [0.0, 0.005 * sc], false);
    }
    let top = add(base, [0.0, gh, 0.0]);
    let cap = [[0.05 * sc, 0.0], [0.092 * sc, 0.0], [0.092 * sc, 0.022 * sc], [0.06 * sc, 0.045 * sc], [0.03 * sc, 0.1 * sc], [0.016 * sc, 0.12 * sc], [0.0, 0.125 * sc]];
    turn(&mut k.trim, top, UP, &cap, 6, 0.0, true);
    for i in 0..6 {
        finial(&mut k.trim, add(top, add(mul(dir(i as f32 * sixth), 0.088 * sc), [0.0, 0.02 * sc, 0.0])), UP, 0.075 * sc);
    }
    finial(&mut k.trim, add(top, [0.0, 0.118 * sc, 0.0]), UP, 0.3 * sc);
}

/// The apron under the grille, the bumpers with their plaque, and the lamps.
fn front_end(k: &mut Kit, g: &Plan) {
    let d = k.d;
    let apron = [[g.xg - 0.05, g.y0 - 0.07], [g.xg + 0.2, g.y0 - 0.07], [g.xg + 0.2, g.y0 - 0.03], [g.xg - 0.05, g.y0 + 0.02]];
    plate(&mut k.body, [0.0; 3], [X, UP, Z], &apron, [-0.62, 0.62]);
    // The bumpers: a deep bar with square ends, a lighter one over it.
    let xf = g.xg + 0.33;
    let yb = g.y0;
    plate(&mut k.trim, [0.0; 3], [X, UP, Z], &[[xf - 0.03, yb - 0.05], [xf + 0.025, yb - 0.045], [xf + 0.03, yb + 0.045], [xf - 0.03, yb + 0.05]], [-0.88, 0.88]);
    plate(&mut k.trim, [0.0; 3], [X, UP, Z], &[[xf - 0.04, yb + 0.07], [xf, yb + 0.07], [xf, yb + 0.1], [xf - 0.04, yb + 0.1]], [-0.84, 0.84]);
    let xr = g.xr - 0.72;
    plate(&mut k.trim, [0.0; 3], [X, UP, Z], &[[xr - 0.03, yb - 0.05], [xr + 0.03, yb - 0.05], [xr + 0.03, yb + 0.05], [xr - 0.025, yb + 0.045]], [-0.86, 0.86]);
    for s in [-1.0f32, 1.0] {
        plate(&mut k.trim, [0.0; 3], [X, UP, Z], &[[xf - 0.05, yb - 0.07], [xf + 0.045, yb - 0.065], [xf + 0.05, yb + 0.12], [xf - 0.05, yb + 0.125]], [s * 0.86, s * 0.94]);
        plate(&mut k.trim, [0.0; 3], [X, UP, Z], &[[xr - 0.05, yb - 0.07], [xr + 0.05, yb - 0.07], [xr + 0.05, yb + 0.07], [xr - 0.05, yb + 0.07]], [s * 0.84, s * 0.92]);
        pipe(&mut k.dark, &[[g.xg + 0.15, yb, s * 0.38], [xf - 0.03, yb, s * 0.38]], &|_| [0.025, 0.025], 6, UP, Shade::Smooth, true);
        pipe(&mut k.dark, &[[g.xc + 0.05, yb, s * 0.5], [xr + 0.03, yb, s * 0.5]], &|_| [0.025, 0.025], 6, UP, Shade::Smooth, true);
        // The carriage lamps: two by the grille, one on each rear corner on
        // a bracket.
        lantern(k, [g.xg + 0.13, g.y0 - 0.03, s * 0.48], 1.15, 0.33);
        let foot = [g.xw + 0.05, g.yb - 0.2, s * (g.cw + 0.085)];
        rod(&mut k.trim, &[[g.xw + 0.05, g.yb - 0.15, s * (g.cw - 0.02)], [g.xw + 0.05, g.yb - 0.15, s * (g.cw + 0.085)]], 0.012, 6);
        lantern(k, foot, 0.8, 0.12);
    }
    // The diamond plaque on the bumper, with its quatrefoil.
    let o = [xf + 0.03, yb + 0.02, 0.0];
    let ax = [Z, UP, X];
    let diamond = [[0.0, -0.11], [0.15, 0.0], [0.0, 0.11], [-0.15, 0.0]];
    plate(&mut k.trim, o, ax, &diamond, [0.0, 0.03]);
    plate(&mut k.dark, o, ax, &quatrefoil([0.0, 0.0], 0.07, steps(6, d).max(3)), [0.03, 0.036]);
    let inset: Vec<V3> = diamond.iter().map(|p| add(o, [0.03, p[1] * 0.8, p[0] * 0.8])).collect();
    strip(&mut k.dark, &inset, X, 0.008, [0.0, 0.004], true);
}

/// A wing over the front or the rear wheel on the side `s`: a crowned
/// channel with a rolled, silvered lip swept round the wheel, a crest rib,
/// hanging cusps over the wheel, a dark quatrefoil boss, pale strokes.
fn fender(k: &mut Kit, g: &Plan, s: f32, front: bool, seed: u32) {
    let d = k.d;
    let rf = g.r + 0.11;
    let cx = if front { g.xf } else { g.xr };
    let arcp = |deg: f32| -> P2 {
        let a = deg.to_radians();
        [cx + rf * a.cos(), g.r + rf * a.sin()]
    };
    let ctrl: Vec<P2> = if front {
        vec![[cx + 0.6, g.y0 + 0.04], [cx + 0.55, g.y0 + 0.11], arcp(32.0), arcp(55.0), arcp(78.0), arcp(101.0), arcp(124.0), arcp(144.0), [cx - 0.6, g.r + 0.13], [cx - 0.8, g.rb + 0.06], [cx - 0.98, g.rb + 0.022], [cx - 1.08, g.rb + 0.012]]
    } else {
        vec![[cx + 0.95, g.rb + 0.012], [cx + 0.8, g.rb + 0.03], [cx + 0.6, g.r + 0.12], arcp(44.0), arcp(66.0), arcp(90.0), arcp(114.0), arcp(138.0), arcp(160.0), [cx - rf - 0.02, g.r + 0.02], [cx - rf - 0.06, g.r - 0.05]]
    };
    let path = spline(&ctrl, steps(4, d).max(2));
    // How far the wing has turned into the running board (0 over its wheel).
    let flat = |x: f32| if front { smooth((cx - 0.55 - x) / 0.4) } else { smooth((x - cx - 0.5) / 0.35) };
    let np = path.len();
    let m = steps(10, d).max(4);
    let th = 0.016;
    let nz = mul(Z, s);
    let mut rows = Vec::with_capacity(np);
    let mut ins = Vec::with_capacity(np);
    let (mut crest, mut crest2, mut lip, mut nrms, mut skirt) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, p) in path.iter().enumerate() {
        let (pa, pb) = (path[i.saturating_sub(1)], path[(i + 1).min(np - 1)]);
        let t = unit([pb[0] - pa[0], pb[1] - pa[1], 0.0]);
        let nr = [t[1], -t[0], 0.0];
        let b = flat(p[0]);
        let zi = lerp(if front { 0.55 } else { g.tz - 0.18 }, g.cw, b);
        let zo = lerp(g.tz + 0.175, 0.985, b);
        let crown = 0.05 * (1.0 - b) + 0.008;
        let drop = 0.075 * (1.0 - b) + 0.02;
        let pt = |z: f32, h: f32| -> V3 { [p[0] + nr[0] * h, p[1] + nr[1] * h, s * z] };
        let bulge = |u: f32| crown * (4.0 * u * (1.0 - u)).max(0.0).powf(0.6);
        let mut row = vec![pt(zi, -0.03)];
        let mut inside = vec![pt(zi + 0.02, -0.015)];
        for j in 0..=m {
            let u = j as f32 / m as f32;
            row.push(pt(lerp(zi, zo, u), bulge(u)));
            inside.push(pt(lerp(zi, zo, u), bulge(u) - th * 0.5));
        }
        for (z, h) in [(zo + 0.014, -0.012), (zo + 0.01, -drop), (zo - 0.006, -drop), (zo - 0.004, -0.012 - th)] {
            row.push(pt(z, h));
            inside.push(pt(zo - 0.012, -drop * 0.5));
        }
        for j in (0..=m).rev() {
            let u = j as f32 / m as f32;
            row.push(pt(lerp(zi, zo, u), bulge(u) - th));
            inside.push(pt(lerp(zi, zo, u), bulge(u) - th * 0.5));
        }
        rows.push(row);
        ins.push(inside);
        crest.push(pt(lerp(zi, zo, 0.45), bulge(0.45)));
        crest2.push(pt(lerp(zi, zo, 0.75), bulge(0.75)));
        lip.push(pt(zo + 0.014, -0.014));
        skirt.push((pt(zo + 0.012, -drop), t, b));
        nrms.push(nr);
    }
    skin(&mut k.body, &rows, &|i, j| ins[i][j], [false, true], Shade::Smooth);
    if let (Some(r0), Some(r1)) = (rows.first(), rows.last()) {
        let (p0, p1) = (path[0], path[np - 1]);
        let (t0, t1) = (unit([path[1][0] - p0[0], path[1][1] - p0[1], 0.0]), unit([p1[0] - path[np - 2][0], p1[1] - path[np - 2][1], 0.0]));
        face(&mut k.body, r0, add(mean(r0), t0));
        face(&mut k.body, r1, sub(mean(r1), t1));
    }
    rod(&mut k.trim, &lip, 0.011, 6);
    let rib: Vec<V3> = crest.iter().zip(&nrms).map(|(p, n)| add(*p, mul(*n, 0.003))).collect();
    rod(&mut k.trim, &rib, 0.0065, 5);
    // Small cusps hanging from the lip over the wheel.
    let mut run = 0.0f32;
    for i in 1..np {
        let (p, t, b) = skirt[i];
        run += len(sub(p, skirt[i - 1].0));
        if b < 0.25 && run > 0.12 {
            run = 0.0;
            let nr = nrms[i];
            plate(&mut k.body, p, [t, nr, nz], &[[-0.016, 0.004], [0.016, 0.004], [0.0, -0.03]], [-0.004, 0.004]);
        }
    }
    // A dark quatrefoil boss in a silvered ring on the forward slope.
    let at = if front { np / 5 } else { np * 2 / 5 };
    if let (Some(c), Some(n)) = (crest.get(at), nrms.get(at)) {
        let t = unit(cross(nz, *n));
        let o = add(*c, mul(*n, 0.002));
        let ax = [t, nz, *n];
        plate(&mut k.dark, o, ax, &quatrefoil([0.0, 0.0], 0.06, steps(6, d).max(3)), [0.0, 0.006]);
        let ring: Vec<V3> = arc([0.0, 0.0], 0.075, 0.0, sh::TAU, 20).iter().take(20).map(|p| add(o, add(mul(t, p[0]), mul(nz, p[1])))).collect();
        strip(&mut k.trim, &ring, *n, 0.014, [0.0, 0.008], true);
    }
    // Pale rubbed strokes along its crown.
    let id = (if front { 50 } else { 60 }) + (if s > 0.0 { 5 } else { 0 });
    dashes(&mut k.rub, &crest, &nrms, 0.014, seed, id);
    dashes(&mut k.rub, &crest2, &nrms, 0.01, seed, id + 1);
}

/// A running board on the side `s`, between the wings.
fn running_board(k: &mut Kit, g: &Plan, s: f32) {
    let (x0, x1) = (g.xf - 1.04, g.xr + 0.9);
    let poly = [[x1, g.rb - 0.035], [x0, g.rb - 0.035], [x0, g.rb], [x1, g.rb]];
    plate(&mut k.body, [0.0; 3], [X, UP, Z], &poly, [s * 0.8, s * 0.985]);
    strip(&mut k.trim, &[[x0, g.rb - 0.017, s * 0.985], [x1, g.rb - 0.017, s * 0.985]], mul(Z, s), 0.03, [0.0, 0.008], false);
    for q in 0..4 {
        let z = s * (0.83 + 0.04 * q as f32);
        strip(&mut k.tread, &[[x0 - 0.04, g.rb, z], [x1 + 0.04, g.rb, z]], UP, 0.012, [0.0, 0.004], false);
    }
}

/// A wheel round the axle at `c` on the side `s`: a fat tyre with a
/// chevron tread, a silvered rim, a dark dished disc with four raised
/// petals edged in silver, a turned hub cap with a point.
fn wheel(k: &mut Kit, g: &Plan, c: V3, s: f32) {
    let d = k.d;
    let (r, rim) = (g.r, g.rim);
    let out = mul(Z, s);
    // Multiples of four, so a corner of the tyre and a rib of its tread
    // stand right under the axle.
    let n = (steps(60, d) / 4).max(3) * 4;
    let ns = steps(14, d).max(6);
    // The tyre's body stops short of the outer radius by its tread's ribs.
    let body = r - 0.006;
    let (rc, hr, ha) = ((body + rim) * 0.5, (body - rim) * 0.5, 0.1);
    let spin = |a: f32| -> V3 { [a.cos(), a.sin(), 0.0] };
    let cen: Vec<V3> = (0..n).map(|i| add(c, mul(spin(i as f32 / n as f32 * sh::TAU), rc))).collect();
    let rows: Vec<Vec<V3>> = cen.iter().enumerate().map(|(i, ci)| {
        let e = spin(i as f32 / n as f32 * sh::TAU);
        (0..ns).map(|j| {
            let q = j as f32 / ns as f32 * sh::TAU;
            add(*ci, add(mul(e, hr * se(q.cos(), 3.0)), mul(Z, ha * se(q.sin(), 3.0))))
        }).collect()
    }).collect();
    skin(&mut k.rubber, &rows, &|i, _| cen[i], [true, true], Shade::Smooth);
    // The tread: raised ribs over the crown in chevrons.
    let nt = (steps(44, d) / 4).max(3) * 4;
    for i in 0..nt {
        let a0 = i as f32 / nt as f32 * sh::TAU;
        let path: Vec<V3> = [-0.95f32, -0.5, 0.0, 0.5, 0.95].iter().map(|&q| {
            let e = spin(a0 + 0.05 * q.abs());
            add(c, add(mul(e, rc + hr * se(q.cos(), 3.0) + 0.0015), mul(Z, ha * 1.01 * se(q.sin(), 3.0))))
        }).collect();
        pipe(&mut k.tread, &path, &|_| [0.0045, 0.0045], 4, spin(a0), Shade::Flat, false);
    }
    // The rim, the dished disc and its back.
    turn(&mut k.trim, c, out, &[[rim + 0.012, -0.05], [rim + 0.012, 0.035], [rim - 0.004, 0.05], [rim - 0.02, 0.04]], n, 0.0, false);
    turn(&mut k.dark, c, out, &[[rim - 0.02, 0.04], [rim - 0.035, 0.038], [0.62 * rim, 0.05], [0.36 * rim, 0.066], [0.0, 0.07]], n, 0.0, false);
    turn(&mut k.dark, c, out, &[[0.0, -0.05], [rim + 0.012, -0.05]], steps(24, d).max(8), 0.0, false);
    // Four raised petals edged in silver, each with a dark vein.
    let np = steps(8, d).max(3);
    for p in 0..4 {
        let a = sh::PI * 0.25 + p as f32 * sh::PI * 0.5;
        let e1 = spin(a);
        let e2 = cross(out, e1);
        let (r0, r1) = (0.3 * rim, 0.86 * rim);
        let half = |t: f32| 0.17 * rim * (t * sh::PI).sin().max(0.0).powf(0.75);
        let mut poly: Vec<P2> = (0..=np).map(|i| {
            let t = i as f32 / np as f32;
            [lerp(r0, r1, t), half(t)]
        }).collect();
        poly.extend((1..np).rev().map(|i| {
            let t = i as f32 / np as f32;
            [lerp(r0, r1, t), -half(t)]
        }));
        plate(&mut k.body, c, [e1, e2, out], &poly, [0.044, 0.06]);
        let edge: Vec<V3> = poly.iter().map(|q| add(c, add(add(mul(e1, q[0]), mul(e2, q[1])), mul(out, 0.06)))).collect();
        strip(&mut k.trim, &edge, out, 0.008, [0.0, 0.004], true);
        let vein = [add(c, add(mul(e1, 0.42 * rim), mul(out, 0.06))), add(c, add(mul(e1, 0.78 * rim), mul(out, 0.06)))];
        strip(&mut k.dark, &vein, out, 0.006, [0.0, 0.003], false);
    }
    turn(&mut k.trim, c, out, &[[0.36 * rim, 0.062], [0.36 * rim, 0.075], [0.28 * rim, 0.09], [0.15 * rim, 0.1], [0.0, 0.104]], steps(16, d).max(6), 0.0, false);
    finial(&mut k.trim, add(c, mul(out, 0.1)), out, 0.06);
}

/// What shows through the glass: the dashboard, the steering wheel and two
/// benches of pleated rolls.
fn interior(k: &mut Kit, g: &Plan) {
    let wz = g.zg - 0.05;
    plate(&mut k.dark, [0.0; 3], [X, UP, Z], &[[g.xa - 0.16, g.yb - 0.12], [g.xa - 0.03, g.yb - 0.12], [g.xa - 0.03, g.yb + 0.09], [g.xa - 0.12, g.yb + 0.1]], [-wz, wz]);
    for x in [g.xa - 0.78, g.xb - 0.7] {
        let back = [[x - 0.09, g.yb - 0.12], [x + 0.06, g.yb - 0.12], [x + 0.02, g.yb + 0.37], [x - 0.02, g.yb + 0.41], [x - 0.07, g.yb + 0.4], [x - 0.11, g.yb + 0.35]];
        plate(&mut k.leather, [0.0; 3], [X, UP, Z], &back, [-wz, wz]);
        let rolls = 9;
        for q in 0..rolls {
            let z = -wz + 0.06 + (2.0 * wz - 0.12) * q as f32 / (rolls - 1) as f32;
            pipe(&mut k.leather, &[[x + 0.06, g.yb - 0.08, z], [x + 0.045, g.yb + 0.2, z], [x + 0.022, g.yb + 0.34, z]], &|_| [0.036, 0.036], 6, X, Shade::Smooth, true);
        }
    }
    // The steering wheel on the right, its column down to the dashboard.
    let hub = [g.xa - 0.36, g.yb + 0.17, 0.4];
    let face_to = unit([-0.6, 0.8, 0.0]);
    let (e1, e2) = basis(face_to);
    let ring: Vec<V3> = (0..=24).map(|i| {
        let a = i as f32 / 24.0 * sh::TAU;
        add(hub, add(mul(e1, 0.19 * a.cos()), mul(e2, 0.19 * a.sin())))
    }).collect();
    rod(&mut k.leather, &ring, 0.014, 6);
    for i in 0..3 {
        let a = i as f32 / 3.0 * sh::TAU + 0.5;
        rod(&mut k.trim, &[hub, add(hub, add(mul(e1, 0.18 * a.cos()), mul(e2, 0.18 * a.sin())))], 0.008, 5);
    }
    rod(&mut k.dark, &[hub, [g.xa - 0.1, g.yb - 0.05, 0.4]], 0.02, 6);
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// The paint in the tone `rgb`: the catalogue's layered concrete surface,
/// aged and tinted, so it draws as a matt wash with a soft mottle and a
/// fine grain (the Gothic bicycle's iron, column 163).
fn paint(rgb: V3, seed: u32) -> Surface {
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
    let g = Plan::new(v.f("length"), v.f("roof"), v.f("wheel"));
    let (base_rgb, light) = (v.color("color"), v.color("light"));
    let mut k = Kit { d, ..Kit::default() };
    hull_skin(&mut k, &g);
    ridge(&mut k, &g);
    greenhouse(&mut k, &g);
    roof(&mut k, &g, seed);
    grille(&mut k, &g);
    front_end(&mut k, &g);
    interior(&mut k, &g);
    for s in [-1.0f32, 1.0] {
        sides(&mut k, &g, s, seed);
        fender(&mut k, &g, s, true, seed);
        fender(&mut k, &g, s, false, seed);
        running_board(&mut k, &g, s);
        wheel(&mut k, &g, [g.xf, g.r, s * g.tz], s);
        wheel(&mut k, &g, [g.xr, g.r, s * g.tz], s);
    }
    let glow = presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, light).number(0, 1.4 / 8.0).seed(seed ^ 0x9);
    let mut parts = vec![
        Part::new(done(k.ink), INK).material("stone"),
        Part::surfaced(done(k.dark), paint(tint(base_rgb, TONES[0]), seed ^ 0x4)),
        Part::surfaced(done(k.body), paint(tint(base_rgb, TONES[1]), seed ^ 0x5)),
        Part::surfaced(done(k.trim), paint(SILVER, seed ^ 0x6)),
        Part::new(done(k.rub), tint(base_rgb, RUBBED)).material("stone"),
        Part::surfaced(done(k.rubber), paint(RUBBER, seed ^ 0x7)),
        Part::new(done(k.tread), tint(RUBBER, TREAD)).material("stone"),
        Part::surfaced(done(k.leather), paint(LEATHER, seed ^ 0x8)),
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
        let Some(a) = reg.get("vehicles-sedans") else { panic!("the asset is not in this build") };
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

    /// The sedan stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the ground,
    /// every part is sound and the painted parts carry their materials.
    #[test]
    fn the_sedan_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("vehicles-sedans: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 95_000, "{th} triangles at High");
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
        // A sedan's size: about its length long, about two metres wide, its
        // spires a little over the roof.
        assert!((hi[0] - lo[0] - LENGTH).abs() < 0.35, "{} long", hi[0] - lo[0]);
        assert!(hi[1] > ROOF && hi[1] < ROOF + 0.45, "{} high", hi[1]);
        assert!(hi[2] - lo[2] > 1.8 && hi[2] - lo[2] < 2.2, "{} wide", hi[2] - lo[2]);
        assert!((lo[2] + hi[2]).abs() < 1e-3, "not centred across: {} to {}", lo[2], hi[2]);
    }

    /// The same seed makes the same sedan; another seed moves only its pen
    /// work, never its shape.
    #[test]
    fn the_seed_moves_the_pen_work_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        for i in [0usize, 1, 2, 3, 5, 6, 7, 8] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        assert_ne!(a[4].mesh, other[4].mesh, "the rubbed strokes did not move");
    }

    /// The length stretches the car, the roof raises its crown, the wheel
    /// radius sizes the tyres and lifts the body with them.
    #[test]
    fn length_roof_and_wheel_do_what_they_say() {
        let base = bounds(&made(&[], 1, 0.5));
        let long = bounds(&made(&[("length", 5.6)], 1, 0.5));
        assert!(((long.1[0] - long.0[0]) - (base.1[0] - base.0[0]) - 0.7).abs() < 0.05, "0.7 m longer made it {} longer", (long.1[0] - long.0[0]) - (base.1[0] - base.0[0]));
        let tall = bounds(&made(&[("roof", 2.05)], 1, 0.5));
        assert!((tall.1[1] - base.1[1] - 0.13).abs() < 0.02, "the spires rose {}", tall.1[1] - base.1[1]);
        let big = made(&[("wheel", 0.46)], 1, 0.5);
        let tyre_top = |p: &[Part]| p[5].mesh.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        let small = made(&[], 1, 0.5);
        assert!((tyre_top(&big) - tyre_top(&small) - 0.14).abs() < 0.01, "the tyres grew {}", tyre_top(&big) - tyre_top(&small));
        assert!(bounds(&big).0[1].abs() < 1e-3, "the big wheels' foot is at {}", bounds(&big).0[1]);
    }

    /// The lamps glow: their part is the glow material in the light's
    /// colour, with a lamp either side of the grille and one on each rear
    /// corner.
    #[test]
    fn the_lamps_glow() {
        let parts = made(&[], 1, 1.0);
        let glass = &parts[8];
        assert!(glass.surface.is_some(), "the lamps are not painted");
        let g = Plan::new(LENGTH, ROOF, WHEEL);
        let near = |x: f32, z: f32| glass.mesh.vertices.iter().any(|v| (v[0] - x).abs() < 0.12 && (v[2] - z).abs() < 0.12);
        for s in [-1.0f32, 1.0] {
            assert!(near(g.xg + 0.13, s * 0.48), "no lamp by the grille on {s}");
            assert!(near(g.xw + 0.05, s * (g.cw + 0.085)), "no lamp on the rear corner on {s}");
        }
        assert!(glass.mesh.vertices.iter().all(|v| v[1] > g.y0 && v[1] < g.yr), "a lamp is out of place");
    }

    /// The shapes the tracery is drawn from: a pointed arch comes to its
    /// point on its middle line; a Tudor arch rises to its height on its
    /// middle line, is the same both sides and stays under it; a
    /// quatrefoil has four cusps nearer its middle than its lobes.
    #[test]
    fn arches_point_and_foils_cusp() {
        let (pts, rise) = pointed(1.0, 1.0, 12);
        assert!((rise - 0.866).abs() < 1e-3, "an equilateral arch rises {rise}");
        assert!(pts[12][0].abs() < 1e-5 && (pts[12][1] - rise).abs() < 1e-5, "its point is at {:?}", pts[12]);
        for (w, h) in [(0.8f32, 0.15f32), (0.7, 0.17), (0.4, 0.15)] {
            let t = depressed(w, h, 14);
            let n = t.len();
            assert!(n % 2 == 1, "{n} points");
            assert!(t[n / 2][0].abs() < 1e-5 && (t[n / 2][1] - h).abs() < 1e-4, "its point is at {:?}", t[n / 2]);
            assert!((t[0][0] + w * 0.5).abs() < 1e-4 && t[0][1].abs() < 1e-4, "its left foot is at {:?}", t[0]);
            assert!(t[..=n / 2].windows(2).all(|p| p[1][1] >= p[0][1] - 1e-6), "its left half dips: {t:?}");
            for i in 0..n {
                assert!((t[i][0] + t[n - 1 - i][0]).abs() < 1e-4 && (t[i][1] - t[n - 1 - i][1]).abs() < 1e-4, "not the same both sides at {i}");
                assert!((-1e-4..=h + 1e-4).contains(&t[i][1]), "{:?} is outside it", t[i]);
            }
        }
        let foil = quatrefoil([0.0, 0.0], 1.0, 16);
        let far = |p: &P2| (p[0] * p[0] + p[1] * p[1]).sqrt();
        let (near, wide) = (foil.iter().map(far).fold(f32::MAX, f32::min), foil.iter().map(far).fold(0.0, f32::max));
        assert!(near > 0.2 && near < 0.4 && wide > 0.9 && wide <= 1.0, "cusps at {near}, lobes to {wide}");
    }
}
