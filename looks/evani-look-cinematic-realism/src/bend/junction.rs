//! Two full-width departures from the track. Entry vertices are shared
//! with the ragged outer asphalt edge; the far cross sections are exact
//! world-space joins for the road network.
use super::*;

pub const SOUTH_EXIT: [[f32; 2]; 4] = [[65.44, 24.], [59.30, 28.90], [51., 26.95], [51., 34.]];
const EAST_EXIT: [[f32; 2]; 4] = [[132.54, 0.], [141., 0.], [151., 0.], [160., 0.]];
const HALF: f32 = 3.5;
const STEPS: usize = 88;
const WIDTH: usize = 10;

/// World-space elevation at the south approach. The outgoing road meets
/// the apron with a slope of -0.32 m/m and no crossfall.
pub fn south_exit_height(z: f32) -> f32 {
    let t = ((z - 29.) / 5.).clamp(0., 1.);
    5. - 1.4 * t * t + 0.4 * t * t * t
}

#[derive(Clone, Copy, PartialEq)]
enum Branch {
    East,
    South,
}

impl Branch {
    fn controls(self) -> [P; 4] {
        let q = if self == Self::East {
            EAST_EXIT
        } else {
            SOUTH_EXIT
        };
        q.map(|[x, z]| [x - 60., 0., z + 14.])
    }
    fn height(self, p: P) -> f32 {
        if self == Self::East {
            0.
        } else {
            south_exit_height(p[2] - 14.) - 5.
        }
    }
    fn frame(self, t: f32) -> (P, P) {
        let [a, b, c, d] = self.controls();
        let ab = lerp(a, b, t);
        let bc = lerp(b, c, t);
        let cd = lerp(c, d, t);
        let from = lerp(ab, bc, t);
        let to = lerp(bc, cd, t);
        let p = lerp(from, to, t);
        (p, unit(cross(sub(to, from), UP)))
    }
}

/// Distance to the edge of a seven-metre paved corridor, including
/// the flared junction mouths. Negative values are inside the pavement.
pub(super) fn clearance([x, _, z]: P) -> f32 {
    let extra = 2.68 * ease((83. - x) / 10.);
    let east = (z - 14.).abs().hypot((69. - x).max(x - 131.).max(0.)) - HALF - extra;
    if x > 20. || !(19.0..=63.0).contains(&z) {
        return east;
    }
    let mut best = east;
    let mut from = Branch::South.controls()[0];
    for i in 1..=25 {
        let t = i as f32 / 24.;
        let to = if i == 25 {
            [-9., 0., 55.]
        } else {
            Branch::South.frame(t).0
        };
        let u = to[0] - from[0];
        let v = to[2] - from[2];
        let a = x - from[0];
        let c = z - from[2];
        let f = ((u * a + v * c) / (u * u + v * v)).clamp(0., 1.);
        let width = HALF + 2.72 * ease((0.42 - t) / 0.38);
        best = best.min((a - f * u).hypot(c - f * v) - width);
        from = to;
    }
    best
}

/// Grade the bank under the road and blend back into the hillside
/// over several metres. No hard lip is left at the edge of the tar.
pub(super) fn grade(p: P, existing: f32) -> f32 {
    let d = clearance(p);
    let eastern = p[0] > 20.;
    let reach = if eastern {
        ease((p[0] - 68.) / 3.) * ease((160. - p[0]) / 29.)
    } else {
        ease((54. - p[2]) / 5.96)
    };
    if reach <= 0. {
        return existing;
    }
    let target = if eastern {
        0.
    } else {
        Branch::South.height(p) - 0.32 * (p[2] - 48.).max(0.)
    };
    let width = if eastern && p[0] > 88. {
        11. + 0.65 * (existing - target).abs()
    } else {
        3.71
    };
    let blend = (1. - ease((d - 0.42) / width)) * reach;
    let grade = if !eastern && p[2] > 48. {
        (target - 0.051).min(existing)
    } else {
        target - 0.051
    };
    existing + blend * (grade - existing)
}

struct Mouth {
    kind: Branch,
    center: usize,
    edge: [P; WIDTH * 2 + 1],
}

impl Mouth {
    fn locate(kind: Branch, road: &[Station], seams: &[[f32; 2]], w: f32) -> Self {
        let target = kind.controls()[0];
        let distance = |i: usize| {
            let d = sub(road[i].at(-w, 0.), target);
            dot(d, d)
        };
        let mut center = 0;
        for i in 1..road.len() {
            if distance(i) < distance(center) {
                center = i;
            }
        }
        let edge = std::array::from_fn(|j| {
            let i = (center + road.len() + j - WIDTH) % road.len();
            road[i].at(-w - seams[i][0], 0.)
        });
        Self { kind, center, edge }
    }
    fn point(&self, u: f32, t: f32) -> P {
        let ([mut x, _, mut z], side) = self.kind.frame(t);
        let s = 2. * u - 1.;
        let index = u * (WIDTH * 2) as f32;
        let k = (index as usize).min(WIDTH * 2 - 1);
        let inlet = lerp(self.edge[k], self.edge[k + 1], index - k as f32);
        let (origin, across) = self.kind.frame(0.);
        let delta = sub(inlet, add(origin, mul(across, s * HALF)));
        let flare = 1. - ease(t / 0.4);
        x += side[0] * s * HALF + delta[0] * flare;
        z += side[2] * s * HALF + delta[2] * flare;
        let p = [x, 0., z];
        [x, self.kind.height(p), z]
    }
    fn layer(&self, b: &mut Batch, r: &mut Rng) {
        let section = |j: usize| {
            let t = j as f32 / STEPS as f32;
            std::array::from_fn::<_, 21, _>(|k| {
                let u = k as f32 / (WIDTH * 2) as f32;
                let p = if j == 0 {
                    self.edge[k]
                } else {
                    self.point(u, t)
                };
                let mut n = UP;
                if self.kind == Branch::South {
                    let g = ((p[2] - 43.) / 5.).clamp(0., 1.);
                    n = unit([0., 1., (2.8 * g - 1.2 * g * g) / 5.]);
                }
                (p, n)
            })
        };
        let mut prev = section(0);
        for j in 1..=STEPS {
            let row = section(j);
            for k in 0..WIDTH * 2 {
                let col = match k {
                    0 | 19 => 0x494848,
                    2 | 3 | 7 | 12 | 16 | 17 => 0x4d4b4b,
                    _ => 0x504e4c,
                };
                surface_cell(
                    b,
                    Mat::Asphalt,
                    col,
                    [prev[k], prev[k + 1], row[k + 1], row[k]],
                );
            }
            for i in [0, WIDTH * 2] {
                let side = if i == 0 { -1. } else { 1. };
                let a = prev[i].0;
                let c = row[i].0;
                let verge = |p: P| {
                    let mut out = add(p, mul(unit(cross(sub(c, a), UP)), 0.27 * side));
                    out[1] = self.kind.height(out) - 0.055;
                    // At both ends the shoulder meets an independent road.
                    // Keep the joins perpendicular on those final sections.
                    if p[0] == 100. {
                        out[0] = 100.;
                    }
                    if p[2] == 48. {
                        out[2] = 48.;
                    }
                    out
                };
                let z = verge(a);
                let d = verge(c);
                if i == 0 {
                    b.quad(Mat::Meadow, LOAM, a, c, d, z);
                } else {
                    b.quad(Mat::Meadow, LOAM, z, d, c, a);
                }
                let inward = if i == 0 { 1 } else { WIDTH * 2 - 1 };
                let line = |s: [(P, P); 21], f| rise(lerp(s[i].0, s[inward].0, f), 0.0045);
                let width = r.range(0.21, 0.26);
                let [l, u, v, w] = [
                    line(prev, 0.36),
                    line(row, 0.36),
                    line(row, 0.36 + width),
                    line(prev, 0.36 + width),
                ];
                if i == 0 {
                    b.quad(Mat::Asphalt, 0xcac6b9, w, v, u, l);
                } else {
                    b.quad(Mat::Asphalt, 0xcac6b9, l, u, v, w);
                }
            }
            // Short paint marks stop before the swept junction radius.
            let step = if self.kind == Branch::South { 23 } else { 15 };
            if j > STEPS / 4 && j % step < step / 3 {
                let marking =
                    |s: [(P, P); 21], i: usize| rise(lerp(s[WIDTH].0, s[i].0, 0.123), 0.004);
                b.quad(
                    Mat::Asphalt,
                    0xac874a,
                    marking(prev, WIDTH - 1),
                    marking(prev, WIDTH + 1),
                    marking(row, WIDTH + 1),
                    marking(row, WIDTH - 1),
                );
            }
            prev = row;
        }
    }
}

pub(super) fn pave(
    b: &mut Batch,
    road: &[Station],
    w: f32,
    seams: &[[f32; 2]],
    seed: u32,
) -> Vec<bool> {
    let mut openings = vec![false; road.len()];
    if road.len() <= WIDTH * 2 {
        return openings;
    }
    let mut paint = Rng(seed.rotate_left(7));
    for kind in [Branch::East, Branch::South] {
        let entry = Mouth::locate(kind, road, seams, w);
        let separation = sub(entry.edge[WIDTH], kind.controls()[0]);
        if dot(separation, separation) > 2.25 {
            continue;
        }
        for k in 0..WIDTH * 2 {
            openings[(entry.center + road.len() + k - WIDTH) % road.len()] = true;
        }
        entry.layer(b, &mut paint);
    }
    openings
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(lib: &MeshLibrary, items: &Parts, p: P) -> f32 {
        let mut ray = [([0., -1., 0.], f32::INFINITY, u32::MAX)];
        let eye = rise(p, 7.);
        probe_scene(lib, items, [0.; 3], eye, &mut ray);
        assert!(ray[0].1.is_finite(), "missing driveable contact at {p:?}");
        eye[1] - ray[0].1
    }

    #[test]
    fn spurs_have_level_edges_and_unobstructed_seven_metre_joins() {
        for kind in [Branch::East, Branch::South] {
            let (origin, right) = kind.frame(0.);
            let entry = Mouth {
                kind,
                center: WIDTH,
                edge: std::array::from_fn(|i| add(origin, mul(right, (i as f32 - 10.) * 0.52))),
            };
            let mut b = Batch::new();
            entry.layer(&mut b, &mut Rng(51));
            let mut lib = MeshLibrary::default();
            let parts: Parts = b
                .install(&mut lib)
                .unwrap()
                .into_iter()
                .filter(drive_surface)
                .collect();
            for k in 0..=8 {
                let t = k as f32 / 8.;
                for r in [0.002, 0.5, 0.998] {
                    let p = entry.point(r, t);
                    let h = sample(&lib, &parts, p);
                    assert!(
                        (h - p[1]).abs() < 0.004,
                        "incorrect road elevation {p:?} -> {h}"
                    );
                }
            }
            let a = entry.point(0., 1.);
            let c = entry.point(1., 1.);
            assert!((dot(sub(a, c), sub(a, c)) - 49.).abs() < 1e-4);
            let world = add(lerp(a, c, 0.5), [60., 5., -14.]);
            assert_eq!(
                world,
                if kind == Branch::East {
                    [160., 5., 0.]
                } else {
                    [51., 4., 34.]
                }
            );
        }
    }

    #[test]
    fn market_bays_and_every_tread_are_ground_not_overhead_furniture() {
        let mut b = Batch::new();
        let mut stops = Vec::new();
        terrace::build(&mut b, &mut Rng(58), &|_, _| -0.08, &mut stops);
        let mut lib = MeshLibrary::default();
        let all = b.install(&mut lib).unwrap();
        let parts: Parts = all.iter().copied().filter(drive_surface).collect();
        assert!(parts.iter().all(|p| p.material != Mat::Wood.slot()));
        for (x, y, z) in [
            (51., 4., 34.),
            (51., 3.6, 36.5),
            (51., 3.6, 38.2),
            (60., 3.6, 37.5),
        ] {
            let p = [x - 60., y - 5., z + 14.];
            assert!((sample(&lib, &parts, p) - p[1]).abs() < 0.003);
        }
        let mut prev = 3.744;
        for i in 0..22 {
            let z = 35. + (i as f32 + 0.5) * 5.95 / 22.;
            let h = sample(&lib, &parts, [-15.2, 0., z + 14.]) + 5.;
            assert!((0.16..0.18).contains(&(prev - h)));
            prev = h;
        }
        assert!((prev - 0.005).abs() < 0.002);
        for [ax, az, bx, bz] in stops {
            let u = bx - ax;
            let v = bz - az;
            let f = (((-9. - ax) * u + (48. - az) * v) / (u * u + v * v)).clamp(0., 1.);
            assert!(
                (ax + 9. + f * u).hypot(az - 48. + f * v) > 3.5,
                "rail crosses south spur"
            );
        }
    }
}
