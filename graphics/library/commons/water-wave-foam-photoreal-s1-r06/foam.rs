//! Wave foam (`water-wave-foam`, Evani.commons column 143, photoreal): the
//! foam a broken wave leaves on the sea, lying on plain, dark, nearly flat
//! water. Along the front of the plot a dense band of fresh foam, a net of
//! foam walls round packed, rounded cells (holes) of every size, the thicker
//! walls full of small bubbles, open water flowing through it in winding
//! lanes that join its holes into pools. From about two metres back it
//! thins and breaks up, ragged, into thin lace ribbons, then lace along
//! curving wave crests, holed and broken; further back only faint, broken
//! hairlines are left along the crests, fading out at `reach`.
//!
//! The foam is a film in the water's own surface, no thicker than a sheet of
//! paper: no walls standing up, no slab. Its sheet is cut out of a
//! thickness field by marching triangles into nine close tones, from a
//! grey, see-through film up to a thick, white core, its edges thinning out
//! over their last few centimetres; its normals follow a gentle, lumpy
//! relief, so the scene's light shades soft highlights and hollows, its
//! closed bubbles are little domes, and wet glints catch the light here and
//! there. Its outlines and tone edges are placed where its fields really
//! cross each grid edge (not where a straight line between the grid's
//! nodes would), so they follow smooth curves with no stair steps, and its
//! edges are ragged at every scale, never long and even. Behind it, from
//! about two and a half metres back, a lace web lies along the wave crests:
//! cells of foam round rounded holes of water, fraying into loose threads
//! at its margins, smaller cells near and bigger far back, keeping clear of
//! the patch's own foam. The patch's holes are drawn over the sheet: each
//! the Voronoi cell of a jittered grid inset by half a wall's width (never
//! under about three pixels), rounded into a smooth blob
//! and gently bent, so the foam left between them is a net of walls, thin
//! or thick; in thick foam a cell splits into smaller round ones, in thin
//! foam two cells run into one big gap. A hole's rim thins down into it in
//! one to three narrow rings, each a lighter tone, their normals tipping
//! further into the hole towards their inner edge (the light shades them
//! darker towards the water, so the steps blend into a ramp), round the
//! open water or, now and then, round a thin grey film over the hole.
//! Behind the dense band, thin white lace ribbons wind between open gaps.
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

use evani_procedural::{Output, ParamSpec as P, Part, Values, geo, noise};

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
/// Each tone's look material: all wet, as the water is (the look's glass is
/// its white, smooth material; the foam's own colour does the rest).
const MATERIALS: [&str; TONE_COUNT] = ["glass"; TONE_COUNT];
const TONE_COUNT: usize = 9;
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

/// Draws the polygon round `middle` (a fan of wedges, open water) into `b`,
/// `lift` m over the water, only where the foam is (`edge` over zero; its
/// value at each corner in `fs`): a corner out past the foam's edge is
/// pulled in along its spoke to where the edge crosses it, so the hole's
/// outline there runs along the foam's own edge, corner by corner (never in
/// long straight cuts). A hole whose middle is past the edge is left out. A
/// hole at the foam's edge bites into it this way, never past it over the
/// open water.
fn fan_pulled(
    b: &mut geo::MeshBuilder,
    poly: &[[f32; 2]],
    fs: &[f32],
    middle: [f32; 2],
    edge: &dyn Fn(f32, f32) -> f32,
    lift: f32,
    seed: u32,
) {
    if edge(middle[0], middle[1]) < 0.0 {
        return;
    }
    let at = |v: [f32; 2]| [v[0], surface(v[0], v[1], seed) + lift, v[1]];
    let pts: Vec<[f32; 2]> = poly
        .iter()
        .zip(fs)
        .map(|(v, &f)| {
            if f >= 0.0 {
                return *v;
            }
            let p = |t: f32| {
                [
                    middle[0] + (v[0] - middle[0]) * t,
                    middle[1] + (v[1] - middle[1]) * t,
                ]
            };
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..6 {
                let m = 0.5 * (lo + hi);
                let q = p(m);
                if edge(q[0], q[1]) >= 0.0 {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            p(lo)
        })
        .collect();
    let c = b.vertex(at(middle), normal(middle[0], middle[1], seed));
    let vs: Vec<u32> = pts
        .iter()
        .map(|&v| b.vertex(at(v), normal(v[0], v[1], seed)))
        .collect();
    let n = pts.len();
    for k in 0..n {
        let k1 = (k + 1) % n;
        up(b, [c, vs[k], vs[k1]], [middle, pts[k], pts[k1]]);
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
/// out, ragged, from about 1.2 + 0.8 `fresh` m back to 1.2 + 2 `fresh` m,
/// then thin, lacy streaks trailing behind it out to about 4.5 m.
fn patch(x: f32, z: f32, d: f32, fresh: f32, seed: u32) -> (f32, f32) {
    let s = seed;
    let n = 0.8 * fbm(x * 0.32, z * 1.2, s ^ 0x61, 3) + 0.5 * fbm(x * 1.2, z * 2.2, s ^ 0x62, 2);
    // Its depth bent by noises at four scales, so its back edge is ragged
    // everywhere, in tongues and bays a metre or so across, smaller frills
    // on them and fingers of a few centimetres on those: nowhere a long,
    // even line.
    let de = d
        + 0.45 * fbm(x * 0.7, z * 0.5, s ^ 0x63, 2)
        + 0.22 * fbm(x * 2.2, z * 1.6, s ^ 0x60, 2)
        + 0.12 * fbm(x * 6.5, z * 4.5, s ^ 0x5f, 2)
        + 0.05 * fbm(x * 17.0, z * 12.0, s ^ 0x5e, 1);
    let fade = smoothstep(1.2 + 0.8 * fresh, 1.2 + 2.0 * fresh, de);
    // Along the front a dense band of foam right across, its open gaps
    // further back.
    let full = n + 0.68 - 1.35 * fade + 0.6 * (1.0 - smoothstep(1.9, 2.6, de))
        - 0.8 * smoothstep(3.3, 4.0, de);
    // The streaks: about 30 cm wide along the zero lines of a noise
    // stretched across the view, here and there, thinning out by 4.5 m.
    // Their lines are bent at every scale down to a few centimetres and
    // their edges frayed, so no edge runs straight along the view.
    let wx =
        x + 0.6 * fbm(x * 0.5, z * 0.5, s ^ 0x66, 2) + 0.2 * fbm(x * 2.0, z * 2.6, s ^ 0x56, 2);
    let wz =
        z + 0.09 * fbm(x * 1.6, z * 1.6, s ^ 0x57, 2) + 0.035 * fbm(x * 6.0, z * 6.0, s ^ 0x5d, 1);
    let line = fbm(wx * 0.22, wz * 1.5, s ^ 0x67, 3).abs();
    let here = smoothstep(-0.1, 0.25, fbm(x * 0.35, z * 0.6, s ^ 0x68, 2));
    let streak = (0.11 - line) * 3.0 * here - 0.35 * smoothstep(2.8, 4.6, de)
        + 0.12 * fbm(x * 2.5, z * 4.0, s ^ 0x69, 2)
        + 0.08 * fbm(x * 8.0, z * 9.0, s ^ 0x5c, 1);
    let streak = if fresh > 0.0 {
        streak - 0.5 * (1.0 - smoothstep(2.0, 2.8, de))
    } else {
        -1.0
    };
    let full = full.max(streak).max(web(x, z, d, fresh, seed));
    (0.8 * full, full)
}

/// The lanes of open water winding through the fresh patch (so the water
/// flows through the foam in channels, joining its holes into pools): along
/// the zero lines of two warped noises, 2 to 10 cm wide (the second's
/// narrower), none right at the front, so the dense band there stays. At
/// (x, z), `d` m back: about the distance (m) out from the nearest lane's
/// edge (negative in a lane).
fn lanes(x: f32, z: f32, d: f32, seed: u32) -> f32 {
    let s = seed;
    let (cx, cz) = (
        x + 0.35 * fbm(x * 0.8, z * 0.8, s ^ 0x7a, 2),
        z + 0.25 * fbm(x * 0.8 + 3.3, z * 0.8, s ^ 0x7b, 2),
    );
    // Each noise's value over its usual slope: about metres off its line.
    let l1 = fbm(cx * 0.6, cz * 0.95, s ^ 0x7c, 2).abs() / 0.75;
    let l2 = fbm(cx * 1.0 + 7.7, cz * 0.7, s ^ 0x7d, 2).abs() / 0.95;
    let front = 1.0 - smoothstep(1.5, 2.3, d);
    let wide = (0.01 + 0.04 * (0.5 + 0.5 * fbm(x * 0.9, z * 1.1, s ^ 0x7e, 2))) * (1.0 - front);
    (l1 - wide).min(l2 - 0.4 * wide) + 0.3 * front
}

/// Behind the dense band (2.3 to 5.4 m back), lace: foam ribbons 10 to 25 cm
/// wide (half that far back) along the winding zero lines of a noise, round
/// open gaps half a metre to a metre and a half across, here and there; how
/// full of foam it is at (x, z), `d` m back, as [`patch`] (negative off the
/// lace).
fn web(x: f32, z: f32, d: f32, fresh: f32, seed: u32) -> f32 {
    let s = seed;
    if fresh > 0.0 {
        let f = |x: f32, z: f32| {
            let (wx, wz) = (
                x + 0.3 * fbm(x * 0.9, z * 0.9, s ^ 0x6c, 2),
                z + 0.2 * fbm(x * 0.9 + 5.1, z * 0.9, s ^ 0x6d, 2),
            );
            fbm(wx * 0.9, wz * 1.6, s ^ 0x6e, 2)
        };
        // How far off the line (m): the noise over its slope, so a ribbon
        // keeps its width (no blobs where the noise is flat).
        const E: f32 = 0.02;
        let (gx, gz) = (
            (f(x + E, z) - f(x - E, z)) / (2.0 * E),
            (f(x, z + E) - f(x, z - E)) / (2.0 * E),
        );
        let off = f(x, z).abs() / (gx * gx + gz * gz).sqrt().max(0.4);
        // Half its width (m): 4 to 9 cm, a third of that far back.
        let half = (0.04 + 0.05 * (0.5 + 0.5 * fbm(x * 0.7, z * 1.3, s ^ 0x6f, 2)))
            * (1.0 - 0.65 * smoothstep(3.0, 5.0, d));
        let rise = 0.12 * (d - 3.0).max(0.0);
        // Where it starts and ends, ragged as the patch's edge is.
        let dr = d
            + 0.25 * fbm(x * 2.2, z * 1.6, s ^ 0x60, 2)
            + 0.12 * fbm(x * 6.5, z * 4.5, s ^ 0x5f, 2);
        let here = smoothstep(-0.3 + rise, 0.1 + rise, fbm(x * 0.4, z * 0.8, s ^ 0x70, 2))
            * smoothstep(2.3, 2.8, dr)
            * (1.0 - smoothstep(4.8, 5.4, dr));
        // Off the lace (outside its band, or where it is not), clearly none.
        (half - off) * 4.0 * here - 0.5 * (1.0 - here)
    } else {
        -1.0
    }
}

/// Half a wall's width (m) in the fresh patch where it is `full` (`h`: the
/// cell's own hash): deep in it walls of every width, some thick (full of
/// small bubbles); at its margins only thin threads of lace.
fn wall_w(full: f32, h: f32) -> f32 {
    let thin = 0.0025 + 0.009 * h;
    let thick = 0.006 + 0.014 * h + 0.06 * h * h * h;
    thin + (thick - thin) * smoothstep(-0.05, 0.55, full)
}

/// The chance that a cell of a net, centred at `p`, runs into its
/// neighbour (a big gap): in the fresh patch (`in_patch`) more where its
/// foam is thin and never in the dense band along the front; never in the
/// lace ribbons (their holes are already big on their narrow ribbons).
fn gap_want(p: [f32; 2], half: f32, fresh: f32, seed: u32, in_patch: bool) -> f32 {
    if !in_patch {
        return 0.0;
    }
    let d = half - p[1];
    // Only a cell whose own hole is drawn runs on (else its neighbour's
    // hole would be lost with it).
    if d > 1.2 + 4.4 * fresh || p[0].abs() > (0.65 + 0.62 * d).min(half) {
        return 0.0;
    }
    let (o, full) = patch(p[0], p[1], d, fresh, seed);
    if o < 0.0 || (full > 0.0 && full <= web(p[0], p[1], d, fresh, seed) + 1e-6) {
        return 0.0;
    }
    (0.05 + 0.35 * (1.0 - smoothstep(0.0, 0.6, full))) * smoothstep(2.1, 2.8, d)
}

/// The fresh patch's net: holes about 22 cm apart.
const NET_CELL: f32 = 0.22;
/// The lace ribbons' net: holes about half a metre apart.
const BAND_CELL: f32 = 0.32;

/// The foam's fields and nets.
struct Field {
    half: f32,
    reach: f32,
    fresh: f32,
    lace: f32,
    seed: u32,
    /// The fresh patch's holes...
    net: Cells,
    /// ...the lace ribbons' ones...
    band_net: Cells,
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
            bend: 0.05,
            freq: 3.0,
        };
        let band_net = Cells {
            cell: BAND_CELL,
            seed: s ^ 0x34,
            bend: 0.1,
            freq: 1.3,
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
        let want = move |p: [f32; 2]| gap_want(p, half, fresh, s, true);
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
            (wall_w(full, h) - 1.15 * e - 0.002 + bite)
                .min(o - 0.004)
                .min(lanes(x, z, half - z, s) - 0.01)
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
            band_net,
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

    /// A crest's gap field: where it is under zero the crest has broken off.
    fn crest_gap(&self, wx: f32, wz: f32, d: f32) -> f32 {
        (0.32 - 0.0065 * d) - fbm(wx * 0.11, wz * 0.28, self.seed ^ 0x43, 2)
    }

    /// The lace ribbons at (x, z), as [`Field::at`]: a ribbon of foam along
    /// a crest line, 10 cm to a metre wide (wider in its clumps), broken
    /// where the crest is; its holes are drawn over it ([`Field::holes`]).
    fn band(&self, x: f32, z: f32) -> [f32; 3] {
        let d = self.back(z);
        if self.lace <= 0.0 || !(BAND_START..=BAND_END).contains(&d) {
            return [-1.0, 1.0, 0.0];
        }
        let s = self.seed;
        let (wx, wz) = self.warp(x, z);
        let c = self.crest(wx, wz);
        // How far from the crest line (m): its value over its slope.
        let e = 0.08;
        let gx = (self.crest_at(x + e, z) - self.crest_at(x - e, z)) / (2.0 * e);
        let gz = (self.crest_at(x, z + e) - self.crest_at(x, z - e)) / (2.0 * e);
        let off = c.abs() / (gx * gx + gz * gz).sqrt().max(0.02);
        let clump = smoothstep(-0.15, 0.5, fbm(wx * 0.3, wz * 0.6, s ^ 0x46, 3));
        let on = smoothstep(0.0, 0.12, self.crest_gap(wx, wz, d));
        let grow =
            smoothstep(BAND_START, BAND_START + 2.0, d) * (1.0 - smoothstep(11.0, BAND_END, d));
        let fray = 0.2 + 1.6 * (0.5 + 0.5 * fbm(wx * 1.5, wz * 3.0, s ^ 0x47, 2));
        // Less a pixel and a half (seen along the view), so where a ribbon
        // would thin to a hairline it ends instead (the web's threads are
        // the thin lace there).
        let hw = (0.4 * clump - 0.02) * fray * on * grow * self.lace - 1.5 * px(d).1;
        // Its edge frayed into threads by a fine noise (no flat border).
        let threads = fbm(wx * 4.0, wz * 7.0, s ^ 0x48, 2);
        let inside = hw - off - 0.07 * threads.max(0.0);
        let outline = inside.min((self.spread(d) - x.abs()) * 0.1);
        let t = (0.2 + 0.55 * clump * smoothstep(0.0, 0.25, inside))
            * smoothstep(0.0, 0.05, inside + 0.02)
            * (1.0 - 0.45 * smoothstep(7.0, 20.0, d));
        [outline, 1.0, t]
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
        let wide = 0.12 + 0.4 * (0.5 + 0.5 * fbm(wx * 0.3, wz * 0.55, s ^ 0x84, 2));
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
        let wide2 = 0.06 + 0.18 * (0.5 + 0.5 * fbm(wx * 0.45, wz * 0.8, s ^ 0x88, 2));
        let near2 = 1.0 - smoothstep(0.35 * wide2, wide2, off2);
        let here2 = smoothstep(-0.05, 0.3, fbm(wx * 0.35, wz * 0.7, s ^ 0x87, 2));
        // Close behind the dense foam, the web almost everywhere: the
        // pools of water left as the foam breaks up.
        let close = (1.0 - smoothstep(3.2, 4.6, d))
            * smoothstep(-0.35, 0.15, fbm(wx * 0.6, wz * 1.1, s ^ 0x89, 2));
        (near * on * (0.3 + 0.7 * patchy))
            .max(0.75 * near2 * here2)
            .max(0.8 * close)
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
    /// `full`: a grey film fraying out past its edge, lighter foam in it and
    /// thick white foam deep in it, in soft puffs.
    fn sheet_t(&self, x: f32, z: f32, full: f32) -> f32 {
        let s = self.seed;
        if full < 0.0 {
            return 0.12 + 0.05 * fbm(x * 6.0, z * 6.0, s ^ 0x65, 2);
        }
        (0.2 + 0.3 * smoothstep(0.0, 0.5, full)
            + 0.55 * fbm(x * 1.7, z * 1.7, s ^ 0x64, 2)
            + 0.18 * fbm(x * 5.0, z * 5.0, s ^ 0x65, 2))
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
        let lane = lanes(x, z, d, self.seed);
        let side = self.spread(d) - x.abs() - 0.02;
        let outline = (o + 0.05)
            .min(lane)
            .min(d - 1.2)
            .min(side)
            .min(self.half - 0.2 - x.abs());
        // The foam thins out over its last 5 to 30 cm, frayed into threads
        // by a fine noise, so its edge fades through every tone into the
        // water instead of ending crisply.
        let s = self.seed;
        let fray = 0.03 + 0.12 * (0.5 + 0.5 * fbm(x * 2.2, z * 3.5, s ^ 0x6a, 2));
        let thread = (0.5
            + 0.5
                * (0.6 * fbm(x * 3.0, z * 3.0, s ^ 0x6b, 2)
                    + 0.5 * fbm(x * 12.0, z * 10.0, s ^ 0x58, 1)))
        .clamp(0.0, 1.0);
        let mut t = self.sheet_t(x, z, full);
        // The lace ribbons: white foam, frayed over only their last few
        // centimetres.
        let wb = web(x, z, d, self.fresh, s);
        let fray = if wb > 0.0 && wb >= full - 1e-6 {
            t = t.max(
                (0.55 + 0.4 * smoothstep(0.0, 0.25, wb)) * (1.0 - 0.35 * smoothstep(3.0, 5.2, d)),
            );
            0.25 * fray
        } else {
            fray
        };
        // At a lane's edge it thins out over only 2 to 4 cm.
        let taper = smoothstep(0.0, fray, o + 0.05 - 0.06 * thread)
            * smoothstep(0.0, 0.02 + 0.02 * thread, lane);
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
        let want = |p: [f32; 2]| gap_want(p, self.half, self.fresh, self.seed, true);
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

    /// The holes: the fresh patch's net (`fresh`) or the lace ribbons' one,
    /// each drawn where its cell's middle is in or near the foam, in three
    /// sizes: now and then two cells run into one big gap (their wall
    /// gone), more where the foam is thin; in thick foam near the front most
    /// cells split into two to four smaller, round ones with thin walls
    /// between; the rest one hole a cell, every one rounded into a smooth
    /// blob. A hole wholly in the foam thins into the water through its rim
    /// (one to three narrow rings, their tones stepping evenly down from the
    /// foam's round it), round open water or, now and then, a grey film; one
    /// at the foam's edge or a lane's is only open water, biting into the
    /// edge, so the lane's water and its run together.
    fn holes(&self, fresh: bool, k: f32, tones: &mut Tones, water: &mut geo::MeshBuilder) {
        let net = if fresh { &self.net } else { &self.band_net };
        let c = net.cell;
        let (d0, d1) = if fresh {
            (1.15, self.patch_end())
        } else {
            (BAND_START, BAND_END.min(self.reach))
        };
        let (z0, z1) = (self.half - d1, self.half - d0);
        let xh = self.spread(d1) + c;
        let want = |p: [f32; 2]| gap_want(p, self.half, self.fresh, self.seed, fresh);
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
                let (o, w, t, full) = if fresh {
                    let (o, full) = patch(p[0], p[1], d, self.fresh, self.seed);
                    if full > 0.0 && full <= web(p[0], p[1], d, self.fresh, self.seed) + 1e-6 {
                        // In the lace ribbons: no holes, only bubbles.
                        continue;
                    }
                    if gone.is_none() && h2 > 0.82 && full > 0.3 {
                        // A solid lump of foam: no hole.
                        continue;
                    }
                    // No wall thinner than about three pixels: thinner, it
                    // flickers in and out, so neighbouring holes seem to
                    // overlap like two layers.
                    (
                        o,
                        wall_w(full, h).max(1.5 * px(d).0),
                        self.sheet_t(p[0], p[1], full),
                        full,
                    )
                } else {
                    let [o, _, t] = self.band(p[0], p[1]);
                    (o, -0.03 + 0.04 * h + 0.05 * t, t, 0.0)
                };
                if o < -0.5 * c {
                    continue;
                }
                let poly = net.hole(a, b, w, gone);
                if poly.len() < 3 {
                    continue;
                }
                let hs = noise::hash2(a, b, net.seed ^ 0x5e11);
                let pieces = if fresh
                    && gone.is_none()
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
                    let (outline, middle, r) = net.shape(poly, 7.0 * px(d).0 / k, round);
                    // Where the foam's sheet is (a few millimetres in from
                    // its outline, the lanes' too, so a hole never shows
                    // past it over the water).
                    // Only where the sheet is drawn: in its outline and
                    // thick enough for its first tone (where it is thinner,
                    // the water under it shows, and a hole's water lying
                    // over that would show its own edge there, like a
                    // second layer).
                    let edge = |x: f32, z: f32| {
                        let [o, _, t] = if fresh {
                            self.at(x, z)
                        } else {
                            self.band(x, z)
                        };
                        o.min(0.15 * (t - LEVELS[0] - 0.02)) - 0.006
                    };
                    let fs: Vec<f32> = outline.iter().map(|v| edge(v[0], v[1])).collect();
                    let lift = (if fresh { 0.0006 } else { 0.0012 }) + 0.0002 * d;
                    if fs.iter().all(|&f| f < 0.0) {
                        continue;
                    }
                    if fs.iter().any(|&f| f < 0.0) {
                        // At the foam's edge (or a lane's) a hole is rimless
                        // open water cut to the foam, so it runs into the
                        // water past it. It lies a little over the rimmed
                        // ones, so where it runs into one it covers that rim.
                        fan_pulled(
                            water,
                            &outline,
                            &fs,
                            middle,
                            &edge,
                            lift + 0.0003,
                            self.seed,
                        );
                        continue;
                    }
                    let hr = noise::hash2(a + 31 * i as i32, b, net.seed ^ 0x51f1);
                    // The rim: 2 to 5 cm of the way in (at most 60
                    // percent).
                    let rim = ((0.25 + 0.3 * hr) * r).clamp(0.02, 0.05).min(0.6 * r) / r.max(1e-4);
                    // A ring every 3 or so pixels of it on screen (one to
                    // four), their tones stepping evenly down from the
                    // foam's round it towards the water's: a smooth ramp.
                    let wide = rim * r / px(d).0 * k;
                    let count = ((wide / 3.0).round() as usize).clamp(1, 3);
                    // In thin foam a hole is plain open water (a rim there
                    // would be no lighter than the film round it).
                    let top = Tones::tone_of(t).unwrap_or(0);
                    let rims: Vec<usize> = if hr < 0.8 && w > 0.004 && top >= 3 {
                        (0..count)
                            .map(|i| top * (count - i) / (count + 1))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let film = !rims.is_empty() && top >= 4 && h2 < 0.08;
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

/// The foam's lumpy relief at (x, z): the surface's normal tipped by up to
/// about `amp` / 2 down the slopes of a gentle, lumpy height (lumps about
/// 14 and 28 cm across), smooth enough for the grid's corners to follow
/// (no facets), so the scene's light gives the foam soft highlights and
/// hollows.
fn domed(x: f32, z: f32, amp: f32, seed: u32) -> [f32; 3] {
    let n = normal(x, z, seed);
    if amp <= 0.0 {
        return n;
    }
    let h = |x: f32, z: f32| {
        fbm(x * 7.0, z * 7.0, seed ^ 0xd0e1, 1) + 0.8 * fbm(x * 3.5, z * 3.5, seed ^ 0xd0e2, 1)
    };
    const E: f32 = 0.004;
    let gx = (h(x + E, z) - h(x - E, z)) / (2.0 * E);
    let gz = (h(x, z + E) - h(x, z - E)) / (2.0 * E);
    let k = 0.03 * amp;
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
        if nd.iter().all(|n| n[2] < 0.0) || nd.iter().all(|n| n[4] < LEVELS[0]) {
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
        for (tone, &a) in LEVELS.iter().enumerate() {
            let (a, b) = (a, LEVELS.get(tone + 1).copied().unwrap_or(f32::MAX));
            if hi < a || lo >= b {
                continue;
            }
            let mut poly = if lo >= a {
                rest.clone()
            } else {
                self.clip(&rest, t, 2, a, tone as u8, true, at)
            };
            if hi >= b {
                poly = self.clip(&poly, t, 2, b, tone as u8 + 1, false, at);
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
/// Where the lace bands start and end (m back from the front).
const BAND_START: f32 = 3.2;
const BAND_END: f32 = 24.0;
/// The fresh patch grid's columns across the fan (at High)...
const PATCH_COLUMNS: f32 = 190.0;
/// ...and its rows' spacing on screen (pixels, at High).
const PATCH_PITCH: f32 = 9.0;

/// The lace web of the middle distance (about 2.5 to 24 m back): along the
/// wave crests, in winding bands a quarter of a metre to a metre wide,
/// broken here and there, foam lace round open cells of water, as the foam
/// a wave left behind is drawn out into a net. Its cells are a jittered
/// grid's Voronoi cells (four nets, cells of 12, 20, 32 and 50 cm, the
/// bigger further back). In the band's body a cell is a patch of foam with
/// a rounded hole of open water over it, inset from each wall by one to two
/// pixels as seen across that wall, so neighbouring cells leave thin walls
/// between their holes, thickening where three meet; at its margins only
/// some walls are left, as loose threads (ribbons a pixel or two wide).
/// Every corner is bent by the same gentle warp, so the web stays joined.
/// None where the fresh patch's own foam or the lace ribbons are.
fn lace_web(f: &Field, k: f32, tones: &mut Tones, water: &mut geo::MeshBuilder) {
    if f.lace <= 0.0 || k <= 0.0 {
        return;
    }
    let s = f.seed;
    for (cell, d0, d1, salt) in [
        (0.12f32, 2.0f32, 8.0f32, 0x81u32),
        (0.2, 6.5, 12.5, 0x82),
        (0.32, 11.0, 18.0, 0x83),
        (0.5, 16.0, 24.0, 0x86),
    ] {
        let d1 = d1.min(f.reach);
        if d1 <= d0 + 1.0 {
            continue;
        }
        let net = Cells {
            cell,
            seed: s ^ salt,
            bend: 0.0,
            freq: 1.0,
        };
        let (z0, z1) = (f.half - d1, f.half - d0);
        let xh = f.spread(d1);
        let bend = |p: [f32; 2]| -> [f32; 2] {
            let (u, v) = (p[0] / cell, p[1] / cell);
            [
                p[0] + 0.25 * cell * fbm(u * 1.3, v * 1.3, s ^ salt ^ 0x5a5a, 2),
                p[1] + 0.25 * cell * fbm(u * 1.3 + 4.7, v * 1.3, s ^ salt ^ 0xa5a5, 2),
            ]
        };
        // Whether the fresh patch's own foam or the lace ribbons are at a
        // point (or within 3 cm of it): the web keeps clear of them, so it
        // never lies over them like a second layer.
        let taken = |p: [f32; 2]| -> bool {
            let [o, _, t] = f.at(p[0], p[1]);
            let [ob, _, tb] = f.band(p[0], p[1]);
            (o > -0.03 && t >= LEVELS[0]) || (ob > -0.03 && tb >= LEVELS[0])
        };
        // How much lace there is at a point.
        let mask = |p: [f32; 2]| -> f32 {
            let d = f.back(p[1]);
            if d < d0 || d > d1 || p[0].abs() > 0.97 * f.spread(d) || taken(p) {
                return 0.0;
            }
            smoothstep(d0, d0 + 1.0, d)
                * (1.0 - smoothstep(d1 - 2.0, d1, d))
                * f.web_mask(p[0], p[1], d)
        };
        let (a0, b0) = (
            (-xh / cell).floor() as i32 - 2,
            (z0 / cell).floor() as i32 - 2,
        );
        let (na, nb) = (
            (xh / cell).ceil() as i32 + 2 - a0 + 1,
            (z1 / cell).ceil() as i32 + 2 - b0 + 1,
        );
        // Each cell's mask at its site (none if any of its corners is
        // taken), and whether it would be a lace cell...
        let cells: Vec<(f32, bool)> = (0..nb)
            .flat_map(|j| (0..na).map(move |i| (a0 + i, b0 + j)))
            .map(|(a, b)| {
                let mut on = mask(net.site(a, b));
                if on > 0.0 && net.hole(a, b, 0.0, None).into_iter().any(&taken) {
                    on = 0.0;
                }
                (
                    on,
                    noise::hash2(a, b, s ^ salt ^ 0x79) < smoothstep(0.3, 0.6, on),
                )
            })
            .collect();
        // ...which it is when at least two of the eight round it would be
        // too (no lone cells, like rings floating on the water).
        let lace: Vec<bool> = (0..nb * na)
            .map(|k| {
                let (i, j) = (k % na, k / na);
                cells[k as usize].1
                    && (-1..=1)
                        .flat_map(|dj| (-1..=1).map(move |di| (i + di, j + dj)))
                        .filter(|&(x, y)| {
                            (x, y) != (i, j)
                                && x >= 0
                                && y >= 0
                                && x < na
                                && y < nb
                                && cells[(y * na + x) as usize].1
                        })
                        .count()
                        >= 2
            })
            .collect();
        let solid = |a: i32, b: i32| -> bool {
            let (i, j) = (a - a0, b - b0);
            i >= 0 && j >= 0 && i < na && j < nb && lace[(j * na + i) as usize]
        };
        let at = |v: [f32; 2], up: f32| [v[0], surface(v[0], v[1], s) + up, v[1]];
        for b in b0 + 1..b0 + nb - 1 {
            for a in a0 + 1..a0 + na - 1 {
                let p = net.site(a, b);
                let d = f.back(p[1]);
                let far = smoothstep(6.0, 22.0, d);
                let lift = 0.0016 + 0.00025 * d;
                let poly = net.hole(a, b, 0.0, None);
                let n = poly.len();
                if n < 3 {
                    continue;
                }
                if solid(a, b) {
                    let on = cells[((b - b0) * na + a - a0) as usize].0;
                    let (pxx, pzz) = px(d);
                    // Half a wall, in pixels.
                    let wpx = (0.75 + 0.9 * on)
                        * (1.0 - 0.3 * far)
                        * (1.0 + 0.8 * (1.0 - smoothstep(2.6, 5.0, d)))
                        * (0.8 + 0.4 * noise::hash2(a, b, s ^ salt ^ 0x78))
                        * f.lace.min(1.5);
                    // Its hole: the cell inset from each wall by `wpx`
                    // pixels as seen across that wall.
                    let r = 3.5 * cell;
                    let mut hole = vec![
                        [p[0] - r, p[1] + r],
                        [p[0] + r, p[1] + r],
                        [p[0] + r, p[1] - r],
                        [p[0] - r, p[1] - r],
                    ];
                    for db in -2..=2 {
                        for da in -2..=2 {
                            if (da, db) == (0, 0) || hole.len() < 3 {
                                continue;
                            }
                            let q = net.site(a + da, b + db);
                            let (nx, nz) = (q[0] - p[0], q[1] - p[1]);
                            let l = (nx * nx + nz * nz).sqrt().max(1e-6);
                            let (nx, nz) = (nx / l, nz / l);
                            let wm = wpx * ((nx * pxx).powi(2) + (nz * pzz).powi(2)).sqrt();
                            hole = clip_half(&hole, p, [nx, nz], 0.5 * l - wm);
                        }
                    }
                    let Some(tone) = Tones::tone_of((0.45 + 0.3 * on) * (1.0 - 0.3 * far)) else {
                        continue;
                    };
                    // The foam: the whole cell, each wall bent (in two
                    // pieces in the nearer nets, where a wall is longer on
                    // screen).
                    let mut rim: Vec<[f32; 2]> = Vec::with_capacity(2 * n);
                    for i in 0..n {
                        let (e0, e1) = (poly[i], poly[(i + 1) % n]);
                        rim.push(bend(e0));
                        if cell < 0.3 {
                            rim.push(bend([0.5 * (e0[0] + e1[0]), 0.5 * (e0[1] + e1[1])]));
                        }
                    }
                    let mid = bend(p);
                    let bld = &mut tones.builders[tone];
                    let c = bld.vertex(at(mid, lift), normal(mid[0], mid[1], s));
                    let vs: Vec<u32> = rim
                        .iter()
                        .map(|&v| bld.vertex(at(v, lift), domed(v[0], v[1], RELIEF[tone], s)))
                        .collect();
                    for i in 0..vs.len() {
                        let i1 = (i + 1) % vs.len();
                        up(bld, [c, vs[i], vs[i1]], [mid, rim[i], rim[i1]]);
                    }
                    // The hole over it: open water, rounded, a corner about
                    // every 8 pixels round it.
                    if hole.len() >= 3 {
                        let round: Vec<[f32; 2]> = rounded(&hole, 8.0 * pxx / k, 0.5)
                            .into_iter()
                            .map(bend)
                            .collect();
                        let m = round.len() as f32;
                        let hc = round
                            .iter()
                            .fold([0.0f32; 2], |a, v| [a[0] + v[0] / m, a[1] + v[1] / m]);
                        let c = water.vertex(at(hc, lift + 0.0004), normal(hc[0], hc[1], s));
                        let vs: Vec<u32> = round
                            .iter()
                            .map(|&v| water.vertex(at(v, lift + 0.0004), normal(v[0], v[1], s)))
                            .collect();
                        for i in 0..vs.len() {
                            let i1 = (i + 1) % vs.len();
                            up(water, [c, vs[i], vs[i1]], [hc, round[i], round[i1]]);
                        }
                    }
                    continue;
                }
                // Not a lace cell: loose threads along some of its walls,
                // each drawn once, by the lower of the two cells it parts
                // (the other's site is this one's mirrored in it), and none
                // along a lace cell (its foam is the edge there).
                for i in 0..n {
                    let (e0, e1) = (poly[i], poly[(i + 1) % n]);
                    let (ex, ez) = (e1[0] - e0[0], e1[1] - e0[1]);
                    let l = (ex * ex + ez * ez).sqrt();
                    if l < 1e-4 {
                        continue;
                    }
                    let mid = [0.5 * (e0[0] + e1[0]), 0.5 * (e0[1] + e1[1])];
                    let nn = [ez / l, -ex / l];
                    let t = (mid[0] - p[0]) * nn[0] + (mid[1] - p[1]) * nn[1];
                    let q = [p[0] + 2.0 * t * nn[0], p[1] + 2.0 * t * nn[1]];
                    let (ob, oa) = ((q[1] / cell).floor() as i32, (q[0] / cell).floor() as i32);
                    if (ob, oa) < (b, a) || solid(oa, ob) {
                        continue;
                    }
                    let on = mask(mid);
                    let dm = f.back(mid[1]);
                    // Fewer close up, where a lone thread is long on screen.
                    let id = (a.wrapping_mul(8).wrapping_add(i as i32), b);
                    if noise::hash2(id.0, id.1, s ^ salt ^ 0x77)
                        > smoothstep(0.2, 0.55, on) * (0.1 + 0.9 * smoothstep(3.5, 6.0, dm))
                        || taken(e0)
                        || taken(e1)
                    {
                        continue;
                    }
                    let far = smoothstep(6.0, 22.0, dm);
                    let w = (1.0 + 1.6 * on)
                        * (1.0 - 0.4 * far)
                        * (1.0 + 0.8 * (1.0 - smoothstep(2.6, 5.0, dm)))
                        * (0.7 + 0.6 * noise::hash2(id.0, id.1, s ^ salt ^ 0x7a))
                        * f.lace.min(1.5);
                    let Some(tone) = Tones::tone_of((0.4 + 0.4 * on) * (1.0 - 0.3 * far)) else {
                        continue;
                    };
                    let pts = [e0, mid, e1].map(bend);
                    for j in 0..2 {
                        tones.ribbon(tone, pts[j], pts[j + 1], w, lift, s);
                    }
                }
            }
        }
    }
}

/// The lace and the streaks behind the fresh patch, as ribbons along the
/// zero lines of two warped noises: long, sinuous crest lines (stretched
/// across the view, bent by the warp) and a finer net of lace hugging them.
/// A crest line swells into a bright clump here and there and breaks off
/// in gaps, more and more further back, until only faint, broken hairlines
/// are left; widths are in screen pixels of the laid-out view, so a strand
/// is as thin seen across as seen along.
fn strands(f: &Field, k: f32, tones: &mut Tones) {
    let d0 = 3.0;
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
    // They grow out of the fresh patch as it breaks up.
    let grow = smoothstep(3.0, 4.8, d);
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
        let on = smoothstep(0.0, 0.12, gap - 0.006 * (d - 15.0).max(0.0));
        if side && d > 20.0 {
            return;
        }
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
    // No thin lines in the middle distance (the lace web is the lace there:
    // only bright clumps); only far back, where the last lines fade out, a pixel or two.
    if w < 0.8 + 3.4 * (1.0 - smoothstep(13.0, 21.0, d)) {
        return;
    }
    let lift = 0.0015 + 0.00025 * d;
    // Mostly a grey, thin film the water shows through; a lighter core in
    // the nearer clumps only.
    if w > 3.5 && dens >= 0.55 && d < 18.0 {
        if let Some(t) = Tones::tone_of(dens * 0.35) {
            tones.ribbon(t, a, b, w, lift, s);
        }
        if let Some(t) = Tones::tone_of(dens * 0.8) {
            tones.ribbon(t, a, b, w * 0.5, lift + 0.0008 + 0.0001 * d, s);
        }
    } else if let Some(t) = Tones::tone_of(dens * 0.55) {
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
    let mut glints = geo::MeshBuilder::new();
    if f.fresh > 0.0 {
        tones.grid(
            &f,
            &rows(1.1, f.patch_end(), k),
            ((PATCH_COLUMNS * k).round() as usize).max(16),
            &|x, z| f.at(x, z),
            (0.0, 0.0),
        );
        f.holes(true, k, &mut tones, &mut holes);
        f.medium.discs(&f, &mut holes, &mut tones);
        if k > 0.75 {
            f.small.discs(&f, &mut holes, &mut tones);
        }
        f.glints(k, &mut glints);
    }
    if f.lace > 0.0 && BAND_START < f.reach {
        // The lace ribbons: rows about 5 pixels apart, just over the
        // patch where they cross it.
        let mut ds = vec![BAND_START];
        while let Some(&d) = ds.last().filter(|&&d| d < BAND_END.min(f.reach)) {
            ds.push((d + (5.0 * px(d).1 / k).max(0.005)).min(BAND_END.min(f.reach)));
        }
        tones.grid(
            &f,
            &ds,
            ((210.0 * k).round() as usize).max(16),
            &|x, z| f.band(x, z),
            (0.0003, 0.0001),
        );
        f.holes(false, k, &mut tones, &mut holes);
    }
    lace_web(&f, k, &mut tones, &mut holes);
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
            2 + TONE_COUNT,
            "the water, the tones of foam and its glints"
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
