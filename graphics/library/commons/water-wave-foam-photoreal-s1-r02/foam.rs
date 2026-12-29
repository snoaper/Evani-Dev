//! Wave foam (`water-wave-foam`, Evani.commons column 143, photoreal): the
//! foam a broken wave leaves on the sea, lying on plain, dark, nearly flat
//! water. Along the front of the plot a patch of fresh foam, a white film
//! full of round bubble holes of every size packed so close that only thin
//! bridges are left between them; behind it the patch opens into big holes
//! and breaks up into lace, a net of thin strands along curving wave crests
//! with brighter clumps where the crest swells; further back only faint,
//! broken hairlines are left along the crests, fading out at `reach`.
//!
//! The foam is a film in the water's own surface, no thicker than a sheet of
//! paper: no walls, no slab. It is cut out of a thickness field by marching
//! triangles into four tones, from a grey, see-through film at its frayed
//! edges and over the film-covered bubbles (the dark water shows through) up
//! to a thick white core, so its edges thin into the water instead of
//! ending in a step. It takes the water's own smooth normal (the brightest
//! tones a slight bubbly jitter of it), so no facets show.
//!
//! The grid follows the view the foam is laid out for (a player standing
//! just in front of its front edge, eye 1.6 m over the water, looking back
//! over it): its columns fan out with distance and its rows are about the
//! same height on screen near (where the bubbles are) and much finer far
//! back, where the hairlines are a pixel or two high. Triangles are only
//! made where there is foam.
//!
//! The water is a sheet with a low swell and two short wave trains across it
//! (a few centimetres), only the foam's staging. The front of the plot is +z
//! (the plot's `size` square is centred on the origin).
//!
//! Written fresh for Evani.Dev (marching triangles, jittered-grid cell noise
//! and bubble packing are standard techniques); nothing copied.

use std::collections::HashMap;

use evani_procedural::{Output, ParamSpec as P, Part, Values, geo, noise};

/// Fresh foam (linear): a bright white, a little cool.
pub const FOAM: [f32; 3] = [0.86, 0.885, 0.92];
/// The plain dark water under it (linear, a dark grey-teal).
pub const WATER: [f32; 3] = [0.046, 0.055, 0.054];
/// The plot's width by default (m).
pub const SIZE: f32 = 60.0;
/// How far back from the front the foam reaches by default (m).
pub const REACH: f32 = 50.0;

pub const PARAMS: [P; 6] = [
    P::num("size", SIZE, 8.0, 200.0)
        .unit("m")
        .describe("Width of the square of water (m)"),
    P::num("reach", REACH, 6.0, 190.0)
        .unit("m")
        .describe("How far back from the front the foam reaches before it fades out (m)"),
    P::num("fresh", 1.0, 0.0, 2.0).describe(
        "Depth of the fresh, bubbly foam patch along the front (1: about 3.4 m; 0: none)",
    ),
    P::num("lace", 1.0, 0.0, 2.0).describe("Width of the foam's lace and streaks (0: none)"),
    P::color("color", FOAM).describe("Foam colour"),
    P::color("water", WATER).describe("Water colour"),
];

/// The view the grid is laid out for: the eye's height over the water (m)...
const EYE: f32 = 1.6;
/// ...how far in front of the front edge it stands (m)...
const STAND: f32 = 0.5;
/// ...and one screen pixel's angle (rad): 36 degrees of view over 941 rows.
const PX: f32 = 0.000_668;

/// The foam's tones: where the thickness passes each of these, the next
/// tone starts (under the first: open water).
const LEVELS: [f32; TONE_COUNT] = [0.12, 0.36, 0.6, 0.82];
/// Each tone's share of the foam colour over the water's.
const TONES: [f32; TONE_COUNT] = [0.26, 0.48, 0.72, 0.96];
/// Each tone's look material: all wet, as the water is (the look's glass is
/// its white, smooth material; the foam's own colour does the rest).
const MATERIALS: [&str; TONE_COUNT] = ["glass", "glass", "glass", "glass"];
const TONE_COUNT: usize = 4;

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fbm(x: f32, z: f32, seed: u32, octaves: u32) -> f32 {
    noise::fbm2(x, z, seed, octaves, 2.0, 0.5)
}

/// Ground metres per screen pixel at `d` back, across (x) and along (z).
fn px(d: f32) -> (f32, f32) {
    let g = (d + STAND).max(0.3);
    let s2 = g * g + EYE * EYE;
    (s2.sqrt() * PX, s2 * PX / EYE)
}

/// Bubble holes of one size: a round hole about every `cell` m (on a
/// jittered grid), each as wide as a share of the way to its nearest
/// neighbour, so the foam between them is a net of thin bridges. Some holes
/// are covered by a thin film of foam (the water shows grey through it).
struct Bubbles {
    cell: f32,
    i0: i32,
    j0: i32,
    ni: i32,
    nj: i32,
    /// Per grid cell: x, z, radius (0: no hole), film (1: a film-covered
    /// hole, 0: an open one), and the turn of its wobble (cos, sin).
    pts: Vec<[f32; 6]>,
}

impl Bubbles {
    /// Over x in `[-xh, xh]` and z in `[z0, z1]`. `fill(x, z, hash)` says
    /// whether a hole is there, how far to its nearest neighbour it reaches
    /// and how wide a bridge it leaves to the bigger holes already made,
    /// which it keeps out of (`room`: the distance to their edges); a hole
    /// with no room is left out. So each size fills the gaps between the
    /// bigger ones, and the foam is a net of thin bridges.
    fn new(
        cell: f32,
        (xh, z0, z1): (f32, f32, f32),
        seed: u32,
        (film_share, rmax): (f32, f32),
        fill: impl Fn(f32, f32, f32) -> Option<(f32, f32)>,
        room: &dyn Fn(f32, f32) -> f32,
    ) -> Self {
        let i0 = (-xh / cell).floor() as i32 - 1;
        let j0 = (z0 / cell).floor() as i32 - 1;
        let ni = ((xh / cell).ceil() as i32 + 1 - i0 + 1).max(1);
        let nj = ((z1 / cell).ceil() as i32 + 1 - j0 + 1).max(1);
        let mut pts = vec![[0.0f32; 6]; (ni * nj) as usize];
        let mut fills = vec![(0.0f32, 0.0f32); (ni * nj) as usize];
        for j in 0..nj {
            for i in 0..ni {
                let (ci, cj) = (i0 + i, j0 + j);
                let x = (ci as f32 + 0.12 + 0.76 * noise::hash2(ci, cj, seed)) * cell;
                let z = (cj as f32 + 0.12 + 0.76 * noise::hash2(ci, cj, seed ^ 0x68e3_1da4)) * cell;
                let k = (j * ni + i) as usize;
                let turn = noise::hash2(ci, cj, seed ^ 0x7f4a_7c15) * std::f32::consts::TAU;
                pts[k] = [x, z, 0.0, 0.0, turn.cos(), turn.sin()];
                if let Some(f) = fill(x, z, noise::hash2(ci, cj, seed ^ 0x1b56_c4e9)) {
                    fills[k] = f;
                    let h = noise::hash2(ci, cj, seed ^ 0x3c6e_f372);
                    pts[k][3] = if h < film_share { 1.0 } else { 0.0 };
                }
            }
        }
        // Each hole reaches its share of the way to its nearest neighbour,
        // and keeps a bridge's width from the bigger holes.
        let mut r = vec![0.0f32; pts.len()];
        for j in 0..nj {
            for i in 0..ni {
                let k = (j * ni + i) as usize;
                let (f, bridge) = fills[k];
                if f <= 0.0 {
                    continue;
                }
                let mut nn = f32::MAX;
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (a, b) = (i + di, j + dj);
                        if (di, dj) == (0, 0)
                            || a < 0
                            || b < 0
                            || a >= ni
                            || b >= nj
                            || fills[(b * ni + a) as usize].0 <= 0.0
                        {
                            continue;
                        }
                        let q = pts[(b * ni + a) as usize];
                        nn = nn
                            .min(((q[0] - pts[k][0]).powi(2) + (q[1] - pts[k][1]).powi(2)).sqrt());
                    }
                }
                let rr = (0.5 * f * nn)
                    .min(rmax * cell)
                    .min(room(pts[k][0], pts[k][1]) - bridge);
                r[k] = if rr < 0.12 * cell { 0.0 } else { rr };
            }
        }
        for (p, r) in pts.iter_mut().zip(r) {
            p[2] = r;
        }
        Self {
            cell,
            i0,
            j0,
            ni,
            nj,
            pts,
        }
    }

    /// At (x, z): the distance (m) outside the nearest open hole and outside
    /// the nearest film-covered one (negative inside).
    fn at(&self, x: f32, z: f32) -> (f32, f32) {
        let (ci, cj) = (
            (x / self.cell).floor() as i32 - self.i0,
            (z / self.cell).floor() as i32 - self.j0,
        );
        let (mut open, mut film) = (1.0f32, 1.0f32);
        for j in cj - 1..=cj + 1 {
            for i in ci - 1..=ci + 1 {
                if i < 0 || j < 0 || i >= self.ni || j >= self.nj {
                    continue;
                }
                let p = self.pts[(j * self.ni + i) as usize];
                if p[2] <= 0.0 {
                    continue;
                }
                let (dx, dz) = (x - p[0], z - p[1]);
                let l = (dx * dx + dz * dz).sqrt();
                let e = if l > 1e-6 {
                    l - p[2] * wobble(dx / l, dz / l, p[4], p[5])
                } else {
                    -p[2]
                };
                if p[3] > 0.0 {
                    film = film.min(e);
                } else {
                    open = open.min(e);
                }
            }
        }
        (open, film)
    }
}

/// A hole's outline at the direction (c, s) from its centre, turned by its
/// own (tc, ts): a little lumpy, about ten percent either way.
fn wobble(c: f32, s: f32, tc: f32, ts: f32) -> f32 {
    let (c, s) = (c * tc - s * ts, s * tc + c * ts);
    1.0 + 0.07 * (3.0 * s - 4.0 * s * s * s) + 0.05 * (2.0 * c * c - 1.0)
}

impl Bubbles {
    /// Every hole as a flat disc lying just over the water (an open one in
    /// the water's own colour into `open`, a film-covered one into `film`),
    /// where it is in the foam (`outline` at its centre over minus its
    /// radius, in `metres`; else over zero): its outline follows its wobble, a segment every few screen
    /// pixels.
    fn discs(
        &self,
        f: &Field,
        outline: &dyn Fn(f32, f32) -> f32,
        metres: bool,
        open: &mut geo::MeshBuilder,
        film: &mut geo::MeshBuilder,
    ) {
        for p in &self.pts {
            let r = p[2];
            if r <= 0.0 {
                continue;
            }
            let (x, z) = (p[0], p[1]);
            let d = f.back(z);
            if x.abs() > f.spread(d) || outline(x, z) < if metres { -r } else { 0.0 } {
                continue;
            }
            let lift = 0.0006 + 0.0002 * d;
            let n = ((std::f32::consts::TAU * r / (px(d).0 * 6.0)).round() as usize).clamp(6, 20);
            let b = if p[3] > 0.0 { &mut *film } else { &mut *open };
            let c = b.vertex([x, surface(x, z, f.seed) + lift, z], normal(x, z, f.seed));
            let ring: Vec<u32> = (0..n)
                .map(|k| {
                    let a = k as f32 / n as f32 * std::f32::consts::TAU;
                    let (ca, sa) = (a.cos(), a.sin());
                    let rr = r * wobble(ca, sa, p[4], p[5]);
                    let (vx, vz) = (x + rr * ca, z + rr * sa);
                    b.vertex(
                        [vx, surface(vx, vz, f.seed) + lift, vz],
                        normal(vx, vz, f.seed),
                    )
                })
                .collect();
            // The angle runs from +x towards +z: clockwise seen from above,
            // so each triangle goes centre, next, this.
            for k in 0..n {
                b.tri(c, ring[(k + 1) % n], ring[k]);
            }
        }
    }
}

/// The foam's thickness field.
struct Field {
    half: f32,
    reach: f32,
    fresh: f32,
    lace: f32,
    seed: u32,
    small: Bubbles,
    medium: Bubbles,
    big: Bubbles,
    /// The holes in the lace bands behind the patch.
    lace_holes: Bubbles,
}

/// How far back the fresh patch reaches at x (m): about 3.4 m, ragged.
fn patch_end(x: f32, fresh: f32, seed: u32) -> f32 {
    if fresh <= 0.0 {
        return 0.0;
    }
    (3.4 + 1.0 * fbm(x * 0.17, 3.7, seed ^ 0x21, 2) + 0.45 * fbm(x * 0.6, 1.1, seed ^ 0x22, 2))
        * fresh
}

/// How far into the patch (0 at its front, 1 at its back edge) a point is.
fn patch_u(x: f32, d: f32, fresh: f32, seed: u32) -> f32 {
    let end = patch_end(x, fresh, seed);
    ((d - 1.5) / (end - 1.5).max(0.5)).clamp(0.0, 1.0)
}

impl Field {
    fn new(v: &Values, seed: u32) -> Self {
        let half = v.f("size").max(1.0) * 0.5;
        let fresh = v.f("fresh").max(0.0);
        let (s, h) = (seed, half);
        let end = 3.4 * 1.6 * fresh + 1.5;
        let xh = (0.65 + 0.62 * end).min(half) + 0.5;
        let (z0, z1) = (half - end - 1.0, half);
        let u = move |x: f32, z: f32| patch_u(x, h - z, fresh, s);
        let area = (xh, z0, z1);
        // The bridges between holes: about half a centimetre to a centimetre
        // at the front, thinner towards the patch's back, where it frays into
        // lace.
        let bridge = move |x: f32, z: f32, r: f32| 0.003 + 0.006 * (1.0 - u(x, z)) * (0.5 + r);
        // Big dark gaps first, few at the front, many at the back, where the
        // patch breaks up into lace...
        let big = Bubbles::new(
            0.5,
            area,
            s ^ 0x33,
            (0.1, 0.85),
            move |x, z, r| {
                let u = u(x, z);
                (r < 0.1 + 0.7 * u).then_some((0.62 + 0.33 * u, 0.0))
            },
            &|_, _| f32::MAX,
        );
        // ...middling bubbles between them...
        // Thick foam in places (fewer middling bubbles, more small ones).
        let thick =
            move |x: f32, z: f32| smoothstep(-0.25, 0.3, fbm(x * 0.7, z * 0.9, s ^ 0x35, 2));
        let medium = Bubbles::new(
            0.13,
            area,
            s ^ 0x32,
            (0.22, 0.8),
            move |x, z, r| {
                (r < 0.92 - 0.55 * thick(x, z)).then_some((0.8 + 0.18 * r, bridge(x, z, r)))
            },
            &|x, z| {
                let (o, f) = big.at(x, z);
                o.min(f)
            },
        );
        // ...and small ones in what is left.
        let small = Bubbles::new(
            0.055,
            area,
            s ^ 0x31,
            (0.3, 0.75),
            move |x, z, r| (r < 0.92).then_some((0.86 + 0.12 * r, bridge(x, z, r))),
            &|x, z| {
                let (o, f) = big.at(x, z);
                let (o2, f2) = medium.at(x, z);
                o.min(f).min(o2).min(f2)
            },
        );
        // The lace bands' holes, bigger, over the middle distance.
        let lace_holes = Bubbles::new(
            0.42,
            (
                (0.65 + 0.62 * BAND_END).min(half) + 0.5,
                half - BAND_END - 0.5,
                half - BAND_START + 0.5,
            ),
            s ^ 0x34,
            (0.3, 0.8),
            |_, _, r| (r < 0.85).then_some((0.75 + 0.2 * r, 0.0)),
            &|_, _| f32::MAX,
        );
        Self {
            half,
            reach: v.f("reach").min(half * 2.0).max(2.0),
            fresh,
            lace: v.f("lace").max(0.0),
            seed,
            small,
            medium,
            big,
            lace_holes,
        }
    }

    /// The lines' bends: long sweeps and shorter wiggles.
    fn warp(&self, x: f32, z: f32) -> (f32, f32) {
        let s = self.seed;
        (
            x + 2.2 * fbm(x * 0.1, z * 0.22, s ^ 0x11, 3)
                + 0.6 * fbm(x * 0.45, z * 0.9, s ^ 0x12, 2),
            z + 1.6 * fbm(x * 0.1 + 31.7, z * 0.22, s ^ 0x13, 3)
                + 0.45 * fbm(x * 0.45 + 9.1, z * 0.9, s ^ 0x14, 2),
        )
    }

    /// The crest field (warped): its zero lines are the wave crests the foam
    /// lies along.
    fn crest(&self, wx: f32, wz: f32) -> f32 {
        fbm(wx * 0.12, wz * 0.4, self.seed ^ 0x41, 3)
    }

    /// The lace field (warped): its zero lines are the finer net.
    fn lace_net(&self, wx: f32, wz: f32) -> f32 {
        fbm(wx * 0.6, wz * 1.05, self.seed ^ 0x51, 2)
    }

    /// A crest's gap field: where it is under zero the crest has broken off.
    fn crest_gap(&self, wx: f32, wz: f32, d: f32) -> f32 {
        (0.32 - 0.0065 * d) - fbm(wx * 0.11, wz * 0.28, self.seed ^ 0x43, 2)
    }

    /// The lace bands at (x, z), as [`Field::at`]: a band of foam along a
    /// crest line, wider in its clumps, broken where the crest is (the holes
    /// in it are discs).
    fn band(&self, x: f32, z: f32) -> [f32; 3] {
        let d = self.back(z);
        if self.lace <= 0.0 || !(BAND_START..=BAND_END).contains(&d) {
            return [-1.0, 1.0, 0.0];
        }
        let s = self.seed;
        let (wx, wz) = self.warp(x, z);
        let c = self.crest(wx, wz);
        let clump = smoothstep(-0.1, 0.45, fbm(wx * 0.3, wz * 0.6, s ^ 0x46, 3));
        let on = smoothstep(0.0, 0.12, self.crest_gap(wx, wz, d));
        let grow =
            smoothstep(BAND_START, BAND_START + 1.6, d) * (1.0 - smoothstep(13.0, BAND_END, d));
        let hw = (0.08 + 0.12 * (1.0 - smoothstep(9.0, 16.0, d)))
            * clump
            * clump
            * on
            * grow
            * self.lace;
        let outline = (hw - c.abs()).min((self.spread(d) - x.abs()) * 0.1);
        let dens = (0.55 + 0.45 * clump) * (1.0 - 0.35 * smoothstep(7.0, 18.0, d));
        [outline, 1.0, dens]
    }

    /// How far back from the front (m).
    fn back(&self, z: f32) -> f32 {
        self.half - z
    }

    /// The half width (m) of the fan the foam covers at `d` back.
    fn spread(&self, d: f32) -> f32 {
        (0.65 + 0.62 * d.max(0.0)).min(self.half)
    }

    /// The fresh patch at (x, z): its outline, about the distance (m) in
    /// from its nearest edge (negative over open water, in a hole or past
    /// its edges); the film-covered bubbles' outline the same way (negative
    /// inside one: a thin film the water shows grey through); and the
    /// foam's thickness there, 0..1 (its tone, by [`LEVELS`]). They are
    /// apart so each outline stays a true distance: cut on the grid, a round
    /// gap stays round.
    fn at(&self, x: f32, z: f32) -> [f32; 3] {
        let d = self.back(z);
        if self.fresh <= 0.0
            || d < 1.1
            || d > self.reach
            || d > patch_end(x, self.fresh, self.seed) + 1.0
        {
            return [-1.0, 1.0, 0.0];
        }
        let s = self.seed;
        // The big gaps are cut out of the sheet; the smaller bubbles are
        // discs drawn on it (Bubbles::discs).
        let (o3, f3) = self.big.at(x, z);
        let end = patch_end(x, self.fresh, s);
        let u = patch_u(x, d, self.fresh, s);
        // Its front edge just out of the picture, its back edge ragged, its
        // sides at the fan's edge.
        let front = d - 1.47 - 0.05 * fbm(x * 0.9, 0.3, s ^ 0x23, 2);
        let side = self.spread(d) - x.abs() - 0.02;
        let outline = o3
            .min(front)
            .min((end - d) * 0.3)
            .min(side)
            .min(self.half - 0.2 - x.abs());
        // Thicker, whiter puffs and thinner, greyer film, a metre or two
        // across; the film thins towards the patch's back and its edges.
        let puff = fbm(x * 0.8, z * 1.0, s ^ 0x75, 3) + 0.35 * fbm(x * 3.2, z * 3.2, s ^ 0x76, 2);
        let mut dens = (0.86 + 0.7 * puff).clamp(0.3, 1.0)
            * (1.0 - 0.45 * u)
            * (1.0 - smoothstep(self.reach - 16.0, self.reach, d));
        dens *= 0.55 + 0.45 * smoothstep(0.0, 0.25, (end - d) * 0.3);
        [outline, f3, dens]
    }
}

/// The water's surface height (m): a low swell from the sea (crests along x)
/// and two shorter wave trains across it, a few centimetres in all, its
/// troughs over y = 0 (the asset's base: a host's ground plane there would
/// hide anything under it).
fn surface(x: f32, z: f32, seed: u32) -> f32 {
    let p = |k: u32| noise::hash2(k as i32, 7, seed) * std::f32::consts::TAU;
    0.11 + 0.04 * (0.55 * z + 0.08 * x + p(1)).sin()
        + 0.014 * (1.3 * z - 0.5 * x + p(2)).sin()
        + 0.006 * (1.1 * x + 1.6 * z + p(3)).sin()
}

/// The surface's normal at (x, z).
fn normal(x: f32, z: f32, seed: u32) -> [f32; 3] {
    let p = |k: u32| noise::hash2(k as i32, 7, seed) * std::f32::consts::TAU;
    let (a, b, c) = (
        (0.55 * z + 0.08 * x + p(1)).cos(),
        (1.3 * z - 0.5 * x + p(2)).cos(),
        (1.1 * x + 1.6 * z + p(3)).cos(),
    );
    let dx = 0.04 * 0.08 * a - 0.014 * 0.5 * b + 0.006 * 1.1 * c;
    let dz = 0.04 * 0.55 * a + 0.014 * 1.3 * b + 0.006 * 1.6 * c;
    let l = (dx * dx + 1.0 + dz * dz).sqrt();
    [-dx / l, 1.0 / l, -dz / l]
}

/// How far the water sheet lies under the true surface (m): its flat
/// triangles cut under the crests and over the troughs, so it is drawn this
/// much lower, more where its rows are wider apart.
fn drop(d: f32) -> f32 {
    0.006 + 0.0007 * d.max(0.0)
}

/// The water sheet over the plot (rows closer together at the front).
fn sea(half: f32, density: f32, seed: u32) -> geo::Mesh {
    let k = density.max(0.05).sqrt();
    let nx = ((60.0 * k).round() as usize).max(8);
    let mut rows = vec![0.0f32];
    let mut d = 0.0f32;
    while d < half * 2.0 {
        d = (d + (0.16 + 0.028 * d) / k).min(half * 2.0);
        rows.push(d);
    }
    let mut b = geo::MeshBuilder::new();
    let row = nx + 1;
    for &d in &rows {
        for i in 0..row {
            let x = -half + 2.0 * half * i as f32 / nx as f32;
            let z = half - d;
            b.vertex([x, surface(x, z, seed) - drop(d), z], normal(x, z, seed));
        }
    }
    let row = row as u32;
    for j in 0..rows.len() as u32 - 1 {
        for i in 0..nx as u32 {
            let a = j * row + i;
            // z falls with j, so (a, a+1, a+row+1) is counter-clockwise from
            // above: the sheet faces up.
            b.tri(a, a + 1, a + row + 1);
            b.tri(a, a + row + 1, a + row);
        }
    }
    b.finish()
}

/// The fresh patch grid's rows (m back from the front), from `d0` to `d1`:
/// about [`PATCH_PITCH`] screen pixels apart (`k`: the tier's detail), a
/// little wider at the patch's back, where its holes are bigger, and much
/// wider in front of the picture.
fn rows(d0: f32, d1: f32, k: f32) -> Vec<f32> {
    let mut out = vec![d0];
    let mut d = d0;
    while d < d1 - 1e-4 {
        let pitch = if d < 1.4 {
            24.0
        } else {
            PATCH_PITCH * (1.0 + 0.35 * smoothstep(3.5, 6.0, d))
        };
        d = (d + (pitch * px(d).1 / k).max(0.004)).min(d1);
        out.push(d);
    }
    out
}

/// A point of the foam's outline shared between grid triangles: a grid
/// node, or where the outline (level [`OUTLINE`]) or a tone's level crosses
/// the grid edge between two nodes (the lower first).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Node(u32),
    Cross(u32, u32, u8),
}

/// The outline's and the film-covered bubbles' level ids in a
/// [`Key::Cross`].
const OUTLINE: u8 = 99;
const FILM: u8 = 98;

/// A corner of a polygon being cut: where it is, the fields there (the
/// outline, the film's outline, the thickness), which of its triangle's
/// edges it lies on (bits), and its key when it is shared.
#[derive(Clone, Copy)]
struct Corner {
    x: f32,
    z: f32,
    g: [f32; 3],
    on: u8,
    key: Option<Key>,
}

impl Corner {
    fn node(nd: [f32; 5], on: u8, key: u32) -> Self {
        Self {
            x: nd[0],
            z: nd[1],
            g: [nd[2], nd[3], nd[4]],
            on,
            key: Some(Key::Node(key)),
        }
    }
}

/// The foam in its tones, one mesh each.
struct Tones {
    half: f32,
    /// How far over the water the grid being cut lies: a + b * d (m).
    lift: (f32, f32),
    builders: Vec<geo::MeshBuilder>,
    maps: Vec<HashMap<Key, u32>>,
    // Every grid node so far: x, z, outline, film outline, thickness.
    nodes: Vec<[f32; 5]>,
}

impl Tones {
    fn new(half: f32) -> Self {
        Self {
            half,
            lift: (0.0, 0.0),
            builders: (0..TONE_COUNT).map(|_| geo::MeshBuilder::new()).collect(),
            maps: (0..TONE_COUNT).map(|_| HashMap::new()).collect(),
            nodes: Vec::new(),
        }
    }

    /// The tone a thickness falls in (`None`: under the first level).
    fn tone_of(t: f32) -> Option<usize> {
        LEVELS.iter().rposition(|&l| t >= l)
    }

    fn vertex(&mut self, tone: usize, c: &Corner, seed: u32) -> u32 {
        if let Some(k) = c.key
            && let Some(&v) = self.maps[tone].get(&k)
        {
            return v;
        }
        let (x, z) = (c.x, c.z);
        let mut n = normal(x, z, seed);
        if tone + 1 >= TONE_COUNT {
            // The thick foam's bubbly surface: a slight jitter of the normal.
            let (qx, qz) = ((x * 400.0).round() as i32, (z * 400.0).round() as i32);
            let (a, b) = (
                noise::hash2(qx, qz, seed ^ 0x99) - 0.5,
                noise::hash2(qx, qz, seed ^ 0x9a) - 0.5,
            );
            let (nx, ny, nz) = (n[0] + 0.5 * a, n[1], n[2] + 0.5 * b);
            let l = (nx * nx + ny * ny + nz * nz).sqrt();
            n = [nx / l, ny / l, nz / l];
        }
        let lift = self.lift.0 + self.lift.1 * (self.half - z);
        let v = self.builders[tone].vertex([x, surface(x, z, seed) + lift, z], n);
        if let Some(k) = c.key {
            self.maps[tone].insert(k, v);
        }
        v
    }

    /// Cut `poly` (in triangle `t`) to where field `k` (0 outline, 1 film,
    /// 2 thickness) is at least `lvl` (`above`) or under it. A cut on one of
    /// the triangle's edges is placed from the edge's own nodes, so the
    /// triangle beside it cuts there too.
    fn clip(
        &self,
        poly: &[Corner],
        t: [u32; 3],
        k: usize,
        lvl: f32,
        id: u8,
        above: bool,
    ) -> Vec<Corner> {
        let g = |c: &Corner| c.g[k];
        let keep = |c: &Corner| (g(c) >= lvl) == above;
        let mut out = Vec::with_capacity(poly.len() + 2);
        for i in 0..poly.len() {
            let (p, q) = (&poly[i], &poly[(i + 1) % poly.len()]);
            if keep(p) {
                out.push(*p);
            }
            if keep(p) == keep(q) {
                continue;
            }
            let common = p.on & q.on;
            if common != 0 {
                let e = common.trailing_zeros() as usize;
                let (a, b) = (t[e].min(t[(e + 1) % 3]), t[e].max(t[(e + 1) % 3]));
                let (na, nb) = (self.nodes[a as usize], self.nodes[b as usize]);
                let f = ((lvl - na[2 + k]) / (nb[2 + k] - na[2 + k])).clamp(0.0, 1.0);
                let m = |i: usize| na[i] + (nb[i] - na[i]) * f;
                out.push(Corner {
                    x: m(0),
                    z: m(1),
                    g: [m(2), m(3), m(4)],
                    on: 1 << e,
                    key: Some(Key::Cross(a, b, id)),
                });
            } else {
                let f = ((lvl - g(p)) / (g(q) - g(p))).clamp(0.0, 1.0);
                let m = |a: f32, b: f32| a + (b - a) * f;
                out.push(Corner {
                    x: m(p.x, q.x),
                    z: m(p.z, q.z),
                    g: [0, 1, 2].map(|i| m(p.g[i], q.g[i])),
                    on: 0,
                    key: None,
                });
            }
        }
        out
    }

    fn emit(&mut self, tone: usize, poly: &[Corner], seed: u32) {
        if poly.len() < 3 {
            return;
        }
        let vs: Vec<u32> = poly.iter().map(|c| self.vertex(tone, c, seed)).collect();
        for w in 1..vs.len() - 1 {
            self.builders[tone].tri(vs[0], vs[w], vs[w + 1]);
        }
    }

    /// One grid triangle (counter-clockwise from above): cut to the
    /// outline; the film-covered bubbles in it are the thinnest tone, the
    /// rest is cut into tones by its thickness.
    fn tri(&mut self, t: [u32; 3], seed: u32) {
        let nd = t.map(|k| self.nodes[k as usize]);
        if nd.iter().all(|n| n[2] < 0.0) || nd.iter().all(|n| n[4] < LEVELS[0]) {
            return;
        }
        let tri: Vec<Corner> = (0..3)
            .map(|k| Corner::node(nd[k], (1 << k) | (1 << ((k + 2) % 3)), t[k]))
            .collect();
        let foam = self.clip(&tri, t, 0, 0.0, OUTLINE, true);
        if foam.len() < 3 {
            return;
        }
        let rest = if foam.iter().any(|c| c.g[1] < 0.0) {
            let film = self.clip(&foam, t, 1, 0.0, FILM, false);
            self.emit(0, &film, seed);
            self.clip(&foam, t, 1, 0.0, FILM, true)
        } else {
            foam
        };
        if rest.len() < 3 {
            return;
        }
        let (lo, hi) = rest.iter().fold((f32::MAX, f32::MIN), |(a, b), c| {
            (a.min(c.g[2]), b.max(c.g[2]))
        });
        for (tone, &a) in LEVELS.iter().enumerate() {
            let (a, b) = (
                a,
                LEVELS.get(tone + 1).copied().unwrap_or(f32::MAX),
            );
            if hi < a || lo >= b {
                continue;
            }
            let mut poly = if lo >= a {
                rest.clone()
            } else {
                self.clip(&rest, t, 2, a, tone as u8, true)
            };
            if hi >= b {
                poly = self.clip(&poly, t, 2, b, tone as u8 + 1, false);
            }
            self.emit(tone, &poly, seed);
        }
    }

    /// A grid of `ds` rows, `n` columns across the fan, cut along the fields
    /// of `at` ([`Field::at`] or [`Field::band`]), `lift` over the water. A
    /// run of cells wholly inside the foam and one tone is drawn as one quad
    /// (two triangles, at most [`RUN`] cells long, so its edges stay on the
    /// surface); every other cell is cut.
    fn grid(
        &mut self,
        f: &Field,
        ds: &[f32],
        n: usize,
        at: &dyn Fn(f32, f32) -> [f32; 3],
        lift: (f32, f32),
    ) {
        self.lift = lift;
        let first = self.nodes.len() as u32;
        for &d in ds {
            let w = f.spread(d);
            let z = f.half - d;
            for i in 0..=n {
                let x = (i as f32 / n as f32 * 2.0 - 1.0) * w;
                let [o, film, t] = at(x, z);
                self.nodes.push([x, z, o, film, t]);
            }
        }
        let row = n as u32 + 1;
        let tone = |me: &Self, k: u32| {
            let nd = me.nodes[k as usize];
            match (nd[2] >= 0.0, nd[3] < 0.0) {
                (false, _) => None,
                (true, true) => Some(TONE_COUNT),
                (true, false) => Self::tone_of(nd[4]),
            }
        };
        let solid = |me: &Self, a: u32| {
            let t = tone(me, a);
            if t.is_some()
                && tone(me, a + 1) == t
                && tone(me, a + row) == t
                && tone(me, a + row + 1) == t
            {
                t
            } else {
                None
            }
        };
        for j in 0..ds.len() as u32 - 1 {
            let mut i = 0u32;
            while i < n as u32 {
                let a = first + j * row + i;
                if let Some(t) = solid(self, a) {
                    // A whole cell of film is drawn in the thinnest tone.
                    let (t, key) = (t, t);
                    let t = if t == TONE_COUNT { 0 } else { t };
                    let mut len = 1u32;
                    while len < RUN && i + len < n as u32 && solid(self, a + len) == Some(key) {
                        len += 1;
                    }
                    // z falls with j: (a, b, c) is counter-clockwise from above.
                    let quad = [a, a + len, a + len + row, a + row];
                    let vs = quad.map(|k| {
                        let nd = self.nodes[k as usize];
                        self.vertex(t, &Corner::node(nd, 0, k), f.seed)
                    });
                    self.builders[t].tri(vs[0], vs[1], vs[2]);
                    self.builders[t].tri(vs[0], vs[2], vs[3]);
                    i += len;
                    continue;
                }
                let (b, c, e) = (a + 1, a + row + 1, a + row);
                // The diagonal alternates so the outlines have no grain.
                if (i + j).is_multiple_of(2) {
                    self.tri([a, b, c], f.seed);
                    self.tri([a, c, e], f.seed);
                } else {
                    self.tri([a, b, e], f.seed);
                    self.tri([b, c, e], f.seed);
                }
                i += 1;
            }
        }
    }

    /// One ribbon of foam in `tone` from `a` to `b` (x, z), `w` screen
    /// pixels wide, lifted `lift` m over the water, its ends stretched by
    /// half its width so a line of them has no gaps at its bends.
    fn ribbon(&mut self, tone: usize, a: [f32; 2], b: [f32; 2], w: f32, lift: f32, seed: u32) {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dz * dz).sqrt();
        if l < 1e-5 {
            return;
        }
        let (tx, tz) = (dx / l, dz / l);
        let z = 0.5 * (a[1] + b[1]);
        let (px, pz) = px(self.half - z);
        // Metres per pixel across the ribbon and along it.
        let across = 1.0 / ((tz / px).powi(2) + (tx / pz).powi(2)).sqrt();
        let along = 1.0 / ((tx / px).powi(2) + (tz / pz).powi(2)).sqrt();
        let (hw, ext) = (0.5 * w * across, 0.5 * w * along);
        let (nx, nz) = (-tz * hw, tx * hw);
        let ends = [
            [a[0] - tx * ext, a[1] - tz * ext],
            [b[0] + tx * ext, b[1] + tz * ext],
        ];
        let c = [
            [ends[0][0] + nx, ends[0][1] + nz],
            [ends[1][0] + nx, ends[1][1] + nz],
            [ends[1][0] - nx, ends[1][1] - nz],
            [ends[0][0] - nx, ends[0][1] - nz],
        ];
        let bld = &mut self.builders[tone];
        let vs = c.map(|p| {
            bld.vertex(
                [p[0], surface(p[0], p[1], seed) + lift, p[1]],
                normal(p[0], p[1], seed),
            )
        });
        // Counter-clockwise from above: the cross product's y,
        // (e.z g.x - e.x g.z), positive.
        let (e, g) = (
            [c[1][0] - c[0][0], c[1][1] - c[0][1]],
            [c[2][0] - c[0][0], c[2][1] - c[0][1]],
        );
        if e[1] * g[0] - e[0] * g[1] > 0.0 {
            bld.tri(vs[0], vs[1], vs[2]);
            bld.tri(vs[0], vs[2], vs[3]);
        } else {
            bld.tri(vs[0], vs[2], vs[1]);
            bld.tri(vs[0], vs[3], vs[2]);
        }
    }
}

/// The longest run of whole cells drawn as one quad.
const RUN: u32 = 8;
/// Where the lace bands start and end (m back from the front).
const BAND_START: f32 = 3.2;
const BAND_END: f32 = 24.0;
/// The fresh patch grid's columns across the fan (at High)...
const PATCH_COLUMNS: f32 = 300.0;
/// ...and its rows' spacing on screen (pixels, at High).
const PATCH_PITCH: f32 = 7.0;

/// The lace and the streaks behind the fresh patch, as ribbons along the
/// zero lines of two warped noises: long, sinuous crest lines (stretched
/// across the view, bent by the warp) and a finer net of lace hugging them.
/// A crest line swells into a bright clump here and there and breaks off
/// in gaps, more and more further back, until only faint, broken hairlines
/// are left; widths are in screen pixels of the laid-out view, so a strand
/// is as thin seen across as seen along.
fn strands(f: &Field, k: f32, tones: &mut Tones) {
    let d0 = 2.4;
    if f.lace <= 0.0 || d0 + 1.0 >= f.reach {
        return;
    }
    // The grid the lines are traced on: about four pixels a row.
    let n = ((200.0 * k).round() as usize).max(16);
    let mut ds = vec![d0];
    let mut d = d0;
    while d < f.reach {
        d = (d + (4.0 * px(d).1 / k).max(0.01)).min(f.reach);
        ds.push(d);
    }
    let row = n + 1;
    let mut at: Vec<[f32; 4]> = Vec::with_capacity(ds.len() * row);
    for &d in &ds {
        let w = f.spread(d);
        let z = f.half - d;
        for i in 0..=n {
            let x = (i as f32 / n as f32 * 2.0 - 1.0) * w;
            let (wx, wz) = f.warp(x, z);
            at.push([x, z, f.crest(wx, wz), f.lace_net(wx, wz)]);
        }
    }
    for j in 0..ds.len() - 1 {
        for i in 0..n {
            let cs = [
                j * row + i,
                j * row + i + 1,
                (j + 1) * row + i + 1,
                (j + 1) * row + i,
            ]
            .map(|q| at[q]);
            // The crest line, two side strands braided along it, the lace.
            for (which, lvl, kind) in [
                (2usize, 0.0, Kind::Crest),
                (2, -0.045, Kind::Side),
                (2, 0.045, Kind::Side),
                (3, 0.0, Kind::Lace),
            ] {
                for (a, b) in zero_lines(&cs, which, lvl) {
                    strand(f, tones, a, b, kind);
                }
            }
        }
    }
}

/// Which line a strand is part of.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Crest,
    Side,
    Lace,
}

/// Where a field's line at `lvl` crosses one grid cell (its corners `cs`,
/// the field in slot `which`): marching squares, one or two segments.
fn zero_lines(cs: &[[f32; 4]; 4], which: usize, lvl: f32) -> Vec<([f32; 2], [f32; 2])> {
    let v = cs.map(|c| c[which] - lvl);
    let on = v.map(|x| x > 0.0);
    let mut cross: Vec<[f32; 2]> = Vec::with_capacity(4);
    for e in 0..4 {
        let (p, q) = (e, (e + 1) % 4);
        if on[p] != on[q] {
            let t = v[p] / (v[p] - v[q]);
            cross.push([
                cs[p][0] + (cs[q][0] - cs[p][0]) * t,
                cs[p][1] + (cs[q][1] - cs[p][1]) * t,
            ]);
        }
    }
    match cross.len() {
        2 => vec![(cross[0], cross[1])],
        4 => vec![(cross[0], cross[1]), (cross[2], cross[3])],
        _ => Vec::new(),
    }
}

/// One piece of a crest line or of the lace, from `a` to `b`.
fn strand(f: &Field, tones: &mut Tones, a: [f32; 2], b: [f32; 2], kind: Kind) {
    let s = f.seed;
    let (x, z) = (0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]));
    let d = f.back(z);
    if x.abs() > 0.97 * f.spread(d) {
        return;
    }
    let (wx, wz) = f.warp(x, z);
    let grow = smoothstep(2.8, 4.4, d);
    let fade = 1.0 - smoothstep(f.reach - 14.0, f.reach, d);
    let (w, dens) = if kind == Kind::Lace {
        // The lace only close to a crest line.
        let near = 1.0 - smoothstep(0.1, 0.3, f.crest(wx, wz).abs());
        let gap = (0.16 - 0.005 * d) - fbm(wx * 0.4, wz * 0.75, s ^ 0x53, 2);
        let on = smoothstep(0.0, 0.1, gap);
        let w = (1.6 + 2.4 * fbm(wx * 0.6, wz * 1.0, s ^ 0x52, 2).max(0.0))
            * near
            * on
            * (1.0 - smoothstep(14.0, 28.0, d));
        (w, (0.5 - 0.15 * smoothstep(6.0, 20.0, d)) * fade)
    } else {
        let clump = smoothstep(0.05, 0.45, fbm(wx * 0.35, wz * 0.7, s ^ 0x44, 3))
            * (1.0 - smoothstep(12.0, 30.0, d));
        let side = kind == Kind::Side;
        let gap = f.crest_gap(wx, wz, d)
            - if side {
                0.12 + 0.25 * fbm(wx * 0.3, wz * 0.6, s ^ 0x45, 2)
            } else {
                0.0
            };
        let on = smoothstep(0.0, 0.12, gap);
        let w = (2.6 + 5.0 * clump)
            * (1.0 - 0.4 * smoothstep(16.0, 45.0, d))
            * on
            * if side { 0.55 } else { 1.0 };
        (
            w,
            (0.6 + 0.4 * clump)
                * (1.0 - 0.45 * smoothstep(8.0, 40.0, d))
                * fade
                * (0.6 + 0.4 * on)
                * if side { 0.8 } else { 1.0 },
        )
    };
    let w = w * grow * f.lace;
    if w < 0.8 {
        return;
    }
    let lift = 0.0015 + 0.00025 * d;
    if w > 3.5 && dens >= LEVELS[2] {
        // A wide clump: a greyer, frayed film with a whiter core.
        if let Some(t) = Tones::tone_of(dens * 0.5) {
            tones.ribbon(t, a, b, w, lift, s);
        }
        if let Some(t) = Tones::tone_of(dens) {
            tones.ribbon(t, a, b, w * 0.55, lift + 0.0008 + 0.0001 * d, s);
        }
    } else if let Some(t) = Tones::tone_of(dens * 0.85) {
        tones.ribbon(t, a, b, w, lift, s);
    }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The asset: the water sheet and the foam on it in its tones.
pub fn make(v: &Values, seed: u32) -> Output {
    let f = Field::new(v, seed);
    let k = v.density().max(0.05).sqrt();
    let (foam, water) = (v.color("color"), v.color("water"));
    let mut tones = Tones::new(f.half);
    let mut holes = geo::MeshBuilder::new();
    if f.fresh > 0.0 {
        let end = (3.4 * 1.6 * f.fresh + 1.0).min(f.reach);
        tones.grid(
            &f,
            &rows(1.1, end, k),
            ((PATCH_COLUMNS * k).round() as usize).max(16),
            &|x, z| f.at(x, z),
            (0.0, 0.0),
        );
        for b in [&f.medium, &f.small] {
            b.discs(
                &f,
                &|x, z| f.at(x, z)[0],
                true,
                &mut holes,
                &mut tones.builders[0],
            );
        }
    }
    if f.lace > 0.0 && BAND_START < f.reach {
        // The lace bands: rows about 3.5 pixels apart, just over the patch
        // where they cross it.
        let mut ds = vec![BAND_START];
        while let Some(&d) = ds.last().filter(|&&d| d < BAND_END.min(f.reach)) {
            ds.push((d + (3.5 * px(d).1 / k).max(0.005)).min(BAND_END.min(f.reach)));
        }
        tones.grid(
            &f,
            &ds,
            ((200.0 * k).round() as usize).max(16),
            &|x, z| f.band(x, z),
            (0.0003, 0.0001),
        );
        f.lace_holes.discs(
            &f,
            &|x, z| f.band(x, z)[0],
            false,
            &mut holes,
            &mut tones.builders[0],
        );
    }
    strands(&f, k, &mut tones);
    let mut sheet = sea(f.half, v.density(), seed);
    geo::merge(&mut sheet, &holes.finish());
    let mut parts = vec![Part::new(sheet, water).material("glass")];
    for (tone, b) in tones.builders.into_iter().enumerate() {
        let m = b.finish();
        if !m.indices.is_empty() {
            parts.push(Part::new(m, mix(water, foam, TONES[tone])).material(MATERIALS[tone]));
        }
    }
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        Values::defaults(&PARAMS)
    }

    fn tris(o: &Output) -> usize {
        o.meshes().iter().map(|m| m.indices.len() / 3).sum()
    }

    /// Within the 100,000-triangle budget at High, lighter at Low, the same
    /// every run, the water and every tone of foam there.
    #[test]
    fn foam_builds_light_and_repeatable() {
        let high = make(&values().with_density(1.0), 3);
        let low = make(
            &values().with_density(evani_procedural::detail::Density::for_tier("low")),
            3,
        );
        let (h, l) = (tris(&high), tris(&low));
        let Output::Parts(parts) = &high else {
            panic!("parts")
        };
        let each: Vec<usize> = parts.iter().map(|p| p.mesh.indices.len() / 3).collect();
        println!("wave foam: {h} triangles at High, {l} at Low; per part {each:?}");
        assert_eq!(
            parts.len(),
            1 + TONE_COUNT,
            "the water and the tones of foam"
        );
        assert!(high.is_valid());
        assert!(h < 100_000, "{h} triangles at High");
        assert!(l < h, "{l} at Low, {h} at High");
        assert_eq!(h, tris(&make(&values().with_density(1.0), 3)));
    }

    /// The foam is a film: no part of it stands more than a few millimetres
    /// to a few centimetres (far back) off the water's surface.
    #[test]
    fn foam_lies_in_the_surface() {
        let Output::Parts(parts) = make(&values().with_density(0.5), 5) else {
            panic!("parts")
        };
        for p in &parts[1..] {
            for v in &p.mesh.vertices {
                let lift = v[1] - surface(v[0], v[2], 5);
                assert!((-1e-4..0.02).contains(&lift), "{v:?}: {lift}");
            }
        }
    }

    /// Most foam at the front (the fresh patch), much less in the lace and
    /// the streaks (on the ground: far back a hairline is wide there, as it
    /// is a pixel or two high on screen); none past the reach.
    #[test]
    fn foam_thins_with_distance() {
        let o = make(&values().with_density(1.0), 3);
        let Output::Parts(parts) = &o else {
            panic!("parts")
        };
        let half = SIZE * 0.5;
        // The share of the fan's area covered by foam between d0 and d1 back.
        let share = |d0: f32, d1: f32| {
            let mut area = 0.0f32;
            for p in &parts[1..] {
                for t in p.mesh.indices.chunks(3) {
                    let v = [0, 1, 2].map(|k| p.mesh.vertices[t[k] as usize]);
                    let d = half - (v[0][2] + v[1][2] + v[2][2]) / 3.0;
                    if d >= d0 && d < d1 {
                        area += 0.5
                            * ((v[1][0] - v[0][0]) * (v[2][2] - v[0][2])
                                - (v[2][0] - v[0][0]) * (v[1][2] - v[0][2]))
                                .abs();
                    }
                }
            }
            let fan = (d1 - d0) * 2.0 * (0.65 + 0.62 * 0.5 * (d0 + d1)).min(half);
            area / fan
        };
        let (fresh, lace, far, gone) = (
            share(1.6, 3.0),
            share(6.0, 14.0),
            share(25.0, 45.0),
            share(50.5, 58.0),
        );
        println!("foam share: fresh {fresh}, lace {lace}, far {far}, past the reach {gone}");
        assert!(fresh > 0.4, "fresh {fresh}");
        assert!(lace < fresh * 0.5 && lace > 0.005, "lace {lace}");
        assert!(far < fresh * 0.5 && far > 0.001, "far {far}");
        assert!(gone == 0.0, "past the reach {gone}");
    }
}
