//! Surveyed road shoulders, roadside plantings and the eastern meadows.
//! The bank is swept from the actual driving course. All growth takes its
//! root from an emitted triangle, including where the ground falls away
//! toward the village and where the two walking routes cross the verge.
use super::{valley::Relief, *};

pub(super) type Ground<'a> = &'a dyn Fn(f32, f32) -> f32;
type Corner = (P, P);
const EARTH: &[u32] = &[0x51412e, 0x645439, 0x766348, 0x8a7554];
const HERB: &[u32] = &[0x4c5531, 0x5c6235, 0x716f41, 0x827749, 0x908151];
const STONE: &[u32] = &[0x514f48, 0x666054, 0x766d5c, 0x89816f];

// Cross sections grow steadily wider past the hard shoulder. The inner
// vertex is shared with the gravel drainage strip in paving().
const DISTANCE: &[f32] = &[
    0.46, 0.54, 0.65, 0.78, 0.93, 1.10, 1.27, 1.46, 1.67, 1.91, 2.18, 2.46, 2.76, 3.09, 3.44, 3.83,
    4.24, 4.69, 5.17, 5.68, 6.22, 6.79, 7.39, 8.04, 8.72, 9.44, 10.22, 11.02, 11.89, 12.76, 13.68,
    14.61, 15.58, 16.58, 17.63,
];

fn distance_to_trail([x, _, z]: P) -> f32 {
    // Connector coordinates in the same frame as the driving samples.
    let mut best = f32::INFINITY;
    for (a, b, c, d) in [
        (-24., 10., -14., 10.),
        (-14., 10., -3.5, 9.),
        (-5., 10., -13., 18.),
        (-13., 18., -19., 25.),
        (-19., 25., -24., 34.),
    ] {
        let u = c - a;
        let v = d - b;
        let t = (((x - a) * u + (z - b) * v) / (u * u + v * v)).clamp(0., 1.);
        best = best.min((x - a - t * u).hypot(z - b - t * v));
    }
    // Include the full mouth of the junction. Plants on either side
    // must clear the approach by their crown radius, not just the trunk.
    let gap = (z - 8.5).abs() - 4.5;
    best.min((x + 3.4).max(0.).hypot(gap.max(0.)))
}

/// Reserve the surveyed belfry plinth and the access apron alongside it.
fn tower_distance([x, _, z]: P) -> f32 {
    (x - 9.43).hypot(z - 52.484)
}

/// Road stations are local, but the public walking survey is world-space.
fn elevation(land: Ground<'_>, [x, _, z]: P) -> f32 {
    land(x + 60., z - 14.) - 5.
}

struct Shelf<'a> {
    land: Ground<'a>,
    w: f32,
    forms: Relief,
}

impl Shelf<'_> {
    fn point(&self, station: Station, offset: f32) -> P {
        let outward = mul(station.right, -1.);
        let radial = unit(sub(station.p, [34., 0., 1.]));
        let bearing = unit(lerp(outward, radial, ease((offset - 4.) / 13.) * 0.68));
        let mut p = add(station.p, mul(bearing, offset + self.w));
        let [x, _, z] = p;
        if offset <= DISTANCE[0] {
            return station.at(-self.w - offset, -0.036);
        }
        let base = elevation(self.land, p);
        let macro_noise = self.forms.noise(x * 0.134, z * 0.126);
        let tufts = self.forms.noise(x * 0.53, z * 0.61);
        let gravel = self.forms.noise(x * 2.7, z * 2.14);
        let bank = 0.25 + 0.16 * macro_noise + 0.07 * tufts + 0.021 * gravel;
        let roll = (0.52 + 0.48 * (x * 0.125 - z * 0.216).cos()) * ease((offset - 2.4) / 6.);
        let crown = (bank + roll * (0.62 + 0.47 * macro_noise)) * ease((offset - 0.44) / 1.8);
        let trail = ease((distance_to_trail(p) - 1.0) / 1.65);
        let approach = ease((x + 23.4) / 2.8);
        let town = (1. - ease((z - 49.) / 4.7) * (1. - ease((x - 18.) / 3.)))
            * ease((tower_distance(p) - 2.36) / 1.44);
        let blend = trail * approach * town * ease((17.56 - offset) / 3.7) * ease((z + 49.) / 3.88);
        let soil = base - 0.18 + (0.138 + crown) * blend;
        let mut y = -0.036 + (soil + 0.036) * ease((offset - 0.46) / 0.82);

        // A shelf over water must close below the waterline, even where
        // the road turns away from the straight survey boundary.
        let run = (-z - 3.06).min(-x - 3.93);
        if run > 0. {
            let shore = -0.064 - 5.73 * ease(run / (4.81 + macro_noise * 0.74))
                + (0.28 * tufts + 0.098 * gravel) * ease(run / 2.);
            y += (shore - y) * ease(run / 0.49) * ease((offset - 0.46) / 0.45);
        }
        p[1] = junction::grade(p, y);
        p
    }
}

fn normal(row: &[P], before: &[P], after: &[P], k: usize) -> P {
    let v = sub(row[(k + 1).min(row.len() - 1)], row[k.saturating_sub(1)]);
    unit(cross(sub(after[k], before[k]), v))
}

fn at(q: [Corner; 4], s: f32, t: f32) -> P {
    // Exact barycentric position on the two triangles of surface_cell.
    if s >= t {
        add(mul(q[0].0, 1. - s), add(mul(q[1].0, s - t), mul(q[2].0, t)))
    } else {
        add(mul(q[0].0, 1. - t), add(mul(q[2].0, s), mul(q[3].0, t - s)))
    }
}

fn soil(q: &[Corner; 4], forms: Relief) -> (Mat, u32) {
    if cfg!(feature = "surface") {
        return (Mat::Meadow, 0x85805c);
    }
    let (p, n) = q[0];
    let [x, y, z] = p;
    let field = forms.noise(x * 0.124, z * 0.183) * 0.63 + forms.noise(x * 0.74, z * 0.9) * 0.37;
    let (mat, palette) = if n[1] < 0.69 || (y < -2. && x < -4. && z < -3.) {
        (Mat::Rock, STONE)
    } else if field < -0.32 || n[1] < 0.83 {
        (Mat::Meadow, EARTH)
    } else {
        (Mat::Meadow, HERB)
    };
    let tone = 0.52 + 0.53 * field + 0.133 * forms.noise(x * 2.07, z * 2.34);
    (
        mat,
        palette[(tone.clamp(0., 0.999) * palette.len() as f32) as usize],
    )
}

fn batters(b: &mut Batch, r: &mut Rng, ground: &Shelf<'_>, rows: &[Vec<P>]) {
    let total = rows.len();
    let mut rough = Rng(r.0.rotate_left(17));
    for (i, row) in rows.iter().enumerate() {
        let next = &rows[(i + 1) % total];
        let before = &rows[(i + total - 1) % total];
        let after = &rows[(i + 2) % total];
        let left = |k: usize| (row[k], normal(row, before, next, k));
        let right = |k: usize| (next[k], normal(next, row, after, k));
        for (k, &d) in DISTANCE[..DISTANCE.len() - 1].iter().enumerate() {
            let q = [left(k), right(k), right(k + 1), left(k + 1)];
            if q.iter()
                .all(|&(p, _)| p[1] < -5.34 && p[0] < -4. && p[2] < -3.)
            {
                continue;
            }
            let (mat, mut col) = soil(&q, ground.forms);
            if k <= 1 {
                col = if k == 0 { LOAM } else { EARTH[2] };
            }
            surface_cell(b, mat, col, q);
            let root = at(q, r.unit(), r.unit());
            let [x, y, z] = root;
            if terrace::clearance(root) < 1.56
                || junction::clearance(root) < 1.32
                || tower_distance(root) < 3.7
                || distance_to_trail(root) < 1.36
                || y < elevation(ground.land, root) - 0.07
                || x < -22.
                || z < -46.
                || d > 13.65
            {
                continue;
            }
            let damp = ground.forms.noise(x * 0.57, z * 0.69);
            let patch = 0.45 + 0.44 * damp;
            if d < 2.8 && r.unit() < patch * 0.94 {
                let h = r.range(0.074, 0.213) + 0.085 * patch;
                trees::tuft(b, r, root, q[0].1, h);
            } else if (2.6..8.6).contains(&d) && r.unit() < patch * 0.17 {
                let h = r.range(0.14, 0.35);
                trees::tuft(b, r, root, q[0].1, h);
            }
            if d < 1.6 && rough.unit() < 0.18 {
                let width = rough.range(0.023, 0.117);
                geology::scree(b, &mut rough, root, width);
            }
            if (1.38..7.8).contains(&d) && r.unit() < 0.039 * patch && z > -43. {
                let h = r.range(0.37, 1.15).min(d * 0.57);
                trees::brush(b, r, root, h);
            }
            if (1.67..8.68).contains(&d) && rough.unit() < 0.008 && damp < -0.17 {
                let w = rough.range(0.165, 0.65);
                let heading = direction(rough.range(0., TAU));
                geology::fracture(b, &mut rough, root, heading, [w, w * 1.1, w * 1.31]);
            }
        }
    }
}

fn forest(
    b: &mut Batch,
    r: &mut Rng,
    ground: &Shelf<'_>,
    rows: &[Vec<P>],
    barriers: &mut Vec<[f32; 4]>,
) {
    // Deeper thickets on the eastern watershed. On the south, break the
    // planting into groves so the campanile is visible between trees.
    let mut positions: Vec<P> = Vec::new();
    for pass in 0..3 {
        for (i, row) in rows.iter().enumerate().step_by(3) {
            let k = match pass {
                0 => r.range(14., 19.) as usize,
                1 => r.range(20., 25.) as usize,
                _ => r.range(25., 30.) as usize,
            };
            let root = row[k];
            let [x, y, z] = root;
            if terrace::clearance(root) < 4.83
                || junction::clearance(root) < 4.25
                || tower_distance(root) < 6.6
                || distance_to_trail(root) < 3.8
                || x < -20.
                || z < -46.5
                || y < elevation(ground.land, root) - 0.036
                || (x < 18. && z < 3.6)
                || (x < 20. && z > 51.)
            {
                continue;
            }
            let height = r.range(4.2, 9.3);
            let grove = ground.forms.noise(x * 0.103, z * 0.097);
            let open = z > 38. && x < 32.;
            let chance = if open { 0.086 } else { 0.235 + 0.168 * grove };
            if r.unit() > chance
                || positions
                    .iter()
                    .any(|&p| dot(sub(p, root), sub(p, root)) < 6.45)
            {
                continue;
            }
            let species = if open || x < 0. || (i + pass) % 7 == 0 {
                trees::Species::Orchard
            } else if grove < -0.18 {
                trees::Species::Pine
            } else if grove > 0.27 {
                trees::Species::Larch
            } else if i % 2 == 0 {
                trees::Species::Oak
            } else {
                trees::Species::Fir
            };
            let h = if pass == 0 { height.min(6.7) } else { height };
            trees::plant(b, r, root, h, species);
            positions.push(root);
            let f = h * 0.02;
            barriers.push([x - f, z, x + f, z]);
        }
    }
}

pub(super) fn banks(
    b: &mut Batch,
    r: &mut Rng,
    road: &[Station],
    w: f32,
    land: Ground<'_>,
    barriers: &mut Vec<[f32; 4]>,
) {
    let shelf = Shelf {
        land,
        w,
        forms: Relief(r.0),
    };
    let mut rows = Vec::with_capacity(2 * road.len());
    for (i, &here) in road.iter().enumerate() {
        let next = road[(i + 1) % road.len()];
        for frame in [here, here.between(next, 0.5)] {
            rows.push(DISTANCE.iter().map(|&d| shelf.point(frame, d)).collect());
        }
    }
    batters(b, r, &shelf, &rows);
    forest(b, &mut Rng(r.0.rotate_left(13)), &shelf, &rows, barriers);
    trees::roadside(b, &mut Rng(r.0.rotate_left(7)), &rows, barriers);
}

/// East of the municipal boundary the shoulder turns into wooded foothills,
/// two broad valleys and the weathered ridges of the outer mountain chain.
/// Coordinates on the seam are shared with the village's southern range.
fn uplands(land: Ground<'_>, forms: Relief, x: f32, z: f32) -> f32 {
    let distance = (x - 88.).max(0.);
    let apron = land(148., (z - 14.).min(82.)) - 5. - if z <= 45. { 0.058 } else { 0. };
    let boundary = apron + (-6. - apron) * ease((z - 96.) / 12.);
    let foot = (x - 86.5).clamp(0., 1.5);
    let saddle = boundary - 0.39 * (1. - ease(foot / 1.5));
    let seam = ease(distance / 12.);
    let q = forms.noise(z * 0.039, distance * 0.023);
    let ravine = forms.noise(z * 0.074 + q * 0.61, distance * 0.044);
    let fine = forms.noise(z * 0.28 + x * 0.038, x * 0.211);
    let ripple = forms.noise(x * 0.39 + z * 0.53, z * 0.57);
    let ridge = |s: f32, w: f32| (-((distance - s) / w).powi(2)).exp();
    let terrace = ridge(19. + 6.2 * q, 11.) * (3.46 + 2.65 * ravine);
    let spine = ridge(55. + 7. * (z * 0.071).cos(), 19.) * (8.2 + 5.4 * q + 1.6 * ravine);
    let folds = ridge(101. + 16. * q, 24.) * (11.2 + 5.4 * (z * 0.059).sin() + 6.6 * ravine);
    let spires = 1. - forms.noise(z * 0.028, distance * 0.012).abs();
    let cirque = 16.5 + 11.7 * (z * 0.023).sin() + 14.7 * spires + 7.3 * ravine;
    let ridge_line = 158. + 11. * (z * 0.032).cos() + 12. * q + 3.1 * ravine;
    let chutes = forms.noise(z * 0.119 + q * 1.35, distance * 0.032).abs();
    let tooth = 1.2 * forms.noise(z * 0.45, distance * 0.31) + 3.6 * (chutes - 0.5);
    let alpine = ridge(ridge_line, 25.) * (cirque + tooth);
    let massif =
        ridge(242. + 21. * q, 38.) * (37. + 31. * (z * 0.049).cos() + 25. * spires + tooth * 2.7);
    let field = 0.63 * q + 0.38 * ravine + 0.139 * fine + 0.05 * ripple;
    let relief = 1.5 * field + terrace + spine + folds + alpine + massif;
    let north = ease((z + 153.) / 34.);
    saddle + seam * (relief - 7. * (1. - north)) - ease((distance - 296.) / 24.) * 15.
}

fn eastern_range(b: &mut Batch, r: &mut Rng, land: Ground<'_>, forms: Relief) {
    // Progressive spacing follows world geography. All sections stay in
    // the level at all times and meet along a single line of vertices.
    let point = |i: usize, j: usize| {
        let x = if i < 64 {
            86.5 + i as f32 * 0.66
        } else if i < 128 {
            128.74 + (i - 64) as f32 * 1.26
        } else {
            209.38 + (i - 128) as f32 * 1.86
        };
        let z = if j < 210 {
            -155. + j as f32 * 1.18
        } else {
            92.8 + (j - 210) as f32 * 2.03
        };
        let x = x + ease((x - 89.) / 7.) * forms.noise(x * 1.12, z * 0.82) * 0.19;
        let z = z + forms.noise(z * 1.31, x * 0.86) * 0.26;
        [
            x,
            junction::grade([x, 0., z], uplands(land, forms, x, z)),
            z,
        ]
    };
    let row = |j| (0..=238).map(|i| point(i, j)).collect::<Vec<_>>();
    let mut before = row(0);
    let mut current = before.clone();
    let mut next = row(1);
    let mut last: Vec<Corner> = vec![];
    let mut grove = Rng(r.0.rotate_left(21));
    for j in 0..=364 {
        let mut line = Vec::with_capacity(current.len());
        for (i, &p) in current.iter().enumerate() {
            let across = sub(
                current[(i + 1).min(current.len() - 1)],
                current[i.saturating_sub(1)],
            );
            let n = unit(cross(sub(next[i], before[i]), across));
            line.push((p, n));
            if i == 0 || j == 0 {
                continue;
            }
            let [x, y, z] = p;
            let f = forms.noise(x * 0.075, z * 0.086) + 0.4 * forms.noise(x * 0.17, z * 0.32);
            let density = forms.noise(x * 0.14, z * 0.083);
            let tone = (0.5 + f * 0.31 + density * 0.18).clamp(0., 0.999);
            let (mat, palette) = if y > 38. + f * 8.9 && n[1] > 0.54 {
                (Mat::Plaster, &[0xbbbfc2, 0xd4d7da, 0xe3e6e3][..])
            } else if n[1] < 0.71 || y > 21. + density * 5. || x > 217. {
                (
                    Mat::Rock,
                    &[0x33465a, 0x495766, 0x545e68, 0x646e77, 0x79818c][..],
                )
            } else if n[1] < 0.82 {
                (Mat::Rock, STONE)
            } else if density < 0.24 || x > 141. {
                (Mat::Meadow, &[0x384931, 0x465330, 0x59613a, 0x68643b][..])
            } else {
                (Mat::Meadow, HERB)
            };
            let col = palette[(tone * palette.len() as f32) as usize];
            let (mat, col) = if cfg!(feature = "surface") {
                (Mat::Meadow, 0x85805c)
            } else {
                (mat, col)
            };
            surface_cell(b, mat, col, [last[i - 1], line[i - 1], line[i], last[i]]);
            if !(91.5..165.).contains(&x) || !(-55.0..131.).contains(&z) {
                continue;
            }
            if n[1] < 0.59 || fields::farmyard(x, z) || junction::clearance(p) < 4.65 {
                continue;
            }
            let humid = (0.47 - 0.4 * density).clamp(0.13, 0.93);
            if grove.unit() < humid * 0.044 {
                let species = if x < 118. && grove.unit() < 0.31 {
                    trees::Species::Orchard
                } else if f < -0.26 {
                    trees::Species::Larch
                } else if z > 57. || x < 106. {
                    trees::Species::Pine
                } else {
                    trees::Species::Fir
                };
                let h = grove.range(3.6, 10.5);
                trees::plant(b, &mut grove, p, h, species);
            } else if x < 104. && r.unit() < 0.025 {
                let h = r.range(0.54, 1.51);
                trees::brush(b, r, p, h);
            }
        }
        last = line;
        before = current;
        current = next;
        next = row(j + 2);
    }
    // Sample exactly the displaced triangles used above, including the
    // shoulder grading and grid jitter under the farmstead.
    let site = |x: f32, z: f32| {
        let i = ((x - 86.5) / 0.66).floor() as usize;
        let j = ((z + 155.) / 1.18).floor() as usize;
        for u in i.saturating_sub(1)..=i + 1 {
            for v in j.saturating_sub(1)..=j + 1 {
                let [a, c, d, e] = [
                    point(u, v),
                    point(u, v + 1),
                    point(u + 1, v + 1),
                    point(u + 1, v),
                ];
                for [b, c] in [[c, d], [d, e]] {
                    let h = sub(b, a);
                    let k = sub(c, a);
                    let det = h[0] * k[2] - h[2] * k[0];
                    let s = ((x - a[0]) * k[2] - (z - a[2]) * k[0]) / det;
                    let t = (h[0] * (z - a[2]) - h[2] * (x - a[0])) / det;
                    if s >= 0. && t >= 0. && s + t <= 1. {
                        return a[1] + h[1] * s + k[1] * t;
                    }
                }
            }
        }
        junction::grade([x, 0., z], uplands(land, forms, x, z))
    };
    fields::farms(b, r, &site);
}

fn pasture(b: &mut Batch, r: &mut Rng, land: Ground<'_>, forms: Relief) {
    // On the south side of the pass the planted earth is continuous with
    // the actual hill sampler, even twelve metres below the nearest crest.
    let field = |x: f32, z: f32| {
        let roll = forms.noise(x * 0.137, z * 0.18) + 0.37 * forms.noise(x * 0.36, z * 0.29);
        let edge = ease((x - 18.) / 4.)
            * ease((87.9 - x) / 4.)
            * ease((z - 51.) / 5.)
            * ease((95.95 - z) / 4.);
        let y = land(x + 60., z - 14.) - 5.;
        y - 0.13 + edge * (0.39 + 0.14 * roll)
    };
    let point = |i: usize, j: usize| {
        let x = 18. + i as f32 * 0.625;
        let z = 51. + j as f32 * 0.625;
        let p = [x, field(x, z), z];
        let n = unit([
            field(x - 0.31, z) - field(x + 0.31, z),
            0.62,
            field(x, z - 0.31) - field(x, z + 0.31),
        ]);
        (p, n)
    };
    let mut prev: Vec<_> = (0..=112).map(|i| point(i, 0)).collect();
    let mut orchard = Rng(r.0.rotate_left(17));
    for j in 1..=72 {
        let row: Vec<_> = (0..=112).map(|i| point(i, j)).collect();
        for i in 0..112 {
            let q = [prev[i], row[i], row[i + 1], prev[i + 1]];
            let (mat, col) = soil(&q, forms);
            surface_cell(b, mat, col, q);
            let ([x, y, z], normal) = row[i];
            if y < land(x + 60., z - 14.) - 5.02 || z < 60. {
                continue;
            }
            let shade = forms.noise(x * 0.129, z * 0.137);
            if j % 7 == 1 && i % 8 == 1 && x < 42. && z < 84. && orchard.unit() > 0.11 {
                let h = orchard.range(2.6, 4.27);
                trees::plant(b, &mut orchard, row[i].0, h, trees::Species::Orchard);
            } else if x > 44. && shade > 0.26 && orchard.unit() < 0.038 {
                let h = orchard.range(3.1, 7.89);
                let kind = if x > 63. {
                    trees::Species::Pine
                } else {
                    trees::Species::Fir
                };
                trees::plant(b, &mut orchard, row[i].0, h, kind);
            } else if r.unit() < 0.039 {
                let h = r.range(0.25, 0.62);
                trees::tuft(b, r, row[i].0, normal, h);
            }
        }
        prev = row;
    }
}

pub(super) fn eastern_country(b: &mut Batch, r: &mut Rng, land: Ground<'_>) {
    let forms = Relief(r.0.rotate_left(17));
    eastern_range(b, r, land, forms);
    pasture(b, r, land, forms);
}
