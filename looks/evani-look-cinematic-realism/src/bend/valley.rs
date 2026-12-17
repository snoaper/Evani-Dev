//! The glacial valley has three distinct catchments. Each one is a complete
//! height field with a reverse slope. Spines, hanging valleys and snow
//! gullies follow the same underlying relief.
use super::*;

// The road origin is 60 m east of Cambria. The stone divide is at world
// x=36 and both bodies of water meet the same datum at world y=0.04.
const WEST: f32 = -24.;
const WATER: f32 = -4.96;
const ALP: &[u32] = &[0x273b56, 0x354e6e, 0x415e7e, 0x526e89, 0x6f879c, 0x879baa];
const SNOW: &[u32] = &[0xc0ced9, 0xe3ebef, 0xf3f5f2];
const PASTURE: &[u32] = &[0x4b522e, 0x5f5e3a, 0x716943, 0x82744d, 0x948455];
const WOODS: &[u32] = &[0x323d2c, 0x414d32, 0x4e5738, 0x595b38];

/// Broad structure in metres. The saddle between two glaciated cirques
/// sits below a crag on the west side of the main divide.
const DIVIDE: &[(f32, f32)] = &[
    (-211., 18.),
    (-176., 24.),
    (-151., 21.),
    (-117., 17.),
    (-82., 20.),
    (-64., 16.8),
    (-44., 22.),
    (-33., 24.),
    (-24., 14.8),
    (-20., 19.6),
    (-16.4, 24.3),
    (-13.1, 28.76),
    (-9.2, 26.35),
    (-7.1, 25.9),
    (-4.6, 24.),
    (-1.9, 25.5),
    (1.6, 25.2),
    (8., 22.1),
    (12., 20.6),
    (17., 19.3),
    (19., 21.55),
    (21.2, 22.),
    (26., 23.9),
    (32., 21.2),
    (40., 23.7),
    (46., 22.9),
    (57., 27.5),
    (79., 22.),
    (114., 29.),
    (143., 17.),
    (179., 26.),
    (227., 24.),
];
const SPUR: &[(f32, f32)] = &[
    (-155., 8.),
    (-109., 4.),
    (-80., 2.),
    (-58., 5.8),
    (-39., 9.2),
    (-23., 7.3),
    (-8., 8.5),
    (4., 10.),
    (17., 10.4),
    (36., 14.1),
    (58., 18.),
    (92., 10.),
    (119., 13.),
    (159., 9.7),
    (196., 15.),
];

fn profile(x: f32, points: &[(f32, f32)]) -> f32 {
    for pair in points.windows(2) {
        let [(a, h), (d, j)] = [pair[0], pair[1]];
        if x <= d {
            return h + (j - h) * ((x - a) / (d - a)).clamp(0., 1.);
        }
    }
    points[points.len() - 1].1
}

#[derive(Clone, Copy)]
pub(super) struct Relief(pub(super) u32);
impl Relief {
    pub(super) fn noise(self, x: f32, z: f32) -> f32 {
        let x0 = x.floor();
        let z0 = z.floor();
        let hash = |i: i32, j: i32| {
            let mut u =
                (i as u32).wrapping_mul(0x9e3779b9) ^ (j as u32).wrapping_mul(0x69069) ^ self.0;
            u = (u ^ (u >> 16)).wrapping_mul(0x7feb352d);
            u = (u ^ (u >> 15)).wrapping_mul(0x846ca68b);
            (u ^ (u >> 16)) as f32 * (2. / u32::MAX as f32) - 1.
        };
        let row = |j| {
            let a = hash(x0 as i32, j);
            a + (hash(x0 as i32 + 1, j) - a) * ease(x - x0)
        };
        let a = row(z0 as i32);
        a + (row(z0 as i32 + 1) - a) * ease(z - z0)
    }
    fn ridge(self, x: f32, z: f32, high: bool) -> f32 {
        let scale = if high { 1. } else { 0.64 };
        let pass = if high { -252. } else { -174. };
        let spine = pass + scale * (7.3 * (0.059 * x).sin() + self.noise(x * 0.09, 21.7) * 6.);
        let width = (z - spine).abs();
        let strike = x + width * 0.28 * (x * 0.063).sin() + 2.3 * self.noise(x * 0.075, z * 0.036);
        let y = profile(strike, if high { DIVIDE } else { SPUR });
        let fault = self.noise(strike * 0.101, z * 0.052).abs();
        let crack = self.noise(strike * 0.32, z * 0.097).abs();
        let splinters = self.noise(x * 0.78, z * 0.43);
        let spine_noise = 1.42 * self.noise(x * 0.19, z * 0.097) + 0.75 * splinters;
        let flutes = (fault * 5.2 + crack * 2.7 - 3.1) * ease(width / 16.);
        let descent = if z > spine {
            if high { 0.465 } else { 0.29 }
        } else {
            0.61
        };
        let crest = y + scale * (spine_noise + flutes) - width * descent;
        // Both reverse slopes slip under the floodplain west of the saddle.
        -10. + (crest + 10.) * ease((x - WEST) / if high { 9. } else { 18. })
    }
    fn terrace(self, x: f32, z: f32) -> f32 {
        let edge = -7.5 + 0.38 * (z + 51.) + 3.1 * (z * 0.16).sin();
        let inland = ease((x - edge.max(-17.)) / 29.);
        let undulations = 1.8 * self.noise(x * 0.08, z * 0.051)
            + 0.65 * self.noise(x * 0.18, z * 0.104)
            + 0.26 * self.noise(x * 0.31, z * 0.23);
        let climb = ease((-z - 46.) / 32.);
        let shoulder = 3.12 + 0.059 * x + 1.83 * (x * 0.071 + z * 0.037).sin();
        // A wooded headland between the reservoir and the hill town, well
        // beyond the road's northern hairpin. Its west toe falls into the cove.
        let headland = 13.16
            * (-((x - 16.4) / 12.5).powi(2) - ((z + 72.) / 14.2).powi(2)).exp()
            * ease((x + 1.) / 13.);
        let ribs = ease((x + 2.) / 11.)
            * (1.46 * self.noise(x * 0.16, z * 0.132) + 0.26 * self.noise(x * 0.56, z * 0.34));
        let terrain = (shoulder + undulations + headland + ribs) * climb - 0.18;
        let shore = -6.68 + 0.8 * undulations;
        (shore + (terrain - shore) * inland) - ease((-z - 112.) / 25.) * 7.9
    }
}

fn range(b: &mut Batch, r: &mut Rng, relief: Relief, high: bool) {
    let (xmin, nx, zmin, nz, dx, dz) = if high {
        (-24., 368, -333., 136, 0.64, 1.14)
    } else {
        (-24., 169, -222., 78, 1.33, 1.71)
    };
    let point = |i: usize, j: usize| {
        let x = xmin + i as f32 * dx;
        let z = zmin + j as f32 * dz;
        let x = x + dx * 0.31 * relief.noise(x * 3.1, z * 1.1);
        let z = z + dz * 0.22 * relief.noise(z * 1.7, x * 0.57);
        [x, relief.ridge(x, z, high), z]
    };
    let mut previous: Vec<_> = (0..=nx).map(|i| point(i, 0)).collect();
    for j in 1..=nz {
        let row: Vec<_> = (0..=nx).map(|i| point(i, j)).collect();
        for i in 0..nx {
            let a = previous[i];
            let u = row[i];
            let v = row[i + 1];
            let d = previous[i + 1];
            if a[1].max(u[1]).max(v[1]).max(d[1]) < -7. {
                continue;
            }
            let [x, y, z] = u;
            let erosion = relief.noise(x * 0.071, z * 0.13);
            let scree = relief.noise((x - z * 0.28) * 0.43, z * 0.11);
            let slides = relief.noise(x * 0.21, z * 0.051);
            let frost = y + erosion * 2.1 + scree * 1.45 + slides * 2.;
            let forest = erosion + 0.74 * slides + 0.45 * scree;
            for [p, q, s] in [[a, u, v], [a, v, d]] {
                let n = unit(cross(sub(q, p), sub(s, p)));
                let light = (0.5 + 0.45 * n[1] - 0.45 * n[0] + 0.24 * scree).clamp(0., 1.);
                let (mat, col) = if high && frost + 4.65 * n[1] > 25.6 && n[1] > 0.61 {
                    (Mat::Plaster, r.pick(SNOW))
                } else if high || (y > 7.5 && forest < -0.62) || n[1] < 0.46 {
                    (Mat::Rock, ALP[(light * 5.).round() as usize])
                } else if forest > 0.45 {
                    (Mat::Meadow, PASTURE[(light * 4.).round() as usize])
                } else {
                    (Mat::Meadow, WOODS[(light * 3.).round() as usize])
                };
                b.tri(mat, col, p, q, s);
            }
            if !high && z > -184. && y > -4.7 && forest < 0.24 && r.unit() < 0.27 {
                let h = r.range(1.23, 3.91);
                trees::plant(b, r, u, h, trees::Species::Fir);
            }
        }
        previous = row;
    }
}

fn reservoir(b: &mut Batch, r: &mut Rng, relief: Relief) {
    // At this scale the shader supplies capillary ripples. Larger swells
    // change the reflection angle without a second, coplanar water surface.
    let point = |i: usize, j: usize| {
        let z = -190.4 + j as f32 * 1.21;
        // The narrow throat beneath the old stone ridge closes the gap
        // between the channel and the pool. Stay east of the river mesh:
        // its banks and water are already owned by the Cambria terrain.
        let reach = profile(
            -z,
            &[
                (40., 0.),
                (53., 1.4),
                (63., 2.85),
                (79., 8.55),
                (92., 11.5),
                (104., 15.),
                (116., 18.),
                (125., 17.),
                (137., 0.),
            ],
        );
        let west = WEST - reach;
        let x = west + (-1. - west) * (i as f32 / 58.);
        let swell = 0.024 * relief.noise(x * 0.34, z * 0.79) + 0.013 * (x * 0.49 + z * 1.39).sin();
        [x, WATER + swell, z]
    };
    let mut prev: Vec<_> = (0..=58).map(|i| point(i, 0)).collect();
    for j in 1..=155 {
        let row: Vec<_> = (0..=58).map(|i| point(i, j)).collect();
        for i in 0..58 {
            let [x, _, z] = row[i];
            let tone = relief.noise(x * 0.039, z * 0.17) + 0.21 * relief.noise(x * 0.32, z * 0.61);
            let col = if x > -10. || z > -12. {
                0x536e76
            } else if tone > 0.47 {
                0x96a6a8
            } else if tone < -0.42 {
                0x7f9199
            } else {
                0x8c9fa7
            };
            b.quad(Mat::Water, col, prev[i], row[i], row[i + 1], prev[i + 1]);
        }
        prev = row;
    }

    // Low wooded islands break up the reflection beyond the inlet.
    for (x, z, rx, rz, h) in [
        (-18., -115., 1.89, 1.32, 0.54),
        (-10., -131., 2.2, 1.7, 0.68),
        (-19., -140., 2.7, 3.3, 0.61),
    ] {
        let peak = [x, WATER + h, z];
        let outline = |i: usize| {
            let a = i as f32 * TAU / 24.;
            let radius = 1. + 0.16 * (5. * a).sin() + 0.09 * (11. * a).cos();
            [x + rx * radius * a.cos(), -5.22, z + rz * radius * a.sin()]
        };
        for i in 0..24 {
            let a = outline(i);
            let c = outline((i + 1) % 24);
            b.tri(Mat::Meadow, r.pick(WOODS), peak, c, a);
            let tree = r.range(0.82, 2.87);
            let pos = lerp(peak, lerp(a, c, r.unit()), r.range(0.28, 0.68));
            trees::plant(b, r, pos, tree, trees::Species::Pine);
        }
    }
}

fn hamlet(b: &mut Batch, r: &mut Rng, ground: P, yaw: f32, scale: f32, tower: bool) {
    // Limewashed farmsteads, dark shutters, pantile roofs and the occasional
    // stone campanile. Each foundation runs down into its own sloping plot.
    let x_axis = direction(-yaw);
    let z_axis = cross(x_axis, UP);
    let local = |x: f32, y: f32, z: f32| {
        rise(
            add(ground, add(mul(x_axis, scale * x), mul(z_axis, scale * z))),
            scale * y,
        )
    };
    let plaster = r.pick(&[0xceb98e, 0xb6a782, 0xdecda9, 0xc0ad95]);
    let tile = r.pick(&[0x7d4630, 0x94563b, 0x724736, 0x8c5c44]);
    let w = r.range(1.45, 2.38);
    let d = r.range(1.14, 1.52);
    let eaves = r.range(1.69, 2.14);
    let ridge = eaves + r.range(0.78, 1.12);
    b.block_yaw(
        Mat::Plaster,
        plaster,
        local(0., 0.5 * (eaves - 1.42), 0.),
        mul([2. * w, eaves + 1.42, 2. * d], scale),
        0.,
        yaw,
    );
    for side in [-1., 1.] {
        let c = side * w;
        b.tri(
            Mat::Plaster,
            plaster,
            local(c, eaves, d * side),
            local(c, eaves, -d * side),
            local(c, ridge, 0.),
        );
        let z = side * (d + 0.18);
        let edge = side * (w + 0.144);
        b.quad(
            Mat::Tile,
            tile,
            local(-edge, eaves - 0.09, z),
            local(edge, eaves - 0.09, z),
            local(edge, ridge, 0.),
            local(-edge, ridge, 0.),
        );
        b.beam(
            Mat::Wood,
            BARK,
            local(-edge, eaves - 0.14, z),
            local(edge, eaves - 0.14, z),
            0.11 * scale,
            0.13 * scale,
        );
        for col in [-0.62, 0., 0.62] {
            let at = local(col * w, eaves - 0.57, side * (d + 0.01));
            b.block_yaw(
                Mat::Wood,
                0x302a21,
                at,
                mul([0.38, 0.52, 0.06], scale),
                0.,
                yaw,
            );
        }
    }
    b.block_yaw(
        Mat::Plaster,
        plaster,
        local(-0.49 * w, ridge, 0.43 * d),
        mul([0.31, 1.39, 0.32], scale),
        0.,
        yaw,
    );
    if tower {
        let centre = |x, y, z| local(x + w * 0.69, y, z - d * 0.79);
        b.block_yaw(
            Mat::Plaster,
            0xdecda9,
            centre(0., 1.67, 0.),
            mul([1.37, 5.97, 1.37], scale),
            0.,
            yaw,
        );
        for y in [3.51, 4.54] {
            b.block_yaw(
                Mat::Rock,
                0x807667,
                centre(0., y, 0.),
                mul([1.46, 0.15, 1.46], scale),
                0.,
                yaw,
            );
        }
        let square =
            [[-0.8, -0.8], [0.8, -0.8], [0.8, 0.8], [-0.8, 0.8]].map(|[x, z]| centre(x, 4.64, z));
        for k in 0..4 {
            b.tri(
                Mat::Tile,
                0x544e42,
                square[(k + 1) % 4],
                square[k],
                centre(0., 6.82, 0.),
            );
        }
        for x in [-0.28, 0.28] {
            b.block_yaw(
                Mat::Wood,
                0x302a21,
                centre(x, 4., 0.69),
                mul([0.27, 0.67, 0.06], scale),
                0.,
                yaw,
            );
        }
    }
}

fn foothills(b: &mut Batch, r: &mut Rng, relief: Relief) {
    // The farm belt rises from the shore on one continuous folded surface.
    // Sample the rock and the trees on the very same lattice. This keeps
    // trunks embedded all the way up the exposed, steep side of the pass.
    use crate::overlook::{TreeKind, plant_tree};
    let mut hedgerow = Rng(r.0.rotate_left(11));
    let point = |i: usize, j: usize| {
        let x = if i < 160 {
            -23.9 + i as f32 * 0.43
        } else {
            44.9 + (i - 160) as f32 * 1.6
        };
        let z = -139. + j as f32 * 0.54;
        let y = relief.terrace(x, z);
        let normal = unit([
            relief.terrace(x - 0.31, z) - relief.terrace(x + 0.31, z),
            0.62,
            relief.terrace(x, z - 0.31) - relief.terrace(x, z + 0.31),
        ]);
        ([x, y, z], normal)
    };
    let mut previous: Vec<_> = (0..=210).map(|i| point(i, 0)).collect();
    for j in 1..=170 {
        let row: Vec<_> = (0..=210).map(|i| point(i, j)).collect();
        for i in 0..210 {
            let ([x, y, z], normal) = row[i];
            if y < -6.1 && x < -13. {
                continue;
            }
            let tint = relief.noise(x * 0.081, z * 0.114) + 0.4 * relief.noise(x * 0.33, z * 0.26);
            let forest = tint < 0.064;
            let stone = normal[1] < 0.71 + 0.1 * tint;
            let (mat, col) = if stone {
                (Mat::Rock, if tint > 0.15 { 0x858075 } else { 0x736d61 })
            } else if forest {
                (Mat::Meadow, if tint < -0.5 { 0x4c5534 } else { 0x5d6139 })
            } else {
                (Mat::Meadow, if tint > 0.62 { 0x857a4c } else { 0x726d43 })
            };
            let (mat, col) = if cfg!(feature = "surface") {
                (Mat::Meadow, 0x85805c)
            } else {
                (mat, col)
            };
            surface_cell(
                b,
                mat,
                col,
                [previous[i], row[i], row[i + 1], previous[i + 1]],
            );
            if y < -4.25 || x < -5. || z < -117. {
                continue;
            }
            let p = rise(row[i].0, -0.064);
            // Coppiced terraces, a belt of broadleaf orchard trees and
            // occasional fir spires provide depth and different silhouettes.
            if x < 35. && z > -90. && normal[1] > 0.36 {
                let chance = if forest { 0.0105 } else { 0.0025 };
                if hedgerow.unit() < chance {
                    let h = hedgerow.range(1.48, 4.52);
                    let kind = if hedgerow.unit() < 0.56 {
                        TreeKind::Fir
                    } else {
                        TreeKind::Orchard
                    };
                    plant_tree(b, &mut hedgerow, p, h, kind);
                } else if hedgerow.unit() < 0.009 && x < 21. {
                    let h = hedgerow.range(0.35, 1.15);
                    trees::bush(b, &mut hedgerow, p, h);
                }
            } else if forest && hedgerow.unit() < 0.011 {
                let h = hedgerow.range(1.28, 3.8);
                plant_tree(b, &mut hedgerow, p, h, TreeKind::Fir);
            }
        }
        previous = row;
    }
    for (x, z, h, kind) in [
        (2.1, -58.1, 3.7, TreeKind::Olive),
        (6.2, -64.7, 3.9, TreeKind::Holm),
        (11.4, -59.2, 3.1, TreeKind::Coppice),
        (9.2, -61.1, 4.6, TreeKind::Orchard),
        (15.8, -54.4, 4.1, TreeKind::Orchard),
        (20.8, -60.6, 4.2, TreeKind::Coppice),
    ] {
        let foot = [x, relief.terrace(x, z) - 0.07, z];
        plant_tree(b, &mut hedgerow, foot, h, kind);
    }
    for (x, z, size) in [
        (-11., -106., 0.58),
        (12., -93., 0.66),
        (35., -105., 0.79),
        (82., -81., 0.95),
    ] {
        for (i, (dx, dz)) in [
            (0., 0.),
            (-4., 2.),
            (5., -1.),
            (2., 4.),
            (-3., -4.),
            (5., 4.),
        ]
        .into_iter()
        .enumerate()
        {
            let x = x + dx;
            let z = z + dz;
            let y = relief.terrace(x, z);
            if y < -3.2 {
                continue;
            }
            let angle = r.range(-0.94, 1.19);
            let s = size * r.range(0.92, 1.06);
            hamlet(b, r, [x, y, z], angle, s, i == 0);
        }
    }
    for (x, z) in [(-8., -168.), (28., -171.), (8., -155.), (20., -170.)] {
        let y = relief.ridge(x, z, false);
        let angle = r.unit();
        hamlet(b, r, [x, y, z], angle, 0.69, false);
    }
}

pub(super) fn basin(b: &mut Batch, r: &mut Rng) {
    let relief = Relief(r.0);
    reservoir(b, r, relief);
    foothills(b, r, relief);
    range(b, r, relief, false);
    range(b, r, relief, true);
}

// The two independently generated valleys must leave the same channel open.
// Trace the assembled geometry from both survey points, in world coordinates.
#[cfg(test)]
#[test]
fn watershed_sightlines() {
    let seed = 514263u32;
    let pass = b"pass".iter().fold(seed ^ 0x811c9dc5, |s, c| {
        (s ^ u32::from(*c)).wrapping_mul(16777619)
    });
    // The eastern shoulder lies between the circuit and the town. Sample
    // the height on that line using the actual terrain and stream seed.
    let relief = Relief(pass.rotate_left(21));
    let crossing = lerp([-0.125, 1.83, 7.86], [26.4, 22.9, -153.5], 0.5);
    let ridge = relief.terrace(crossing[0], crossing[2]);
    println!("road to town line y={} headland y={ridge}", crossing[1]);
    assert!(ridge > crossing[1]);
    let mut scene = MeshLibrary::default();
    let mut west = Batch::new();
    let shelf = |x: f32, z: f32| {
        let d = -z;
        -0.058 * d + 0.0007 * d * d + 0.30 * ease(x.abs() / 6.) - 0.98 * ease((d - 6.) / 6.)
    };
    crate::overlook::build(&mut west, seed, &shelf);
    let mut east = Batch::new();
    basin(&mut east, &mut Rng(pass.rotate_left(21)));
    let assemblies = [
        (west.install(&mut scene).unwrap(), [0., 16., 0.]),
        (east.install(&mut scene).unwrap(), [60., 5., -14.]),
    ];
    let targets = [
        [8., 1.92, -151.],
        [18.4, 0.04, -166.],
        [25.8, 0.04, -184.],
        [22.4, 0.04, -195.],
        [10.6, 0.04, -212.],
        [8.5, 0.04, -222.],
        [16.9, 0.04, -239.],
        [25.8, 0.04, -259.],
    ];
    for offset in [0., 0.6] {
        let eye = [offset, 17.64 + offset * 0.22, 0.];
        let mut probes = targets.map(|p| (sub(p, eye), f32::INFINITY, u32::MAX));
        for (parts, origin) in &assemblies {
            probe_scene(&scene, parts, *origin, eye, &mut probes);
        }
        for (i, (dir, depth, kind)) in probes.iter().enumerate() {
            println!(
                "eye={offset} target={:?} first={:?} material={kind}",
                targets[i],
                add(eye, mul(*dir, *depth))
            );
        }
        for (i, (_, depth, kind)) in probes.iter().enumerate() {
            assert_eq!(
                *kind,
                if i == 0 {
                    Mat::Rock.slot()
                } else {
                    Mat::Water.slot()
                },
                "target {:?}",
                targets[i]
            );
            assert!((*depth - 1.).abs() < 0.01);
        }
    }
}
