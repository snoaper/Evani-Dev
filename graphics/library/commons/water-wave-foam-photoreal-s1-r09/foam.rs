//! Wave foam (`water-wave-foam`, Evani.commons column 143, photoreal): the
//! foam a broken wave leaves on the sea, lying on plain, dark, nearly flat
//! water. Along the front of the plot a dense band of fresh foam, a net of
//! foam walls round packed, rounded cells (holes) of every size, the thicker
//! walls full of small bubbles, mottled white and grey in small puffs. From
//! about two and a half metres back it breaks up, ragged, in tongues and
//! bays, into an irregular lace along curving wave crests, greying with
//! distance and gone by about 10 m; further back only faint, thin, broken
//! grey lines are left along the crests, fading out at `reach`.
//!
//! The foam is a film in the water's own surface, no thicker than a sheet of
//! paper: no walls standing up, no slab. Its sheet is cut out of a
//! thickness field by marching triangles into nine close tones, from a
//! grey, see-through film up to a thick, white core, its edges thinning out
//! over their last 3 to 11 cm into a grey film, its back edge frayed into
//! tendrils and loose flecks; in the thick foam the tones follow curving
//! clusters of bubbles (whiter walls, greyer middles), never big flat grey
//! blotches. Every tone is painted on the GPU with froth ([`froth`]: the
//! catalogue's porous stone recipe in the tone's own colour): countless
//! pits a few millimetres to a centimetre across and a fine grain of domes
//! catching the overcast light, fading by themselves to their average a few
//! metres back. Its normals follow a gentle, lumpy
//! relief of bubble clusters a few centimetres across, so the scene's light
//! shades soft highlights and grey hollows, its closed bubbles are little
//! domes, and wet glints catch the light here and there. Its outlines and tone edges are placed where its fields really
//! cross each grid edge (not where a straight line between the grid's
//! nodes would), so they follow smooth curves with no stair steps, and its
//! edges are ragged at every scale, never long and even. Behind it, from
//! about two and a quarter metres back, a lace lies in streaks and arcs
//! along the wave crests: threads of foam along the curving walls of cells
//! about 18 cm across, a pixel to six wide, thicker along the streaks and
//! close behind the dense foam, a few walls gone (cells run together), each
//! thread over a fainter, wider film it fades into the water through, and in
//! the streaks' fullest parts a finer net of cells a third the size inside
//! them; every cell of it a closed loop, keeping clear of the patch's own
//! foam; one layer, never water over foam. The patch's holes are drawn
//! over the sheet, always wholly inside it (at its edge they shrink): each
//! the Voronoi cell of a jittered grid inset by half a wall's width (never
//! under about three pixels), rounded into a smooth blob
//! and gently bent, so the foam left between them is a net of walls, thin
//! or thick; in thick foam a cell splits into smaller round ones, in thin
//! foam two cells run into one big gap. A hole's rim (1.5 to 4 cm) thins
//! down into it in one to three narrow rings, each a little darker, their
//! normals tipping
//! further into the hole towards their inner edge (the light shades them
//! darker towards the water, so the steps blend into a ramp), round the
//! water (a touch milky, as in a photo of fresh foam) or, now and then,
//! round a thin grey film over the hole. Further back the crest lines are
//! short, broken dashes, and all over the far water many faint, wavy,
//! broken lines of old foam, fainter towards `reach`.
//!
//! The grid follows the view the foam is laid out for (a player standing
//! just in front of its front edge, eye 1.6 m over the water, looking back
//! over it): its columns fan out with distance and its rows are about the
//! same height on screen near and much finer far back, where the hairlines
//! are a pixel or two high. Triangles are only made where there is foam.
//!
//! The water is a sheet with a low swell and two short wave trains across it
//! (a few centimetres), only the foam's staging. The front of the plot is +z
//! (the plot's `size` square is centred on the origin).
//!
//! Written fresh for Evani.Dev (marching triangles, jittered-grid cells,
//! Voronoi insets, smooth minimums, Fourier smoothing and bubble packing
//! are standard techniques); nothing copied.

use std::collections::HashMap;

use evani_procedural::{Output, ParamSpec as P, Part, Values, geo, noise, surface::Surface};

/// Fresh foam (linear): a soft, neutral white, as wet foam under an
/// overcast sky is.
pub const FOAM: [f32; 3] = [0.47, 0.468, 0.474];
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
        "Depth of the fresh, bubbly foam patch along the front (1: it breaks up 3 to 5 m back; 0: none)",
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
/// tone starts (under the first: open water). Nine close steps, so the foam
/// goes from a see-through grey film to thick white in a smooth ramp
/// rather than a few flat fills.
const LEVELS: [f32; TONE_COUNT] = [0.04, 0.12, 0.21, 0.31, 0.42, 0.53, 0.64, 0.75, 0.86];
/// Each tone's share of the foam colour over the water's: brightness rises
/// smoothly with the thickness, from a grey film the water shows through
/// to thick white foam.
const TONES: [f32; TONE_COUNT] = [0.17, 0.27, 0.37, 0.47, 0.57, 0.67, 0.77, 0.87, 0.96];
const TONE_COUNT: usize = 9;
/// The fresh patch's holes' water: this share of the foam colour over the
/// water's.
const POOL: f32 = 0.045;
/// The wet glints' share of the foam colour over the water's: brighter
/// than the whitest foam, as light caught on a wet bubble is.
const GLINT: f32 = 1.5;
/// How strongly each tone's surface is domed by its bubbles (the tilt of
/// its normals, so the scene's light shades the relief): none in the thin
/// film, most in the thick foam.
const RELIEF: [f32; TONE_COUNT] = [0.0, 0.2, 0.4, 0.6, 0.75, 0.9, 1.0, 1.1, 1.15];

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

/// A triangle of `b` facing up (counter-clockwise from above), whichever
/// way its corners (`v`, at `p`: x and z) came.
fn up(b: &mut geo::MeshBuilder, v: [u32; 3], p: [[f32; 2]; 3]) {
    let e = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
    let g = [p[2][0] - p[0][0], p[2][1] - p[0][1]];
    if e[1] * g[0] - e[0] * g[1] >= 0.0 {
        b.tri(v[0], v[1], v[2]);
    } else {
        b.tri(v[0], v[2], v[1]);
    }
}

/// The part of convex `poly` where (v - p) . n is at most `off`.
fn clip_half(poly: &[[f32; 2]], p: [f32; 2], n: [f32; 2], off: f32) -> Vec<[f32; 2]> {
    let f = |v: [f32; 2]| (v[0] - p[0]) * n[0] + (v[1] - p[1]) * n[1] - off;
    let mut out = Vec::with_capacity(poly.len() + 1);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (fa, fb) = (f(a), f(b));
        if fa <= 0.0 {
            out.push(a);
        }
        if (fa <= 0.0) != (fb <= 0.0) {
            let t = fa / (fa - fb);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}

/// A net of foam cells: cell centres on a jittered grid about `cell` m
/// apart; each cell's hole is its Voronoi cell inset from each of its walls
/// by half the wall's width, so what is left between the holes is a net of
/// foam walls. `bend` (m) and `freq` (per m): the gentle warp every hole's
/// outline is bent by, the same for neighbours, so the walls between them
/// keep their width.
struct Cells {
    cell: f32,
    seed: u32,
    bend: f32,
    freq: f32,
}

impl Cells {
    fn site(&self, a: i32, b: i32) -> [f32; 2] {
        [
            (a as f32 + 0.08 + 0.84 * noise::hash2(a, b, self.seed)) * self.cell,
            (b as f32 + 0.08 + 0.84 * noise::hash2(a, b, self.seed ^ 0x5bd1_e995)) * self.cell,
        ]
    }

    /// The warp at (x, z) (m).
    fn bent(&self, x: f32, z: f32) -> [f32; 2] {
        let (fx, fz) = (x * self.freq, z * self.freq);
        [
            self.bend * fbm(fx, fz, self.seed ^ 0x0b3e, 2),
            self.bend * fbm(fx + 9.3, fz, self.seed ^ 0x0b3f, 2),
        ]
    }

    /// At (x, z), before the warp: which cell it is in, the cell next to it
    /// across the nearest wall, and half the gap between the distances to
    /// their two centres (m), about its distance to the wall between them.
    fn wall(&self, x: f32, z: f32) -> ((i32, i32), (i32, i32), f32) {
        let (ci, cj) = (
            (x / self.cell).floor() as i32,
            (z / self.cell).floor() as i32,
        );
        let (mut d1, mut d2, mut id, mut id2) = (f32::MAX, f32::MAX, (ci, cj), (ci, cj));
        for b in cj - 1..=cj + 1 {
            for a in ci - 1..=ci + 1 {
                let p = self.site(a, b);
                let l = ((p[0] - x).powi(2) + (p[1] - z).powi(2)).sqrt();
                if l < d1 {
                    d2 = d1;
                    id2 = id;
                    d1 = l;
                    id = (a, b);
                } else if l < d2 {
                    d2 = l;
                    id2 = (a, b);
                }
            }
        }
        (id, id2, 0.5 * (d2 - d1))
    }

    /// Cell (a, b)'s hole: its Voronoi cell inset `w` m from each wall
    /// (none towards `gone`, a cell it has run into: a big gap); empty when
    /// nothing is left.
    fn hole(&self, a: i32, b: i32, w: f32, gone: Option<(i32, i32)>) -> Vec<[f32; 2]> {
        let p = self.site(a, b);
        let r = 3.5 * self.cell;
        let mut poly = vec![
            [p[0] - r, p[1] + r],
            [p[0] + r, p[1] + r],
            [p[0] + r, p[1] - r],
            [p[0] - r, p[1] - r],
        ];
        for db in -2..=2 {
            for da in -2..=2 {
                if (da, db) == (0, 0) || gone == Some((a + da, b + db)) {
                    continue;
                }
                let q = self.site(a + da, b + db);
                let (nx, nz) = (q[0] - p[0], q[1] - p[1]);
                let l = (nx * nx + nz * nz).sqrt().max(1e-6);
                let off = 0.5 * l - w;
                if off <= 0.0 {
                    return Vec::new();
                }
                poly = clip_half(&poly, p, [nx / l, nz / l], off);
                if poly.len() < 3 {
                    return Vec::new();
                }
            }
        }
        poly
    }

    /// A hole's outline: `poly` rounded like a bubble ([`rounded`], about a
    /// corner every `px` m round it, `round` soft) and bent by the warp,
    /// with its middle and mean radius (m).
    fn shape(&self, poly: &[[f32; 2]], px: f32, round: f32) -> (Vec<[f32; 2]>, [f32; 2], f32) {
        let out: Vec<[f32; 2]> = rounded(poly, px, round)
            .into_iter()
            .map(|v| {
                let w = self.bent(v[0], v[1]);
                [v[0] + w[0], v[1] + w[1]]
            })
            .collect();
        let n = out.len() as f32;
        let c = out
            .iter()
            .fold([0.0f32; 2], |a, v| [a[0] + v[0] / n, a[1] + v[1] / n]);
        let r = out
            .iter()
            .map(|v| ((v[0] - c[0]).powi(2) + (v[1] - c[1]).powi(2)).sqrt())
            .sum::<f32>()
            / n;
        (out, c, r)
    }
}

/// Convex `poly` rounded like a bubble (a smooth Voronoi cell): in each
/// direction from its middle, the soft minimum of the distances to its
/// edges' lines, so its corners round off into a smooth, rounded outline
/// that keeps its stretch and stays inside `poly` (`round`: how soft, 0.45
/// a rounded cell, about 1 nearly a circle); a corner about every `step` m
/// round it (8 to 24).
fn rounded(poly: &[[f32; 2]], step: f32, round: f32) -> Vec<[f32; 2]> {
    let m = poly.len();
    let c = poly.iter().fold([0.0f32; 2], |a, v| {
        [a[0] + v[0] / m as f32, a[1] + v[1] / m as f32]
    });
    // Each edge's line: its outward normal and its distance from the middle.
    let edges: Vec<([f32; 2], f32)> = (0..m)
        .filter_map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % m]);
            let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
            let l = (ex * ex + ez * ez).sqrt();
            if l < 1e-6 {
                return None;
            }
            let n = [ez / l, -ex / l];
            let off = (a[0] - c[0]) * n[0] + (a[1] - c[1]) * n[1];
            Some(if off < 0.0 {
                ([-n[0], -n[1]], -off)
            } else {
                (n, off)
            })
        })
        .collect();
    let rin = edges.iter().map(|e| e.1).fold(f32::MAX, f32::min);
    if edges.len() < 3 || rin <= 1e-5 {
        return poly.to_vec();
    }
    let k = round * rin;
    let n = ((std::f32::consts::TAU * rin * 1.15 / step.max(1e-5)).round() as usize).clamp(8, 24);
    let dirs: Vec<[f32; 2]> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [a.cos(), a.sin()]
        })
        .collect();
    let r: Vec<f32> = dirs
        .iter()
        .map(|u| {
            let sum: f32 = edges
                .iter()
                .filter_map(|(nn, off)| {
                    let cu = u[0] * nn[0] + u[1] * nn[1];
                    (cu > 1e-4).then(|| (-(off / cu - rin) / k).exp())
                })
                .sum();
            (rin - k * sum.max(1e-12).ln()).max(0.0)
        })
        .collect();
    // Only its broad shape kept (its mean and first three waves round it),
    // so even a long cell's straight sides bow into a rounded blob; shrunk
    // just enough to stay inside the cell, so no wall gets thinner.
    let waves: Vec<(f32, f32)> = (1..=3)
        .map(|h| {
            dirs.iter()
                .zip(&r)
                .fold((0.0f32, 0.0f32), |(a, b), (u, &ri)| {
                    let t = h as f32 * u[1].atan2(u[0]);
                    (
                        a + 2.0 * ri * t.cos() / n as f32,
                        b + 2.0 * ri * t.sin() / n as f32,
                    )
                })
        })
        .collect();
    let mean = r.iter().sum::<f32>() / n as f32;
    let smooth: Vec<f32> = dirs
        .iter()
        .map(|u| {
            let a = u[1].atan2(u[0]);
            let w = waves.iter().enumerate().fold(0.0f32, |s, (h, (ca, sa))| {
                let t = (h + 1) as f32 * a;
                s + ca * t.cos() + sa * t.sin()
            });
            (mean + w).max(1e-5)
        })
        .collect();
    let fit = r
        .iter()
        .zip(&smooth)
        .map(|(ri, si)| ri / si)
        .fold(1.0f32, f32::min);
    dirs.iter()
        .zip(&smooth)
        .map(|(u, si)| {
            let r = si * fit;
            [c[0] + r * u[0], c[1] + r * u[1]]
        })
        .collect()
}

/// Whether cell (a, b) of `net` runs into the cell on its +x side, the wall
/// between them gone (a big gap); `want` gives the chance at a cell's
/// centre. A cell run into from its -x side never runs on itself, so a gap
/// is at most two cells.
fn merges(net: &Cells, a: i32, b: i32, want: &dyn Fn([f32; 2]) -> f32) -> bool {
    let wants = |a: i32| noise::hash2(a, b, net.seed ^ 0x4d3a) < want(net.site(a, b));
    wants(a) && !wants(a - 1)
}

/// Hole `poly` (convex) split into `m` smaller holes round points jittered
/// about its middle, `w` m of foam wall between them: the finer cells of
/// thick foam, of uneven sizes.
fn split(poly: &[[f32; 2]], m: usize, w: f32, seed: u32, key: (i32, i32)) -> Vec<Vec<[f32; 2]>> {
    let n = poly.len() as f32;
    let c = poly
        .iter()
        .fold([0.0f32; 2], |s, v| [s[0] + v[0] / n, s[1] + v[1] / n]);
    let r = poly
        .iter()
        .map(|v| ((v[0] - c[0]).powi(2) + (v[1] - c[1]).powi(2)).sqrt())
        .fold(f32::MAX, f32::min);
    let turn = noise::hash2(key.0, key.1, seed ^ 0x2f) * std::f32::consts::TAU;
    let sites: Vec<[f32; 2]> = (0..m)
        .map(|i| {
            let a = turn
                + std::f32::consts::TAU
                    * (i as f32 + 0.3 * noise::hash2(key.0, key.1 + 13 * i as i32, seed ^ 0x31))
                    / m as f32;
            let rr = r * (0.4 + 0.45 * noise::hash2(key.0 + 7 * i as i32, key.1, seed ^ 0x30));
            [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
        })
        .collect();
    sites
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let mut q = poly.to_vec();
            for (j, t) in sites.iter().enumerate() {
                if i == j {
                    continue;
                }
                let (nx, nz) = (t[0] - s[0], t[1] - s[1]);
                let l = (nx * nx + nz * nz).sqrt().max(1e-6);
                q = clip_half(&q, *s, [nx / l, nz / l], 0.5 * l - w);
                if q.len() < 3 {
                    return None;
                }
            }
            Some(q)
        })
        .collect()
}

/// The sheet's normal at (x, z), tipped by `tip` towards (tx, tz): a rim
/// sloping down into a hole.
fn tipped(x: f32, z: f32, to: [f32; 2], tip: f32, seed: u32) -> [f32; 3] {
    let n = normal(x, z, seed);
    let (dx, dz) = (to[0] - x, to[1] - z);
    let l = (dx * dx + dz * dz).sqrt().max(1e-6);
    let v = [n[0] + tip * dx / l, n[1], n[2] + tip * dz / l];
    geo::normalize(v)
}

/// One ring of a hole's rim in `b`: from `outer` in to `inner`, its normals
/// tipped `tips` (outer, inner) towards `mid`, so it slopes down into the
/// hole and the scene's light shades it.
fn ring(
    b: &mut geo::MeshBuilder,
    (outer, inner): (&[[f32; 2]], &[[f32; 2]]),
    mid: [f32; 2],
    tips: (f32, f32),
    lift: f32,
    seed: u32,
) {
    let n = outer.len();
    let at = |v: [f32; 2]| [v[0], surface(v[0], v[1], seed) + lift, v[1]];
    let vo: Vec<u32> = outer
        .iter()
        .map(|&v| b.vertex(at(v), tipped(v[0], v[1], mid, tips.0, seed)))
        .collect();
    let vi: Vec<u32> = inner
        .iter()
        .map(|&v| b.vertex(at(v), tipped(v[0], v[1], mid, tips.1, seed)))
        .collect();
    for k in 0..n {
        let k1 = (k + 1) % n;
        up(b, [vo[k], vo[k1], vi[k1]], [outer[k], outer[k1], inner[k1]]);
        up(b, [vo[k], vi[k1], vi[k]], [outer[k], inner[k1], inner[k]]);
    }
}

/// Draws one hole, `outline` round its `middle`, `lift` m over the water.
/// Its rim (`rim`: its share of the way in) thins down into it in a ring
/// per tone of `rims` (outer to inner, each lighter than the last), each
/// ring's normals tipping further into the hole towards its inner edge, so
/// the light darkens it as the next, thinner tone starts: the foam fades
/// into the hole in a smooth ramp rather than steps; then its middle: open
/// water into `water`, or a thin grey film (`film`, tone 0) the water shows
/// through. The rim is wider on the hole's far side (its far wall, seen
/// sloping down into it) than on its near side. With no rim tones the whole
/// hole is its middle.
#[allow(clippy::too_many_arguments)]
fn draw_hole(
    tones: &mut Tones,
    water: &mut geo::MeshBuilder,
    (outline, middle): (&[[f32; 2]], [f32; 2]),
    rim: f32,
    rims: &[usize],
    film: bool,
    lift: f32,
    seed: u32,
) {
    let n = outline.len();
    if n < 3 {
        return;
    }
    let at = |v: [f32; 2]| [v[0], surface(v[0], v[1], seed) + lift, v[1]];
    let (inner, mid) = match rims.len() {
        0 => (outline.to_vec(), middle),
        count => {
            let r = outline
                .iter()
                .map(|v| ((v[0] - middle[0]).powi(2) + (v[1] - middle[1]).powi(2)).sqrt())
                .fold(f32::MAX, f32::min);
            let mid = [middle[0], middle[1] + 0.4 * rim * r];
            // The rings' inner edges, frayed: each wavers round the hole by
            // its own two slow waves.
            let h = |k: u32| {
                noise::hash2(
                    (middle[0] * 977.0) as i32,
                    (middle[1] * 977.0) as i32,
                    seed ^ k,
                )
            };
            let (p1, p2) = (
                h(0x71) * std::f32::consts::TAU,
                h(0x72) * std::f32::consts::TAU,
            );
            let (m1, m2) = (2.0 + (h(0x73) * 3.0).floor(), 5.0 + (h(0x74) * 4.0).floor());
            let edge = |share: f32, fray: f32| -> Vec<[f32; 2]> {
                outline
                    .iter()
                    .map(|v| {
                        let a = (v[1] - middle[1]).atan2(v[0] - middle[0]);
                        let f = share
                            * (1.0
                                + fray * (0.6 * (m1 * a + p1).sin() + 0.4 * (m2 * a + p2).sin()));
                        let f = f.clamp(0.0, 0.92);
                        [
                            mid[0] + (v[0] - middle[0]) * (1.0 - f),
                            mid[1] + (v[1] - middle[1]) * (1.0 - f),
                        ]
                    })
                    .collect()
            };
            // Ring i reaches (i + 1) / count of the rim in, its edge frayed
            // more the further in it is.
            let mut outer = outline.to_vec();
            for (i, &tone) in rims.iter().enumerate() {
                let share = (i + 1) as f32 / count as f32;
                let inner = edge(rim * share, 0.05 + 0.1 * share);
                let last = i + 1 == count;
                ring(
                    &mut tones.builders[tone],
                    (&outer, &inner),
                    mid,
                    if last { (0.12, 0.45) } else { (0.06, 0.25) },
                    lift,
                    seed,
                );
                outer = inner;
            }
            (outer, mid)
        }
    };
    let b = if film { &mut tones.builders[0] } else { water };
    let c = b.vertex(at(mid), normal(mid[0], mid[1], seed));
    let vs: Vec<u32> = inner
        .iter()
        .map(|&v| b.vertex(at(v), normal(v[0], v[1], seed)))
        .collect();
    for k in 0..n {
        let k1 = (k + 1) % n;
        up(b, [c, vs[k], vs[k1]], [mid, inner[k], inner[k1]]);
    }
}

/// Small round bubbles of one size in the foam's walls: a bubble about
/// every `cell` m (on a jittered grid), each as wide as a share of the way
/// to its nearest neighbour and keeping a bridge's width from the holes and
/// the bigger bubbles. Some are covered by a thin film of foam (grey).
struct Bubbles {
    cell: f32,
    i0: i32,
    j0: i32,
    ni: i32,
    nj: i32,
    /// Per grid cell: x, z, radius (0: no bubble), film (1: a film-covered
    /// one, 0: an open one), and the turn of its wobble (cos, sin).
    pts: Vec<[f32; 6]>,
}

impl Bubbles {
    /// Over x in `[-xh, xh]` and z in `[z0, z1]`. `fill(x, z, hash)` says
    /// whether a bubble is there, how far to its nearest neighbour it
    /// reaches and how wide a bridge it leaves; `room` is the distance to
    /// the edges of what is already there (holes, bigger bubbles), which it
    /// keeps out of. A bubble with no room is left out.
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
        // Each bubble reaches its share of the way to its nearest
        // neighbour, and keeps a bridge's width from what is there.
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
                r[k] = if rr < 0.15 * cell { 0.0 } else { rr };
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

    /// At (x, z): the distance (m) outside the nearest bubble (negative
    /// inside one).
    fn at(&self, x: f32, z: f32) -> f32 {
        let (ci, cj) = (
            (x / self.cell).floor() as i32 - self.i0,
            (z / self.cell).floor() as i32 - self.j0,
        );
        let mut out = 1.0f32;
        for j in cj - 1..=cj + 1 {
            for i in ci - 1..=ci + 1 {
                if i < 0 || j < 0 || i >= self.ni || j >= self.nj {
                    continue;
                }
                let p = self.pts[(j * self.ni + i) as usize];
                if p[2] > 0.0 {
                    out = out.min(((x - p[0]).powi(2) + (z - p[1]).powi(2)).sqrt() - p[2] * 1.12);
                }
            }
        }
        out
    }

    /// Every bubble lying just over the foam, its outline following its
    /// wobble, a segment every few screen pixels: an open one a flat disc in
    /// the water's own colour into `open`, its edge sloping into it; a
    /// closed one (film-covered) a dome of foam a tone lighter than the foam
    /// round it, its normals tipping out towards its foot, so the light
    /// gives it a soft highlight on top and a shaded side.
    fn discs(&self, f: &Field, open: &mut geo::MeshBuilder, tones: &mut Tones) {
        for p in &self.pts {
            let r = p[2];
            if r <= 0.0 {
                continue;
            }
            let (x, z) = (p[0], p[1]);
            let d = f.back(z);
            if x.abs() > f.spread(d) {
                continue;
            }
            let lift = 0.0009 + 0.0002 * d;
            let n = ((std::f32::consts::TAU * r / (px(d).0 * 4.0)).round() as usize).clamp(5, 12);
            let dome = p[3] > 0.0;
            let b = if dome {
                let t = f.at(x, z)[2];
                &mut tones.builders[Tones::tone_of(t).map_or(1, |k| (k + 1).min(TONE_COUNT - 1))]
            } else {
                &mut *open
            };
            let ring: Vec<u32> = (0..n)
                .map(|k| {
                    let a = k as f32 / n as f32 * std::f32::consts::TAU;
                    let (ca, sa) = (a.cos(), a.sin());
                    let rr = r * wobble(ca, sa, p[4], p[5]);
                    let (vx, vz) = (x + rr * ca, z + rr * sa);
                    b.vertex(
                        [vx, surface(vx, vz, f.seed) + lift, vz],
                        tipped(vx, vz, [x, z], if dome { -1.4 } else { 0.3 }, f.seed),
                    )
                })
                .collect();
            // The angle runs from +x towards +z: clockwise seen from above,
            // so each triangle goes first, next, this (a bubble is convex).
            if dome {
                let c = b.vertex(
                    [x, surface(x, z, f.seed) + lift + 0.0002, z],
                    normal(x, z, f.seed),
                );
                for k in 0..n {
                    b.tri(c, ring[(k + 1) % n], ring[k]);
                }
            } else {
                for k in 1..n - 1 {
                    b.tri(ring[0], ring[k + 1], ring[k]);
                }
            }
        }
    }
}

/// A bubble's outline at the direction (c, s) from its centre, turned by its
/// own (tc, ts): a little lumpy, about ten percent either way.
fn wobble(c: f32, s: f32, tc: f32, ts: f32) -> f32 {
    let (c, s) = (c * tc - s * ts, s * tc + c * ts);
    1.0 + 0.07 * (3.0 * s - 4.0 * s * s * s) + 0.05 * (2.0 * c * c - 1.0)
}

/// The fresh patch at (x, z), `d` m back: about the distance (m) in from its
/// edge (negative over open water), and how full of foam it is there (0 at
/// its edge, about 1 deep in it). A dense band along the front, thinning
/// out, ragged, from about 1.2 + 0.7 `fresh` m back to 1.2 + 1.7 `fresh` m,
/// gone by about 3.4 m (the lace web lies behind it).
fn patch(x: f32, z: f32, d: f32, fresh: f32, seed: u32) -> (f32, f32) {
    let s = seed;
    let n = 0.8 * fbm(x * 0.32, z * 1.2, s ^ 0x61, 3) + 0.5 * fbm(x * 1.2, z * 2.2, s ^ 0x62, 2);
    // Its depth bent by noises at four scales, so its back edge is ragged
    // everywhere, in tongues and bays a metre or so across, smaller frills
    // on them and fingers of a few centimetres on those: nowhere a long,
    // even line.
    let de = d
        + 0.45 * fbm(x * 0.7, z * 0.5, s ^ 0x63, 2)
        + 0.32 * fbm(x * 2.2, z * 1.6, s ^ 0x60, 2)
        + 0.09 * fbm(x * 6.5, z * 4.5, s ^ 0x5f, 2)
        + 0.04 * fbm(x * 17.0, z * 12.0, s ^ 0x5e, 1)
        // Tendrils and loose flecks where it breaks up (its back edge only:
        // the dense band along the front stays whole).
        + smoothstep(1.6, 2.4, d)
            * (0.06 * fbm(x * 9.0, z * 5.5, s ^ 0x5d, 2) + 0.03 * fbm(x * 26.0, z * 18.0, s ^ 0x5c, 1));
    let fade = smoothstep(1.1 + 0.6 * fresh, 1.1 + 1.6 * fresh, de);
    // Along the front a dense band of foam right across, its open gaps
    // further back.
    let full = n + 0.68 - 1.35 * fade + 0.6 * (1.0 - smoothstep(1.9, 2.6, de))
        - 0.9 * smoothstep(2.6, 3.2, de);
    (0.8 * full, full)
}

/// Half a wall's width (m) in the fresh patch where it is `full` (`h`: the
/// cell's own hash): deep in it walls of every width, some thick (full of
/// small bubbles); at its margins only thin threads of lace.
fn wall_w(full: f32, h: f32) -> f32 {
    let thin = 0.002 + 0.007 * h;
    let thick = 0.003 + 0.007 * h + 0.028 * h * h * h;
    thin + (thick - thin) * smoothstep(-0.05, 0.55, full)
}

/// The chance that a cell of the fresh patch's net, centred at `p`, runs
/// into its neighbour (a big gap): more where its foam is thin (as it
/// breaks up into lace round big pools) and never in the dense band along
/// the front.
fn gap_want(p: [f32; 2], half: f32, fresh: f32, seed: u32) -> f32 {
    let d = half - p[1];
    // Only a cell whose own hole is drawn runs on (else its neighbour's
    // hole would be lost with it).
    if d > 1.2 + 4.4 * fresh || p[0].abs() > (0.65 + 0.62 * d).min(half) {
        return 0.0;
    }
    let (o, full) = patch(p[0], p[1], d, fresh, seed);
    if o < 0.0 {
        return 0.0;
    }
    (0.08 + 0.36 * (1.0 - smoothstep(0.0, 0.6, full))) * smoothstep(1.8, 2.5, d)
}

/// The fresh patch's net: holes about 17 cm apart.
const NET_CELL: f32 = 0.17;

/// The foam's fields and nets.
struct Field {
    half: f32,
    reach: f32,
    fresh: f32,
    lace: f32,
    seed: u32,
    /// The fresh patch's holes...
    net: Cells,
    /// ...and the bubbles in the fresh patch's walls, two sizes.
    medium: Bubbles,
    small: Bubbles,
}

impl Field {
    fn new(v: &Values, seed: u32) -> Self {
        let half = v.f("size").max(1.0) * 0.5;
        let fresh = v.f("fresh").max(0.0);
        let s = seed;
        let net = Cells {
            cell: NET_CELL,
            seed: s ^ 0x33,
            bend: 0.08,
            freq: 3.5,
        };
        // The bubbles keep to the walls: inside a hole's cell, the room is
        // its wall's half width less the distance to the wall.
        let end = (1.2 + 2.4 * fresh).min(half * 2.0);
        let area = (
            (0.65 + 0.62 * end).min(half) + 0.5,
            half - end - 0.5,
            half - 1.0,
        );
        // `bite`: how far (m) a bubble may run into a hole. None where two
        // cells run into each other (their wall is gone: a big gap).
        let want = move |p: [f32; 2]| gap_want(p, half, fresh, s);
        let in_wall = |x: f32, z: f32, bite: f32| {
            let w = net.bent(x, z);
            let (x0, z0) = (x - w[0], z - w[1]);
            let ((a, b), (a2, b2), e) = net.wall(x0, z0);
            if b2 == b
                && ((a2 == a + 1 && merges(&net, a, b, &want))
                    || (a2 == a - 1 && merges(&net, a - 1, b, &want)))
            {
                return -1.0;
            }
            let (o, full) = patch(x0, z0, half - z0, fresh, s);
            let h = noise::hash2(a, b, net.seed ^ 0x2545);
            (wall_w(full, h) - 1.15 * e - 0.002 + bite).min(o - 0.004)
        };
        let fill = move |dmax: f32, share: f32, reach: f32| {
            move |x: f32, z: f32, r: f32| {
                let d = half - z;
                let (o, full) = patch(x, z, d, fresh, s);
                (d < dmax && d > 1.2 && o > 0.3 && full > 0.12 && r < share)
                    .then_some((reach + 0.12 * r, 0.0025))
            }
        };
        let medium = Bubbles::new(
            0.066,
            area,
            s ^ 0x32,
            (0.45, 0.42),
            fill(3.4, 0.8, 0.8),
            &|x, z| in_wall(x, z, 0.008),
        );
        let small = Bubbles::new(
            0.028,
            area,
            s ^ 0x31,
            (0.35, 0.42),
            fill(2.9, 0.9, 0.85),
            &|x, z| in_wall(x, z, 0.0).min(medium.at(x, z)),
        );
        Self {
            half,
            reach: v.f("reach").min(half * 2.0).max(2.0),
            fresh,
            lace: v.f("lace").max(0.0),
            seed,
            net,
            medium,
            small,
        }
    }

    /// How far back the fresh patch's sheet reaches (m).
    fn patch_end(&self) -> f32 {
        (1.2 + 4.4 * self.fresh).min(self.reach)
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

    /// The crest field at (x, z), unwarped.
    fn crest_at(&self, x: f32, z: f32) -> f32 {
        let (wx, wz) = self.warp(x, z);
        self.crest(wx, wz)
    }

    /// The lace field (warped): its zero lines are the finer net.
    fn lace_net(&self, wx: f32, wz: f32) -> f32 {
        fbm(wx * 0.6, wz * 1.05, self.seed ^ 0x51, 2)
    }

    /// The faint far lines' field (warped): its lines at three levels lie
    /// across the view, wavering.
    fn ripple_lines(&self, wx: f32, wz: f32) -> f32 {
        fbm(wx * 0.2, wz * 0.75, self.seed ^ 0x55, 3)
    }

    /// A crest's gap field: where it is under zero the crest has broken off.
    fn crest_gap(&self, wx: f32, wz: f32, d: f32) -> f32 {
        (0.32 - 0.0065 * d) - fbm(wx * 0.11, wz * 0.28, self.seed ^ 0x43, 2)
    }

    /// How much of the middle distance's lace web is at (x, z), `d` back (0
    /// none, about 1 full): in winding bands along the crest lines, 12 to
    /// 52 cm either side of them, patchy and broken here and there, and
    /// thinner along about half of the finer lace net's lines; up to 4.6 m
    /// back, close behind the dense foam, nearly everywhere.
    fn web_mask(&self, x: f32, z: f32, d: f32) -> f32 {
        let s = self.seed;
        let (wx, wz) = self.warp(x, z);
        let c = self.crest(wx, wz);
        let e = 0.08;
        let gx = (self.crest_at(x + e, z) - self.crest_at(x - e, z)) / (2.0 * e);
        let gz = (self.crest_at(x, z + e) - self.crest_at(x, z - e)) / (2.0 * e);
        let off = c.abs() / (gx * gx + gz * gz).sqrt().max(0.02);
        let wide = 0.1 + 0.32 * (0.5 + 0.5 * fbm(wx * 0.3, wz * 0.55, s ^ 0x84, 2));
        let near = 1.0 - smoothstep(0.35 * wide, wide, off);
        let on = smoothstep(-0.12, 0.08, self.crest_gap(wx, wz, d) + 0.12);
        let patchy = smoothstep(-0.3, 0.3, fbm(wx * 0.5, wz * 1.0, s ^ 0x85, 2));
        // And thinner lace along the finer net's lines, 6 to 24 cm either
        // side of them, on about half their length: the web across the
        // water between the crests.
        let l = self.lace_net(wx, wz);
        let lx = (self.lace_at(x + e, z) - self.lace_at(x - e, z)) / (2.0 * e);
        let lz = (self.lace_at(x, z + e) - self.lace_at(x, z - e)) / (2.0 * e);
        let off2 = l.abs() / (lx * lx + lz * lz).sqrt().max(0.05);
        let wide2 = 0.06 + 0.15 * (0.5 + 0.5 * fbm(wx * 0.45, wz * 0.8, s ^ 0x88, 2));
        let near2 = 1.0 - smoothstep(0.35 * wide2, wide2, off2);
        let here2 = smoothstep(-0.05, 0.3, fbm(wx * 0.35, wz * 0.7, s ^ 0x87, 2));
        // Close behind the dense foam, the web almost everywhere: the
        // pools of water left as the foam breaks up.
        let close = (1.0 - smoothstep(2.9, 3.9, d))
            * smoothstep(-0.1, 0.3, fbm(wx * 0.6, wz * 1.1, s ^ 0x89, 2));
        (near * on * (0.3 + 0.7 * patchy))
            .max(0.75 * near2 * here2)
            .max(0.55 * close)
    }

    /// Where (x, z) lies in the space of the lace's cells: the crest lines'
    /// warp, over the cells' size, bent again by a warp of the cells' own so
    /// their walls curve.
    fn cell_uv(&self, x: f32, z: f32, cell: f32) -> [f32; 2] {
        let s = self.seed;
        let (wx, wz) = self.warp(x, z);
        let (u, v) = (wx / cell, wz / cell);
        [
            u + 0.38 * fbm(u * 0.9, v * 0.9, s ^ 0x8a, 2),
            v + 0.38 * fbm(u * 0.9 + 5.3, v * 0.9, s ^ 0x8b, 2),
        ]
    }

    /// One piece of a lace cell's wall, from `a` to `b`: a ribbon of foam
    /// over a wider, fainter one (the grey film its edge fades through),
    /// where the web's bands lie and the fresh patch's foam is not.
    #[allow(clippy::too_many_arguments)]
    fn thread(&self, tones: &mut Tones, a: [f32; 2], b: [f32; 2], cell: f32, net: usize, m: f32) {
        let (x, z) = (0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]));
        let d = self.back(z);
        if d < WEB_D0 || x.abs() > 0.97 * self.spread(d) {
            return;
        }
        let [o, _, t] = self.at(x, z);
        if o > -0.03 && t >= LEVELS[0] {
            return;
        }
        let s = self.seed ^ (net as u32 * 0x1f00);
        let uv = self.cell_uv(x, z, cell);
        // How nearly it runs along the crest lines (the streaks' way):
        // those walls a little wider, so the lace is drawn out along them.
        let e = 0.08;
        let gx = self.crest_at(x + e, z) - self.crest_at(x - e, z);
        let gz = self.crest_at(x, z + e) - self.crest_at(x, z - e);
        let (sx, sz) = (b[0] - a[0], b[1] - a[1]);
        let across = ((sx * gx + sz * gz)
            / ((sx * sx + sz * sz) * (gx * gx + gz * gz)).sqrt().max(1e-9))
        .abs();
        let orient = 1.0 - smoothstep(0.35, 0.9, across);
        let along = 0.5 + 0.5 * fbm(uv[0] * 1.7, uv[1] * 1.7, s ^ 0x8d, 2);
        // A few walls gone: two cells run into one, a loose end tapers.
        let gate = smoothstep(-0.5, -0.25, fbm(uv[0] * 0.8, uv[1] * 0.8, s ^ 0x8e, 2));
        let far = smoothstep(4.0, 9.0, d);
        // Its width in pixels.
        let close = 1.0 - smoothstep(2.6, 4.5, d);
        let w = (0.7 + 2.3 * m + 1.4 * along)
            * (0.65 + 0.35 * orient)
            * gate
            * (1.0 - 0.3 * far)
            * (1.0 + 0.45 * close)
            * if net == 0 { 1.0 } else { 0.85 };
        if w < 0.7 {
            return;
        }
        let body = (0.17 + 0.22 * m + 0.06 * along) * (1.0 - 0.35 * far);
        let lift = 0.0016 + 0.00025 * d;
        if w > 2.8 {
            tones.ribbon(0, a, b, w + 2.0, lift, self.seed);
        }
        if let Some(tone) = Tones::tone_of(if w > 1.6 { body } else { 0.6 * body }) {
            tones.ribbon(tone, a, b, w, lift + 0.0004, self.seed);
        }
    }

    /// The lace field at (x, z), unwarped.
    fn lace_at(&self, x: f32, z: f32) -> f32 {
        let (wx, wz) = self.warp(x, z);
        self.lace_net(wx, wz)
    }

    /// How far back from the front (m).
    fn back(&self, z: f32) -> f32 {
        self.half - z
    }

    /// The half width (m) of the fan the foam covers at `d` back.
    fn spread(&self, d: f32) -> f32 {
        (0.65 + 0.62 * d.max(0.0)).min(self.half)
    }

    /// The fresh patch's sheet's thickness (0..1) at (x, z), where it is
    /// `full`: a grey film fraying out past its edge, greyer, thinner lace
    /// where it breaks up and thick foam deep in it, mottled in small puffs
    /// of white and grey a few centimetres across (its bubbles catching
    /// the light and shading each other), never in big grey blotches.
    fn sheet_t(&self, x: f32, z: f32, full: f32) -> f32 {
        let s = self.seed;
        if full < 0.0 {
            return 0.12 + 0.05 * fbm(x * 6.0, z * 6.0, s ^ 0x65, 2);
        }
        // Froth: clusters of bubbles about 9 cm across, whiter along the
        // walls where two meet and a shade greyer in their middles, inside
        // looser 20 cm clusters; the broad mottle kept low, so thick foam is
        // white with soft grey hollows, never big flat grey blotches.
        // The cells bent by a gentle warp, so their walls curve (never the
        // straight sides of a Voronoi cell).
        let (u, v) = (
            x * 11.0 + 0.45 * fbm(x * 4.0, z * 4.0, s ^ 0x68, 2),
            z * 11.0 + 0.45 * fbm(x * 4.0 + 7.3, z * 4.0, s ^ 0x69, 2),
        );
        let (f1, f2) = noise::cells2(u, v, s ^ 0x66);
        let wall = 1.0 - smoothstep(0.0, 0.25, f2 - f1);
        (0.06
            + 0.36 * smoothstep(0.0, 0.7, full)
            + 0.06 * fbm(x * 1.7, z * 1.7, s ^ 0x64, 2)
            + 0.18 * fbm(x * 9.0, z * 9.0, s ^ 0x65, 1)
            + 0.24 * wall)
            .clamp(0.0, 1.0)
    }

    /// The fresh patch's sheet at (x, z): its outline, about the distance (m)
    /// in from its nearest edge (negative over open water or past its
    /// edges; a grey film a few centimetres wide frays out past the foam's
    /// own edge), an unused film outline (always over zero) and the
    /// thickness there, 0..1 (its tone, by [`LEVELS`]).
    fn at(&self, x: f32, z: f32) -> [f32; 3] {
        let d = self.back(z);
        if self.fresh <= 0.0 || d < 1.1 || d > self.patch_end() {
            return [-1.0, 1.0, 0.0];
        }
        let (o, full) = patch(x, z, d, self.fresh, self.seed);
        let side = self.spread(d) - x.abs() - 0.02;
        // Towards its back only the fuller foam: where it is nearly gone,
        // none (no thin grey islands and slivers left behind it; the lace
        // web lies there).
        let o = o - 0.14 * smoothstep(2.2, 2.8, d);
        let outline = (o + 0.05)
            .min(d - 1.2)
            .min(side)
            .min(self.half - 0.2 - x.abs());
        // The foam thins out over its last 2 to 7 cm, frayed into threads
        // by a fine noise, so its edge fades through every tone into the
        // water instead of ending crisply (wider, it would be a grey film
        // with the holes' water lying over it).
        let s = self.seed;
        let fray = 0.03 + 0.08 * (0.5 + 0.5 * fbm(x * 2.2, z * 3.5, s ^ 0x6a, 2));
        let thread = (0.5
            + 0.5
                * (0.6 * fbm(x * 3.0, z * 3.0, s ^ 0x6b, 2)
                    + 0.5 * fbm(x * 12.0, z * 10.0, s ^ 0x58, 1)))
        .clamp(0.0, 1.0);
        let t = self.sheet_t(x, z, full);
        let taper = smoothstep(0.0, fray, o + 0.05 - 0.06 * thread);
        [outline, 1.0, t * taper]
    }

    /// Wet glints on the thick foam near the front: here and there (about
    /// one every 7 cm) a tiny bright speck, a pixel or two across, on a
    /// foam wall clear of the holes and bubbles.
    fn glints(&self, k: f32, b: &mut geo::MeshBuilder) {
        const CELL: f32 = 0.035;
        let (d0, d1) = (1.6, self.patch_end().min(3.0));
        if d1 <= d0 {
            return;
        }
        let (z0, z1) = (self.half - d1, self.half - d0);
        let xh = self.spread(d1);
        let want = |p: [f32; 2]| gap_want(p, self.half, self.fresh, self.seed);
        let s = self.seed ^ 0x9e37;
        for j in (z0 / CELL).floor() as i32..=(z1 / CELL).ceil() as i32 {
            for i in (-xh / CELL).floor() as i32..=(xh / CELL).ceil() as i32 {
                if noise::hash2(i, j, s) > 0.3 * k {
                    continue;
                }
                let x = (i as f32 + noise::hash2(i, j, s ^ 1)) * CELL;
                let z = (j as f32 + noise::hash2(i, j, s ^ 2)) * CELL;
                let d = self.back(z);
                if d < d0 || d > d1 || x.abs() > self.spread(d) - 0.05 {
                    continue;
                }
                let [o, _, t] = self.at(x, z);
                if o < 0.03 || t < 0.6 {
                    continue;
                }
                let w = self.net.bent(x, z);
                let (x0, z0) = (x - w[0], z - w[1]);
                let ((a, bb), (a2, b2), e) = self.net.wall(x0, z0);
                if b2 == bb
                    && ((a2 == a + 1 && merges(&self.net, a, bb, &want))
                        || (a2 == a - 1 && merges(&self.net, a - 1, bb, &want)))
                {
                    continue;
                }
                let (_, full) = patch(x0, z0, d, self.fresh, self.seed);
                let h = noise::hash2(a, bb, self.net.seed ^ 0x2545);
                if e > 0.85 * wall_w(full, h)
                    || self.medium.at(x, z) < 0.004
                    || self.small.at(x, z) < 0.003
                {
                    continue;
                }
                let (pxx, pzz) = px(d);
                let r = 1.2 + 0.8 * noise::hash2(i, j, s ^ 3);
                let (rx, rz) = (r * pxx, r * pzz);
                let y = surface(x, z, self.seed) + 0.0014 + 0.0002 * d;
                let n = normal(x, z, self.seed);
                let p = [[x - rx, z], [x, z - rz], [x + rx, z], [x, z + rz]];
                let v = p.map(|q| b.vertex([q[0], y, q[1]], n));
                up(b, [v[0], v[1], v[2]], [p[0], p[1], p[2]]);
                up(b, [v[0], v[2], v[3]], [p[0], p[2], p[3]]);
            }
        }
    }

    /// The fresh patch's holes, each drawn where its cell's middle is in or
    /// near the foam, in three
    /// sizes: now and then two cells run into one big gap (their wall
    /// gone), more where the foam is thin; in thick foam near the front most
    /// cells split into two to four smaller, round ones with thin walls
    /// between; the rest one hole a cell, every one rounded into a smooth
    /// blob. A hole wholly in the foam thins into the water through its rim
    /// (one to three narrow rings, their tones stepping evenly down from the
    /// foam's round it), round open water or, now and then, a grey film. A
    /// hole at the foam's edge shrinks until it lies wholly in the foam (or
    /// is left out), so no hole's water ever lies over the foam's own edge.
    fn holes(&self, k: f32, tones: &mut Tones, water: &mut geo::MeshBuilder) {
        let net = &self.net;
        let c = net.cell;
        let (d0, d1) = (1.15, self.patch_end());
        let (z0, z1) = (self.half - d1, self.half - d0);
        let xh = self.spread(d1) + c;
        let want = |p: [f32; 2]| gap_want(p, self.half, self.fresh, self.seed);
        for b in (z0 / c).floor() as i32 - 1..=(z1 / c).ceil() as i32 + 1 {
            for a in (-xh / c).floor() as i32 - 1..=(xh / c).ceil() as i32 + 1 {
                let p = net.site(a, b);
                let d = self.back(p[1]);
                if d < d0 || d > d1 || p[0].abs() > self.spread(d) + 0.5 * c {
                    continue;
                }
                // Run into by the cell on its -x side: part of that one's gap.
                if merges(net, a - 1, b, &want) {
                    continue;
                }
                let gone = merges(net, a, b, &want).then_some((a + 1, b));
                let h = noise::hash2(a, b, net.seed ^ 0x2545);
                let h2 = noise::hash2(a, b, net.seed ^ 0x7a31);
                let (o, full) = patch(p[0], p[1], d, self.fresh, self.seed);
                if gone.is_none() && h2 > 0.9 && full > 0.3 {
                    // A solid lump of foam: no hole.
                    continue;
                }
                // No wall thinner than about three pixels: thinner, it
                // flickers in and out, so neighbouring holes seem to
                // overlap like two layers.
                let w = wall_w(full, h).max(1.5 * px(d).0);
                let t = self.sheet_t(p[0], p[1], full);
                if o < -0.5 * c {
                    continue;
                }
                let poly = net.hole(a, b, w, gone);
                if poly.len() < 3 {
                    continue;
                }
                let hs = noise::hash2(a, b, net.seed ^ 0x5e11);
                let pieces = if gone.is_none()
                    && hs < 0.6 * smoothstep(0.1, 0.55, full) * (1.0 - smoothstep(2.4, 3.2, d))
                {
                    let m = 2 + (noise::hash2(a, b, net.seed ^ 0x5e12) * 2.99) as usize;
                    split(&poly, m, 0.2 * w + 0.004, net.seed, (a, b))
                } else {
                    vec![poly]
                };
                // The pieces of a split cell nearly round (else they would
                // be wedges round its middle, like petals).
                let round = if pieces.len() > 1 { 1.0 } else { 0.45 };
                for (i, poly) in pieces.iter().enumerate() {
                    // A corner about every 6 pixels round it (at High).
                    let (mut outline, middle, mut r) = net.shape(poly, 7.0 * px(d).0 / k, round);
                    // Where the foam's sheet is (a few millimetres in from
                    // its outline, so a hole never shows past it over the
                    // water).
                    // Only where the sheet is drawn: in its outline and
                    // thick enough for its first tone (where it is thinner,
                    // the water under it shows, and a hole's water lying
                    // over that would show its own edge there, like a
                    // second layer).
                    let edge = |x: f32, z: f32| {
                        let [o, _, t] = self.at(x, z);
                        o.min(0.15 * (t - LEVELS[0] - 0.02)) - 0.006
                    };
                    let fs: Vec<f32> = outline.iter().map(|v| edge(v[0], v[1])).collect();
                    let lift = 0.0006 + 0.0002 * d;
                    if fs.iter().all(|&f| f < 0.0) {
                        continue;
                    }
                    if fs.iter().any(|&f| f < 0.0) {
                        // At the foam's edge a hole shrinks
                        // round its middle until it lies wholly in the foam,
                        // a wall left between it and the water past it: no
                        // hole is ever cut open into the water, so none
                        // lies over the foam's own edge in long dark wedges.
                        // Too small then, none.
                        if edge(middle[0], middle[1]) < 0.0 {
                            continue;
                        }
                        let at = |v: [f32; 2], m: f32| {
                            [
                                middle[0] + (v[0] - middle[0]) * m,
                                middle[1] + (v[1] - middle[1]) * m,
                            ]
                        };
                        let fits = |m: f32| {
                            outline.iter().all(|&v| {
                                let q = at(v, m);
                                edge(q[0], q[1]) >= 0.0
                            })
                        };
                        let (mut lo, mut hi) = (0.0f32, 1.0f32);
                        for _ in 0..6 {
                            let m = 0.5 * (lo + hi);
                            if fits(m) {
                                lo = m;
                            } else {
                                hi = m;
                            }
                        }
                        if lo < 0.3 {
                            continue;
                        }
                        let m = 0.9 * lo;
                        outline = outline.iter().map(|&v| at(v, m)).collect();
                        r *= m;
                    }
                    let hr = noise::hash2(a + 31 * i as i32, b, net.seed ^ 0x51f1);
                    // The rim: 1.5 to 4 cm of the way in (at most 45
                    // percent): a soft, shaded slope down into the hole,
                    // not a hard cut-out edge.
                    let rim =
                        ((0.16 + 0.2 * hr) * r).clamp(0.015, 0.04).min(0.45 * r) / r.max(1e-4);
                    // A ring every 3 or so pixels of it on screen (one to
                    // three), their tones stepping evenly down from the
                    // foam's round it towards the water's: a smooth ramp.
                    let wide = rim * r / px(d).0 * k;
                    let count = ((wide / 3.0).round() as usize).clamp(1, 3);
                    // In thin foam a hole is plain open water (a rim there
                    // would be no lighter than the film round it).
                    let top = Tones::tone_of(t).unwrap_or(0);
                    let rims: Vec<usize> = if hr < 0.8 && w > 0.004 && top >= 3 {
                        // Down from just under the foam's own tone to about
                        // half of it at the water's edge.
                        (0..count)
                            .map(|i| top - 1 - (top / 2 - 1) * i / (count - 1).max(1))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let film = !rims.is_empty() && top >= 4 && h2 < 0.2;
                    let lift = if rims.is_empty() { lift + 0.0003 } else { lift };
                    draw_hole(
                        tones,
                        water,
                        (&outline, middle),
                        rim,
                        &rims,
                        film,
                        lift,
                        self.seed,
                    );
                }
            }
        }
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

/// The foam's lumpy relief at (x, z): the surface's normal tipped down the
/// slopes of a lumpy height (lumps about 7, 14 and 28 cm across: clusters
/// of bubbles), `amp` strong, smooth enough for the grid's corners to
/// follow (no facets), so the scene's light gives the foam soft highlights
/// and grey hollows that blend into each other.
fn domed(x: f32, z: f32, amp: f32, seed: u32) -> [f32; 3] {
    let n = normal(x, z, seed);
    if amp <= 0.0 {
        return n;
    }
    let h = |x: f32, z: f32| {
        0.6 * fbm(x * 14.0, z * 14.0, seed ^ 0xd0e3, 1)
            + fbm(x * 7.0, z * 7.0, seed ^ 0xd0e1, 1)
            + 0.8 * fbm(x * 3.5, z * 3.5, seed ^ 0xd0e2, 1)
    };
    const E: f32 = 0.003;
    let gx = (h(x + E, z) - h(x - E, z)) / (2.0 * E);
    let gz = (h(x, z + E) - h(x, z - E)) / (2.0 * E);
    let k = 0.05 * amp;
    geo::normalize([n[0] - k * gx, n[1], n[2] - k * gz])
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
    let nx = ((32.0 * k).round() as usize).max(8);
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
/// about [`PATCH_PITCH`] screen pixels apart (`k`: the tier's detail), about
/// half that behind the dense band, where the lace is thin, and much wider
/// in front of the picture.
fn rows(d0: f32, d1: f32, k: f32) -> Vec<f32> {
    let mut out = vec![d0];
    let mut d = d0;
    while d < d1 - 1e-4 {
        let pitch = if d < 1.4 {
            24.0
        } else {
            PATCH_PITCH * (1.0 - 0.55 * smoothstep(2.6, 3.6, d))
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

/// Where along the grid edge from node `na` to `nb` (0 to 1) field `k` of
/// `at` crosses `lvl`: a few halvings of the edge, then a straight line
/// over the last short piece.
fn refine(
    na: [f32; 5],
    nb: [f32; 5],
    k: usize,
    lvl: f32,
    at: &dyn Fn(f32, f32) -> [f32; 3],
) -> f32 {
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    let (mut glo, mut ghi) = (na[2 + k] - lvl, nb[2 + k] - lvl);
    for _ in 0..5 {
        let m = 0.5 * (lo + hi);
        let g = at(na[0] + (nb[0] - na[0]) * m, na[1] + (nb[1] - na[1]) * m)[k] - lvl;
        if (g >= 0.0) == (glo >= 0.0) {
            (lo, glo) = (m, g);
        } else {
            (hi, ghi) = (m, g);
        }
    }
    let d = glo - ghi;
    lo + (hi - lo)
        * if d.abs() > 1e-12 {
            (glo / d).clamp(0.0, 1.0)
        } else {
            0.5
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
    /// The thickness bands a grid is cut into: from each level up to the
    /// next, in its tone ([`default_bands`] unless a grid sets its own).
    bands: Vec<(f32, usize)>,
}

impl Tones {
    fn new(half: f32) -> Self {
        Self {
            half,
            lift: (0.0, 0.0),
            builders: (0..TONE_COUNT).map(|_| geo::MeshBuilder::new()).collect(),
            maps: (0..TONE_COUNT).map(|_| HashMap::new()).collect(),
            nodes: Vec::new(),
            bands: default_bands(),
        }
    }

    /// The tone a thickness falls in (`None`: under the first level).
    fn tone_of(t: f32) -> Option<usize> {
        LEVELS.iter().rposition(|&l| t >= l)
    }

    /// The tone the grid being cut draws a thickness in (`None`: under its
    /// first band).
    fn band_of(&self, t: f32) -> Option<usize> {
        self.bands
            .iter()
            .rposition(|&(l, _)| t >= l)
            .map(|i| self.bands[i].1)
    }

    fn vertex(&mut self, tone: usize, c: &Corner, seed: u32) -> u32 {
        if let Some(k) = c.key
            && let Some(&v) = self.maps[tone].get(&k)
        {
            return v;
        }
        let (x, z) = (c.x, c.z);
        // The foam's bubbly relief, more in thicker foam.
        let n = domed(x, z, RELIEF[tone], seed);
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
    /// triangle beside it cuts there too: where the field `at` itself
    /// crosses the level along that edge ([`refine`]), not where a straight
    /// line between the nodes' values would, so an outline follows the
    /// field's own curve instead of stepping from grid cell to grid cell.
    #[allow(clippy::too_many_arguments)]
    fn clip(
        &self,
        poly: &[Corner],
        t: [u32; 3],
        k: usize,
        lvl: f32,
        id: u8,
        above: bool,
        at: &dyn Fn(f32, f32) -> [f32; 3],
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
                let f = refine(na, nb, k, lvl, at);
                let (x, z) = (na[0] + (nb[0] - na[0]) * f, na[1] + (nb[1] - na[1]) * f);
                let mut g = at(x, z);
                g[k] = lvl;
                out.push(Corner {
                    x,
                    z,
                    g,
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
    fn tri(&mut self, t: [u32; 3], seed: u32, at: &dyn Fn(f32, f32) -> [f32; 3]) {
        let nd = t.map(|k| self.nodes[k as usize]);
        if nd.iter().all(|n| n[2] < 0.0) || nd.iter().all(|n| n[4] < self.bands[0].0) {
            return;
        }
        let tri: Vec<Corner> = (0..3)
            .map(|k| Corner::node(nd[k], (1 << k) | (1 << ((k + 2) % 3)), t[k]))
            .collect();
        let foam = self.clip(&tri, t, 0, 0.0, OUTLINE, true, at);
        if foam.len() < 3 {
            return;
        }
        let rest = if foam.iter().any(|c| c.g[1] < 0.0) {
            let film = self.clip(&foam, t, 1, 0.0, FILM, false, at);
            self.emit(0, &film, seed);
            self.clip(&foam, t, 1, 0.0, FILM, true, at)
        } else {
            foam
        };
        if rest.len() < 3 {
            return;
        }
        let (lo, hi) = rest.iter().fold((f32::MAX, f32::MIN), |(a, b), c| {
            (a.min(c.g[2]), b.max(c.g[2]))
        });
        for i in 0..self.bands.len() {
            let (a, tone) = self.bands[i];
            let b = self.bands.get(i + 1).map_or(f32::MAX, |n| n.0);
            if hi < a || lo >= b {
                continue;
            }
            let mut poly = if lo >= a {
                rest.clone()
            } else {
                self.clip(&rest, t, 2, a, i as u8, true, at)
            };
            if hi >= b {
                poly = self.clip(&poly, t, 2, b, i as u8 + 1, false, at);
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
                (true, false) => me.band_of(nd[4]),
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
                    self.tri([a, b, c], f.seed, at);
                    self.tri([a, c, e], f.seed, at);
                } else {
                    self.tri([a, b, e], f.seed, at);
                    self.tri([b, c, e], f.seed, at);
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
const RUN: u32 = 5;
/// The fresh patch grid's columns across the fan (at High)...
const PATCH_COLUMNS: f32 = 140.0;
/// ...and its rows' spacing on screen (pixels, at High).
const PATCH_PITCH: f32 = 9.0;

/// The middle distance's lace: from and to how far back (m)...
const WEB_D0: f32 = 2.2;
const WEB_D1: f32 = 9.0;
/// ...the grid its walls are traced on: columns across the fan and rows'
/// spacing on screen (pixels), at High...
const WEB_COLUMNS: f32 = 280.0;
const WEB_PITCH: f32 = 6.0;
/// ...and its cells (m across; the perspective makes them smaller on
/// screen further back).
const WEB_CELL: f32 = 0.18;

/// The foam's own bands: each of [`LEVELS`] in its own tone.
fn default_bands() -> Vec<(f32, usize)> {
    LEVELS.iter().enumerate().map(|(i, &l)| (l, i)).collect()
}

/// The lace of the middle distance (about 2.2 to 9 m back): threads of foam
/// along the walls of cells about 18 cm across, where the web's bands lie
/// ([`Field::web_mask`]). The cells are a jittered grid's Voronoi cells in a
/// space bent by a warp of their own, so every wall curves; their walls are
/// traced on a grid of about [`WEB_PITCH`] pixels (where two neighbouring
/// grid nodes lie in different cells, the wall crosses the edge between
/// them, placed exactly; where three or four cells meet in a grid square,
/// their walls join in its middle). Each piece of wall is a ribbon a pixel
/// to five wide, wider where the web is fuller and thicker and thinner along
/// its length, about a third of the walls tapering out and gone (cells run
/// together, loose ends), and under each a wider, fainter ribbon: the grey
/// film a thread's edge fades into the water through. The threads grey
/// further back. One layer: none where the fresh patch's own foam is.
fn lace_threads(f: &Field, k: f32, tones: &mut Tones) {
    if f.lace <= 0.0 || k <= 0.0 {
        return;
    }
    let d1 = WEB_D1.min(f.reach);
    if d1 <= WEB_D0 + 0.5 {
        return;
    }
    let s = f.seed;
    let mut ds = vec![WEB_D0];
    let mut d = WEB_D0;
    while d < d1 - 1e-4 {
        d = (d + (WEB_PITCH * px(d).1 / k).max(0.002)).min(d1);
        ds.push(d);
    }
    let n = ((WEB_COLUMNS * k).round() as usize).max(32);
    for (net, cell, salt) in [(0usize, WEB_CELL, 0x8cu32), (1, WEB_CELL / 2.8, 0x9c)] {
        let (segs, middles) = web_walls(f, &ds, n, cell, s ^ salt);
        // Each cell's share of the web, at its middle.
        let mut ms: HashMap<(i32, i32), f32> = HashMap::with_capacity(middles.len());
        for (id, c) in &middles {
            let (x, z) = (c[0] / c[2], c[1] / c[2]);
            let d = f.back(z);
            let m = f.web_mask(x, z, d)
                * smoothstep(WEB_D0, WEB_D0 + 0.4, d)
                * (1.0 - smoothstep(WEB_D1 - 2.5, WEB_D1, d))
                * f.lace.min(1.5);
            let m = if net == 0 {
                m
            } else {
                smoothstep(0.5, 0.95, m)
            };
            ms.insert(*id, m);
        }
        for (a, b, c1, c2) in segs {
            let m = ms
                .get(&c1)
                .copied()
                .unwrap_or(0.0)
                .max(ms.get(&c2).copied().unwrap_or(0.0));
            if m >= 0.08 {
                f.thread(tones, a, b, cell, net, m);
            }
        }
    }
}

/// A piece of a lace cell's wall: its two ends and the two cells it parts.
type Wall = ([f32; 2], [f32; 2], (i32, i32), (i32, i32));

/// The walls of the lace's cells (`cell` m across, sites seeded `seed`)
/// traced on the grid of rows `ds` and `n` columns across the fan: where two
/// neighbouring nodes lie in different cells, the wall crosses the edge
/// between them where the two sites are equally far; where three or four
/// cells meet in a grid square, their walls join in its middle.
#[allow(clippy::type_complexity)]
fn web_walls(
    f: &Field,
    ds: &[f32],
    n: usize,
    cell: f32,
    s: u32,
) -> (Vec<Wall>, HashMap<(i32, i32), [f32; 3]>) {
    let row = n + 1;
    // Each node: where it is, where it lies in the cells' space and the
    // cell it is in.
    let mut nodes: Vec<([f32; 2], [f32; 2], (i32, i32))> = Vec::with_capacity(ds.len() * row);
    // Each cell's nodes, summed (x, z, count): its middle.
    let mut middles: HashMap<(i32, i32), [f32; 3]> = HashMap::new();
    for &d in ds {
        let w = f.spread(d);
        let z = f.half - d;
        for i in 0..=n {
            let x = (i as f32 / n as f32 * 2.0 - 1.0) * w;
            let uv = f.cell_uv(x, z, cell);
            let id = web_site(uv, s);
            let c = middles.entry(id).or_insert([0.0; 3]);
            *c = [c[0] + x, c[1] + z, c[2] + 1.0];
            nodes.push(([x, z], uv, id));
        }
    }
    let mut segs: Vec<Wall> = Vec::new();
    for j in 0..ds.len() - 1 {
        for i in 0..n {
            let q = [
                j * row + i,
                j * row + i + 1,
                (j + 1) * row + i + 1,
                (j + 1) * row + i,
            ];
            let cs = q.map(|k| nodes[k]);
            if cs.iter().all(|c| c.2 == cs[0].2) {
                continue;
            }
            // Where the wall crosses each edge whose two ends lie in
            // different cells: where the two sites are equally far.
            let mut cross: Vec<([f32; 2], (i32, i32), (i32, i32))> = Vec::with_capacity(4);
            for e in 0..4 {
                let (a, b) = (cs[e], cs[(e + 1) % 4]);
                if a.2 == b.2 {
                    continue;
                }
                let (sa, sb) = (web_point(a.2, s), web_point(b.2, s));
                let gap = |uv: [f32; 2]| {
                    ((uv[0] - sa[0]).powi(2) + (uv[1] - sa[1]).powi(2)).sqrt()
                        - ((uv[0] - sb[0]).powi(2) + (uv[1] - sb[1]).powi(2)).sqrt()
                };
                let (ga, gb) = (gap(a.1), gap(b.1));
                let t = if (ga - gb).abs() > 1e-9 {
                    (ga / (ga - gb)).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                cross.push((
                    [
                        a.0[0] + (b.0[0] - a.0[0]) * t,
                        a.0[1] + (b.0[1] - a.0[1]) * t,
                    ],
                    a.2,
                    b.2,
                ));
            }
            let mut ids: Vec<(i32, i32)> = cs.iter().map(|c| c.2).collect();
            ids.sort_unstable();
            ids.dedup();
            if ids.len() == 2 && cross.len() == 2 {
                segs.push((cross[0].0, cross[1].0, cross[0].1, cross[0].2));
            } else if ids.len() == 2 && cross.len() == 4 {
                segs.push((cross[0].0, cross[1].0, cross[0].1, cross[0].2));
                segs.push((cross[2].0, cross[3].0, cross[2].1, cross[2].2));
            } else if cross.len() >= 2 {
                let m = cross.len() as f32;
                let mid = cross
                    .iter()
                    .fold([0.0f32; 2], |a, v| [a[0] + v.0[0] / m, a[1] + v.0[1] / m]);
                for c in &cross {
                    segs.push((c.0, mid, c.1, c.2));
                }
            }
        }
    }
    (segs, middles)
}

/// The site of the lace's cell (`cell` in its lattice).
fn web_point(cell: (i32, i32), seed: u32) -> [f32; 2] {
    let s = seed;
    [
        cell.0 as f32 + noise::hash2(cell.0, cell.1, s),
        cell.1 as f32 + noise::hash2(cell.0, cell.1, s ^ 0x5bd1_e995),
    ]
}

/// The lace's cell a point of the cells' space lies in: its nearest site.
fn web_site(uv: [f32; 2], seed: u32) -> (i32, i32) {
    let (xi, yi) = (uv[0].floor() as i32, uv[1].floor() as i32);
    let mut best = (f32::MAX, (xi, yi));
    for j in -1..=1 {
        for i in -1..=1 {
            let c = (xi + i, yi + j);
            let p = web_point(c, seed);
            let d = (p[0] - uv[0]).powi(2) + (p[1] - uv[1]).powi(2);
            if d < best.0 {
                best = (d, c);
            }
        }
    }
    best.1
}

/// The last of the foam, behind the lace web: faint, thin, broken lines
/// along the zero lines of two warped noises: long, sinuous crest lines
/// (stretched across the view, bent by the warp) and a finer net of lace
/// hugging them. They grow out of the lace web from about 7 m back, a
/// pixel to three wide and grey (the water shows through them), and break
/// off in gaps more and more further back until they fade out at `reach`;
/// widths are in screen pixels of the laid-out view, so a strand is as thin
/// seen across as seen along. One layer: never over the lace web.
fn strands(f: &Field, k: f32, tones: &mut Tones) {
    let d0 = 6.5;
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
    let mut at: Vec<[f32; 5]> = Vec::with_capacity(ds.len() * row);
    for &d in &ds {
        let w = f.spread(d);
        let z = f.half - d;
        for i in 0..=n {
            let x = (i as f32 / n as f32 * 2.0 - 1.0) * w;
            let (wx, wz) = f.warp(x, z);
            at.push([
                x,
                z,
                f.crest(wx, wz),
                f.lace_net(wx, wz),
                f.ripple_lines(wx, wz),
            ]);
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
                (4, -0.22, Kind::Faint),
                (4, 0.0, Kind::Faint),
                (4, 0.22, Kind::Faint),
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
    /// The faint, wavy lines of old foam all over the far water.
    Faint,
}

/// Where a field's line at `lvl` crosses one grid cell (its corners `cs`,
/// the field in slot `which`): marching squares, one or two segments.
fn zero_lines(cs: &[[f32; 5]; 4], which: usize, lvl: f32) -> Vec<([f32; 2], [f32; 2])> {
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
    // They grow out of the lace web as it thins out.
    let grow = smoothstep(6.5, 8.5, d);
    let fade = 1.0 - smoothstep(f.reach - 14.0, f.reach, d);
    let (w, dens) = if kind == Kind::Faint {
        // Short, broken pieces, most of them gone, fading in from 7 m back.
        let fb = 2.2 / (1.0 + 0.05 * d);
        let breaks = fbm(wx * fb * 2.0, wz * fb * 2.6, s ^ 0x56, 2);
        let here = smoothstep(-0.25, 0.1, fbm(wx * 0.18, wz * 0.5, s ^ 0x57, 2));
        let on = smoothstep(-0.06, 0.12, breaks) * here * smoothstep(7.0, 10.0, d);
        (1.3 * on, 0.45 * fade)
    } else if kind == Kind::Lace {
        // The lace only close to a crest line.
        let near = 1.0 - smoothstep(0.1, 0.3, f.crest(wx, wz).abs());
        let gap = (0.1 - 0.005 * d) - fbm(wx * 0.4, wz * 0.75, s ^ 0x53, 2);
        let on = smoothstep(0.0, 0.1, gap);
        // Broken into dashes as the crest lines are (below), more often.
        let fb = 3.0 / (1.0 + 0.06 * d);
        let breaks = fbm(wx * fb * 2.5, wz * fb * 3.0, s ^ 0x4e, 1);
        let w = (1.0 + 1.4 * fbm(wx * 0.6, wz * 1.0, s ^ 0x52, 2).max(0.0))
            * near
            * on
            * smoothstep(-0.2, 0.0, breaks)
            * (1.0 - smoothstep(14.0, 24.0, d));
        (w, (0.45 - 0.15 * smoothstep(8.0, 20.0, d)) * fade)
    } else {
        let clump = smoothstep(0.05, 0.45, fbm(wx * 0.35, wz * 0.7, s ^ 0x44, 3))
            * (1.0 - smoothstep(12.0, 30.0, d));
        let side = kind == Kind::Side;
        let gap = f.crest_gap(wx, wz, d)
            - 0.08
            - if side {
                0.12 + 0.25 * fbm(wx * 0.3, wz * 0.6, s ^ 0x45, 2)
            } else {
                0.0
            };
        // Broken into short dashes along its length too (pieces of a few
        // tens of centimetres near, a metre or so far back, a little over
        // half of the line left), never a long unbroken line.
        let fb = 2.5 / (1.0 + 0.06 * d);
        let beads = fbm(wx * fb, wz * 1.6 * fb, s ^ 0x4b, 2);
        // ...and gaps three times as often on top, so no run of it goes on
        // for metres.
        let breaks = fbm(wx * fb * 3.3, wz * fb * 4.0, s ^ 0x4d, 1);
        let on = smoothstep(0.0, 0.12, gap - 0.006 * (d - 15.0).max(0.0))
            * smoothstep(-0.06, 0.12, beads)
            * smoothstep(-0.3, -0.05, breaks);
        if side && d > 12.0 {
            return;
        }
        let w = (1.2 + 1.8 * clump)
            * (1.0 - 0.35 * smoothstep(14.0, 45.0, d))
            * on
            * if side { 0.6 } else { 1.0 };
        (
            w,
            (0.6 + 0.3 * clump)
                * (1.0 - 0.45 * smoothstep(8.0, 40.0, d))
                * fade
                * (0.6 + 0.4 * on)
                * if side { 0.8 } else { 1.0 },
        )
    };
    let w = w * grow * f.lace;
    if w < 0.7 {
        return;
    }
    let lift = 0.0015 + 0.00025 * d;
    // Gently wavy: each end moved back or forward by a slow wave across
    // (two or three pixels on screen, about every 70), the same for the
    // next piece sharing that end, so a line wavers instead of running
    // ruler-straight.
    let wave = |p: [f32; 2]| -> [f32; 2] {
        let db = f.back(p[1]).max(1.0);
        let k = 1.0 / (0.035 * db);
        [
            p[0],
            p[1] + 0.034
                * db
                * smoothstep(7.0, 12.0, db)
                * fbm(p[0] * k, p[1] * 0.2 * k, s ^ 0x4c, 2),
        ]
    };
    // A grey, thin line the water shows through.
    if let Some(t) = Tones::tone_of(dens * 0.34) {
        tones.ribbon(t, wave(a), wave(b), w, lift, s);
    }
}

/// The froth on a tone of foam: the catalogue's stone recipe in its porous
/// variant (no new shader), its colour the tone's own, so the GPU paints
/// every tone with countless tiny bubbles: pits a few millimetres to a
/// centimetre across (cells of 2 cm, some share of them holed, deeper in
/// the thicker tones) shaded dark at their bottoms, and a fine grain of
/// 5 mm domes over the rest that catches the overcast light. Both fade into
/// their average by themselves where they get smaller than a pixel (a few
/// metres back), so the lace and the lines further back stay clean.
fn froth(rgb: [f32; 3], tone: usize, seed: u32) -> Surface {
    // Stone (6), porous (4), no extras or conditions; colours A, B (a shade
    // darker, the broad mottle) and C (unused); numbers: rough .45, no
    // veins, the holes' cells at 50 a metre, grains at 200 a metre, the
    // share of holed cells.
    const BASE: Surface = Surface::hex(
        "06040000f0f0f0d8d8d88080807300ffff000000800000000000000000000000",
        0.45,
        0.0,
    );
    let pits = (0.3 + 0.07 * tone as f32).min(0.85);
    // A touch warmer than the flat tones: the textured path's sky light
    // tints it a little blue.
    let rgb = [rgb[0] * 1.02, rgb[1], rgb[2] * 0.965];
    BASE.number(7, pits)
        .tint(rgb)
        .seed(seed ^ (0x5f00 + tone as u32))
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
    let mut glints = geo::MeshBuilder::new();
    if f.fresh > 0.0 {
        tones.grid(
            &f,
            &rows(1.1, f.patch_end(), k),
            ((PATCH_COLUMNS * k).round() as usize).max(16),
            &|x, z| f.at(x, z),
            (0.0, 0.0),
        );
        f.holes(k, &mut tones, &mut holes);
        f.medium.discs(&f, &mut holes, &mut tones);
        if k > 0.75 {
            f.small.discs(&f, &mut holes, &mut tones);
        }
        f.glints(k, &mut glints);
    }
    lace_threads(&f, k, &mut tones);
    strands(&f, k, &mut tones);
    let mut parts = vec![Part::new(sea(f.half, v.density(), seed), water).material("glass")];
    // The water in the fresh patch's holes a touch milky (the small bubbles
    // just under it), as it is in a photo of fresh foam.
    let pools = holes.finish();
    if !pools.indices.is_empty() {
        parts.push(Part::new(pools, mix(water, foam, POOL)).material("glass"));
    }
    for (tone, b) in tones.builders.into_iter().enumerate() {
        let m = b.finish();
        if !m.indices.is_empty() {
            parts.push(Part::surfaced(
                m,
                froth(mix(water, foam, TONES[tone]), tone, seed),
            ));
        }
    }
    let m = glints.finish();
    if !m.indices.is_empty() {
        parts.push(Part::new(m, mix(water, foam, GLINT)).material("glass"));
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
        // The asset's own seed (1) is what Evani.commons counts.
        let own = tris(&make(&values().with_density(1.0), 1));
        println!("wave foam, seed 1: {own} triangles at High");
        assert!(own < 100_000, "{own} triangles at High (seed 1)");
        let Output::Parts(parts) = &high else {
            panic!("parts")
        };
        let each: Vec<usize> = parts.iter().map(|p| p.mesh.indices.len() / 3).collect();
        println!("wave foam: {h} triangles at High, {l} at Low; per part {each:?}");
        assert_eq!(
            parts.len(),
            3 + TONE_COUNT,
            "the water, the holes' water, the tones of foam and its glints"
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
        // The share of the fan's area covered by foam between d0 and d1 back
        // (not the water, nor the water in the holes).
        let share = |d0: f32, d1: f32| {
            let mut area = 0.0f32;
            for p in &parts[2..] {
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
