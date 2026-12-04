//! Electricity poles, Gothic Hand-Drawn (city-electricity-poles;
//! Evani.commons column 161): a short run of overhead line as its reference
//! draws it, two cast-iron poles on stone plinths with the wires between
//! them. The poles stand on a line along x, each turned `turn` degrees from
//! it (the reference shows them corner on).
//!
//! The main pole, from the ground up: a plinth of dressed stone (two steps
//! of separate blocks over a dark bed, a base course, a die with a blind
//! two-light lancet niche on each face, an overhanging cap that slopes in
//! to a top block), a cast-iron foot with pointed panels, a square shaft of
//! four corner posts round a recessed core (each face's panel closed by a
//! pointed arch) with riveted bands, a collar, an openwork upper shaft, a
//! crossing block with a lozenge on each face, a tabernacle of four gables
//! between corner pinnacles and a spire with a knop and a spike. It carries
//! a full cross-arm at the top and, lower, a long arm on the near side and
//! a short one on the far side; each arm sits on a curved brace (a quarter
//! ellipse, upright at the shaft and level at the arm, its end curled into
//! a volute) with a pierced foil roundel in the corner, and carries pin
//! insulators (three porcelain sheds on a dark pin under a dark cap) over
//! drop pendants. A lantern-shaped transformer hangs under the short arm
//! (an eight-sided cage of glowing lancets between a ribbed dome and a
//! bowl, on swan-neck pipes), and a junction box with a lancet door stands
//! off the shaft on two straps, its conduits running down to the stone.
//! The second pole is the same design, smaller, with one cross-arm and no
//! lantern.
//!
//! The wires hang as catenaries between the insulators' tying grooves: two
//! spans from the main pole to the smaller one (one slack and deep), short
//! slack jumpers between neighbouring insulators and from them to the
//! poles' heads, a feed down to the lantern, and the line running on off
//! both ends, thinning to nothing where the next poles would take it.
//!
//! The style is in the shapes and the tones: every iron and stone solid is
//! sorted by where each face looks, so tops are pale and undersides dark
//! whatever the light (a wash drawing's tones), openings and joints are
//! ink, the porcelain is the palest thing in the picture, the corner posts
//! carry a pale rubbed arris, the stone is hatched with short pen strokes
//! and cracked, and pale ivy and grass grow round the plinths. The stone is
//! painted (the catalogue's cast concrete, rough and a little weathered);
//! the iron draws flat in its tones. The engine's ink outline, where a
//! game turns it on, draws every edge.
//!
//! Written fresh for Evani.Dev. The wires follow the usual overhead-line
//! layout (each insulator a tying point, each span its own slack); the
//! insulators follow a pin insulator's build (rain sheds over a pin, the
//! wire tied in a groove under the head); the niches, panels and roundels
//! follow how Gothic tracery is drawn (a pointed arch struck from two
//! centres on its springing line; foils as circles meeting in cusps; blind
//! tracery on a solid wall).

use evani_procedural::geo::{self, Mesh, MeshBuilder, merge, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the main pole's height to its spike's tip, its tiers of
/// cross-arms, the main span's sag, the poles' spacing (m) and how far each
/// is turned from the line (degrees).
pub const HEIGHT: f32 = 7.4;
pub const ARMS: f32 = 2.0;
pub const SAG: f32 = 0.32;
pub const SPACING: f32 = 4.86;
pub const TURN: f32 = 35.0;
/// The iron's and the stone's mid tones (linear): a cold blue-grey.
pub const COLOR: V3 = [0.3, 0.31, 0.355];
pub const STONE: V3 = [0.26, 0.263, 0.296];
/// The smaller pole against the main one: its height and its sections.
const SMALL: f32 = 0.85;
const SMALL_K: f32 = 0.84;
/// A painted part's tone as its material's own colour (the flat parts'
/// tones are multiplied by the look's material, a painted part's colour is
/// drawn as it is).
const PAINT: f32 = 0.5;

// The tones a face is sorted into.
const DARK: usize = 0;
const MID: usize = 1;
const LIGHT: usize = 2;
const INK: usize = 3;
const POT: usize = 4;
const POT_SHADE: usize = 5;
const GLOW: usize = 6;
const ROCK: usize = 7;
const ROCK_TOP: usize = 8;
const ROCK_DARK: usize = 9;
const IVY: usize = 10;
const IVY_DARK: usize = 11;
const GRASS: usize = 12;
const GRASS_DARK: usize = 13;
const BINS: usize = 14;

fn sub(a: V3, c: V3) -> V3 {
    [a[0] - c[0], a[1] - c[1], a[2] - c[2]]
}

fn add(a: V3, c: V3) -> V3 {
    [a[0] + c[0], a[1] + c[1], a[2] + c[2]]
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

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// The meshes of one pole (or of the whole asset), one per tone.
#[derive(Default)]
struct Bins {
    m: [Mesh; BINS],
}

impl Bins {
    fn put(&mut self, k: usize, m: &Mesh) {
        merge(&mut self.m[k], m);
    }

    /// A solid sorted by where each face looks: faces that look up go to
    /// `tones[0]`, faces that look down to `tones[2]`, the rest to
    /// `tones[1]` (a wash drawing's tones: pale tops over dark undersides).
    fn sorted(&mut self, m: &Mesh, tones: [usize; 3]) {
        for t in m.indices.as_chunks::<3>().0 {
            let (Some(a), Some(c), Some(e)) = (m.vertices.get(t[0] as usize), m.vertices.get(t[1] as usize), m.vertices.get(t[2] as usize)) else { continue };
            let p = |x: &[f32; 6]| [x[0], x[1], x[2]];
            let n = cross(sub(p(c), p(a)), sub(p(e), p(a)));
            if dot(n, n) < 1e-14 {
                continue;
            }
            let n = normalize(n);
            let want = [a[3] + c[3] + e[3], a[4] + c[4] + e[4], a[5] + c[5] + e[5]];
            let up = if dot(n, want) < 0.0 { -n[1] } else { n[1] };
            let k = if up > 0.5 { tones[0] } else if up < -0.5 { tones[2] } else { tones[1] };
            let out = &mut self.m[k];
            let i = out.vertices.len() as u32;
            out.vertices.extend([*a, *c, *e]);
            out.indices.extend([i, i + 1, i + 2]);
        }
    }

    fn iron(&mut self, m: &Mesh) {
        self.sorted(m, [LIGHT, MID, DARK]);
    }

    fn stone(&mut self, m: &Mesh) {
        self.sorted(m, [ROCK_TOP, ROCK, ROCK]);
    }

    /// Every mesh turned `turn` about y (its +x towards -z) and moved to
    /// `at`, merged into `into`.
    fn placed(self, into: &mut Bins, turn: f32, at: V3) {
        for (k, mut m) in self.m.into_iter().enumerate() {
            sh::rotate(&mut m, [0.0, 1.0, 0.0], turn);
            geo::transform(&mut m, [1.0; 3], at);
            merge(&mut into.m[k], &m);
        }
    }
}

/// A flat frame to draw in: the point (u, v) pushed `w` out of the plane
/// is `o` + u·`u` + v·`v` + w·`w`.
#[derive(Clone, Copy)]
struct Plane {
    o: V3,
    u: V3,
    v: V3,
    w: V3,
}

impl Plane {
    /// The pole's own plane (its arms' x and the height y) at depth `z`.
    fn xy(z: f32) -> Self {
        Self { o: [0.0, 0.0, z], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, 1.0] }
    }

    /// A face of a square section round the pole's axis, `d` out from it,
    /// its origin at height `y`: `side` 0 looks along +z, 1 along +x, 2
    /// along -z, 3 along -x; u runs to the right seen from outside.
    fn face(side: u32, d: f32, y: f32) -> Self {
        let (w, u) = match side % 4 {
            0 => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            1 => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            2 => ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0]),
            _ => ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        };
        Self { o: [w[0] * d, y, w[2] * d], u, v: [0.0, 1.0, 0.0], w }
    }

    /// The same frame with its origin moved by (du, dv, dw).
    fn moved(mut self, du: f32, dv: f32, dw: f32) -> Self {
        self.o = self.at([du, dv], dw);
        self
    }

    fn at(&self, p: P2, w: f32) -> V3 {
        add(self.o, self.dir(p, w))
    }

    fn dir(&self, p: P2, w: f32) -> V3 {
        add(add(mul(self.u, p[0]), mul(self.v, p[1])), mul(self.w, w))
    }
}

fn done(b: MeshBuilder) -> Mesh {
    let mut m = b.finish();
    sh::fix_winding(&mut m);
    m
}

/// A bar run along `path` in the plane: `thick` across the path, `deep`
/// through the plane (centred on it); a closed path joins up, an open one
/// is capped.
fn strip(b: &mut MeshBuilder, pl: &Plane, path: &[P2], thick: f32, deep: f32, closed: bool) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let (h, d) = (thick * 0.5, deep * 0.5);
    let nrm: Vec<P2> = (0..n)
        .map(|i| {
            let (a, c) = if closed { (path[(i + n - 1) % n], path[(i + 1) % n]) } else { (path[i.saturating_sub(1)], path[(i + 1).min(n - 1)]) };
            let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-9);
            [-dy / l, dx / l]
        })
        .collect();
    let pt = |i: usize, s: f32, w: f32| pl.at([path[i][0] + nrm[i][0] * h * s, path[i][1] + nrm[i][1] * h * s], w);
    let segs = if closed { n } else { n - 1 };
    for i in 0..segs {
        let j = (i + 1) % n;
        // The two edges of the bar (out and in across the path).
        for s in [1.0f32, -1.0] {
            let (ni, nj) = (pl.dir([nrm[i][0] * s, nrm[i][1] * s], 0.0), pl.dir([nrm[j][0] * s, nrm[j][1] * s], 0.0));
            let a = b.vertex(pt(i, s, -d), ni);
            b.vertex(pt(j, s, -d), nj);
            b.vertex(pt(j, s, d), nj);
            b.vertex(pt(i, s, d), ni);
            b.quad(a, a + 1, a + 2, a + 3);
        }
        // Its front and back.
        for s in [1.0f32, -1.0] {
            let wn = mul(pl.w, s);
            let a = b.vertex(pt(i, 1.0, d * s), wn);
            b.vertex(pt(j, 1.0, d * s), wn);
            b.vertex(pt(j, -1.0, d * s), wn);
            b.vertex(pt(i, -1.0, d * s), wn);
            b.quad(a, a + 1, a + 2, a + 3);
        }
    }
    if !closed {
        for (i, s) in [(0usize, -1.0f32), (n - 1, 1.0)] {
            let t = pl.dir([nrm[i][1] * s, -nrm[i][0] * s], 0.0);
            let a = b.vertex(pt(i, 1.0, -d), t);
            b.vertex(pt(i, -1.0, -d), t);
            b.vertex(pt(i, -1.0, d), t);
            b.vertex(pt(i, 1.0, d), t);
            b.quad(a, a + 1, a + 2, a + 3);
        }
    }
}

/// [`strip`] as a mesh of its own.
fn bar(pl: &Plane, path: &[P2], thick: f32, deep: f32, closed: bool) -> Mesh {
    let mut m = MeshBuilder::new();
    strip(&mut m, pl, path, thick, deep, closed);
    done(m)
}

/// The polygon `poly` of the plane as a plate from `w0` to `w1` out of it.
fn plate(pl: &Plane, poly: &[P2], w0: f32, w1: f32) -> Mesh {
    let mut m = b::extrude_axes(poly, w0, w1, [pl.u, pl.v, pl.w]);
    geo::transform(&mut m, [1.0; 3], pl.o);
    m
}

/// A pointed arch's curve from its left springing (-w/2, 0) over its point
/// (0, `rise`) to its right springing: two arcs struck from centres on the
/// springing line, `n` steps each (a `rise` of half the width or less is a
/// round arch).
fn arch(w: f32, rise: f32, n: u32) -> Vec<P2> {
    let hw = w * 0.5;
    let c = ((rise * rise - hw * hw) / w.max(1e-6)).max(0.0);
    let r = c + hw;
    let a1 = (-c / r.max(1e-6)).clamp(-1.0, 1.0).acos();
    let n = n.max(2);
    let at = |i: u32| {
        let a = sh::PI + (a1 - sh::PI) * i as f32 / n as f32;
        [c + r * a.cos(), r * a.sin()]
    };
    let mut pts: Vec<P2> = (0..=n).map(at).collect();
    pts.extend((0..n).rev().map(|i| {
        let p = at(i);
        [-p[0], p[1]]
    }));
    pts
}

/// A lancet's outline: jambs `hj` high under a pointed arch of `rise`,
/// `w` wide, its sill's middle at the origin (counter-clockwise).
fn lancet(w: f32, hj: f32, rise: f32, n: u32) -> Vec<P2> {
    let mut p = if hj > 1e-4 { vec![[-w * 0.5, 0.0], [w * 0.5, 0.0]] } else { Vec::new() };
    p.extend(arch(w, rise, n).into_iter().rev().map(|q| [q[0], q[1] + hj]));
    p
}

/// The wall over a pointed arch: from its springing line (the origin at
/// its middle) up to `top`, `w` wide, the arch cut out of it.
fn arch_head(w: f32, rise: f32, top: f32, n: u32) -> Vec<P2> {
    let mut p = arch(w, rise, n);
    p.push([w * 0.5, top]);
    p.push([-w * 0.5, top]);
    p
}

/// A foil's outline round the origin: `lobes` round lobes, each an arc of
/// radius `r` struck from a centre `d` out, meeting its neighbours in
/// cusps (closed, counter-clockwise; `turn` turns the first lobe from +x).
fn foil(lobes: u32, d: f32, r: f32, turn: f32, n: u32) -> Vec<P2> {
    let lobes = lobes.clamp(3, 8);
    let half = sh::PI / lobes as f32;
    // Where two lobes meet: on the line between them, `t` from the middle.
    let t = (d * half.cos() - (r * r - d * d * half.sin() * half.sin()).max(0.0).sqrt()).max(0.02 * r);
    let phi = (t * half.sin()).atan2(t * half.cos() - d);
    let n = n.max(3);
    let mut pts = Vec::with_capacity((lobes * n) as usize);
    for k in 0..lobes {
        let a = turn + k as f32 * 2.0 * half;
        for i in 0..n {
            let b2 = a - phi + 2.0 * phi * i as f32 / n as f32;
            pts.push([d * a.cos() + r * b2.cos(), d * a.sin() + r * b2.sin()]);
        }
    }
    pts
}

/// A circle of radius `r` round `c`, `n` points.
fn ring(c: P2, r: f32, n: u32) -> Vec<P2> {
    b::circle(r, n).into_iter().map(|p| [p[0] + c[0], p[1] + c[1]]).collect()
}

fn shifted(poly: Vec<P2>, by: P2) -> Vec<P2> {
    poly.into_iter().map(|p| [p[0] + by[0], p[1] + by[1]]).collect()
}

/// A square frustum `w0` wide at `y0` and `w1` wide `h` higher (0: a
/// point), flat-faced, its faces square to x and z.
fn taper(w0: f32, w1: f32, y0: f32, h: f32) -> Mesh {
    let k = std::f32::consts::SQRT_2 * 0.5;
    let mut m = sh::frustum(w0 * k, w1 * k, h, 4);
    sh::rotate(&mut m, [0.0, 1.0, 0.0], sh::TAU / 8.0);
    sh::flat_shade(&mut m);
    geo::transform(&mut m, [1.0; 3], [0.0, y0, 0.0]);
    m
}

fn moved(mut m: Mesh, by: V3) -> Mesh {
    geo::transform(&mut m, [1.0; 3], by);
    m
}

/// A low six-sided stud on the plane at `at`.
fn rivet(bins: &mut Bins, pl: &Plane, at: P2, r: f32) {
    bins.put(LIGHT, &plate(pl, &ring(at, r, 6), 0.0, r * 0.7));
}

/// A band round the pole's axis at height `y`: `w` square and `h` high,
/// `rivets` studs on each face.
fn band(bins: &mut Bins, w: f32, y: f32, h: f32, rivets: u32) {
    bins.iron(&sh::block([w, h, w], [0.0, y, 0.0]));
    for side in 0..4 {
        let pl = Plane::face(side, w * 0.5, y + h * 0.5);
        for i in 0..rivets {
            let u = ((i as f32 + 0.5) / rivets as f32 - 0.5) * w * 0.84;
            rivet(bins, &pl, [u, 0.0], (h * 0.26).min(0.022));
        }
    }
}

/// A length of the square shaft from `y0` to `y1`, `w` across: a recessed
/// core (tone `core`) between four corner posts, each with a pale arris,
/// and each face's panel closed at its top by a pointed arch.
fn shaft(bins: &mut Bins, w: f32, y0: f32, y1: f32, core: usize, steps: u32) {
    let post = w * 0.23;
    let inner = w - post;
    let h = y1 - y0;
    bins.put(core, &sh::block([inner, h, inner], [0.0, y0, 0.0]));
    let o = (w - post) * 0.5;
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        bins.iron(&sh::block([post, h, post], [sx * o, y0, sz * o]));
        // The rubbed arris: a thin pale fillet down the post's outer corner.
        let e = w * 0.5 - 0.003;
        bins.put(LIGHT, &sh::block([0.016, h, 0.016], [sx * e, y0, sz * e]));
    }
    let span = w - 2.0 * post;
    let rise = (span * 1.15).min(h * 0.4);
    let top = (rise + span * 0.4).min(h * 0.6);
    for side in 0..4 {
        let pl = Plane::face(side, inner * 0.5, y1 - top);
        bins.iron(&plate(&pl, &arch_head(span, rise, top, steps), 0.0, post * 0.5 - 0.006));
    }
}

/// A pin insulator standing on `at`: a dark pin, three porcelain sheds
/// (pale on top, shaded underneath) and a dark cap; `s` its scale. Gives
/// the point a wire is tied at (the groove under its head).
fn insulator(bins: &mut Bins, at: V3, s: f32, sides: u32) -> V3 {
    let p = |r: f32, y: f32| [r * s, y * s];
    bins.iron(&moved(b::revolve(&[p(0.0, 0.0), p(0.065, 0.0), p(0.065, 0.045), p(0.0, 0.045)], sides.min(10)), at));
    let pot = [
        p(0.0, 0.04),
        p(0.085, 0.04),
        p(0.19, 0.068),
        p(0.2, 0.1),
        p(0.12, 0.14),
        p(0.095, 0.152),
        p(0.16, 0.176),
        p(0.17, 0.204),
        p(0.105, 0.238),
        p(0.08, 0.248),
        p(0.125, 0.268),
        p(0.135, 0.294),
        p(0.08, 0.325),
        p(0.0, 0.325),
    ];
    bins.sorted(&moved(b::revolve(&pot, sides), at), [POT, POT, POT_SHADE]);
    let cap = [p(0.0, 0.32), p(0.052, 0.32), p(0.052, 0.348), p(0.03, 0.362), p(0.046, 0.388), p(0.03, 0.412), p(0.0, 0.42)];
    bins.put(DARK, &moved(b::revolve(&cap, sides.min(10)), at));
    [at[0], at[1] + 0.248 * s, at[2]]
}

/// A drop pendant hanging from `at` (an arm's underside): a collar, a bulb
/// and a point; `s` its scale.
fn pendant(bins: &mut Bins, at: V3, s: f32, sides: u32) {
    let p = |r: f32, y: f32| [r * s, y * s];
    let prof = [p(0.0, -0.22), p(0.03, -0.15), p(0.062, -0.085), p(0.04, -0.045), p(0.058, -0.03), p(0.058, 0.0), p(0.0, 0.0)];
    bins.iron(&moved(b::revolve(&prof, sides.min(8)), at));
}

/// A curved brace in the pole's own plane under an arm: from the shaft at
/// (`x0`, `y0`) up and out to the arm's underside at (`x1`, `y1`) (a
/// quarter of an ellipse, upright at the shaft and level at the arm), its
/// end curled into a volute, with a pierced roundel of `lobes` foils in the
/// corner between shaft and arm, and a corbel under its foot.
#[allow(clippy::too_many_arguments)]
fn brace(bins: &mut Bins, x0: f32, y0: f32, x1: f32, y1: f32, k: f32, lobes: u32, steps: u32) {
    let dir = (x1 - x0).signum();
    let (a, rise) = ((x1 - x0).abs(), y1 - y0);
    let pl = Plane::xy(0.0);
    let n = steps * 2;
    let path: Vec<P2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * sh::PI * 0.5;
            [x1 - dir * a * t.cos(), y0 + rise * t.sin()]
        })
        .collect();
    bins.iron(&bar(&pl, &path, 0.07 * k, 0.085 * k, false));
    // A thinner rib inside it, the brace's moulded edge.
    let inner: Vec<P2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * sh::PI * 0.5;
            [x1 - dir * (a - 0.085 * k) * t.cos(), y0 + (rise - 0.085 * k) * t.sin()]
        })
        .collect();
    bins.put(DARK, &bar(&pl, &inner, 0.03 * k, 0.05 * k, false));
    // The roundel in the corner: a ring, and a foil pierced through it.
    let r = 0.18 * a.min(rise);
    let c = [x0 + dir * (r + 0.01 * k), y1 - r - 0.005];
    let t = 0.036 * k;
    bins.iron(&bar(&pl, &ring(c, r - t * 0.5, steps * 3), t, 0.07 * k, true));
    let (fd, fr) = if lobes == 3 { (0.5, 0.47) } else { (0.52, 0.46) };
    let q = r - t;
    let turn = if lobes == 3 { sh::PI * 0.5 } else { sh::PI * 0.25 };
    bins.iron(&bar(&pl, &shifted(foil(lobes, fd * q, fr * q - 0.012 * k, turn, steps), c), 0.024 * k, 0.05 * k, true));
    // The volute at the arm's end of the brace.
    let turns = steps * 3;
    let curl: Vec<P2> = (0..=turns)
        .map(|i| {
            let t = i as f32 / turns as f32;
            let (ang, rr) = (sh::PI * 0.5 - dir * t * sh::PI * 1.6, 0.085 * k * (1.0 - 0.7 * t));
            [x1 + dir * 0.02 * k + rr * ang.cos() * dir.abs(), y1 - 0.095 * k + rr * ang.sin()]
        })
        .collect();
    bins.iron(&bar(&pl, &curl, 0.03 * k, 0.07 * k, false));
    // A cusp on the brace's hollow side, pointing into the open.
    let tq = sh::PI * 0.27;
    let at = [x1 - dir * a * tq.cos(), y0 + rise * tq.sin()];
    let tip = [at[0] + dir * 0.17 * k, at[1] - 0.13 * k];
    bins.iron(&plate(&pl, &[[at[0] - dir * 0.02, at[1] - 0.07 * k], tip, [at[0] + dir * 0.06 * k, at[1] + 0.03 * k]], -0.025 * k, 0.025 * k));
    // The corbel the brace stands on, and its drop.
    bins.iron(&b::cbox([0.1 * k, 0.1 * k, 0.16 * k], [x0 + dir * 0.02 * k, y0 - 0.02 * k, 0.0]));
    pendant(bins, [x0 + dir * 0.03 * k, y0 - 0.07 * k, 0.0], 0.55 * k, 8);
}

/// A cross-arm's beam from `x0` to `x1` (x0 < x1) at height `y` (its
/// middle), `w` across and `h` high, with riveted straps at its ends.
fn beam(bins: &mut Bins, x0: f32, x1: f32, y: f32, w: f32, h: f32) {
    bins.iron(&b::cbox([x1 - x0, h, w], [(x0 + x1) * 0.5, y, 0.0]));
    // A pale moulding along each side's top edge, the beam's chamfer.
    for sz in [-1.0f32, 1.0] {
        bins.put(LIGHT, &b::cbox([x1 - x0 - 0.02, 0.014, 0.014], [(x0 + x1) * 0.5, y + h * 0.5 - 0.004, sz * (w * 0.5 - 0.002)]));
    }
    for x in [x0 + 0.07, x1 - 0.07] {
        strap(bins, x, y, w, h);
    }
}

/// An iron strap round a beam at `x`, a bolt head on each side.
fn strap(bins: &mut Bins, x: f32, y: f32, w: f32, h: f32) {
    bins.iron(&b::cbox([0.11, h + 0.035, w + 0.035], [x, y, 0.0]));
    for sz in [-1.0f32, 1.0] {
        let pl = Plane { o: [x, y, sz * (w * 0.5 + 0.0175)], u: [sz, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, sz] };
        rivet(bins, &pl, [0.0, 0.0], 0.024);
    }
}

/// A die face's blind tracery: a pointed niche with a dark back, a
/// moulding round it, two lancet lights and an oculus, the quoins' joints
/// either side, hatching (more on the faces in shade: `shade` 0..1) and a
/// crack. The plane's origin is the face's bottom middle.
#[allow(clippy::too_many_arguments)]
fn niche(bins: &mut Bins, pl: &Plane, wd: f32, hd: f32, k: f32, shade: f32, seed: u32, steps: u32) {
    let (wn, v0) = (wd * 0.6, hd * 0.09);
    let (hj, rise) = (hd * 0.44, hd * 0.36);
    let at = pl.moved(0.0, v0, 0.0);
    bins.put(ROCK_DARK, &plate(&at, &lancet(wn, hj, rise, steps), 0.0, 0.006));
    // The moulding round the niche and its sill.
    let mut round = vec![[-wn * 0.5, 0.0]];
    round.extend(arch(wn, rise, steps).into_iter().map(|q| [q[0], q[1] + hj]));
    round.push([wn * 0.5, 0.0]);
    bins.stone(&bar(&at.moved(0.0, 0.0, 0.022 * k), &round, 0.055 * k, 0.06 * k, false));
    bins.stone(&plate(&at, &shifted(b::rect(wn + 0.16 * k, 0.06 * k), [0.0, -0.03 * k]), 0.0, 0.07 * k));
    // Two lights, the mullion between them and the oculus in the head.
    let wl = wn * 0.33;
    let (hl, rl) = (hj * 0.98, wl * 1.05);
    for side in [-1.0f32, 1.0] {
        let light = at.moved(side * wn * 0.215, 0.035 * k, 0.0);
        bins.put(INK, &plate(&light, &lancet(wl, hl, rl, steps), 0.006, 0.011));
        let mut edge = vec![[-wl * 0.5, 0.0]];
        edge.extend(arch(wl, rl, steps).into_iter().map(|q| [q[0], q[1] + hl]));
        edge.push([wl * 0.5, 0.0]);
        bins.put(ROCK, &bar(&light.moved(0.0, 0.0, 0.017 * k), &edge, 0.022 * k, 0.03 * k, false));
    }
    let eye = [0.0, hj + rise * 0.47];
    bins.put(INK, &plate(&at, &ring(eye, wn * 0.085, steps * 2), 0.006, 0.011));
    bins.put(ROCK, &bar(&at.moved(0.0, 0.0, 0.017 * k), &ring(eye, wn * 0.1, steps * 2), 0.02 * k, 0.03 * k, true));
    // The quoins either side: the courses' joints as ink lines.
    let (edge, margin) = (wd * 0.5, (wd - wn) * 0.5 - 0.04 * k);
    for side in [-1.0f32, 1.0] {
        for (i, f) in [0.3f32, 0.56, 0.8].into_iter().enumerate() {
            let v = hd * f + sh::range(seed, i as u32, 7, -0.02, 0.02);
            let (ua, ub) = (side * edge, side * (edge - margin * sh::range(seed, i as u32, 8 + (side > 0.0) as u32, 0.7, 1.0)));
            bins.put(INK, &bar(&pl.moved(0.0, 0.0, 0.002), &[[ua, v], [ub, v]], 0.011, 0.004, false));
        }
    }
    // Pen hatching: short slanting strokes on the margins.
    let strokes = (2.0 + shade * 9.0) as u32;
    for i in 0..strokes {
        let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x4a7c, i, c, a, e);
        let side = if r(1, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
        let (u, v, l) = (side * (edge - margin * r(2, 0.15, 0.85)), hd * r(3, 0.08, 0.9), r(4, 0.05, 0.11) * k);
        bins.put(INK, &bar(&pl.moved(0.0, 0.0, 0.002), &[[u, v], [u + l * 0.45, v + l]], 0.007, 0.004, false));
    }
    // A crack wandering down from the head.
    let mut crack = Vec::new();
    let (mut u, mut v) = (sh::range(seed, 1, 21, -0.3, 0.3) * wd, hd * 0.99);
    for i in 0..5 {
        crack.push([u, v]);
        u = (u + sh::range(seed, i, 22, -0.07, 0.07) * wd).clamp(-edge * 0.9, edge * 0.9);
        v -= sh::range(seed, i, 23, 0.03, 0.09) * hd;
    }
    bins.put(INK, &bar(&pl.moved(0.0, 0.0, 0.003), &crack, 0.008, 0.004, false));
}

/// The stone plinth: two steps of separate blocks over a dark bed, a base
/// course, the die with its niches, and a cap that overhangs and slopes in
/// to a top block. Gives its top's height and the cap's lip (its half
/// width and the height of its top edge).
fn plinth(bins: &mut Bins, k: f32, hs: f32, seed: u32, steps: u32) -> (f32, f32, f32) {
    let mut y0 = 0.0;
    for (tier, (w, h)) in [(1.5 * k, 0.37 * hs), (1.24 * k, 0.27 * hs)].into_iter().enumerate() {
        bins.put(INK, &sh::block([w - 0.05, h - 0.03, w - 0.05], [0.0, y0, 0.0]));
        let cell = w / 3.0;
        for i in 0..3u32 {
            for j in 0..3u32 {
                if i == 1 && j == 1 {
                    continue;
                }
                let id = tier as u32 * 16 + i * 4 + j;
                let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x57e9, id, c, a, e);
                let size = [cell - 0.012, h - r(1, 0.0, 0.02), cell - 0.012];
                let at = [(i as f32 - 1.0) * cell + r(2, -0.006, 0.006), y0, (j as f32 - 1.0) * cell + r(3, -0.006, 0.006)];
                bins.stone(&b::rounded_box(size, 0.028 * k, 2, at));
            }
        }
        y0 += h;
    }
    let (wb, hb) = (1.08 * k, 0.11 * hs);
    bins.stone(&b::rounded_box([wb, hb, wb], 0.025 * k, 2, [0.0, y0, 0.0]));
    y0 += hb;
    let (wd, hd) = (0.98 * k, 0.95 * hs);
    bins.stone(&sh::block([wd, hd, wd], [0.0, y0, 0.0]));
    for side in 0..4 {
        // The faces that look along -x and -z are the ones in shade.
        let shade = if side >= 2 { 1.0 } else { 0.25 };
        niche(bins, &Plane::face(side, wd * 0.5, y0), wd, hd, k, shade, seed.wrapping_add(side * 77), steps);
    }
    y0 += hd;
    let (wc, hc) = (1.24 * k, 0.09 * hs);
    bins.stone(&sh::block([wc, hc, wc], [0.0, y0, 0.0]));
    // The lip's joints: an ink tick or two on each side.
    for side in 0..4 {
        let pl = Plane::face(side, wc * 0.5 + 0.002, y0);
        for i in 0..2u32 {
            let u = sh::range(seed ^ 0x11, side * 4 + i, 1, -0.4, 0.4) * wc;
            bins.put(INK, &bar(&pl, &[[u, 0.0], [u + 0.01, hc]], 0.009, 0.004, false));
        }
    }
    y0 += hc;
    let lip = y0;
    let (wt, ht) = (0.64 * k, 0.22 * hs);
    bins.stone(&taper(wc, wt, y0, ht));
    y0 += ht;
    let top = 0.1 * hs;
    bins.stone(&sh::block([0.56 * k, top, 0.56 * k], [0.0, y0, 0.0]));
    (y0 + top, wc * 0.5, lip)
}

/// The lantern-shaped transformer hanging at (`x`, `y`) (its body's
/// middle): an eight-sided cage of glowing lancets between a ribbed dome
/// and a bowl, on swan-neck pipes from the shaft. Gives its top (where the
/// feed comes in).
fn lantern(bins: &mut Bins, x: f32, y: f32, k: f32, half: f32, round: u32, steps: u32) -> V3 {
    let (r, h) = (0.3 * k, 0.52 * k);
    let (y0, y1) = (y - h * 0.5, y + h * 0.5);
    let at = [x, 0.0, 0.0];
    // The cage: a dark eight-sided drum with a lit lancet on every face.
    let mut drum = sh::frustum(r, r, h, 8);
    sh::rotate(&mut drum, [0.0, 1.0, 0.0], sh::TAU / 16.0);
    sh::flat_shade(&mut drum);
    bins.put(DARK, &moved(drum, [x, y0, 0.0]));
    let apothem = r * (sh::TAU / 16.0).cos();
    let wf = 2.0 * r * (sh::TAU / 16.0).sin();
    for i in 0..8u32 {
        let a = i as f32 / 8.0 * sh::TAU;
        let (w, u) = ([a.cos(), 0.0, -a.sin()], [-a.sin(), 0.0, -a.cos()]);
        let pl = Plane { o: add([x, y0 + h * 0.12, 0.0], mul(w, apothem)), u, v: [0.0, 1.0, 0.0], w };
        bins.put(GLOW, &plate(&pl, &lancet(wf * 0.46, h * 0.5, wf * 0.42, steps), 0.0, 0.008));
        let mut edge = vec![[-wf * 0.23, 0.0]];
        edge.extend(arch(wf * 0.46, wf * 0.42, steps).into_iter().map(|q| [q[0], q[1] + h * 0.5]));
        edge.push([wf * 0.23, 0.0]);
        bins.put(MID, &bar(&pl.moved(0.0, 0.0, 0.012), &edge, 0.02 * k, 0.026 * k, false));
        // A rib up each corner of the cage.
        let c = a + sh::TAU / 16.0;
        bins.iron(&b::rod([x + r * c.cos(), y0, -r * c.sin()], [x + r * c.cos(), y1, -r * c.sin()], 0.016 * k, 5));
    }
    // The rims, the ribbed dome with its knop, and the bowl with its drop.
    let rim = |yy: f32| b::revolve(&[[0.0, yy], [r * 1.14, yy], [r * 1.14, yy + 0.05 * k], [0.0, yy + 0.05 * k]], round);
    bins.iron(&moved(rim(y1), at));
    bins.iron(&moved(rim(y0 - 0.05 * k), at));
    let dome: Vec<P2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32 * sh::PI * 0.5;
            [r * 1.02 * t.cos(), y1 + 0.05 * k + 0.24 * k * t.sin()]
        })
        .collect();
    let mut prof = vec![[0.0, y1 + 0.05 * k]];
    prof.extend(dome);
    bins.iron(&moved(b::revolve(&prof, round), at));
    let top = y1 + 0.29 * k;
    bins.iron(&moved(b::revolve(&[[0.0, top - 0.01], [0.07 * k, top - 0.01], [0.07 * k, top + 0.03 * k], [0.035 * k, top + 0.05 * k], [0.05 * k, top + 0.08 * k], [0.0, top + 0.1 * k]], 8), at));
    for i in 0..8u32 {
        let a = i as f32 / 8.0 * sh::TAU + sh::TAU / 16.0;
        let path: Vec<V3> = (0..=steps)
            .map(|j| {
                let t = j as f32 / steps as f32 * sh::PI * 0.5;
                let rr = r * 1.04 * t.cos();
                [x + rr * a.cos(), y1 + 0.05 * k + 0.25 * k * t.sin(), -rr * a.sin()]
            })
            .collect();
        bins.put(LIGHT, &sh::tube(&path, |_| 0.012 * k, 4));
    }
    let bowl: Vec<P2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32 * sh::PI * 0.5;
            [r * 0.98 * t.sin(), y0 - 0.05 * k - 0.2 * k * t.cos()]
        })
        .collect();
    let mut under = vec![[0.0, y0 - 0.25 * k]];
    under.extend(bowl.into_iter().skip(1));
    under.push([0.0, y0 - 0.05 * k]);
    bins.iron(&moved(b::revolve(&under, round), at));
    pendant(bins, [x, y0 - 0.24 * k, 0.0], 0.7 * k, 8);
    // The swan necks: two pipes from the dome up, over and into the shaft,
    // and two from the bowl down, round and back to it.
    for sz in [-1.0f32, 1.0] {
        let z = sz * 0.07 * k;
        let (px, py) = (x - 0.1 * k, top - 0.04 * k);
        let n = steps * 2;
        let up: Vec<V3> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32 * sh::PI * 0.5;
                [half + (px - half) * t.cos(), py + 0.3 * k * t.sin(), z]
            })
            .collect();
        bins.iron(&sh::tube(&up, |_| 0.03 * k, 6));
        let (qx, qy) = (x - 0.05 * k, y0 - 0.2 * k);
        let down: Vec<V3> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32 * sh::PI * 0.5;
                [half + (qx - half) * t.cos(), qy - 0.32 * k * t.sin(), z]
            })
            .collect();
        bins.iron(&sh::tube(&down, |_| 0.034 * k, 6));
    }
    // The straps that hold the pipes to the shaft.
    for yy in [top + 0.26 * k, y0 - 0.52 * k] {
        bins.iron(&b::cbox([0.07 * k, 0.09 * k, 0.26 * k], [half + 0.02 * k, yy, 0.0]));
    }
    [x, top + 0.1 * k, 0.0]
}

/// The junction box standing off the shaft's -z face on two straps, its
/// lancet door looking along -x, a pipe from its top into the shaft and
/// its conduits running down to `foot` (the stone they reach), `out` from
/// the axis.
#[allow(clippy::too_many_arguments)]
fn junction(bins: &mut Bins, y: f32, k: f32, half: f32, foot: f32, out: f32, steps: u32, seed: u32) {
    let size = [0.24 * k, 0.62 * k, 0.44 * k];
    let c = [-0.1 * k, y, -out];
    bins.iron(&b::cbox(size, c));
    // Its lid, a little wider, and a plinth under it.
    bins.iron(&b::cbox([size[0] + 0.04 * k, 0.045 * k, size[2] + 0.04 * k], [c[0], c[1] + size[1] * 0.5 + 0.02 * k, c[2]]));
    bins.iron(&b::cbox([size[0] + 0.03 * k, 0.04 * k, size[2] + 0.03 * k], [c[0], c[1] - size[1] * 0.5 - 0.018 * k, c[2]]));
    // The door: a sunk lancet panel with a moulding, a stud at each corner.
    let door = Plane { o: [c[0] - size[0] * 0.5, c[1] - size[1] * 0.36, c[2]], u: [0.0, 0.0, 1.0], v: [0.0, 1.0, 0.0], w: [-1.0, 0.0, 0.0] };
    let (wl, hl, rl) = (size[2] * 0.5, size[1] * 0.4, size[2] * 0.36);
    bins.put(INK, &plate(&door, &lancet(wl, hl, rl, steps), 0.0, 0.006));
    let mut edge = vec![[-wl * 0.5, 0.0]];
    edge.extend(arch(wl, rl, steps).into_iter().map(|q| [q[0], q[1] + hl]));
    edge.push([wl * 0.5, 0.0]);
    edge.push([-wl * 0.5, 0.0]);
    bins.iron(&bar(&door.moved(0.0, 0.0, 0.012), &edge, 0.024 * k, 0.026 * k, false));
    for (su, sv) in [(-1.0f32, 0.0f32), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
        rivet(bins, &door, [su * size[2] * 0.4, -size[1] * 0.08 + sv * size[1] * 0.86], 0.016 * k);
    }
    // Two straps to the shaft.
    for dy in [-0.17f32, 0.17] {
        let (z0, z1) = (c[2] + size[2] * 0.5, -half);
        bins.iron(&b::cbox([0.05 * k, 0.07 * k, z1 - z0], [c[0] + 0.02 * k, y + dy * k, (z0 + z1) * 0.5]));
        bins.iron(&b::cbox([half * 2.0 + 0.05 * k, 0.07 * k, 0.03 * k], [0.0, y + dy * k, -half - 0.012 * k]));
    }
    // The pipe from its top up and into the shaft.
    let top = y + size[1] * 0.5 + 0.04 * k;
    let n = steps * 2;
    let rise: Vec<V3> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * sh::PI * 0.5;
            let (z0, z1) = (c[2] + size[2] * 0.2, -half);
            [c[0], top + 0.34 * k * t.sin(), z1 + (z0 - z1) * t.cos()]
        })
        .collect();
    bins.iron(&sh::tube(&rise, |_| 0.03 * k, 6));
    // The conduits down to the stone, held by a saddle half way.
    let bottom = y - size[1] * 0.5 - 0.03 * k;
    for (i, dx) in [-0.06f32, 0.03].into_iter().enumerate() {
        let (px, pz) = (c[0] + dx * k, c[2] - size[2] * 0.12 + i as f32 * size[2] * 0.26);
        let sway = sh::range(seed, i as u32, 31, -0.02, 0.02);
        let path = [[px, bottom, pz], [px + sway, (bottom + foot) * 0.5, pz], [px, foot, pz]];
        bins.iron(&sh::tube(&path, |_| 0.034 * k, 6));
    }
    bins.iron(&b::cbox([0.2 * k, 0.05 * k, 0.3 * k], [c[0] - 0.01 * k, (bottom + foot) * 0.5 + 0.1 * k, c[2] + size[2] * 0.02]));
}

/// A five-lobed ivy leaf at `at` in the frame (`u` across, `v` along its
/// length, `n` its face), `size` long: shown from both sides.
fn ivy_leaf(b: &mut MeshBuilder, at: V3, u: V3, v: V3, n: V3, size: f32) {
    const EDGE: [P2; 12] = [[0.0, 0.0], [0.28, 0.02], [0.56, 0.3], [0.3, 0.42], [0.43, 0.8], [0.15, 0.7], [0.0, 1.0], [-0.15, 0.7], [-0.43, 0.8], [-0.3, 0.42], [-0.56, 0.3], [-0.28, 0.02]];
    let p = |q: P2| add(at, add(mul(u, q[0] * size), mul(v, q[1] * size)));
    for s in [1.0f32, -1.0] {
        let nn = normalize([n[0] * s, n[1] * s + 0.7, n[2] * s]);
        let c = b.vertex(p([0.0, 0.42]), nn);
        for q in EDGE {
            b.vertex(p(q), nn);
        }
        for i in 0..12u32 {
            let (a, e) = (c + 1 + i, c + 1 + (i + 1) % 12);
            // Counter-clockwise seen from the side this copy faces.
            let front = dot(cross(u, v), n) * s > 0.0;
            if front { b.tri(c, a, e) } else { b.tri(c, e, a) }
        }
    }
}

/// A cluster of `count` ivy leaves on the plane round (0, 0), `spread`
/// across and up, hanging mostly downward.
fn ivy(bins: &mut Bins, pl: &Plane, spread: P2, count: u32, k: f32, seed: u32) {
    let mut leaves = [MeshBuilder::new(), MeshBuilder::new()];
    for i in 0..count {
        let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x1f7, i, c, a, e);
        let at = pl.at([r(1, -0.5, 0.5) * spread[0], r(2, -0.5, 0.5) * spread[1]], r(3, 0.025, 0.07));
        // Its length points down and aside, tipped a little off the wall.
        let a = -sh::PI * 0.5 + r(4, -1.1, 1.1);
        let v = normalize(pl.dir([a.cos(), a.sin()], r(5, 0.1, 0.45)));
        let u = normalize(cross(v, pl.w));
        let n = cross(u, v);
        ivy_leaf(&mut leaves[usize::from(r(6, 0.0, 1.0) < 0.3)], at, u, v, n, r(7, 0.09, 0.15) * k);
    }
    let [a, c] = leaves;
    bins.put(IVY, &a.finish());
    bins.put(IVY_DARK, &c.finish());
}

/// A tuft of grass at (`x`, `z`): thin blades leaning out from one foot.
fn tuft(bins: &mut Bins, x: f32, z: f32, k: f32, seed: u32, id: u32, blades: u32) {
    let mut out = [MeshBuilder::new(), MeshBuilder::new()];
    for i in 0..blades {
        let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x6a55, id * 64 + i, c, a, e);
        let (yaw, h, w, lean) = (r(1, 0.0, sh::TAU), r(2, 0.1, 0.3) * k, r(3, 0.012, 0.022) * k, r(4, 0.03, 0.14) * k);
        let (dx, dz) = (yaw.cos(), yaw.sin());
        let b = &mut out[usize::from(r(5, 0.0, 1.0) < 0.4)];
        let foot = [x + r(6, -0.04, 0.04), 0.0, z + r(7, -0.04, 0.04)];
        // Across the blade (level, square to its lean) and three steps up it.
        let side = [-dz, 0.0, dx];
        let n = normalize([dx * 0.4, 1.0, dz * 0.4]);
        let base = b.mesh.vertices.len() as u32;
        for j in 0..=3u32 {
            let t = j as f32 / 3.0;
            let c = [foot[0] + dx * lean * t * t, h * t, foot[2] + dz * lean * t * t];
            let half = w * 0.5 * (1.0 - t * 0.95);
            b.vertex(add(c, mul(side, -half)), n);
            b.vertex(add(c, mul(side, half)), n);
        }
        for j in 0..3u32 {
            let a = base + j * 2;
            b.quad(a, a + 1, a + 3, a + 2);
            b.quad(a + 1, a, a + 2, a + 3);
        }
    }
    let [a, c] = out;
    bins.put(GRASS, &a.finish());
    bins.put(GRASS_DARK, &c.finish());
}

/// One pole to build.
struct Spec {
    /// Its height to the spike's tip (m) and its sections' scale.
    height: f32,
    k: f32,
    /// Its tiers of cross-arms: the first is the full arm at the top; the
    /// others are a long arm on the near side and a short one on the far
    /// side, each lower than the last.
    tiers: u32,
    /// Whether it carries the lantern, and how much ivy and grass.
    lantern: bool,
    growth: f32,
    seed: u32,
    /// The mesh density (1 at High).
    d: f32,
}

/// Where a pole's wires are tied (in its own frame).
#[derive(Default)]
struct Ties {
    /// Each arm's insulators' grooves, from the near (-x) end outward in.
    near: Vec<Vec<V3>>,
    far: Vec<Vec<V3>>,
    /// The pole's head (where the droppers go in), its collar and the
    /// lantern's top.
    head: [V3; 2],
    collar: V3,
    lantern: Option<V3>,
}

/// One pole in its own frame (its arms along x, standing on the origin).
fn pole(bins: &mut Bins, s: &Spec) -> Ties {
    let (k, hs) = (s.k, s.height / HEIGHT);
    let round = ((16.0 * s.d) as u32).max(8);
    let steps = ((7.0 * s.d) as u32).max(3);
    let mut ties = Ties::default();

    // The stone.
    let (y1, lip, lip_y) = plinth(bins, k, hs, s.seed, steps);

    // The iron foot: a plate, a box with pointed panels and a tapering neck.
    bins.iron(&sh::block([0.6 * k, 0.05 * hs, 0.6 * k], [0.0, y1, 0.0]));
    let (wf, hf) = (0.5 * k, 0.22 * hs);
    bins.iron(&sh::block([wf, hf, wf], [0.0, y1 + 0.05 * hs, 0.0]));
    for side in 0..4 {
        let pl = Plane::face(side, wf * 0.5, y1 + 0.075 * hs);
        for su in [-1.0f32, 1.0] {
            bins.put(INK, &plate(&pl.moved(su * wf * 0.23, 0.0, 0.0), &lancet(wf * 0.28, hf * 0.3, wf * 0.3, steps), 0.0, 0.005));
        }
        rivet(bins, &pl, [0.0, hf * 0.62], 0.02 * k);
    }
    let y2 = y1 + 0.05 * hs + hf;
    bins.iron(&taper(wf, 0.37 * k, y2, 0.13 * hs));
    let y3 = y2 + 0.13 * hs;

    // The shaft, its bands and its collar.
    let (w, half) = (0.335 * k, 0.1675 * k);
    let collar = 4.45 * hs;
    let mid = (y3 + collar) * 0.5;
    band(bins, 0.4 * k, y3, 0.07 * k, 2);
    shaft(bins, w, y3 + 0.07 * k, mid, DARK, steps);
    band(bins, 0.39 * k, mid, 0.06 * k, 2);
    shaft(bins, w, mid + 0.06 * k, collar, DARK, steps);
    band(bins, 0.44 * k, collar, 0.11 * k, 3);
    bins.iron(&sh::block([0.4 * k, 0.03 * k, 0.4 * k], [0.0, collar + 0.11 * k, 0.0]));
    ties.collar = [0.0, collar + 0.1 * k, 0.0];

    // The openwork upper shaft: the same posts round an ink core.
    let cross_y = 5.95 * hs;
    let up0 = collar + 0.14 * k;
    let wu = 0.3 * k;
    let half_way = (up0 + cross_y) * 0.5;
    shaft(bins, wu, up0, half_way, INK, steps);
    band(bins, 0.33 * k, half_way, 0.035 * k, 0);
    shaft(bins, wu, half_way + 0.035 * k, cross_y, INK, steps);

    // The crossing block the top arm goes through, a lozenge on each face.
    let (wb, hb) = (0.37 * k, 0.43 * hs);
    band(bins, 0.4 * k, cross_y, 0.04 * k, 0);
    bins.iron(&sh::block([wb, hb, wb], [0.0, cross_y + 0.04 * k, 0.0]));
    for side in 0..4 {
        let pl = Plane::face(side, wb * 0.5, cross_y + 0.04 * k + hb * 0.5);
        let (a, c) = (wb * 0.22, hb * 0.3);
        bins.put(LIGHT, &bar(&pl.moved(0.0, 0.0, 0.008), &[[0.0, -c], [a, 0.0], [0.0, c], [-a, 0.0]], 0.018 * k, 0.016, true));
        bins.put(INK, &plate(&pl, &[[0.0, -c * 0.5], [a * 0.5, 0.0], [0.0, c * 0.5], [-a * 0.5, 0.0]], 0.0, 0.005));
    }
    let arm_y = cross_y + 0.04 * k + hb * 0.5;
    let block_top = cross_y + 0.04 * k + hb;
    band(bins, 0.41 * k, block_top, 0.04 * k, 0);

    // The tabernacle: four gables over pointed openings between corner
    // pinnacles, round an ink core.
    let t0 = block_top + 0.04 * k;
    let (wt, ht) = (0.32 * k, 0.2 * hs);
    bins.put(INK, &sh::block([wt * 0.78, ht * 1.5, wt * 0.78], [0.0, t0, 0.0]));
    for side in 0..4 {
        let pl = Plane::face(side, wt * 0.5 - 0.02 * k, t0);
        let (wo, ro) = (wt * 0.52, ht * 0.86);
        let mut gable = vec![[-wt * 0.5, 0.0], [-wo * 0.5, 0.0]];
        gable.extend(arch(wo, ro, steps).into_iter().skip(1));
        gable.extend([[wt * 0.5, 0.0], [wt * 0.5, ht], [0.0, ht * 1.95], [-wt * 0.5, ht]]);
        bins.iron(&plate(&pl, &gable, 0.0, 0.02 * k));
        // The gable's pale coping.
        bins.put(LIGHT, &bar(&pl.moved(0.0, 0.0, 0.016 * k), &[[-wt * 0.5, ht], [0.0, ht * 1.95], [wt * 0.5, ht]], 0.02 * k, 0.03 * k, false));
    }
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let o = wt * 0.5 - 0.005 * k;
        let post = 0.055 * k;
        bins.iron(&sh::block([post, ht * 1.15, post], [sx * o, t0, sz * o]));
        bins.iron(&moved(taper(post * 1.5, 0.0, t0 + ht * 1.15, 0.2 * k), [sx * o, 0.0, sz * o]));
    }
    ties.head = [[-0.08 * k, t0 + ht * 0.3, 0.0], [0.08 * k, t0 + ht * 0.3, 0.0]];

    // The spire: a slender pyramid, a knop and a spike.
    let s0 = t0 + ht * 1.5;
    let tip = s.height;
    let knop = s0 + (tip - s0) * 0.66;
    bins.iron(&taper(wt * 0.62, 0.05 * k, s0, knop - s0));
    bins.iron(&moved(b::revolve(&[[0.0, -0.04 * k], [0.05 * k, -0.035 * k], [0.085 * k, 0.0], [0.05 * k, 0.035 * k], [0.0, 0.04 * k]], round.min(10)), [0.0, knop, 0.0]));
    bins.iron(&moved(sh::frustum(0.04 * k, 0.0, tip - knop - 0.02 * k, 6), [0.0, knop + 0.02 * k, 0.0]));

    // The arms, their braces, insulators and pendants.
    let (aw, ah) = (0.15 * k, 0.19 * k);
    let reach = 2.4 * k;
    beam(bins, -reach, reach, arm_y, aw, ah);
    let pot = 0.95 * k;
    let (mut near, mut far) = (Vec::new(), Vec::new());
    let places: &[f32] = if s.tiers > 1 { &[0.11, 0.72] } else { &[0.14] };
    for inset in places {
        let x = reach - inset * k;
        near.push(insulator(bins, [-x, arm_y + ah * 0.5, 0.0], pot, round));
        far.push(insulator(bins, [x, arm_y + ah * 0.5, 0.0], pot, round));
        for sx in [-1.0f32, 1.0] {
            pendant(bins, [sx * x, arm_y - ah * 0.5, 0.0], k, 8);
            if *inset > 0.5 {
                strap(bins, sx * x, arm_y, aw, ah);
            }
        }
    }
    ties.near.push(near);
    ties.far.push(far);
    let drop = (1.12 * hs).min(arm_y - collar - 0.3 * k);
    for sx in [-1.0f32, 1.0] {
        brace(bins, sx * wu * 0.5, arm_y - ah * 0.5 - drop, sx * reach * 0.64, arm_y - ah * 0.5, k, 4, steps);
    }
    for tier in 1..s.tiers {
        let ty = arm_y - (1.02 + (tier - 1) as f32 * 0.9) * hs;
        // The long arm on the near side.
        let long = 2.3 * k;
        beam(bins, -long, -wu * 0.5, ty, aw * 0.93, ah * 0.93);
        strap(bins, -wu * 0.5 - 0.08, ty, aw, ah);
        let mut tied = Vec::new();
        for inset in [0.11f32, 0.86] {
            let x = long - inset * k;
            tied.push(insulator(bins, [-x, ty + ah * 0.465, 0.0], pot * 0.95, round));
            pendant(bins, [-x, ty - ah * 0.465, 0.0], k, 8);
        }
        ties.near.push(tied);
        brace(bins, -wu * 0.5, ty - ah * 0.5 - 0.62 * hs, -long * 0.56, ty - ah * 0.5, k, 3, steps);
        // The short arm on the far side, a little lower.
        let (short, sy) = (1.68 * k, ty - 0.22 * hs);
        beam(bins, wu * 0.5, short, sy, aw * 0.8, ah * 0.8);
        strap(bins, wu * 0.5 + 0.08, sy, aw * 0.85, ah * 0.85);
        ties.far.push(vec![insulator(bins, [short - 0.13 * k, sy + ah * 0.4, 0.0], pot * 0.95, round)]);
        pendant(bins, [short - 0.13 * k, sy - ah * 0.4, 0.0], k, 8);
        brace(bins, wu * 0.5, sy - ah * 0.4 - 0.4 * hs, short * 0.5, sy - ah * 0.4, k, 3, steps);
        // The lantern hangs under the first short arm.
        if s.lantern && tier == 1 {
            ties.lantern = Some(lantern(bins, 0.82 * k, sy - 1.02 * hs, k, half, round, steps));
        }
    }

    // The junction box and its conduits.
    let out = if s.lantern { 0.62 * k } else { lip + 0.1 * k };
    let (box_y, foot) = if s.lantern { (3.0 * hs, lip_y + 0.06 * hs) } else { (3.3 * hs, 0.64 * hs) };
    junction(bins, box_y, k, half, foot, out, steps, s.seed);

    // Ivy on the plinth and grass round its foot.
    if s.growth > 0.0 {
        let n = |c: f32| (c * s.growth * s.d.max(0.5)) as u32;
        let die = 0.75 * hs + 0.95 * hs;
        // Over the cap's near corner and down the die's shaded face.
        ivy(bins, &Plane::face(3, 0.62 * k, die).moved(0.3 * k, 0.0, 0.0), [0.5 * k, 0.5 * hs], n(13.0), k, s.seed);
        ivy(bins, &Plane::face(3, 0.5 * k, die - 0.45 * hs).moved(0.36 * k, 0.0, 0.0), [0.26 * k, 0.5 * hs], n(6.0), k, s.seed ^ 0x2);
        ivy(bins, &Plane::face(0, 0.62 * k, die).moved(-0.42 * k, 0.03, 0.0), [0.3 * k, 0.34 * hs], n(6.0), k, s.seed ^ 0x3);
        ivy(bins, &Plane::face(0, 0.5 * k, die - 0.3 * hs).moved(0.44 * k, 0.0, 0.0), [0.14 * k, 0.4 * hs], n(4.0), k, s.seed ^ 0x4);
        // By the steps.
        ivy(bins, &Plane::face(3, 0.77 * k, 0.4 * hs).moved(0.5 * k, 0.0, 0.0), [0.5 * k, 0.5 * hs], n(8.0), k, s.seed ^ 0x5);
        ivy(bins, &Plane::face(0, 0.77 * k, 0.36 * hs).moved(0.56 * k, 0.0, 0.0), [0.34 * k, 0.44 * hs], n(5.0), k, s.seed ^ 0x6);
        ivy(bins, &Plane::face(0, 0.77 * k, 0.2 * hs).moved(-0.6 * k, 0.0, 0.0), [0.3 * k, 0.3 * hs], n(3.0), k, s.seed ^ 0x7);
        let tufts = n(16.0);
        for i in 0..tufts {
            let r = |c: u32, a: f32, e: f32| sh::range(s.seed ^ 0x7af7, i, c, a, e);
            // Round the lower step, most on the two sides the picture shows.
            let side = if r(1, 0.0, 1.0) < 0.75 { if r(2, 0.0, 1.0) < 0.5 { 0 } else { 3 } } else { 1 + (r(2, 0.0, 1.0) < 0.5) as u32 };
            let pl = Plane::face(side, 0.75 * k + r(3, 0.03, 0.14), 0.0);
            let at = pl.at([r(4, -0.8, 0.8) * k, 0.0], 0.0);
            tuft(bins, at[0], at[2], k, s.seed, i, 4 + (r(5, 0.0, 5.0) as u32));
        }
    }
    ties
}

/// A wire from `a` to `e`, sagging `sag` at its middle, `r` thick; `fade`
/// thins its far end to nothing (the line running on out of the picture).
fn wire(bins: &mut Bins, a: V3, e: V3, sag: f32, r: f32, fade: bool, n: u32) {
    let mut path = b::catenary(a, e, sag, n);
    for p in &mut path {
        p[1] = p[1].max(0.04);
    }
    bins.put(INK, &sh::tube(&path, |t| if fade { r * (1.0 - ((t - 0.55) / 0.45).clamp(0.0, 1.0)) } else { r }, 6));
}

/// The stone's paint in the tone `rgb`: the catalogue's cast concrete,
/// rough (aggregate and pores) and a little weathered.
fn dressed(rgb: V3, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 3).tint(tint(rgb, PAINT)).number(8, 0.25).seed(seed ^ 0x51)
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let height = v.f("height").max(3.0);
    let tiers = v.f("arms").round().clamp(1.0, 3.0) as u32;
    let (sag, spacing, turn) = (v.f("sag").max(0.0), v.f("spacing").max(1.0), v.f("turn").to_radians());
    let (iron, stone) = (v.color("color"), v.color("stone"));

    let mut all = Bins::default();
    let at = [[-spacing * 0.5, 0.0, 0.0], [spacing * 0.5, 0.0, 0.0]];
    let specs = [
        Spec { height, k: 1.0, tiers, lantern: true, growth: 1.0, seed, d },
        Spec { height: height * SMALL, k: SMALL_K, tiers: 1, lantern: false, growth: 0.55, seed: seed ^ 0x9e37, d },
    ];
    // A pole's own point in the asset's frame (its +x turned towards -z).
    let (sn, cs) = turn.sin_cos();
    let world = |i: usize, p: V3| [at[i][0] + p[0] * cs + p[2] * sn, p[1], at[i][2] - p[0] * sn + p[2] * cs];
    let mut ties = Vec::new();
    for (i, s) in specs.iter().enumerate() {
        let mut bins = Bins::default();
        ties.push(pole(&mut bins, s));
        bins.placed(&mut all, turn, at[i]);
    }

    // The wires.
    let n = ((22.0 * d) as u32).max(8);
    let r = 0.017;
    let (Some(main), Some(small)) = (ties.first(), ties.get(1)) else { return Output::Parts(Vec::new()) };
    let w = |i: usize, p: V3| world(i, p);
    let short = ((8.0 * d) as u32).max(5);
    let run = (spacing * 0.48).clamp(1.5, 5.0);
    for (i, t) in [main, small].into_iter().enumerate() {
        // Jumpers between neighbouring insulators, and droppers from the
        // top arm's inner ones to the head.
        for side in t.near.iter().chain(t.far.iter()) {
            for pair in side.windows(2) {
                wire(&mut all, w(i, pair[0]), w(i, pair[1]), 0.14, r * 0.85, false, short);
            }
        }
        if let (Some(a), Some(e)) = (t.near.first().and_then(|s| s.last()), t.far.first().and_then(|s| s.last())) {
            wire(&mut all, w(i, *a), w(i, t.head[0]), 0.12, r * 0.85, false, short);
            wire(&mut all, w(i, *e), w(i, t.head[1]), 0.12, r * 0.85, false, short);
        }
    }
    // The line running on to the left from every near insulator of the
    // main pole, and to the right from the smaller pole's far one.
    for (j, side) in main.near.iter().enumerate() {
        for (q, p) in side.iter().enumerate() {
            let a = w(0, *p);
            let len = run * (1.0 - 0.12 * q as f32);
            wire(&mut all, a, [a[0] - len, a[1] - 0.1 - 0.04 * j as f32, a[2] + 0.1 * q as f32], sag * 0.35, r, true, n);
        }
    }
    if let Some(p) = small.far.first().and_then(|s| s.first()) {
        let a = w(1, *p);
        wire(&mut all, a, [a[0] + run * 0.75, a[1] - 0.55, a[2]], sag * 0.5, r, true, n);
    }
    // The spans between the poles: from the main pole's far insulators to
    // the smaller pole's near one; the lowest hangs slack and deep.
    if let Some(to) = small.near.first().and_then(|s| s.first()) {
        let e = w(1, *to);
        if let Some(outer) = main.far.first().and_then(|s| s.first()) {
            wire(&mut all, w(0, *outer), e, sag, r, false, n);
        }
        if let Some(inner) = main.far.first().filter(|s| s.len() > 1).and_then(|s| s.last()) {
            let a = w(0, *inner);
            wire(&mut all, a, [a[0] + (e[0] - a[0]) * 0.7, e[1] + 0.05, a[2] + (e[2] - a[2]) * 0.7 + 0.25], sag * 1.4, r, true, n);
        }
        for low in main.far.iter().skip(1) {
            if let Some(p) = low.first() {
                wire(&mut all, w(0, *p), e, sag * 2.4, r, false, n);
            }
        }
    }
    // The feed down to the lantern, and a slack loop from the long lower
    // arm back to the collar.
    if let (Some(top), Some(from)) = (main.lantern, main.far.get(1).and_then(|s| s.first())) {
        wire(&mut all, w(0, *from), w(0, top), 0.1, r * 0.85, false, short);
    }
    if let Some(from) = main.near.get(1).and_then(|s| s.last()) {
        wire(&mut all, w(0, *from), w(0, main.collar), 0.3, r * 0.85, false, short + 4);
    }

    let [dark, mid, light, ink, pot, pot_shade, glow, rock, rock_top, rock_dark, ivy_a, ivy_b, grass_a, grass_b] = all.m;
    let mut parts = vec![
        Part::new(dark, tint(iron, 0.4)),
        Part::new(mid, iron),
        Part::new(light, tint(iron, 2.2)),
        Part::new(ink, [0.006, 0.007, 0.011]),
        Part::new(pot, [1.1, 1.1, 1.15]),
        Part::new(pot_shade, [0.42, 0.43, 0.48]),
        Part::new(glow, [0.9, 1.15, 1.5]),
        Part::surfaced(rock, dressed(stone, seed)),
        Part::surfaced(rock_top, dressed(tint(stone, 1.75), seed)),
        Part::new(rock_dark, tint(stone, 0.2)),
        Part::new(ivy_a, tint(stone, 1.55)),
        Part::new(ivy_b, tint(stone, 0.95)),
        Part::new(grass_a, tint(stone, 1.3)),
        Part::new(grass_b, tint(stone, 0.45)),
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

    fn built(set: impl Fn(&mut Values), tier: &str, seed: u64) -> Option<Output> {
        let reg = crate::registry();
        let a = reg.get("city-electricity-poles")?;
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier(tier));
        set(&mut v);
        Some(a.generate(&v, seed, evani_procedural::REALISM))
    }

    /// The poles stay inside Evani.commons' budget for an object (100,000
    /// triangles at High) with room to spare, Low draws no more than High,
    /// everything stands on the ground, the meshes are sound, the stone is
    /// painted, and two poles stand `spacing` apart, the main one to its
    /// height.
    #[test]
    fn electricity_poles_stay_in_budget_and_on_the_ground() {
        let (Some(high), Some(low)) = (built(|_| {}, "high", 1), built(|_| {}, "low", 1)) else { return };
        let (th, tl) = (count(&high), count(&low));
        println!("city-electricity-poles: {th} triangles at High, {tl} at Low");
        let bounds = high.bounds();
        let Output::Parts(parts) = high else { panic!("parts expected") };
        for (i, p) in parts.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 20_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(parts.len(), 14, "a tone is empty (every tone is used)");
        assert_eq!(parts.iter().filter(|p| p.surface.is_some()).count(), 2, "the painted stone");
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= -1e-4), "under the ground");
        }
        let (lo, hi) = bounds.unwrap();
        assert!((hi[1] - HEIGHT).abs() < 0.02, "the main pole's tip at {}", hi[1]);
        assert!(hi[0] - lo[0] > SPACING + 2.0, "two poles and the line running on: {} m", hi[0] - lo[0]);
    }

    /// The same seed draws the same poles, another seed other ivy and
    /// stone, and each slider and colour changes them.
    #[test]
    fn electricity_poles_follow_their_seed_and_params() {
        let Some(a) = built(|_| {}, "high", 1) else { return };
        assert_eq!(Some(&a), built(|_| {}, "high", 1).as_ref(), "deterministic");
        assert_ne!(Some(&a), built(|_| {}, "high", 2).as_ref(), "the seed changes them");
        let one = built(|v| v.set("arms", evani_procedural::Value::F32(1.0)), "high", 1).unwrap();
        let three = built(|v| v.set("arms", evani_procedural::Value::F32(3.0)), "high", 1).unwrap();
        assert!(count(&one) < count(&a) && count(&a) < count(&three), "{} {} {}", count(&one), count(&a), count(&three));
        let tall = built(|v| v.set("height", evani_procedural::Value::F32(12.0)), "high", 1).unwrap();
        assert!((tall.bounds().unwrap().1[1] - 12.0).abs() < 0.03);
        let slack = built(|v| v.set("sag", evani_procedural::Value::F32(2.0)), "high", 1).unwrap();
        assert!(slack.bounds().unwrap().0[1] >= -1e-4, "a slack wire never goes under the ground");
        let square = built(|v| v.set("turn", evani_procedural::Value::F32(90.0)), "high", 1).unwrap();
        let (lo, hi) = square.bounds().unwrap();
        assert!(hi[2] - lo[2] > 4.5, "turned square to the line, the arms reach across it: {}", hi[2] - lo[2]);
    }

    /// The tracery's curves: a pointed arch springs from its width and
    /// comes to its point, a lancet stands on its sill, and a foil's lobes
    /// meet in cusps inside its circle.
    #[test]
    fn the_tracery_is_drawn_from_its_centres() {
        let a = arch(1.0, 0.9, 6);
        assert_eq!(a.len(), 13);
        assert!((a[0][0] + 0.5).abs() < 1e-5 && a[0][1].abs() < 1e-5 && (a[12][0] - 0.5).abs() < 1e-5, "springs from its width: {:?} {:?}", a[0], a[12]);
        assert!(a[6][0].abs() < 1e-5 && (a[6][1] - 0.9).abs() < 1e-4, "comes to its point: {:?}", a[6]);
        // Pointed: the curve is steeper at the springing than a round arch's chord to the point.
        assert!(a.iter().all(|p| p[1] >= -1e-5 && p[1] <= 0.9 + 1e-4 && p[0].abs() <= 0.5 + 1e-5));
        let round = arch(1.0, 0.3, 6);
        assert!((round[6][1] - 0.5).abs() < 1e-4, "a low rise is a round arch");
        let l = lancet(0.4, 1.0, 0.36, 5);
        assert!(b::area2(&l) > 0.0, "counter-clockwise");
        assert!(l.iter().all(|p| p[1] >= 0.0 && p[1] <= 1.36 + 1e-4));
        for lobes in [3u32, 4] {
            let (d, r) = if lobes == 3 { (0.5, 0.47) } else { (0.52, 0.46) };
            let f = foil(lobes, d, r, 0.0, 8);
            assert_eq!(f.len(), (lobes * 8) as usize);
            let reach = f.iter().map(|p| (p[0] * p[0] + p[1] * p[1]).sqrt()).fold(0.0f32, f32::max);
            let cusp = f.iter().map(|p| (p[0] * p[0] + p[1] * p[1]).sqrt()).fold(f32::MAX, f32::min);
            assert!(reach <= d + r + 1e-4 && reach > 0.9, "{lobes} foils reach {reach}");
            assert!(cusp < 0.25, "{lobes} foils' cusps come in to {cusp}");
        }
    }

    /// A strip is a closed bar: eight triangles a step, two more at each
    /// open end, as thick and as deep as asked.
    #[test]
    fn a_strip_is_a_bar_along_its_path() {
        let pl = Plane::xy(0.5);
        let m = bar(&pl, &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], 0.1, 0.2, false);
        assert_eq!(m.indices.len() / 3, 2 * 8 + 4);
        let (lo, hi) = geo::bounds(&m);
        assert!((lo[1] + 0.05).abs() < 1e-5 && (hi[1] - 0.05).abs() < 1e-5 && (lo[2] - 0.4).abs() < 1e-5 && (hi[2] - 0.6).abs() < 1e-5, "{lo:?} {hi:?}");
        let closed = bar(&pl, &ring([0.0, 0.0], 1.0, 12), 0.1, 0.2, true);
        assert_eq!(closed.indices.len() / 3, 12 * 8);
        // A face of the shaft looks out along its own axis.
        for side in 0..4 {
            let f = Plane::face(side, 0.5, 1.0);
            assert!((dot(cross(f.u, f.v), f.w) - 1.0).abs() < 1e-5, "side {side} is right-handed");
            assert!((dot(f.o, f.w) - 0.5).abs() < 1e-5 && (f.o[1] - 1.0).abs() < 1e-5);
        }
    }
}
