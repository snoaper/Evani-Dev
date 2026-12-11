// evani-block mod: feature = "city-overhead-line-wires"
//! Overhead line wires, Gothic Hand-Drawn (city-overhead-line-wires;
//! Evani.commons column 165): one span of a tram line's overhead wires as
//! its reference draws it, hung between two cast-iron Gothic pillars on
//! stone plinths. The line runs along x; the pillars stand at its two ends
//! and reach towards each other.
//!
//! A pillar, from the ground up: a plinth of dressed stone (two steps of
//! separate pillowed blocks over a dark bed, a base course, a die with a
//! lit two-light window under a foil on each face, a chamfered cornice and
//! a cap that slopes in), a cast-iron foot with blind lancet panels, a
//! moulded band, a square shaft of four corner posts round a recessed core
//! (lit lancets in its upper half), the band the contact wire is held from,
//! two lengths of upper shaft with pale panels, a flared platform with a
//! pinnacle on each corner and a scroll under its outer side, a small
//! arcaded tabernacle, a spire with pale hips behind four steep gables (a
//! lit quatrefoil in each), a knop and a fleur-de-lis.
//!
//! Each pillar carries, towards the other: a long arm that rises a little
//! to an end block with a turned spike on top and a three-shed porcelain
//! insulator hung under it on a shackle; a curved bracket under the arm
//! (upright at the shaft, level at the arm, its end curled into a volute)
//! with a glazed quatrefoil roundel in the corner, a trefoil roundel and a
//! dagger under it and a short arcade of pointed arches between the arm
//! and the curve; and, at the contact wire's height, a bolted plate on a
//! scroll, a knuckle, a forked link, a porcelain insulator lying along the
//! wire and a sleeve.
//!
//! The wires: a three-strand messenger rope hangs between the two hung
//! insulators as a catenary (solved from its sag, not drawn as a parabola),
//! the contact wire runs level between the two sleeves, and droppers hang
//! the one from the other, a clamp at each end: long by the pillars, short
//! in the middle, as on a real line.
//!
//! The style is in the shapes and the tones: every solid is sorted by
//! where each face looks once it stands in its place, so tops are pale,
//! undersides dark and the sides turned from the light a tone darker than
//! the sides turned to it (a wash drawing's tones), openings and joints are
//! ink, the glass is a pale cold blue and the porcelain the palest thing in
//! the picture; the stone is hatched with short pen strokes and cracked,
//! and pale ivy climbs the plinths. The stone is painted (the catalogue's
//! cast concrete); the iron draws flat in its tones. The engine's ink
//! outline, where a game turns it on, draws every edge.
//!
//! Written fresh for Evani.Dev, adapted from the library's Gothic
//! electricity poles (column 161: the tone bins, the drawing plane, the
//! strip and the tracery's curves). The wires follow the usual overhead
//! line (a sagging messenger, a level contact wire, droppers between them,
//! each pillar holding both through insulators); the rope is strands wound
//! round the hanging curve, each a tube carried along it without twisting
//! frames; the roundels follow how Gothic tracery is drawn (foils as
//! circles meeting in cusps, a pointed arch struck from two centres).

use evani_procedural::geo::{self, Mesh, MeshBuilder, merge, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the contact wire's height over the ground, the span
/// between the two pillars, the messenger's sag (m), the droppers in the
/// span and how far each pillar's front is turned towards the middle of the
/// span (degrees).
pub const HEIGHT: f32 = 5.0;
pub const SPAN: f32 = 16.0;
pub const SAG: f32 = 0.95;
pub const DROPPERS: f32 = 5.0;
pub const TURN: f32 = 10.0;
/// The iron's and the stone's mid tones (linear): a cold blue-grey.
pub const COLOR: V3 = [0.3, 0.31, 0.355];
pub const STONE: V3 = [0.26, 0.263, 0.296];

/// A pillar is drawn in its own units and scaled so its contact wire comes
/// to the asked height. In those units: the contact wire's height, the
/// fleur-de-lis' tip, the arm's reach from the pillar's axis and the
/// height the messenger is hung from.
pub const WIRE: f32 = 3.89;
pub const TIP: f32 = 7.06;
pub const REACH: f32 = 3.05;
pub const HUNG: f32 = 5.17;
/// Where the contact wire leaves a pillar's fitting (from its axis).
const TIE: f32 = 1.78;
/// A painted part's tone as its material's own colour (the flat parts'
/// tones are multiplied by the look's material, a painted part's colour is
/// drawn as it is).
const PAINT: f32 = 0.5;
/// The sides that look this way (x, z) are the ones turned from the light.
const FROM_LIGHT: P2 = [-0.958, -0.287];

// The tones a face is sorted into.
const DARK: usize = 0;
const SHADE: usize = 1;
const MID: usize = 2;
const LIGHT: usize = 3;
const INK: usize = 4;
const POT: usize = 5;
const POT_SHADE: usize = 6;
const GLOW: usize = 7;
const PANE: usize = 8;
const ROCK: usize = 9;
const ROCK_SHADE: usize = 10;
const ROCK_TOP: usize = 11;
const ROCK_DARK: usize = 12;
const IVY: usize = 13;
const IVY_DARK: usize = 14;
const BINS: usize = 15;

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

/// The meshes of one piece (a pillar, its arm, the wires), one per tone,
/// and how far the piece is turned about y when it is put in its place.
struct Bins {
    m: [Mesh; BINS],
    yaw: f32,
}

impl Bins {
    fn new(yaw: f32) -> Self {
        Self { m: Default::default(), yaw }
    }

    fn put(&mut self, k: usize, m: &Mesh) {
        merge(&mut self.m[k], m);
    }

    /// A solid sorted by where each face looks once the piece stands in
    /// its place: faces that look up go to `tones[0]`, sides turned to the
    /// light to `tones[1]`, sides turned from it to `tones[2]`, faces that
    /// look down to `tones[3]`.
    fn sorted(&mut self, m: &Mesh, tones: [usize; 4]) {
        let (sn, cs) = self.yaw.sin_cos();
        for t in m.indices.as_chunks::<3>().0 {
            let (Some(a), Some(c), Some(e)) = (m.vertices.get(t[0] as usize), m.vertices.get(t[1] as usize), m.vertices.get(t[2] as usize)) else { continue };
            let p = |x: &[f32; 6]| [x[0], x[1], x[2]];
            let n = cross(sub(p(c), p(a)), sub(p(e), p(a)));
            if dot(n, n) < 1e-14 {
                continue;
            }
            let n = normalize(n);
            let want = [a[3] + c[3] + e[3], a[4] + c[4] + e[4], a[5] + c[5] + e[5]];
            let n = if dot(n, want) < 0.0 { mul(n, -1.0) } else { n };
            // Where the face looks once the piece is turned.
            let (wx, wz) = (n[0] * cs + n[2] * sn, n[2] * cs - n[0] * sn);
            let k = if n[1] > 0.5 {
                tones[0]
            } else if n[1] < -0.5 {
                tones[3]
            } else if wx * FROM_LIGHT[0] + wz * FROM_LIGHT[1] > 0.3 {
                tones[2]
            } else {
                tones[1]
            };
            let out = &mut self.m[k];
            let i = out.vertices.len() as u32;
            out.vertices.extend([*a, *c, *e]);
            out.indices.extend([i, i + 1, i + 2]);
        }
    }

    fn iron(&mut self, m: &Mesh) {
        self.sorted(m, [LIGHT, MID, SHADE, DARK]);
    }

    fn stone(&mut self, m: &Mesh) {
        self.sorted(m, [ROCK_TOP, ROCK, ROCK_SHADE, ROCK_SHADE]);
    }

    fn pot(&mut self, m: &Mesh) {
        self.sorted(m, [POT, POT, POT, POT_SHADE]);
    }

    /// Every mesh turned by the piece's `yaw` about y, scaled by `k` and
    /// moved to `at`, merged into `into`.
    fn placed(self, into: &mut Bins, k: f32, at: V3) {
        for (i, mut m) in self.m.into_iter().enumerate() {
            if m.indices.is_empty() {
                continue;
            }
            sh::rotate(&mut m, [0.0, 1.0, 0.0], self.yaw);
            geo::transform(&mut m, [k; 3], at);
            merge(&mut into.m[i], &m);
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
    /// The line's own plane (x along the line and the height y) at depth
    /// `z`.
    fn xy(z: f32) -> Self {
        Self { o: [0.0, 0.0, z], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, 1.0] }
    }

    /// The plane across the line (z and the height y) at `x`.
    fn zy(x: f32) -> Self {
        Self { o: [x, 0.0, 0.0], u: [0.0, 0.0, -1.0], v: [0.0, 1.0, 0.0], w: [1.0, 0.0, 0.0] }
    }

    /// A face of a square section round the pillar's axis, `d` out from
    /// it, its origin at height `y`: `side` 0 looks along +z, 1 along +x,
    /// 2 along -z, 3 along -x; u runs to the right seen from outside.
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

/// A lancet's moulding as an open path: up the left jamb, over the arch
/// and down the right one.
fn lancet_edge(w: f32, hj: f32, rise: f32, n: u32) -> Vec<P2> {
    let mut p = vec![[-w * 0.5, 0.0]];
    p.extend(arch(w, rise, n).into_iter().map(|q| [q[0], q[1] + hj]));
    p.push([w * 0.5, 0.0]);
    p
}

/// A wall `w` wide and `top` high (its bottom's middle at the origin) with
/// a pointed opening `wo` wide cut up into it from the bottom: jambs
/// `spring` high under an arch of `rise`.
fn pierced(w: f32, top: f32, wo: f32, spring: f32, rise: f32, n: u32) -> Vec<P2> {
    let mut p = vec![[-w * 0.5, 0.0], [-wo * 0.5, 0.0]];
    p.extend(arch(wo, rise, n).into_iter().map(|q| [q[0], q[1] + spring]));
    p.extend([[wo * 0.5, 0.0], [w * 0.5, 0.0], [w * 0.5, top], [-w * 0.5, top]]);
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

/// A band round the pillar's axis at height `y`: `w` square and `h` high,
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

/// A moulded band: a wide fillet under and over a narrower neck.
fn moulding(bins: &mut Bins, w: f32, y: f32, h: f32) {
    let f = h * 0.3;
    bins.iron(&sh::block([w, f, w], [0.0, y, 0.0]));
    bins.iron(&sh::block([w - 0.045, h - 2.0 * f, w - 0.045], [0.0, y + f, 0.0]));
    bins.iron(&sh::block([w, f, w], [0.0, y + h - f, 0.0]));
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
        bins.put(LIGHT, &sh::block([0.014, h, 0.014], [sx * e, y0, sz * e]));
    }
    let span = w - 2.0 * post;
    let rise = (span * 1.15).min(h * 0.4);
    let top = (rise + span * 0.4).min(h * 0.6);
    for side in 0..4 {
        let pl = Plane::face(side, inner * 0.5, y1 - top);
        let mut head = arch(span, rise, steps);
        head.push([span * 0.5, top]);
        head.push([-span * 0.5, top]);
        bins.iron(&plate(&pl, &head, 0.0, post * 0.5 - 0.006));
    }
}

/// Two narrow lancet lights side by side on each face of a shaft `w`
/// across, their sills at `y`, `h` high in all: tone `glass`.
fn lights(bins: &mut Bins, w: f32, y: f32, h: f32, glass: usize, steps: u32) {
    let post = w * 0.23;
    let span = w - 2.0 * post;
    let wl = span * 0.36;
    for side in 0..4 {
        let pl = Plane::face(side, (w - post) * 0.5, y);
        for su in [-1.0f32, 1.0] {
            bins.put(glass, &plate(&pl.moved(su * span * 0.23, 0.0, 0.0), &lancet(wl, h - wl * 1.3, wl * 1.3, steps), 0.0, 0.007));
        }
        // The mullion between them.
        bins.iron(&plate(&pl, &shifted(b::rect(span * 0.1, h * 0.96), [0.0, h * 0.48]), 0.0, 0.016));
    }
}

/// A turned drop hanging from `at`: a collar, a bulb and a point; `s` its
/// scale.
fn pendant(bins: &mut Bins, at: V3, s: f32, sides: u32) {
    let p = |r: f32, y: f32| [r * s, y * s];
    let prof = [p(0.0, -0.22), p(0.03, -0.15), p(0.062, -0.085), p(0.04, -0.045), p(0.058, -0.03), p(0.058, 0.0), p(0.0, 0.0)];
    bins.iron(&moved(b::revolve(&prof, sides.min(8)), at));
}

/// A volute in the plane: a bar curled `turns` half-turns inward from its
/// start `r` above `c`, winding towards `dir` (+1: clockwise seen from the
/// front).
#[allow(clippy::too_many_arguments)]
fn volute(bins: &mut Bins, pl: &Plane, c: P2, r: f32, dir: f32, thick: f32, deep: f32, n: u32) {
    let path: Vec<P2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let (ang, rr) = (sh::PI * 0.5 - dir * t * sh::PI * 1.7, r * (1.0 - 0.7 * t));
            [c[0] + rr * ang.cos(), c[1] + rr * ang.sin()]
        })
        .collect();
    bins.iron(&bar(pl, &path, thick, deep, false));
}

/// Pen strokes on the plane: `count` short slanting ink lines scattered
/// over `w` by `h` (the origin at the bottom's middle), each about `len`
/// long.
fn strokes(bins: &mut Bins, pl: &Plane, w: f32, h: f32, len: f32, count: u32, seed: u32) {
    let at = pl.moved(0.0, 0.0, 0.002);
    for i in 0..count {
        let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x3c9d, i, c, a, e);
        let (u, v, l) = (r(1, -0.46, 0.46) * w, r(2, 0.1, 0.8) * h, r(3, 0.6, 1.3) * len);
        let lean = r(4, 0.3, 0.6);
        bins.put(INK, &bar(&at, &[[u, v], [u + l * lean, (v + l).min(h * 0.96)]], 0.006, 0.004, false));
    }
}

/// A die face's window: a pointed recess with a dark back, a moulding
/// round it and a sill, two lit lancet lights and a lit quatrefoil in a
/// ring in the head, the quoins' joints either side, hatching (more on the
/// faces in shade: `shade` 0..1) and a crack. The plane's origin is the
/// face's bottom middle.
fn window(bins: &mut Bins, pl: &Plane, wd: f32, hd: f32, shade: f32, seed: u32, steps: u32) {
    let (wn, v0) = (wd * 0.66, hd * 0.1);
    let (hj, rise) = (hd * 0.36, hd * 0.44);
    let at = pl.moved(0.0, v0, 0.0);
    bins.put(ROCK_DARK, &plate(&at, &lancet(wn, hj, rise, steps), 0.0, 0.006));
    bins.stone(&bar(&at.moved(0.0, 0.0, 0.02), &lancet_edge(wn, hj, rise, steps), 0.05, 0.05, false));
    bins.stone(&plate(&at, &shifted(b::rect(wn + 0.12, 0.05), [0.0, -0.025]), 0.0, 0.06));
    // Two lights and the mullion between them.
    let wl = wn * 0.36;
    let (hl, rl) = (hj * 0.8, wl * 0.9);
    for side in [-1.0f32, 1.0] {
        let light = at.moved(side * wn * 0.21, 0.03, 0.0);
        bins.put(GLOW, &plate(&light, &lancet(wl, hl, rl, steps), 0.006, 0.012));
        bins.put(ROCK, &bar(&light.moved(0.0, 0.0, 0.018), &lancet_edge(wl, hl, rl, steps), 0.02, 0.028, false));
    }
    // The quatrefoil in the head, in its ring.
    let eye = [0.0, hj + rise * 0.56];
    let r = wn * 0.135;
    bins.put(GLOW, &plate(&at, &shifted(foil(4, r * 0.5, r * 0.5, sh::PI * 0.25, steps), eye), 0.006, 0.012));
    bins.put(ROCK, &bar(&at.moved(0.0, 0.0, 0.018), &ring(eye, r * 1.12, steps * 2), 0.02, 0.028, true));
    // The quoins either side: the courses' joints as ink lines.
    let (edge, margin) = (wd * 0.5, (wd - wn) * 0.5 - 0.03);
    for side in [-1.0f32, 1.0] {
        for (i, f) in [0.3f32, 0.56, 0.8].into_iter().enumerate() {
            let v = hd * f + sh::range(seed, i as u32, 7, -0.02, 0.02);
            let (ua, ub) = (side * edge, side * (edge - margin * sh::range(seed, i as u32, 8 + (side > 0.0) as u32, 0.7, 1.0)));
            bins.put(INK, &bar(&pl.moved(0.0, 0.0, 0.002), &[[ua, v], [ub, v]], 0.009, 0.004, false));
        }
    }
    // Pen hatching: short slanting strokes on the margins.
    let strokes = (2.0 + shade * 9.0) as u32;
    for i in 0..strokes {
        let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x4a7c, i, c, a, e);
        let side = if r(1, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
        let (u, v, l) = (side * (edge - margin * r(2, 0.15, 0.85)), hd * r(3, 0.08, 0.9), r(4, 0.04, 0.09));
        bins.put(INK, &bar(&pl.moved(0.0, 0.0, 0.002), &[[u, v], [u + l * 0.45, v + l]], 0.006, 0.004, false));
    }
    // A crack wandering down from the head.
    let mut crack = Vec::new();
    let (mut u, mut v) = (sh::range(seed, 1, 21, -0.3, 0.3) * wd, hd * 0.99);
    for i in 0..5 {
        crack.push([u, v]);
        u = (u + sh::range(seed, i, 22, -0.07, 0.07) * wd).clamp(-edge * 0.9, edge * 0.9);
        v -= sh::range(seed, i, 23, 0.03, 0.09) * hd;
    }
    bins.put(INK, &bar(&pl.moved(0.0, 0.0, 0.003), &crack, 0.007, 0.004, false));
}

/// The stone plinth: two steps of separate blocks over a dark bed, a base
/// course, the die with its windows, a chamfered cornice and a cap that
/// slopes in. Gives its top's height.
fn plinth(bins: &mut Bins, seed: u32, steps: u32) -> f32 {
    let mut y0 = 0.0;
    for (tier, (w, h, cells)) in [(1.22f32, 0.26f32, 3u32), (0.98, 0.15, 2)].into_iter().enumerate() {
        bins.put(INK, &sh::block([w - 0.05, h - 0.03, w - 0.05], [0.0, y0, 0.0]));
        let cell = w / cells as f32;
        for i in 0..cells {
            for j in 0..cells {
                if cells == 3 && i == 1 && j == 1 {
                    continue;
                }
                let id = tier as u32 * 16 + i * 4 + j;
                let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x57e9, id, c, a, e);
                let size = [cell - 0.012, h - r(1, 0.0, 0.015), cell - 0.012];
                let mid = (cells - 1) as f32 * 0.5;
                let at = [(i as f32 - mid) * cell + r(2, -0.005, 0.005), y0, (j as f32 - mid) * cell + r(3, -0.005, 0.005)];
                bins.stone(&b::rounded_box(size, 0.024, 2, at));
            }
        }
        for side in 0..4 {
            strokes(bins, &Plane::face(side, w * 0.5 - 0.006, y0), w * 0.9, h, h * 0.3, if side >= 2 { 7 } else { 3 }, seed.wrapping_add(tier as u32 * 31 + side));
        }
        y0 += h;
    }
    bins.stone(&b::rounded_box([0.8, 0.07, 0.8], 0.02, 2, [0.0, y0, 0.0]));
    y0 += 0.07;
    let (wd, hd) = (0.72, 0.68);
    bins.stone(&sh::block([wd, hd, wd], [0.0, y0, 0.0]));
    for side in 0..4 {
        // The faces that look along -x and -z are the ones in shade.
        let shade = if side >= 2 { 1.0 } else { 0.3 };
        window(bins, &Plane::face(side, wd * 0.5, y0), wd, hd, shade, seed.wrapping_add(side * 77), steps);
    }
    y0 += hd;
    // The cornice: a chamfer out to an overhanging slab, its joints inked.
    bins.stone(&taper(0.76, 0.92, y0, 0.07));
    y0 += 0.07;
    let (wc, hc) = (0.92, 0.12);
    bins.stone(&sh::block([wc, hc, wc], [0.0, y0, 0.0]));
    for side in 0..4 {
        let pl = Plane::face(side, wc * 0.5 + 0.002, y0);
        for i in 0..2u32 {
            let u = sh::range(seed ^ 0x11, side * 4 + i, 1, -0.4, 0.4) * wc;
            bins.put(INK, &bar(&pl, &[[u, 0.0], [u + 0.01, hc]], 0.008, 0.004, false));
        }
    }
    y0 += hc;
    bins.stone(&sh::block([0.8, 0.07, 0.8], [0.0, y0, 0.0]));
    y0 += 0.07;
    bins.stone(&taper(0.8, 0.54, y0, 0.13));
    y0 + 0.13
}

/// A fleur-de-lis standing on the plane's origin, `s` high: a middle petal
/// like a spear's head, two petals curling out and down, the band that
/// ties them and a foot.
fn fleur(bins: &mut Bins, pl: &Plane, s: f32, deep: f32) {
    let k = s / 0.37;
    let q = |x: f32, y: f32| [x * k, y * k];
    let (w0, w1) = (-deep * 0.5, deep * 0.5);
    bins.iron(&plate(pl, &[q(0.0, 0.08), q(0.034, 0.135), q(0.05, 0.205), q(0.032, 0.285), q(0.0, 0.37), q(-0.032, 0.285), q(-0.05, 0.205), q(-0.034, 0.135)], w0, w1));
    for side in [-1.0f32, 1.0] {
        let path = [q(side * 0.012, 0.03), q(side * 0.03, 0.1), q(side * 0.07, 0.185), q(side * 0.105, 0.225), q(side * 0.14, 0.215), q(side * 0.155, 0.175), q(side * 0.135, 0.14)];
        bins.iron(&bar(pl, &path, 0.03 * k, deep, false));
    }
    bins.iron(&plate(pl, &shifted(b::rect(0.1 * k, 0.03 * k), q(0.0, 0.085)), w0 * 1.3, w1 * 1.3));
    bins.iron(&plate(pl, &[q(-0.03, 0.0), q(0.03, 0.0), q(0.014, 0.07), q(-0.014, 0.07)], w0, w1));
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
fn ivy(bins: &mut Bins, pl: &Plane, spread: P2, count: u32, seed: u32) {
    let mut leaves = [MeshBuilder::new(), MeshBuilder::new()];
    for i in 0..count {
        let r = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x1f7, i, c, a, e);
        let at = pl.at([r(1, -0.5, 0.5) * spread[0], r(2, -0.5, 0.5) * spread[1]], r(3, 0.02, 0.06));
        // Its length points down and aside, tipped a little off the wall.
        let a = -sh::PI * 0.5 + r(4, -1.1, 1.1);
        let v = normalize(pl.dir([a.cos(), a.sin()], r(5, 0.04, 0.22)));
        let u = normalize(cross(v, pl.w));
        let n = cross(u, v);
        ivy_leaf(&mut leaves[usize::from(r(6, 0.0, 1.0) < 0.25)], at, u, v, n, r(7, 0.18, 0.29));
    }
    let [a, c] = leaves;
    bins.put(IVY, &a.finish());
    bins.put(IVY_DARK, &c.finish());
}

/// One pillar in its own frame and units (standing on the origin, its
/// faces square to x and z): the stone, the iron and the ivy, but not what
/// it holds. `ivy_side` is the side (-1: -x, 1: +x) the ivy climbs;
/// `growth` how much of it; `d` the mesh density (1 at High).
fn pillar(bins: &mut Bins, seed: u32, ivy_side: f32, growth: f32, d: f32) {
    let round = ((14.0 * d) as u32).max(8);
    let steps = ((7.0 * d) as u32).max(3);

    // The stone.
    let y1 = plinth(bins, seed, steps);

    // The iron foot: a skirt, a box with blind lancet panels, a moulded band.
    bins.iron(&taper(0.56, 0.42, y1, 0.09));
    let (wf, hf) = (0.4, 0.26);
    let y2 = y1 + 0.09;
    bins.iron(&sh::block([wf, hf, wf], [0.0, y2, 0.0]));
    for side in 0..4 {
        let pl = Plane::face(side, wf * 0.5, y2 + 0.03);
        for su in [-1.0f32, 1.0] {
            bins.put(INK, &plate(&pl.moved(su * wf * 0.23, 0.0, 0.0), &lancet(wf * 0.28, hf * 0.4, wf * 0.3, steps), 0.0, 0.005));
        }
        rivet(bins, &pl, [0.0, hf * 0.66], 0.018);
    }
    let y3 = y2 + hf;
    moulding(bins, 0.48, y3, 0.14);
    let y4 = y3 + 0.14;

    // The lower shaft: a blind length, a thin band, and a length with lit
    // lancets, up to the band the contact wire is held from.
    let w = 0.31;
    let arm_band = WIRE - 0.09;
    let split = y4 + (arm_band - y4) * 0.46;
    shaft(bins, w, y4, split, DARK, steps);
    for side in 0..4 {
        let pl = Plane::face(side, (w - w * 0.23) * 0.5, y4 + 0.06);
        bins.iron(&plate(&pl, &shifted(b::rect(0.018, (split - y4) * 0.5), [0.0, (split - y4) * 0.25]), 0.0, 0.012));
    }
    band(bins, 0.35, split, 0.045, 0);
    shaft(bins, w, split + 0.045, arm_band, DARK, steps);
    lights(bins, w, split + 0.11, (arm_band - split) * 0.7, GLOW, steps);
    band(bins, 0.4, arm_band, 0.18, 2);
    for y in [arm_band - 0.025, arm_band + 0.18] {
        bins.iron(&sh::block([0.44, 0.025, 0.44], [0.0, y, 0.0]));
    }

    // The upper shaft: two lengths with pale panels, a band between them.
    let wu = 0.29;
    let (u0, u1, u2, u3) = (arm_band + 0.205, 4.68, 4.8, 5.46);
    shaft(bins, wu, u0, u1, DARK, steps);
    lights(bins, wu, u0 + 0.07, (u1 - u0) * 0.72, PANE, steps);
    band(bins, 0.36, u1, u2 - u1, 0);
    shaft(bins, wu, u2, u3, DARK, steps);
    lights(bins, wu, u2 + 0.07, (u3 - u2) * 0.72, PANE, steps);

    // The platform: a flare out to a slab, a pinnacle on each corner.
    bins.iron(&taper(0.36, 0.62, u3, 0.05));
    bins.iron(&sh::block([0.62, 0.045, 0.62], [0.0, u3 + 0.05, 0.0]));
    let t0 = u3 + 0.095;
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let o = 0.27;
        bins.iron(&sh::block([0.05, 0.375, 0.05], [sx * o, t0, sz * o]));
        bins.iron(&sh::block([0.085, 0.03, 0.085], [sx * o, t0 + 0.375, sz * o]));
        bins.iron(&moved(taper(0.065, 0.0, t0 + 0.405, 0.28), [sx * o, 0.0, sz * o]));
        pendant(bins, [sx * o, u3 + 0.05, sz * o], 0.42, 6);
    }

    // A scroll under the platform on the pillar's outer side.
    volute(bins, &Plane::xy(0.0), [ivy_side * 0.235, u3 - 0.07], 0.085, -ivy_side, 0.03, 0.06, steps * 3);
    bins.iron(&bar(&Plane::xy(0.0), &[[ivy_side * 0.15, u3 - 0.3], [ivy_side * 0.2, u3 - 0.16], [ivy_side * 0.32, u3 + 0.01]], 0.03, 0.06, false));

    // The tabernacle: a pointed opening on each side between corner posts,
    // round an ink core, under a cornice.
    let (wt, ht) = (0.36, 0.275);
    bins.put(INK, &sh::block([wt * 0.8, ht, wt * 0.8], [0.0, t0, 0.0]));
    for side in 0..4 {
        let pl = Plane::face(side, wt * 0.5 - 0.02, t0);
        bins.iron(&plate(&pl, &pierced(wt, ht, wt * 0.56, ht * 0.3, ht * 0.55, steps), 0.0, 0.02));
    }
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let o = wt * 0.5 - 0.012;
        bins.iron(&sh::block([0.05, ht, 0.05], [sx * o, t0, sz * o]));
    }
    bins.iron(&sh::block([0.44, 0.035, 0.44], [0.0, t0 + ht, 0.0]));

    // The spire: a steep pyramid with pale hips, a knop and the fleur-de-lis.
    let s0 = t0 + ht + 0.035;
    let (ws, hs, tip) = (0.4, 0.735, 0.05);
    bins.iron(&taper(ws, tip, s0, hs));
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        bins.put(LIGHT, &b::bar([sx * ws * 0.5, s0, sz * ws * 0.5], [sx * tip * 0.5, s0 + hs, sz * tip * 0.5], 0.02, 0.02));
    }
    // A steep gable before each face of the spire, a lit quatrefoil in a
    // ring in it and a pale coping on its rakes.
    let (wg, hg) = (0.42, 0.5);
    for side in 0..4 {
        let pl = Plane::face(side, ws * 0.5 - 0.01, s0);
        bins.iron(&plate(&pl, &[[-wg * 0.5, 0.0], [wg * 0.5, 0.0], [0.0, hg]], 0.0, 0.025));
        bins.put(LIGHT, &bar(&pl.moved(0.0, 0.0, 0.02), &[[-wg * 0.5, 0.0], [0.0, hg], [wg * 0.5, 0.0]], 0.022, 0.03, false));
        let (eye, r) = ([0.0, hg * 0.3], 0.08);
        bins.put(GLOW, &plate(&pl, &shifted(foil(4, r * 0.5, r * 0.5, sh::PI * 0.25, steps), eye), 0.025, 0.031));
        bins.iron(&bar(&pl.moved(0.0, 0.0, 0.031), &ring(eye, r * 1.15, steps * 2), 0.018, 0.014, true));
    }
    let knop = s0 + hs + 0.04;
    bins.iron(&moved(b::revolve(&[[0.0, -0.045], [0.045, -0.04], [0.075, 0.0], [0.045, 0.04], [0.0, 0.045]], round.min(10)), [0.0, knop, 0.0]));
    let foot = knop + 0.04;
    fleur(bins, &Plane::xy(0.0).moved(0.0, foot, 0.0), TIP - foot, 0.035);
    fleur(bins, &Plane::zy(0.0).moved(0.0, foot, 0.0), TIP - foot, 0.035);

    // Ivy up one side of the plinth, a few leaves on to the shaft's foot.
    if growth > 0.0 {
        let n = |c: f32| (c * 0.62 * growth * d.max(0.5)).ceil() as u32;
        let side = if ivy_side < 0.0 { 3 } else { 1 };
        // On the side face: on the steps, over the die, on the cornice,
        // the foot and the shaft.
        ivy(bins, &Plane::face(side, 0.62, 0.15), [0.8, 0.26], n(6.0), seed ^ 0x1);
        ivy(bins, &Plane::face(side, 0.5, 0.36), [0.7, 0.16], n(4.0), seed ^ 0x2);
        ivy(bins, &Plane::face(side, 0.37, 0.84), [0.56, 0.66], n(11.0), seed ^ 0x3);
        ivy(bins, &Plane::face(side, 0.47, 1.3), [0.6, 0.16], n(5.0), seed ^ 0x4);
        ivy(bins, &Plane::face(side, 0.21, 1.8), [0.26, 0.4], n(4.0), seed ^ 0x9);
        ivy(bins, &Plane::face(side, 0.165, 2.35), [0.16, 0.6], n(3.0), seed ^ 0xa);
        // Round the corner on to the front.
        ivy(bins, &Plane::face(0, 0.62, 0.15).moved(ivy_side * 0.46, 0.0, 0.0), [0.26, 0.26], n(3.0), seed ^ 0x5);
        ivy(bins, &Plane::face(0, 0.37, 0.84).moved(ivy_side * 0.27, 0.0, 0.0), [0.16, 0.66], n(5.0), seed ^ 0x6);
        ivy(bins, &Plane::face(0, 0.47, 1.3).moved(ivy_side * 0.34, 0.0, 0.0), [0.22, 0.16], n(3.0), seed ^ 0x7);
        ivy(bins, &Plane::face(0, 0.21, 1.8).moved(ivy_side * 0.14, 0.0, 0.0), [0.1, 0.4], n(2.0), seed ^ 0x8);
        // The stem they hang from, wandering up the side by the corner.
        let stem: Vec<V3> = [(0.62f32, 0.0f32), (0.62, 0.25), (0.5, 0.28), (0.5, 0.4), (0.41, 0.43), (0.37, 0.52), (0.37, 1.14), (0.47, 1.22), (0.47, 1.4), (0.3, 1.52), (0.21, 1.68), (0.21, 2.0), (0.165, 2.1), (0.165, 2.62)]
            .into_iter()
            .enumerate()
            .map(|(i, (o, y))| [ivy_side * (o + 0.012), y, o * 0.5 + sh::range(seed ^ 0x51e, i as u32, 1, -0.07, 0.07)])
            .collect();
        bins.put(IVY_DARK, &sh::tube(&stem, |t| 0.014 * (1.0 - 0.6 * t), 5));
    }
}

/// The underside of the arm at `x` out from the pillar's axis.
fn arm_under(x: f32) -> f32 {
    ARM_Y + ARM_RISE * (x - 0.1) / (REACH - 0.1) - ARM_THICK * 0.5
}

/// The arm's middle line at the pillar, how far it rises to its end and
/// how thick it is.
const ARM_Y: f32 = 5.63;
const ARM_RISE: f32 = 0.26;
const ARM_THICK: f32 = 0.13;
/// The bracket's curve: its foot on the shaft, where it meets the arm and
/// how square its bend is (2: a quarter of an ellipse; less: straighter).
const CURVE_FOOT: P2 = [0.155, 4.06];
const CURVE_END: f32 = 2.35;
const CURVE_BEND: f32 = 1.75;

/// The bracket's curve at angle `t` (0 at its foot on the shaft, where it
/// stands upright, to a quarter turn at the arm, where it runs level).
fn curve_at(t: f32) -> P2 {
    let (a, rise) = (CURVE_END - CURVE_FOOT[0], arm_under(CURVE_END) - CURVE_FOOT[1]);
    let e = 2.0 / CURVE_BEND;
    [CURVE_END - a * t.cos().max(0.0).powf(e), CURVE_FOOT[1] + rise * t.sin().max(0.0).powf(e)]
}

/// The height of the bracket's curve at `x`.
fn curve_y(x: f32) -> f32 {
    let (a, rise) = (CURVE_END - CURVE_FOOT[0], arm_under(CURVE_END) - CURVE_FOOT[1]);
    let u = ((CURVE_END - x) / a).clamp(0.0, 1.0);
    CURVE_FOOT[1] + rise * (1.0 - u.powf(CURVE_BEND)).max(0.0).powf(1.0 / CURVE_BEND)
}

/// How far out the bracket's curve is at height `y`.
fn curve_x(y: f32) -> f32 {
    let (a, rise) = (CURVE_END - CURVE_FOOT[0], arm_under(CURVE_END) - CURVE_FOOT[1]);
    let v = ((y - CURVE_FOOT[1]) / rise).clamp(0.0, 1.0);
    CURVE_END - a * (1.0 - v.powf(CURVE_BEND)).max(0.0).powf(1.0 / CURVE_BEND)
}

/// A porcelain insulator's three sheds as a turned profile along its axis
/// from 0 to 0.33: `(radius, along)`.
fn sheds() -> Vec<P2> {
    let mut p = vec![[0.0, 0.0], [0.06, 0.0]];
    for i in 0..3 {
        let t = 0.012 + i as f32 * 0.105;
        p.extend([[0.06, t], [0.15, t + 0.022], [0.156, t + 0.05], [0.075, t + 0.078], [0.06, t + 0.09]]);
    }
    p.extend([[0.06, 0.33], [0.0, 0.33]]);
    p
}

/// What a pillar holds, in the pillar's own frame and units, reaching
/// along +x: the arm with its end block, spike and hung insulator, the
/// bracket under it with its tracery, and the contact wire's fitting.
/// Gives the point the messenger is hung from and the point the contact
/// wire leaves the sleeve at.
fn reach(bins: &mut Bins, d: f32) -> (V3, V3) {
    let round = ((14.0 * d) as u32).max(8);
    let steps = ((7.0 * d) as u32).max(3);
    let pl = Plane::xy(0.0);
    let arm_y = |x: f32| arm_under(x) + ARM_THICK * 0.5;

    // The arm: a beam with a pale moulding along its top, straps, and the
    // end block with its bolts.
    bins.iron(&bar(&pl, &[[0.1, arm_y(0.1)], [REACH, arm_y(REACH)]], ARM_THICK, 0.12, false));
    for sz in [-1.0f32, 1.0] {
        let z = sz * 0.056;
        bins.put(LIGHT, &b::bar([0.2, arm_y(0.2) + ARM_THICK * 0.5 - 0.004, z], [REACH - 0.1, arm_y(REACH - 0.1) + ARM_THICK * 0.5 - 0.004, z], 0.012, 0.012));
    }
    for sz in [-1.0f32, 1.0] {
        let side = Plane { o: [0.0, 0.0, sz * 0.061], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, sz] };
        for i in 0..9u32 {
            let x = 0.45 + i as f32 * 0.27 + sh::range(0x51, i, 3, -0.06, 0.06);
            let (l, dy) = (sh::range(0x51, i, 4, 0.06, 0.14), sh::range(0x51, i, 5, -0.03, 0.02));
            bins.put(INK, &bar(&side, &[[x, arm_y(x) + dy], [x + l, arm_y(x + l) + dy]], 0.007, 0.004, false));
        }
    }
    for x in [0.24, CURVE_END + 0.02] {
        bins.iron(&b::cbox([0.09, ARM_THICK + 0.04, 0.16], [x, arm_y(x), 0.0]));
        for sz in [-1.0f32, 1.0] {
            rivet(bins, &Plane { o: [x, arm_y(x), sz * 0.08], u: [sz, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, sz] }, [0.0, 0.0], 0.02);
        }
    }
    let end = [REACH, arm_y(REACH), 0.0];
    bins.iron(&b::cbox([0.22, 0.2, 0.18], end));
    for sz in [-1.0f32, 1.0] {
        let face = Plane { o: [end[0], end[1], sz * 0.09], u: [sz, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, sz] };
        for u in [-0.055f32, 0.055] {
            rivet(bins, &face, [u, 0.0], 0.024);
            bins.put(INK, &plate(&face, &ring([u, 0.0], 0.009, 6), 0.0, 0.019));
        }
    }
    // The turned spike standing on it.
    let spike = [[0.0, 0.0], [0.075, 0.0], [0.075, 0.035], [0.04, 0.055], [0.036, 0.12], [0.08, 0.15], [0.08, 0.185], [0.042, 0.21], [0.05, 0.25], [0.0, 0.52]];
    bins.iron(&moved(b::revolve(&spike, round), [end[0], end[1] + 0.1, 0.0]));

    // The insulator hung under the block: a shackle, a cap, three
    // porcelain sheds (pale on top, shaded underneath), a cap and a hook.
    let top = end[1] - 0.17;
    bins.iron(&bar(&pl, &ring([end[0], top + 0.035], 0.04, 10), 0.022, 0.022, true));
    bins.iron(&moved(b::revolve(&[[0.0, -0.05], [0.05, -0.05], [0.05, 0.0], [0.0, 0.0]], round.min(10)), [end[0], top, 0.0]));
    bins.pot(&moved(b::revolve(&sheds(), round), [end[0], top - 0.38, 0.0]));
    bins.iron(&moved(b::revolve(&[[0.0, -0.045], [0.045, -0.045], [0.045, 0.0], [0.0, 0.0]], round.min(10)), [end[0], top - 0.38, 0.0]));
    bins.iron(&bar(&pl, &ring([end[0], top - 0.455], 0.034, 10), 0.02, 0.02, true));
    let hung = [end[0], HUNG, 0.0];

    // The bracket: the curve from the shaft up to the arm, a thinner rib
    // inside it, a corbel and a drop under its foot, a volute at its end.
    let n = steps * 4;
    let curve: Vec<P2> = (0..=n).map(|i| curve_at(i as f32 / n as f32 * sh::PI * 0.5)).collect();
    bins.iron(&bar(&pl, &curve, 0.085, 0.1, false));
    let rib: Vec<P2> = curve.iter().map(|p| [p[0] + 0.03, p[1] - 0.03]).take_while(|p| p[1] < arm_under(p[0]) - 0.05).collect();
    bins.put(DARK, &bar(&pl, &rib, 0.022, 0.05, false));
    bins.iron(&b::cbox([0.1, 0.09, 0.15], [CURVE_FOOT[0] + 0.03, CURVE_FOOT[1] - 0.03, 0.0]));
    pendant(bins, [CURVE_FOOT[0] + 0.04, CURVE_FOOT[1] - 0.075, 0.0], 0.55, 8);
    volute(bins, &pl, [CURVE_END + 0.06, arm_under(CURVE_END + 0.06) - 0.095], 0.085, 1.0, 0.03, 0.07, steps * 3);

    // The roundel in the corner: a ring, a quatrefoil pierced through it
    // and glazed.
    let r = 0.33;
    let c = [CURVE_FOOT[0] + r + 0.01, arm_under(CURVE_FOOT[0] + r) - r - 0.005];
    let t = 0.042;
    bins.iron(&bar(&pl, &ring(c, r - t * 0.5, steps * 4), t, 0.08, true));
    let q = r - t;
    let four = shifted(foil(4, 0.52 * q, 0.46 * q - 0.012, sh::PI * 0.25, steps + 2), c);
    bins.iron(&bar(&pl, &four, 0.028, 0.055, true));
    bins.put(GLOW, &plate(&pl, &four, -0.006, 0.006));
    // Under it a smaller ring with a trefoil, and a dagger down to the foot.
    let r2 = 0.13;
    let c2 = [CURVE_FOOT[0] + r2 + 0.01, c[1] - r - r2 + 0.01];
    bins.iron(&bar(&pl, &ring(c2, r2 - 0.014, steps * 3), 0.028, 0.065, true));
    bins.iron(&bar(&pl, &shifted(foil(3, 0.5 * (r2 - 0.028), 0.47 * (r2 - 0.028) - 0.008, sh::PI * 0.5, steps), c2), 0.018, 0.045, true));
    let (d0, d1) = (CURVE_FOOT[1] + 0.14, c2[1] - r2 - 0.02);
    bins.iron(&bar(&pl, &[[CURVE_FOOT[0] + 0.02, d0], [CURVE_FOOT[0] + 0.02, d1], [curve_x(d1 - 0.02) - 0.05, d1 - 0.02]], 0.02, 0.045, true));
    // The arcade between the arm and the curve: bars from the one to the
    // other, a pointed arch in each bay that is high enough to hold one.
    let bars = [c[0] + r + 0.035, 1.14, 1.4, 1.64];
    for x in bars {
        let (y0, y1) = (curve_y(x), arm_under(x) + 0.01);
        if y1 - y0 > 0.03 {
            bins.iron(&bar(&pl, &[[x, y0], [x, y1]], 0.03, 0.05, false));
        }
    }
    for pair in bars.windows(2) {
        let (xa, xb) = (pair[0], pair[1]);
        let xm = (xa + xb) * 0.5;
        let spring = curve_y(xb) + 0.03;
        let rise = arm_under(xm) - 0.02 - spring;
        if rise > 0.05 {
            let head: Vec<P2> = arch(xb - xa - 0.03, rise.max((xb - xa) * 0.5), steps).into_iter().map(|p| [p[0] + xm, (p[1] + spring).min(arm_under(xm + p[0]) + 0.02)]).collect();
            bins.iron(&bar(&pl, &head, 0.024, 0.045, false));
        }
    }

    // The contact wire's fitting, on the band: a bolted plate over a
    // scroll, a lug and a knuckle, a forked link, an insulator lying along
    // the wire between two caps, and a sleeve.
    bins.iron(&b::cbox([0.3, 0.15, 0.07], [0.35, WIRE, 0.0]));
    for sz in [-1.0f32, 1.0] {
        let face = Plane { o: [0.35, WIRE, sz * 0.035], u: [sz, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, sz] };
        for u in [-0.08f32, 0.08] {
            rivet(bins, &face, [u * sz, 0.0], 0.022);
        }
    }
    volute(bins, &pl, [0.3, WIRE - 0.165], 0.085, -1.0, 0.03, 0.06, steps * 3);
    bins.iron(&b::cbox([0.14, 0.08, 0.045], [0.54, WIRE, 0.0]));
    bins.iron(&b::rod([0.62, WIRE, -0.05], [0.62, WIRE, 0.05], 0.07, round.min(12)));
    bins.put(INK, &b::rod([0.62, WIRE, -0.056], [0.62, WIRE, 0.056], 0.024, 6));
    for sy in [-1.0f32, 1.0] {
        bins.iron(&b::rod([0.66, WIRE + sy * 0.045, 0.0], [1.07, WIRE, 0.0], 0.014, 5));
    }
    let x0 = 1.07;
    let along = |m: Mesh, x: f32| {
        let mut m = m;
        sh::rotate(&mut m, [0.0, 0.0, 1.0], -sh::PI * 0.5);
        moved(m, [x, WIRE, 0.0])
    };
    bins.iron(&along(b::revolve(&[[0.0, 0.0], [0.05, 0.0], [0.05, 0.045], [0.0, 0.045]], round.min(10)), x0));
    bins.pot(&along(b::revolve(&sheds(), round), x0 + 0.045));
    bins.iron(&along(b::revolve(&[[0.0, 0.0], [0.05, 0.0], [0.05, 0.045], [0.0, 0.045]], round.min(10)), x0 + 0.375));
    bins.iron(&b::rod([x0 + 0.42, WIRE, 0.0], [TIE, WIRE, 0.0], 0.03, 8));
    bins.iron(&b::cbox([0.07, 0.085, 0.075], [x0 + 0.54, WIRE, 0.0]));
    (hung, [TIE, WIRE, 0.0])
}

/// The curve a wire hangs in between `a` and `e` with `sag` at its middle:
/// a catenary whose parameter is solved from the sag by halving (a parabola
/// is only right for a taut wire), `n` points.
fn hang(a: V3, e: V3, sag: f32, n: u32) -> Vec<V3> {
    let n = n.max(2);
    let run = ((e[0] - a[0]).powi(2) + (e[2] - a[2]).powi(2)).sqrt().max(1e-4);
    // The drop below the chord at `t` (0..1) along it.
    let below: Box<dyn Fn(f32) -> f32> = if sag < 1e-4 {
        Box::new(|_| 0.0)
    } else {
        let deep = |c: f32| c * ((run * 0.5 / c).cosh() - 1.0);
        let (mut lo, mut hi) = (run * 0.02, run * 4000.0);
        for _ in 0..48 {
            let c = (lo * hi).sqrt();
            if deep(c) > sag { lo = c } else { hi = c }
        }
        let c = (lo * hi).sqrt();
        let full = deep(c);
        Box::new(move |t: f32| full - c * (((t - 0.5) * run / c).cosh() - 1.0))
    };
    (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32;
            let p = add(a, mul(sub(e, a), t));
            [p[0], p[1] - below(t), p[2]]
        })
        .collect()
}

/// A rope along `path` (a curve in an upright plane): `strands` strands,
/// each a tube, wound round the path once every `pitch` (m); `r` the rope's
/// radius.
fn rope(bins: &mut Bins, path: &[V3], r: f32, pitch: f32, strands: u32, sides: u32) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let across = {
        let d = sub(path[n - 1], path[0]);
        normalize(cross(normalize([d[0], 0.0, d[2]]), [0.0, 1.0, 0.0]))
    };
    let mut run = vec![0.0f32];
    for w in path.windows(2) {
        let s = sub(w[1], w[0]);
        run.push(run.last().copied().unwrap_or(0.0) + dot(s, s).sqrt());
    }
    let (off, thick) = (r * 0.5, r * 0.56);
    for j in 0..strands {
        let wound: Vec<V3> = (0..n)
            .map(|i| {
                let t = normalize(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
                let up = cross(across, t);
                let a = run[i] / pitch.max(1e-3) * sh::TAU + j as f32 / strands as f32 * sh::TAU;
                add(path[i], add(mul(up, a.cos() * off), mul(across, a.sin() * off)))
            })
            .collect();
        bins.iron(&sh::tube(&wound, |_| thick, sides));
    }
}

/// The stone's paint in the tone `rgb`: the catalogue's cast concrete,
/// rough (aggregate and pores) and a little weathered.
fn dressed(rgb: V3, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 3).tint(tint(rgb, PAINT)).number(8, 0.25).seed(seed ^ 0x51)
}

/// Where the droppers hang along the messenger (0 at one hung insulator, 1
/// at the other): the end ones close by the insulators, the rest evenly
/// between them.
pub fn dropper_places(count: u32) -> Vec<f32> {
    match count {
        0 => Vec::new(),
        1 => vec![0.5],
        n => (0..n).map(|i| 0.065 + 0.87 * i as f32 / (n - 1) as f32).collect(),
    }
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let height = v.f("height").max(2.0);
    let k = height / WIRE;
    // The arms never meet: the span is at least their two reaches and a bit.
    let span = v.f("span").max(2.0 * REACH * k + 1.5);
    let sag = v.f("sag").max(0.0);
    let droppers = v.f("droppers").round().clamp(0.0, 16.0) as u32;
    let turn = v.f("turn").to_radians();
    let (iron, stone) = (v.color("color"), v.color("stone"));

    let mut all = Bins::new(0.0);
    let half = span * 0.5;
    // The left pillar and the right one, each with what it holds reaching
    // towards the other; the fronts turned towards the middle of the span.
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = [side * half, 0.0, 0.0];
        let mut body = Bins::new(-side * turn);
        pillar(&mut body, seed ^ (i as u32 * 0x9e37), side, if i == 0 { 1.0 } else { 0.5 }, d);
        body.placed(&mut all, k, at);
        let mut held = Bins::new(if side < 0.0 { 0.0 } else { sh::PI });
        reach(&mut held, d);
        held.placed(&mut all, k, at);
    }

    // The wires, in metres: the messenger between the two hung insulators,
    // the contact wire between the two sleeves, the droppers between them.
    let (ha, he) = ([-half + REACH * k, HUNG * k, 0.0], [half - REACH * k, HUNG * k, 0.0]);
    // The messenger never hangs lower than just over the contact wire.
    let room = (HUNG * k - height - 0.12 * k).max(0.0);
    let sag = sag.min(room);
    let run = he[0] - ha[0];
    let (rr, rc, rd) = (0.03 * k, 0.017 * k, 0.0095 * k);
    let pitch = 0.2 * k;
    let turns = (run / pitch).max(1.0);
    let points = ((turns * 7.0 * d) as u32).clamp(24, (460.0 * d) as u32 + 24);
    let line = hang(ha, he, sag, points);
    rope(&mut all, &line, rr, run / turns.min(points as f32 / 6.0), 3, if d > 0.7 { 5 } else { 4 });
    // A ferrule where the rope is made off to each hook.
    for (p, q) in [(line[0], line[1]), (line[points as usize - 1], line[points as usize - 2])] {
        let t = normalize(sub(q, p));
        all.iron(&b::rod(p, add(p, mul(t, 0.2 * k)), rr * 1.25, 8));
        all.iron(&b::rod(add(p, [0.0, 0.05 * k, 0.0]), p, 0.012 * k, 5));
    }
    let (ca, ce) = ([-half + TIE * k, height, 0.0], [half - TIE * k, height, 0.0]);
    all.iron(&b::rod(ca, ce, rc, 6));
    let exact = hang(ha, he, sag, 129);
    for t in dropper_places(droppers) {
        let f = t * 128.0;
        let (i, u) = ((f.floor() as usize).min(127), f - f.floor().min(127.0));
        let p = add(mul(exact[i], 1.0 - u), mul(exact[i + 1], u));
        // The clamp on the rope with its tag, the dropper, the clamp on
        // the contact wire with its cap.
        all.iron(&b::cbox([0.085 * k, 0.085 * k, 0.085 * k], p));
        all.iron(&b::cbox([0.05 * k, 0.06 * k, 0.03 * k], [p[0], p[1] - 0.07 * k, p[2]]));
        if p[1] - height > 0.12 * k {
            all.iron(&b::rod([p[0], height, 0.0], [p[0], p[1] - 0.04 * k, 0.0], rd, 5));
        }
        all.iron(&b::cbox([0.085 * k, 0.07 * k, 0.08 * k], [p[0], height, 0.0]));
        all.iron(&b::cbox([0.045 * k, 0.05 * k, 0.045 * k], [p[0], height + 0.055 * k, 0.0]));
    }

    let [dark, shade, mid, light, ink, pot, pot_shade, glow, pane, rock, rock_shade, rock_top, rock_dark, ivy_a, ivy_b] = all.m;
    let mut parts = vec![
        Part::new(dark, tint(iron, 0.28)),
        Part::new(shade, tint(iron, 0.36)),
        Part::new(mid, tint(iron, 1.15)),
        Part::new(light, tint(iron, 2.1)),
        Part::new(ink, [0.006, 0.007, 0.011]),
        Part::new(pot, [0.95, 1.06, 1.18]),
        Part::new(pot_shade, [0.3, 0.4, 0.55]),
        Part::new(glow, [0.72, 1.08, 1.6]),
        Part::new(pane, [0.56, 0.63, 0.76]),
        Part::surfaced(rock, dressed(tint(stone, 1.0), seed)),
        Part::surfaced(rock_shade, dressed(tint(stone, 0.3), seed)),
        Part::surfaced(rock_top, dressed(tint(stone, 1.2), seed)),
        Part::new(rock_dark, tint(stone, 0.2)),
        Part::new(ivy_a, tint(stone, 3.0)),
        Part::new(ivy_b, tint(stone, 1.7)),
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
        let a = reg.get("city-overhead-line-wires")?;
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier(tier));
        set(&mut v);
        Some(a.generate(&v, seed, evani_procedural::REALISM))
    }

    fn num(name: &'static str, x: f32) -> impl Fn(&mut Values) {
        move |v: &mut Values| v.set(name, evani_procedural::Value::F32(x))
    }

    /// The span stays inside Evani.commons' budget for an object (100,000
    /// triangles at High) with room to spare, Low draws no more than High,
    /// everything stands on the ground, the meshes are sound, the stone is
    /// painted, the pillars stand `span` apart and reach their height.
    #[test]
    fn overhead_wires_stay_in_budget_and_on_the_ground() {
        let (Some(high), Some(low)) = (built(|_| {}, "high", 1), built(|_| {}, "low", 1)) else { return };
        let (th, tl) = (count(&high), count(&low));
        println!("city-overhead-line-wires: {th} triangles at High, {tl} at Low");
        let bounds = high.bounds();
        let Output::Parts(parts) = high else { panic!("parts expected") };
        for (i, p) in parts.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 20_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(parts.len(), BINS, "a tone is empty (every tone is used)");
        assert_eq!(parts.iter().filter(|p| p.surface.is_some()).count(), 3, "the painted stone");
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= -1e-4), "under the ground");
        }
        let (lo, hi) = bounds.unwrap();
        let k = HEIGHT / WIRE;
        assert!((hi[1] - TIP * k).abs() < 0.03, "the fleur-de-lis' tip at {}", hi[1]);
        assert!((hi[0] - lo[0] - SPAN - 1.22 * k).abs() < 0.7, "two plinths a span apart: {} m", hi[0] - lo[0]);
    }

    /// The same seed draws the same span, another seed other ivy and
    /// stone, and each slider changes it.
    #[test]
    fn overhead_wires_follow_their_seed_and_params() {
        let Some(a) = built(|_| {}, "high", 1) else { return };
        assert_eq!(Some(&a), built(|_| {}, "high", 1).as_ref(), "deterministic");
        assert_ne!(Some(&a), built(|_| {}, "high", 2).as_ref(), "the seed changes it");
        let few = built(num("droppers", 2.0), "high", 1).unwrap();
        let many = built(num("droppers", 9.0), "high", 1).unwrap();
        assert!(count(&few) < count(&a) && count(&a) < count(&many), "{} {} {}", count(&few), count(&a), count(&many));
        let tall = built(num("height", 7.0), "high", 1).unwrap();
        assert!((tall.bounds().unwrap().1[1] - TIP * 7.0 / WIRE).abs() < 0.04);
        let wide = built(num("span", 40.0), "high", 1).unwrap();
        let (lo, hi) = wide.bounds().unwrap();
        assert!(hi[0] - lo[0] > 40.0 && count(&wide) < 100_000, "a long span stays in budget: {}", count(&wide));
        let slack = built(num("sag", 2.0), "high", 1).unwrap();
        assert_ne!(a, slack, "the sag changes it");
        let square = built(num("turn", 0.0), "high", 1).unwrap();
        assert_ne!(a, square, "the turn changes it");
        // Too short a span is opened until the two arms clear each other.
        let short = built(num("span", 10.0), "high", 1).unwrap();
        let (lo, hi) = short.bounds().unwrap();
        assert!(hi[0] - lo[0] >= 2.0 * REACH * HEIGHT / WIRE + 1.5);
    }

    /// A hung wire is a catenary: it ends on its two points, its middle is
    /// `sag` lower, it is the same either side of the middle, it hangs
    /// below a parabola of the same sag between the middle and the ends
    /// when it is slack, and a taut one is straight.
    #[test]
    fn a_hung_wire_is_a_catenary() {
        let (a, e) = ([-4.0, 6.0, 0.0], [4.0, 6.0, 0.0]);
        let w = hang(a, e, 3.0, 65);
        assert_eq!(w.len(), 65);
        assert!((w[0][1] - 6.0).abs() < 1e-3 && (w[64][1] - 6.0).abs() < 1e-3, "{:?} {:?}", w[0], w[64]);
        assert!((w[32][1] - 3.0).abs() < 2e-3, "the middle hangs the sag lower: {:?}", w[32]);
        for i in 0..32 {
            assert!((w[i][1] - w[64 - i][1]).abs() < 1e-3, "the same either side");
            assert!(w[i + 1][1] <= w[i][1] + 1e-4, "falls to the middle");
        }
        let t = 16.0 / 64.0;
        let parabola = 6.0 - 3.0 * 4.0 * t * (1.0 - t);
        assert!(w[16][1] < parabola - 0.02, "a slack catenary is fuller than a parabola: {} against {parabola}", w[16][1]);
        let taut = hang(a, e, 0.0, 9);
        assert!(taut.iter().all(|p| (p[1] - 6.0).abs() < 1e-5));
        // The droppers: the end ones by the insulators, the rest between.
        let places = dropper_places(5);
        assert_eq!(places.len(), 5);
        assert!((places[2] - 0.5).abs() < 1e-5 && places[0] < 0.1 && places[4] > 0.9);
        assert!(places.windows(2).all(|p| p[1] > p[0]));
        assert_eq!(dropper_places(1), vec![0.5]);
    }

    /// The bracket's curve stands upright on the shaft, runs level into the
    /// arm's underside, and its height and reach agree with each other.
    #[test]
    fn the_bracket_curve_runs_from_the_shaft_to_the_arm() {
        let (foot, end) = (curve_at(0.0), curve_at(sh::PI * 0.5));
        assert!((foot[0] - CURVE_FOOT[0]).abs() < 1e-4 && (foot[1] - CURVE_FOOT[1]).abs() < 1e-4, "{foot:?}");
        assert!((end[0] - CURVE_END).abs() < 1e-3 && (end[1] - arm_under(CURVE_END)).abs() < 1e-3, "{end:?}");
        for i in 1..20 {
            let p = curve_at(i as f32 / 20.0 * sh::PI * 0.5);
            assert!((curve_y(p[0]) - p[1]).abs() < 2e-3 && (curve_x(p[1]) - p[0]).abs() < 2e-3, "{p:?}");
            assert!(p[1] < arm_under(p[0]) + 0.02, "never over the arm's underside by more than a finger: {p:?}");
        }
        // The tracery's curves, as the roundels use them.
        let f = foil(4, 0.52, 0.46, 0.0, 8);
        assert_eq!(f.len(), 32);
        assert!(b::area2(&f) > 0.0, "counter-clockwise");
        let cusp = f.iter().map(|p| (p[0] * p[0] + p[1] * p[1]).sqrt()).fold(f32::MAX, f32::min);
        assert!(cusp < 0.25, "the foils' cusps come in to {cusp}");
        let a = arch(1.0, 0.9, 6);
        assert!(a[6][0].abs() < 1e-5 && (a[6][1] - 0.9).abs() < 1e-4, "an arch comes to its point: {:?}", a[6]);
        assert!(b::area2(&pierced(1.0, 1.2, 0.5, 0.2, 0.6, 6)) > 0.0);
    }

    /// A face is sorted by where it looks once its piece is turned: a box
    /// turned half round swaps its lit and shaded sides.
    #[test]
    fn faces_are_sorted_where_they_stand() {
        let cube = sh::block([1.0, 1.0, 1.0], [0.0, 0.0, 0.0]);
        let (mut a, mut c) = (Bins::new(0.0), Bins::new(sh::PI));
        a.iron(&cube);
        c.iron(&cube);
        for bins in [&a, &c] {
            assert_eq!(bins.m[LIGHT].indices.len() / 3, 2, "the top");
            assert_eq!(bins.m[DARK].indices.len() / 3, 2, "the underside");
            assert_eq!(bins.m[SHADE].indices.len() / 3, 2, "one side is turned from the light");
            assert_eq!(bins.m[MID].indices.len() / 3, 6);
        }
        let looks = |m: &Mesh| m.vertices.iter().map(|v| v[0]).sum::<f32>();
        assert!(looks(&a.m[SHADE]) < 0.0 && looks(&c.m[SHADE]) > 0.0, "the shaded side follows the turn");
    }
}
