//! The limestone terraces, river cut, orchards and hill town.
use super::*;

use evani_world_engram::uplands::{BRIDGE, WATER, river, river_bank};
const STUBBLE: [u32; 7] = [
    0x64643c, 0x777542, 0x84834c, 0x929053, 0xa2985a, 0xb19a61, 0xb5a070,
];
const RIDGE: [u32; 6] = [0x485441, 0x4c584a, 0x5c6852, 0x666d4c, 0x757552, 0x7d7a55];
const EARTH: [u32; 5] = [0x806444, 0x97795a, 0xa98764, 0xbe9d76, 0xcdb28b];
const SHALE: [u32; 4] = [0x666053, 0x81796a, 0x988d77, 0xb0a38b];
const RANGE: [u32; 4] = [0x394857, 0x495767, 0x586673, 0x6a7275];

fn tint(plan: &Country, x: f32, d: f32, y: f32, n: P, grain: f32) -> (Mat, u32) {
    if cfg!(feature = "surface") {
        return (Mat::Meadow, 0x85805c);
    }
    fn shade(pal: &[u32], v: f32) -> u32 {
        pal[(v.clamp(0., 0.999) * pal.len() as f32) as usize]
    }
    let l = grain * 0.15 + noise(x * 0.57, d * 0.58) * 0.135;
    if d > 249. {
        return (
            Mat::Rock,
            shade(
                &RANGE,
                0.42 + l * 0.4 + 0.18 * noise(x * 0.052, d * 0.042) + 0.25 * (n[1] - 0.7),
            ),
        );
    }
    if (26.0..176.0).contains(&d) {
        let w = plan.road_distance(x, d);
        let width = if plan.terrace(x, d) { 1.29 } else { 0.83 };
        if w < width + grain * 0.095 && y > WATER - 0.1 {
            let baked = 0.61 + noise(x * 1.25, d * 1.15) * 0.20 + l - w * 0.12;
            return (Mat::Rock, shade(&EARTH, baked));
        }
    }
    if d < 52. {
        let path = tread(x, d);
        let cover = noise(x * 1.55, d * 1.58) * 0.19 + noise(x * 6.4, d * 7.05) * 0.13;
        if path < 0.92 + grain * 0.18 {
            // Dappled oak shadow and worn walking line.
            let shade_tree = 0.36 * ease(6.7, 3.8, d) * ease(0.84, -0.6, x);
            return (
                Mat::Rock,
                shade(&EARTH, 0.7 + cover + l - shade_tree - 0.18 * path),
            );
        }
        let edge = 0.24 * ease(1.7, 0.92, path);
        let shade_tree = 0.22 * ease(7.5, 4., d) * ease(1.45, -1., x);
        let dry = 0.57 + cover + l - edge - shade_tree + noise(0.22 * x, 0.17 * d) * 0.17;
        return (Mat::Meadow, shade(&STUBBLE, dry));
    }
    if d < 280. && (y < WATER + 0.34 || n[1] < 0.71) {
        return (
            Mat::Rock,
            shade(&SHALE, 0.51 + l + noise(x * 0.4, d * 0.52) * 0.18),
        );
    }
    let u = x + 0.21 * d + noise(x * 0.04, d * 0.045) * 2.1;
    let v = d - 0.18 * x + 1.8 * (x * 0.11).sin();
    let field = noise(
        (u / 11.).floor() * 1.7 + 0.5,
        (v / 8.5).floor() * 1.75 + 0.2,
    );
    let mottled = 0.48 + l * 0.31 + noise(x * 0.14, d * 0.14) * 0.093 + field * 0.18;
    let wood = 0.39 * noise(u / 23., v / 17.) + 0.18 * noise(u / 6., v / 7.) - 0.4 * (1. - n[1]);
    if wood < 0.08 || d > 183. || n[1] < 0.91 {
        (Mat::Meadow, shade(&RIDGE, mottled + wood * 0.4))
    } else {
        (Mat::Meadow, shade(&STUBBLE, mottled + wood * 0.13))
    }
}

fn terrain(b: &mut Batch, r: &mut Rng, plan: &Country) {
    let x_axis = &plan.x;
    let d_axis = &plan.depth;
    let w = x_axis.len();
    let rows = d_axis.len();
    let mut pts = Vec::with_capacity(w * rows);
    for &d in d_axis {
        for &x in x_axis {
            pts.push([x, plan.heights[pts.len()], -d]);
        }
    }
    let mut ns = Vec::with_capacity(pts.len());
    for j in 0..rows {
        for i in 0..w {
            let k = j * w + i;
            let u = sub(pts[k + usize::from(i + 1 < w)], pts[k - usize::from(i > 0)]);
            let v = sub(
                pts[k + usize::from(j + 1 < rows) * w],
                pts[k - usize::from(j > 0) * w],
            );
            ns.push(unit(cross(u, v)));
        }
    }
    // Cache shared corners per pigment across adjacent triangles. Neighbouring
    // pigments still receive the same continuous terrain normal at the seam.
    let mut ids = vec![(0u32, 0u32); pts.len()];
    for (j, &north) in d_axis.iter().enumerate().take(rows - 1) {
        for (i, &east) in x_axis.iter().enumerate().take(w - 1) {
            if (north < 90. && east >= 36.) || (north < 38. && east < -48.) {
                continue;
            }
            let k = j * w + i;
            let a = pts[k];
            let c = pts[k + w + 1];
            let [x, y, z] = lerp(a, c, 0.5);
            let (m, col) = tint(plan, x, -z, y, ns[k], r.range(-1., 1.));
            let mesh = b.mesh(m, col);
            let [a, b, c, d] = [k, k + 1, k + w + 1, k + w].map(|index| {
                if ids[index].0 != col {
                    ids[index] = (col, vertex(mesh, pts[index], ns[index]));
                }
                ids[index].1
            });
            if (i + j) % 2 == 0 {
                mesh.indices.extend([a, b, c, a, c, d]);
            } else {
                mesh.indices.extend([a, b, d, b, c, d]);
            }
        }
    }
}

/// The river is level. Its irregular banks are the intersection of this surface
/// with the same sloping mesh that carries the farms and bridge approaches.
fn water(b: &mut Batch) {
    let mesh = b.mesh(Mat::Water, 0x829eaa);
    for i in 0..=925 {
        let d = 59. + i as f32 * 0.25;
        let (x, width) = river(d);
        let half = (width + 1.) * ease(58., 66., d) * ease(291., 277., d);
        if half <= 0. {
            continue;
        }
        let l = vertex(mesh, [x - half, WATER, -d], UP);
        vertex(mesh, [x + half, WATER, -d], UP);
        if i > 0 {
            mesh.indices.extend([l - 2, l - 1, l, l, l - 1, l + 1]);
        }
    }
}

fn village(b: &mut Batch, plan: &Country) {
    let [x, d] = evani_world_engram::uplands::BELL;
    super::hamlet::tower(b, plan.seed ^ 0x11ac2035, [x, plan.height(x, d), -d]);
    for site in &plan.houses {
        let seed = plan.seed ^ site.id.wrapping_mul(0x9e3779b9);
        let foundation = 1.48;
        super::hamlet::house(b, seed, site.centre, site.size, site.yaw, foundation);
    }
}

fn track(b: &mut Batch, h: Ground<'_>, knots: &[(f32, f32)], width: f32) {
    let start = knots[0].0;
    let end = knots[knots.len() - 1].0;
    let mut last = None;
    let mut d = start;
    while d <= end {
        let x = knot(knots, d);
        let s = knot(knots, d + 0.15) - x;
        let side = unit([0.15, 0., s]);
        let at = |k: f32| {
            let p = add([x, 0., -d], mul(side, k * width));
            [p[0], h(p[0], -p[2]) + 0.065, p[2]]
        };
        let (l, r) = (at(-1.), at(1.));
        if let Some((a, c)) = last {
            b.quad(Mat::Rock, EARTH[4], a, c, r, l);
        }
        last = Some((l, r));
        d += 0.36;
    }
}

fn countryside(b: &mut Batch, h: Ground<'_>, plan: &Country, trunks: &mut Vec<[f32; 3]>) {
    track(
        b,
        h,
        &[
            (97., -61.),
            (107., -54.),
            (128., -54.),
            (138., -39.),
            (161., -29.),
            (172., -49.),
            (209., -53.),
        ],
        0.52,
    );
    plantings(plan, trunks, |rng, at, height, site| match site {
        Site::Grove(columnar) => trees::copse(b, rng, at, height, columnar),
        Site::Named(habit) => trees::sapling(b, rng, at, height, habit),
    });
}

pub(super) enum Site {
    Grove(bool),
    Named(trees::Habit),
}

/// A single seeded walk drives trunk registration, permanent geometry and
/// secondary canopy. Each observer consumes the same reserved tree stream.
pub(super) fn plantings(
    plan: &Country,
    trunks: &mut Vec<[f32; 3]>,
    mut place: impl FnMut(&mut Rng, P, f32, Site),
) {
    let r = &mut Rng(plan.seed ^ 0x152183b7);
    let h = &|x, d| plan.height(x, d);
    for _ in 0..180 {
        let d = r.range(41., 226.);
        let x = r.range(-d * 0.94, (d * 0.88).min(if d < 99. { 29. } else { 170. }));
        let n = (r.range(3., 16.) as i32).max(3);
        let (u, v) = r.range(-PI, PI).sin_cos();
        let kind = r.unit();
        let scale = r.range(0.79, 1.64);
        for i in 0..n {
            let a = x + i as f32 * u * 1.31 + r.range(-1., 1.);
            let c = d + i as f32 * v * 1.31 + r.range(-1., 1.);
            // The hay meadow on the western bank is kept clear of dense
            // growth. Leave the far terraces, field edges and rises wooded.
            let hay_meadow = c < 171.
                && a > -2.7 + 2.8 * (c * 0.17).sin()
                && a < river(c).0 + 10.2 + 1.6 * noise(c * 0.118, 1.);
            if hay_meadow
                || (a > 34. && c < 101.)
                || river_bank(a, c) < 1.9
                || hill((a - 85.) / 14., (c - 167.) / 10.) > 0.4
            {
                continue;
            }
            let p = point(a, c, h);
            let orchard = if (-2.0..33.0).contains(&a) && c > 139. {
                0.14
            } else {
                1.
            };
            let size = scale * r.range(1.46, 3.48) * orchard;
            if p[1] < WATER {
                continue;
            }
            if plan.register_tree(trunks, a, c, size * 0.05) {
                place(r, p, size, Site::Grove(kind < 0.24));
            } else {
                let _ = trees::branch_rng(r, if kind < 0.24 { 139 } else { 281 });
            }
        }
    }
    for _ in 0..86 {
        let d = r.range(77., 221.);
        let (x, w) = river(d);
        let x = x + (w + r.range(1.23, 4.25)) * if r.unit() > 0.5 { 1. } else { -1. };
        if (d - BRIDGE).abs() < 6. || r.unit() < 0.23 {
            continue;
        }
        let p = point(x, d, h);
        let alder_height = if d > 128. && x < 32. {
            0.13
        } else if x < river(d).0 && d < 135. {
            0.40
        } else if (135.0..176.0).contains(&d) {
            0.52
        } else {
            1.
        };
        let size = r.range(1.04, 3.6) * alder_height;
        if plan.register_tree(trunks, x, d, size * 0.05) {
            place(r, p, size, Site::Grove(false));
        } else {
            let _ = trees::branch_rng(r, 281);
        }
    }
    use trees::Habit::{Fir, Orchard};
    for &(x, d, ht, habit) in &[
        (-3., 43., 3.9, Fir),
        (0.9, 37., 3.4, Orchard),
        (1.6, 35., 2.4, Orchard),
        (-1.5, 53., 3.4, Orchard),
        (-7., 39., 2.5, Orchard),
        (-12.2, 35., 3.8, Orchard),
        (10.9, 58., 2.1, Orchard),
        (13.8, 68., 2.6, Orchard),
        (19., 64., 4., Orchard),
        (14., 42., 4.7, Fir),
    ] {
        if plan.register_tree(trunks, x, d, ht * 0.06) {
            place(r, point(x, d, h), ht, Site::Named(habit));
        }
    }
    for _ in 0..39 {
        let x = r.range(66., 108.);
        let d = r.range(147., 180.);
        if (x - 86.).abs() < 4. {
            continue;
        }
        let size = r.range(2.1, 4.7);
        if plan.register_tree(trunks, x, d, size * 0.05) {
            place(r, point(x, d, h), size, Site::Grove(true));
        } else {
            let _ = trees::branch_rng(r, 139);
        }
    }
}

pub(super) fn landscape(b: &mut Batch, plan: &Country, trunks: &mut Vec<[f32; 3]>, h: Ground<'_>) {
    let seed = plan.seed;
    terrain(b, &mut Rng(seed ^ 0x8efd4b39), plan);
    water(b);
    super::stone::bars(b,plan,trunks);
    super::crossing::build(b, &mut Rng(seed ^ 0xcbf35b61));
    village(b, plan);
    countryside(b, h, plan, trunks);
}
