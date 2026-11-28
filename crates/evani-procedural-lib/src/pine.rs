//! Pine trees, photoreal (category 5; Evani.commons column 98, round 1,
//! 2026-11-25): a group of three conifers as the reference shows them, a
//! tall old one in front with a smaller slender one behind it on the left
//! and a young one on the right, each a narrow cone of layered, drooping
//! boughs whose tips turn up.
//!
//! Built from its two blocks, never drawing them itself: the trunk, roots
//! and boughs wear the pine bark block's own paint and the needle sprays the
//! pine needles block's own ([`crate::pine_paint`]: `material:bark.pine`
//! and `material:needle.pine`, each its folded version; the sprays are
//! drawn from both faces).
//!
//! Each tree: a straight, slightly swaying trunk tapering from a flared foot
//! (five or six buttress roots, each its own tube sinking into the ground)
//! to a thin leader; its bark carries broad low ridges in the mesh and the
//! bark block's plated paint, one turn of the pattern round the trunk, so
//! the plates stay a few centimetres across at any girth. From a share of
//! the height up, whorls of four to six boughs (and a shorter bough or two
//! between whorls) leave the trunk round it, each whorl turned on from the
//! last; the boughs droop low on the crown and rise near the top, sag along
//! their length and turn their tips up. The inner part of every bough is
//! bare, so the trunk and bough bases show between the tiers, as on the
//! reference. Out along it the bough and its side shoots (fanning off left
//! and right in the bough's plane, hanging a little) are clothed in flat
//! sprays of needles: along each shoot a row of pointed needle clusters
//! each side, leaning forward so they overlap into a serrated brush, with
//! smaller ones up and down so the spray has depth. Sprays on the crown's
//! outside are lit from above and out; those deep inside turn their light
//! normal down, so the crown is dark between its tiers. The last part of
//! every shoot is the young, lighter growth.
//!
//! Inspired by SeedThree's and threejs-trees' ideas (a trunk and recursive
//! branches, foliage at the tips) and three.js (MIT) TubeGeometry's rings
//! along a path; written fresh here.

use evani_procedural::geo::{Mesh, normalize};
use evani_procedural::{Output, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}

const UP: V3 = [0.0, 1.0, 0.0];

/// The shape of one tree.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    /// Height (m).
    pub height: f32,
    /// The crown's widest radius over the height.
    pub spread: f32,
    /// Where the lowest boughs leave the trunk, as a share of the height.
    pub crown: f32,
    /// Where the crown is widest, as a share of the crown's own height.
    pub peak: f32,
    /// The trunk's radius above its flare over the height.
    pub girth: f32,
    /// Tier density (1 High .. 0.25 Lite): how close the needle clusters
    /// and side shoots grow and how many sides the tubes have.
    pub density: f32,
}

/// The tree's parts, each with its uvs: the wood (trunk, roots and boughs),
/// the needle sprays and the young needles at the shoots' tips.
#[derive(Debug, Default)]
pub struct Tree {
    pub wood: Mesh,
    pub wood_uv: Vec<[f32; 2]>,
    pub needles: Mesh,
    pub needle_uv: Vec<[f32; 2]>,
    pub young: Mesh,
    pub young_uv: Vec<[f32; 2]>,
}

impl Tree {
    /// `o` moved by `at` and turned `yaw` round y.
    fn append(&mut self, o: &Tree, at: V3, yaw: f32) {
        let (sy, cy) = yaw.sin_cos();
        let tr = |v: &[f32; 6]| -> [f32; 6] {
            [
                v[0] * cy + v[2] * sy + at[0],
                v[1] + at[1],
                -v[0] * sy + v[2] * cy + at[2],
                v[3] * cy + v[5] * sy,
                v[4],
                -v[3] * sy + v[5] * cy,
            ]
        };
        for (dst, duv, src, suv) in [
            (&mut self.wood, &mut self.wood_uv, &o.wood, &o.wood_uv),
            (
                &mut self.needles,
                &mut self.needle_uv,
                &o.needles,
                &o.needle_uv,
            ),
            (&mut self.young, &mut self.young_uv, &o.young, &o.young_uv),
        ] {
            let base = dst.vertices.len() as u32;
            dst.vertices.extend(src.vertices.iter().map(tr));
            dst.indices.extend(src.indices.iter().map(|i| i + base));
            duv.extend_from_slice(suv);
        }
    }
}

/// A tube along `path` with `radius[i]` at each point and `sides` round,
/// its rings carried along the path so it never twists. Its uv is laid as
/// the bark recipe wants it: u once round the tube per uv unit (so the
/// pattern wraps without a seam), v along it in turns of the girth the
/// thickest ring has, so the plates keep their shape as the tube tapers;
/// both times `scale` (the paint's metres per uv unit, which the layout
/// divides by again). `disp(i, a)` moves ring `i`'s point at angle `a` out
/// (m).
fn tube(
    mesh: &mut Mesh,
    uvs: &mut Vec<[f32; 2]>,
    path: &[V3],
    radius: &[f32],
    sides: u32,
    scale: f32,
    disp: &dyn Fn(usize, f32) -> f32,
) {
    let n = path.len().min(radius.len());
    if n < 2 {
        return;
    }
    let s = sides.clamp(3, 64) as usize;
    let tangent = |i: usize| normalize(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
    let t0 = tangent(0);
    let mut nrm = normalize(cross(
        t0,
        if t0[1].abs() < 0.9 {
            UP
        } else {
            [1.0, 0.0, 0.0]
        },
    ));
    let r_max = radius[..n].iter().fold(0.0f32, |a, r| a.max(*r)).max(1e-3);
    let girth = sh::TAU * r_max;
    let mut grid: Vec<V3> = Vec::with_capacity(n * s);
    let mut vs: Vec<f32> = Vec::with_capacity(n);
    let mut along = 0.0f32;
    for i in 0..n {
        let tg = tangent(i);
        nrm = normalize(sub(nrm, mul(tg, dot(nrm, tg))));
        let bin = cross(tg, nrm);
        if i > 0 {
            // Thinner up the tube, the plates shorten with the girth.
            along += length(sub(path[i], path[i - 1])) * r_max
                / radius[i].max(radius[i - 1]).max(r_max * 0.2);
        }
        vs.push(along / girth);
        for k in 0..s {
            let a = k as f32 / s as f32 * sh::TAU;
            let d = add(mul(nrm, a.cos()), mul(bin, a.sin()));
            let r = (radius[i] + disp(i, a)).max(0.0);
            grid.push(add(path[i], mul(d, r)));
        }
    }
    let base = mesh.vertices.len() as u32;
    let row = s as u32 + 1;
    let at = |i: usize, k: usize| grid[i * s + k % s];
    for i in 0..n {
        for k in 0..=s {
            let p = at(i, k);
            let du = sub(at(i, k + 1), at(i, k + s - 1));
            let dv = sub(at((i + 1).min(n - 1), k), at(i.saturating_sub(1), k));
            let mut nn = normalize(cross(dv, du));
            let out = sub(p, path[i]);
            if dot(nn, out) < 0.0 {
                nn = mul(nn, -1.0);
            }
            if length(out) < 1e-5 {
                nn = tangent(i);
            }
            mesh.vertices.push([p[0], p[1], p[2], nn[0], nn[1], nn[2]]);
            uvs.push([k as f32 / s as f32 * scale, vs[i] * scale]);
        }
    }
    for i in 0..(n - 1) as u32 {
        for k in 0..s as u32 {
            let a = base + i * row + k;
            let (b, c, d) = (a + row, a + row + 1, a + 1);
            let p = |j: u32| {
                let v = mesh.vertices[j as usize];
                [v[0], v[1], v[2]]
            };
            let nv = mesh.vertices[a as usize];
            let f = cross(sub(p(b), p(a)), sub(p(d), p(a)));
            if dot(f, [nv[3], nv[4], nv[5]]) >= 0.0 {
                mesh.indices.extend_from_slice(&[a, b, c, a, c, d]);
            } else {
                mesh.indices.extend_from_slice(&[a, c, b, a, d, c]);
            }
        }
    }
}

/// One spray of needles along a shoot.
#[derive(Debug, Clone, Copy)]
struct Spray {
    /// Its length (m).
    len: f32,
    /// How far its needle clusters reach out each side at its widest (m).
    half: f32,
    /// The station step along it (m).
    gap: f32,
    /// Sideways in the shoot's plane, and that plane's face (both unit).
    side: V3,
    face: V3,
    /// The light normal its needles shade with (unit).
    light: V3,
    /// The share at its tip that is young growth.
    young: f32,
}

/// A flat spray of needles along `axis` (u from 0 at the shoot's base to 1
/// at its tip): at every station a needle cluster each side, from the
/// shoot forward and out, overlapping the next into a serrated brush, and
/// on alternate stations a smaller one up or down. Each cluster is a
/// single pointed blade (the paint draws it from both faces); its uv is
/// its own cell of the paint, u across it, v from its tip (0) to its base
/// (1). The last `young` share goes into the young needles.
fn spray(t: &mut Tree, axis: &dyn Fn(f32) -> V3, sp: &Spray, s: u32, id: u32) {
    let n = ((sp.len / sp.gap).ceil() as u32).max(2);
    for i in 0..n {
        let (u0, u1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (a, b) = (axis(u0), axis(u1));
        let f = normalize(sub(b, a));
        let k = id.wrapping_mul(131).wrapping_add(i);
        // Widest a little past the middle, narrowing to a pointed tip.
        let w =
            sp.half * (0.55 + 0.45 * (u0 * sh::PI).sin().max(0.0).sqrt()) * (1.0 - 0.45 * u0 * u0);
        let fw = sp.gap * sh::range(s, k, 40, 1.4, 2.0);
        let young = u0 >= 1.0 - sp.young;
        let mut teeth: Vec<V3> = Vec::with_capacity(3);
        for lr in [1.0f32, -1.0] {
            let out = w * sh::range(s, k, if lr > 0.0 { 41 } else { 42 }, 0.75, 1.15);
            teeth.push(add(
                add(add(a, mul(f, fw)), mul(sp.side, lr * out)),
                mul(sp.face, -0.22 * out),
            ));
        }
        let ud = if i.is_multiple_of(2) { 0.55 } else { -0.45 };
        teeth.push(add(
            add(a, mul(f, fw * 0.8)),
            add(
                mul(sp.face, ud * w),
                mul(sp.side, (sh::rnd(s, k, 43) - 0.5) * w * 0.5),
            ),
        ));
        let (mesh, uvs) = if young {
            (&mut t.young, &mut t.young_uv)
        } else {
            (&mut t.needles, &mut t.needle_uv)
        };
        for (j, tip) in teeth.iter().enumerate() {
            let cell = (sh::rnd(s, k, 44 + j as u32) * 16.0).floor();
            // Each blade's normal leans a little its own way out of the
            // spray, so the brush shades as a cupped mound.
            let nn = normalize(add(sp.light, mul(normalize(sub(*tip, a)), 0.3)));
            let v0 = mesh.vertices.len() as u32;
            for (p, uv) in [
                (a, [cell, 1.0]),
                (b, [cell + 1.0, 1.0]),
                (*tip, [cell + 0.5, 0.0]),
            ] {
                mesh.vertices.push([p[0], p[1], p[2], nn[0], nn[1], nn[2]]);
                uvs.push(uv);
            }
            // Wound counter-clockwise from the side the light normal faces.
            let g = cross(sub(b, a), sub(*tip, a));
            if dot(g, nn) >= 0.0 {
                mesh.indices.extend_from_slice(&[v0, v0 + 1, v0 + 2]);
            } else {
                mesh.indices.extend_from_slice(&[v0, v0 + 2, v0 + 1]);
            }
        }
    }
}

/// The crown's radius at a share `t` of its height (0 its foot, 1 the top),
/// over its widest: a little narrower at the foot, widest at `peak`, then
/// straight in to the leader.
fn outline(t: f32, peak: f32) -> f32 {
    let p = peak.clamp(0.05, 0.6);
    if t < p {
        0.7 + 0.3 * noise::smoothstep(0.0, 1.0, t / p)
    } else {
        ((1.0 - t) / (1.0 - p)).clamp(0.0, 1.0).powf(0.95)
    }
}

/// The crown a bough grows in: what it needs to know of its tree.
struct Crown<'a> {
    trunk_at: &'a dyn Fn(f32) -> V3,
    radius_at: &'a dyn Fn(f32) -> f32,
    /// The crown's radius at a height (m).
    wide_at: &'a dyn Fn(f32) -> f32,
    y0: f32,
    y1: f32,
    scale: f32,
    step: f32,
    sides: u32,
    /// Needle cluster reach (m) on this tree.
    needle: f32,
}

impl Crown<'_> {
    /// The light normal for needles at `p`: out from the trunk and up on the
    /// crown's outside, turning down deep inside it.
    fn light(&self, p: V3, fallback: V3) -> V3 {
        let c = (self.trunk_at)(p[1]);
        let o = [p[0] - c[0], 0.0, p[2] - c[2]];
        let r = length(o);
        let out = if r > 1e-4 { mul(o, 1.0 / r) } else { fallback };
        let rr = (r / (self.wide_at)(p[1]).max(0.3)).clamp(0.0, 1.0);
        let deep = (1.0 - rr).powf(1.5) * 0.9;
        normalize(add(
            mul(add(mul(out, 0.6), mul(UP, 0.75)), 1.0 - deep),
            mul(UP, -0.9 * deep),
        ))
    }
}

/// One tree, its foot at the origin.
pub fn tree(sp: &Shape, s: u32) -> Tree {
    let h = sp.height.max(1.0);
    let d = sp.density.clamp(0.25, 1.0);
    let mut t = Tree::default();
    let r0 = (h * sp.girth).max(0.03);
    let scale = crate::pine_paint::bark_trunk().map_or(1.0, |p| p.scale);

    // The trunk: a gently leaning, swaying column to a thin leader, its
    // rings closer together at the foot, where the flare curves.
    let lean = [
        sh::range(s, 1, 1, -1.0, 1.0) * h * 0.012,
        0.0,
        sh::range(s, 1, 2, -1.0, 1.0) * h * 0.012,
    ];
    let trunk_at = |y: f32| -> V3 {
        let f = (y / h).clamp(0.0, 1.0);
        let sway = |k: u32| (noise::value2(f * 3.0, k as f32 * 3.3, s) - 0.5) * h * 0.014 * f;
        [lean[0] * f * f + sway(1), y, lean[2] * f * f + sway(2)]
    };
    let radius_at = |y: f32| -> f32 {
        let f = (y / h).clamp(0.0, 1.0);
        let flare = 1.0 + 0.6 * (-y.max(0.0) / (r0 * 1.8)).exp();
        (r0 * (1.0 - f).powf(0.85) + 0.004) * flare
    };
    let rings = ((h / 0.32 * d.sqrt()).ceil() as usize).clamp(14, 56);
    let path: Vec<V3> = (0..=rings)
        .map(|i| trunk_at(-0.25 + (h + 0.25) * (i as f32 / rings as f32).powf(1.35)))
        .collect();
    let radius: Vec<f32> = path
        .iter()
        .map(|p| {
            if p[1] >= h - 1e-3 {
                0.0
            } else {
                radius_at(p[1])
            }
        })
        .collect();
    // Buttresses: five or six, each its own heading and girth; the trunk
    // swells towards each at its foot and the root itself is a tube (below).
    let nb = 5 + (sh::rnd(s, 2, 1) * 1.99) as u32;
    let roots: Vec<[f32; 3]> = (0..nb)
        .map(|j| {
            [
                j as f32 / nb as f32 * sh::TAU + sh::rnd(s, j, 3) * 0.7,
                sh::range(s, j, 4, 0.7, 1.2),
                sh::range(s, j, 5, 0.7, 1.3),
            ]
        })
        .collect();
    let path_y: Vec<f32> = path.iter().map(|p| p[1]).collect();
    // Broad low ridges along the trunk, wandering a little, so it is no
    // smooth column in a raking light; the plates themselves are the paint.
    let ridges = (sh::TAU * r0 / 0.11).round().max(6.0);
    let bark = |i: usize, a: f32| -> f32 {
        let y = path_y[i].max(0.0);
        let r = radius_at(path_y[i]);
        let lobes = roots
            .iter()
            .map(|rt| rt[1] * (a - rt[0]).cos().max(0.0).powi(4))
            .fold(0.0f32, f32::max);
        let foot = r * (-y / (r0 * 1.1)).exp() * 0.75 * lobes;
        let wander = (noise::value2(y / 1.2, a * 0.5, s ^ 0x0a) - 0.5) * 1.4;
        let ridge = ((a / sh::TAU * ridges + wander).fract() - 0.5).abs() * 2.0;
        foot - r * 0.06 * ridge * ridge
            + r * 0.04 * (noise::value2(a * 1.3, y / 0.8, s ^ 0x0c) - 0.5)
    };
    let sides = (20.0 * d.sqrt()).round().max(8.0) as u32;
    tube(
        &mut t.wood,
        &mut t.wood_uv,
        &path,
        &radius,
        sides,
        scale,
        &bark,
    );
    // The roots: each leaves the foot inside its buttress, runs out low over
    // the ground, thinning, and sinks into it two to three trunk radii out.
    let root_sides = (8.0 * d.sqrt()).round().max(4.0) as u32;
    for (j, rt) in roots.iter().enumerate() {
        let (out, across) = (
            [rt[0].cos(), 0.0, rt[0].sin()],
            [-rt[0].sin(), 0.0, rt[0].cos()],
        );
        let wob = sh::range(s, j as u32, 6, -1.0, 1.0);
        let m = 6;
        let mut pts: Vec<V3> = vec![[out[0] * r0 * 0.1, r0 * 0.5, out[2] * r0 * 0.1]];
        let mut radii = vec![0.0];
        for k in 0..=m {
            let u = k as f32 / m as f32;
            let x = r0 * (0.5 + 2.2 * rt[2] * u);
            let y = r0 * 0.55 * rt[1] * (1.0 - u).powf(1.3) - r0 * 0.9 * u * u;
            let side = r0 * 0.25 * wob * (u * 2.6).sin();
            pts.push([
                out[0] * x + across[0] * side,
                y,
                out[2] * x + across[2] * side,
            ]);
            radii.push(r0 * 0.5 * rt[1] * (1.0 - 0.55 * u.powf(1.1)));
        }
        tube(
            &mut t.wood,
            &mut t.wood_uv,
            &pts,
            &radii,
            root_sides,
            scale,
            &|_, _| 0.0,
        );
    }

    // The crown: whorls of boughs from `crown` of the height up to the
    // leader, each turned on from the last by the golden angle.
    let y0 = h * sp.crown.clamp(0.02, 0.8);
    let y1 = h * 0.97;
    let reach = h * sp.spread.clamp(0.08, 0.6);
    let wide_at = |y: f32| reach * outline(((y - y0) / (y1 - y0)).clamp(0.0, 1.0), sp.peak);
    let spacing = (0.46 * (h / 14.0).sqrt()).max(0.16);
    let crown = Crown {
        trunk_at: &trunk_at,
        radius_at: &radius_at,
        wide_at: &wide_at,
        y0,
        y1,
        scale,
        step: 1.0 / d.sqrt(),
        sides: if d >= 0.5 { 4 } else { 3 },
        needle: 0.23 * (h / 14.0).powf(0.3),
    };
    let mut y = y0;
    let mut whorl = 0u32;
    let mut id = 0u32;
    while y < y1 {
        let tt = (y - y0) / (y1 - y0);
        let wide = wide_at(y);
        let n = if tt > 0.88 {
            3
        } else {
            4 + (sh::rnd(s, whorl, 20) * 2.99) as u32
        };
        let mut boughs: Vec<(f32, f32, f32)> = Vec::new();
        for k in 0..n {
            let az = whorl as f32 * 2.399_963
                + k as f32 / n as f32 * sh::TAU
                + (sh::rnd(s, whorl * 11 + k, 21) - 0.5) * 0.7;
            boughs.push((az, y, wide * sh::range(s, whorl * 11 + k, 22, 0.8, 1.08)));
        }
        // A shorter bough or two between this whorl and the next.
        if tt < 0.85 {
            for k in 0..(1 + (sh::rnd(s, whorl, 23) * 1.99) as u32) {
                let az = sh::rnd(s, whorl * 13 + k, 24) * sh::TAU;
                let dy = spacing * sh::range(s, whorl * 13 + k, 25, 0.3, 0.7);
                boughs.push((
                    az,
                    (y + dy).min(y1),
                    wide * sh::range(s, whorl * 13 + k, 26, 0.5, 0.8),
                ));
            }
        }
        for (az, by, len) in boughs {
            id = id.wrapping_add(1);
            bough(&mut t, &crown, s, id, az, by, len.max(0.2));
        }
        y += spacing * (1.0 - 0.35 * tt) * sh::range(s, whorl, 27, 0.85, 1.15);
        whorl += 1;
    }
    // The leader: young sprays round the top, pointing up.
    let top = trunk_at(h);
    for k in 0..4u32 {
        let a = k as f32 / 4.0 * sh::TAU + sh::rnd(s, k, 50);
        let o = [a.cos(), 0.0, a.sin()];
        let f = normalize(add(UP, mul(o, 0.35)));
        let start = sub(top, [0.0, 0.5, 0.0]);
        let side = normalize(cross(f, o));
        let light = normalize(add(o, UP));
        let sp = Spray {
            len: 0.6,
            half: crown.needle * 0.7,
            gap: 0.09 * crown.step,
            side,
            face: o,
            light,
            young: 0.6,
        };
        spray(
            &mut t,
            &|u: f32| add(start, mul(f, 0.5 * u)),
            &sp,
            s,
            900_000 + k,
        );
    }
    t
}

/// One bough leaving the trunk at height `by` towards `az`, `len` long: its
/// wood, and the needle sprays along it and along its side shoots.
fn bough(t: &mut Tree, c: &Crown, s: u32, id: u32, az: f32, by: f32, len: f32) {
    let tt = ((by - c.y0) / (c.y1 - c.y0).max(1e-3)).clamp(0.0, 1.0);
    let out = [az.cos(), 0.0, az.sin()];
    let side = [-az.sin(), 0.0, az.cos()];
    // Low boughs droop, high ones rise; each sags along its length and turns
    // its tip up.
    let el = -0.4 + 0.75 * tt.powf(1.2) + (sh::rnd(s, id, 30) - 0.5) * 0.16;
    let sag = 0.16 * (1.0 - tt) + 0.04;
    let curl = 0.22 * (1.0 - tt) + 0.06;
    let root = (c.trunk_at)(by);
    let r_trunk = (c.radius_at)(by);
    let start = add(root, mul(out, r_trunk * 0.3));
    // Out through the trunk's side over its first fifth, then on.
    let at = move |u: f32| -> V3 {
        let rise = len * (el.sin() * u - sag * u * u + curl * u * u * u);
        let reach = len * el.cos() * u + r_trunk * 0.7 * (u * 5.0).min(1.0);
        add(add(start, mul(out, reach)), [0.0, rise, 0.0])
    };
    // Short boughs are hidden in the needles: no wood for them.
    if len > 0.7 {
        let m = 4usize;
        let path: Vec<V3> = (0..=m).map(|k| at(k as f32 / m as f32)).collect();
        let rb = (0.006 + len * 0.007).min(r_trunk * 0.35).max(0.006);
        let radius: Vec<f32> = (0..=m)
            .map(|k| rb * (1.0 - k as f32 / m as f32).powf(0.8) + 0.003)
            .collect();
        tube(
            &mut t.wood,
            &mut t.wood_uv,
            &path,
            &radius,
            if len > 1.8 { c.sides } else { 3 },
            c.scale,
            &|_, _| 0.0,
        );
    }
    let tangent = |u: f32| normalize(sub(at((u + 0.02).min(1.0)), at((u - 0.02).max(0.0))));
    // The bough's plane: sideways and its face (up, turned with the bough).
    let face_at = |u: f32| normalize(cross(side, tangent(u)));
    // The inner part of the bough is bare.
    let bare = (0.42 * (len / 2.0).min(1.0)).max(0.08);
    let half = c.needle * (0.8 + 0.4 * (len / 2.5).min(1.0));
    // The bough's own spray, from the bare part to its tip.
    let mid = at((1.0 + bare) * 0.5);
    let own = Spray {
        len: len * (1.0 - bare),
        half,
        gap: 0.09 * c.step,
        side,
        face: face_at(0.7),
        light: c.light(mid, out),
        young: 0.2,
    };
    spray(
        t,
        &|u: f32| at(bare + (1.0 - bare) * u),
        &own,
        s,
        id.wrapping_mul(7919),
    );
    // Side shoots, alternately left and right in the bough's plane, hanging
    // a little, shorter towards the tip.
    let mut u = bare + 0.02;
    let mut k = 0u32;
    while u < 0.92 {
        let p = at(u);
        let tg = tangent(u);
        let face = face_at(u);
        let tid = id.wrapping_mul(4099).wrapping_add(k);
        let lb =
            (len * 0.42 * (1.0 - u).powf(0.5)).clamp(0.14, 0.7) * sh::range(s, tid, 31, 0.8, 1.15);
        let lr = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let phi = sh::range(s, tid, 32, 0.75, 1.1);
        let hang = sh::range(s, tid, 33, -0.35, 0.05);
        let db = normalize(add(
            add(mul(tg, phi.cos()), mul(side, lr * phi.sin())),
            mul(face, hang),
        ));
        let across = normalize(cross(face, db));
        let tip = add(p, mul(db, lb));
        let sp = Spray {
            len: lb,
            half,
            gap: 0.09 * c.step,
            side: across,
            face,
            light: c.light(tip, out),
            young: 0.28,
        };
        // A shoot bends gently up at its end.
        spray(
            t,
            &|v: f32| add(add(p, mul(db, lb * v)), mul(face, lb * 0.12 * v * v)),
            &sp,
            s,
            tid,
        );
        u += (0.17 * c.step / len).max(0.045);
        k += 1;
    }
}

/// The trees of the reference's group after the first (at the origin): x
/// and z in heights of the first, its height over the first's, and its own
/// crown spread, crown foot, widest point and girth.
const GROVE: [[f32; 7]; 2] = [
    // Behind on the left: slender, crowned nearly to the ground.
    [-0.34, -0.2, 0.8, 0.24, 0.16, 0.18, 0.018],
    // Behind on the right: a young tree, full to the ground.
    [0.33, -0.16, 0.47, 0.29, 0.08, 0.16, 0.02],
];

/// The library asset: `grove` pines (the tall one first, at the origin),
/// the wood in the pine bark block's trunk paint, the needle sprays in the
/// pine needles block's paint and the young tips in its young needles, both
/// drawn from both faces.
pub fn make(v: &Values, s: u32) -> Output {
    let h = v.f("height").max(1.0);
    let sp = Shape {
        height: h,
        spread: 0.3 * v.f("spread"),
        crown: 0.27,
        peak: 0.32,
        girth: 0.024,
        density: v.density(),
    };
    let mut all = tree(&sp, s);
    let n = (v.f("grove").round() as usize).clamp(1, GROVE.len() + 1);
    for (i, g) in GROVE.iter().take(n - 1).enumerate() {
        let si = s.wrapping_add((i as u32 + 1).wrapping_mul(104_729));
        let one = tree(
            &Shape {
                height: h * g[2],
                spread: g[3] * v.f("spread"),
                crown: g[4],
                peak: g[5],
                girth: g[6],
                density: sp.density,
            },
            si,
        );
        all.append(&one, [g[0] * h, 0.0, g[1] * h], sh::rnd(si, 0, 4) * sh::TAU);
    }
    let wood = match crate::pine_paint::bark_trunk() {
        Some(p) => Part::surfaced_uv(all.wood, p, all.wood_uv),
        // The bark block isn't in this build: drawn flat, never a stand-in
        // paint (the composition reports the block as missing).
        None => Part::new(all.wood, [0.2, 0.13, 0.08]),
    };
    Output::Parts(vec![
        wood,
        Part::surfaced_uv(
            all.needles,
            crate::pine_paint::needles().cards(),
            all.needle_uv,
        ),
        Part::surfaced_uv(all.young, crate::pine_paint::young().cards(), all.young_uv),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(density: f32) -> Vec<Part> {
        let reg = evani_core::params::ParamRegistry::new();
        let lib = crate::registry();
        let v = Values::read(
            &reg,
            "procedural.trees.pine_trees",
            lib.get("trees-pine-trees")
                .map(|a| a.params())
                .unwrap_or(&[]),
        )
        .with_density(density);
        match make(&v, 1) {
            Output::Parts(p) => p,
            _ => Vec::new(),
        }
    }

    /// The group of three builds within Evani.commons' object budget at the
    /// High tier, and fewer at Lite; every part has a uv per corner, sound
    /// indices and unit normals.
    #[test]
    fn the_group_builds_within_its_budget() {
        let parts = group(1.0);
        assert_eq!(parts.len(), 3);
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!(
            "pine trees: {tris} triangles ({:?})",
            parts.iter().map(|p| p.mesh.triangles()).collect::<Vec<_>>()
        );
        assert!(tris > 30_000 && tris < 95_000, "{tris} triangles");
        for p in &parts {
            assert!(p.surface.is_some(), "every part wears its block's paint");
            assert_eq!(p.uvs.len(), p.mesh.vertices.len());
            assert!(
                p.mesh
                    .indices
                    .iter()
                    .all(|i| (*i as usize) < p.mesh.vertices.len())
            );
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| ((v[3] * v[3] + v[4] * v[4] + v[5] * v[5]).sqrt() - 1.0).abs() < 1e-3)
            );
        }
        let lite: u32 = group(0.25).iter().map(|p| p.mesh.triangles()).sum();
        assert!(lite * 2 < tris, "lite {lite} high {tris}");
    }

    /// The trees stand on the ground (their roots sink into it) and the tall
    /// one reaches its height.
    #[test]
    fn the_trees_stand_on_the_ground_at_their_height() {
        let parts = group(1.0);
        let ys = parts
            .iter()
            .flat_map(|p| p.mesh.vertices.iter().map(|v| v[1]));
        let (lo, hi) = ys.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
        assert!(lo < 0.0 && lo > -0.6, "lowest {lo}");
        assert!(hi > 13.0 && hi < 15.0, "highest {hi}");
    }

    /// The inner sprays are darker: deep in the crown their light normals
    /// turn down, on its outside they face up and out.
    #[test]
    fn the_crown_is_dark_inside() {
        let parts = group(1.0);
        let ny: Vec<f32> = parts[1].mesh.vertices.iter().map(|v| v[4]).collect();
        let down = ny.iter().filter(|y| **y < 0.0).count();
        let up = ny.iter().filter(|y| **y > 0.6).count();
        assert!(
            down > 0 && up > ny.len() / 4,
            "down {down} up {up} of {}",
            ny.len()
        );
    }

    /// The same seed gives the same trees.
    #[test]
    fn the_seed_decides() {
        let reg = evani_core::params::ParamRegistry::new();
        let lib = crate::registry();
        let v = Values::read(
            &reg,
            "procedural.trees.pine_trees",
            lib.get("trees-pine-trees")
                .map(|a| a.params())
                .unwrap_or(&[]),
        );
        let verts = |o: Output| o.meshes().iter().map(|m| m.vertices.len()).sum::<usize>();
        assert_eq!(verts(make(&v, 3)), verts(make(&v, 3)));
        assert_ne!(verts(make(&v, 3)), verts(make(&v, 4)));
    }
}
