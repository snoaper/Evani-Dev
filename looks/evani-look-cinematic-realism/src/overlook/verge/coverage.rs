//! Geometry samples along the two approaches. This is the original plateau
//! profile used by the handling capture. The actual Country triangulates it.
use super::*;
use std::collections::BTreeSet;

pub(super) fn upland(x: f32, z: f32) -> f32 {
    let d = -z;
    let down = smooth((d + 0.9) / 40.);
    let hills = (x * 0.215 + z * 0.087).sin() * 1.34 + (z * 0.35 - x * 0.084).sin() * 0.72;
    let north = smooth((z - 3.) / 30.);
    let west = smooth((-x - 7.) / 29.);
    let east = smooth((x - 10.) / 26.);
    let shore = -14.4 + 1.8 * (z * 0.129).sin();
    let summit = -down * 12.7 + hills * (0.47 + down * 0.61) - smooth(-z / 9.) * 0.93;
    let south = summit * (1. - west) + shore * west;
    let ground = south * (1. - north) - 16. * north;
    let shelf = -11. - 5. * north;
    let blend = (1. - smooth((d - 12.) / 10.))
        * (1. - smooth((x.abs() - 10.) / 8.))
        * (1. - smooth(z / 8.));
    let lip = -0.058 * d + 0.0007 * d * d + smooth(x.abs() / 6.) * 0.30
        - 0.98 * smooth((d - 6.) / 6.)
        + 0.038 * ((x * 1.526 - z * 0.711).sin() + 0.35 * (z * 2.35).sin());
    let y = ground * (1. - east) + shelf * east;
    y + (lip - y) * blend
}

#[derive(Debug)]
struct Coverage {
    grass: usize,
    median: f32,
    p95: f32,
    max: f32,
    covered: f32,
}

fn sample_points(east: bool) -> Vec<[f32; 2]> {
    let mut pts = vec![];
    for side in [-1., 1.] {
        for j in 0..if east { 66 } else { 27 } {
            let at = if east {
                3.25 + j as f32 * 0.49
            } else {
                0.35 + j as f32 * 0.43
            };
            for k in 0..8 {
                let v = 1.38 + 0.432 * k as f32;
                let [x, d] = if east {
                    [at, -branch(at) + side * v]
                } else {
                    [trail(at).0 + side * v, at]
                };
                if tread(x, d) > 1.21 {
                    pts.push([x, d]);
                }
            }
        }
    }
    pts
}

fn measure(out: &Parts, verge: &Verge, lib: &MeshLibrary, plan: &Country, east: bool) -> Coverage {
    let ids: BTreeSet<_> = verge.grass.iter().flatten().map(|p| p.mesh.0).collect();
    let mut grass = vec![];
    let (mut floating, mut contacts, mut high) = (0, 0, 0.0f32);
    let mut unique = BTreeSet::new();
    for p in out {
        let [x, y, z] = p.position;
        if !ids.contains(&p.mesh.0)
            || x < -7.
            || x > 37.
            || !(-17.0..7.).contains(&z)
            || unique.contains(&[x.to_bits(), z.to_bits()])
        {
            continue;
        }
        let floor = plan.height(x, -z);
        assert!(y <= floor + 0.001);
        assert!(clearance(plan, x, -z) >= 0.12 && shoulder(plan, x, -z) >= 1.09);
        assert!(!plan.water(x, -z));
        let mesh = lib.get(p.mesh).unwrap();
        for v in mesh.vertices.iter().step_by(7).filter(|v| v[1] < -0.017) {
            let [u, h, w] = placed(p, [v[0], v[1], v[2]]);
            let lift = h - plan.height(u, -w);
            contacts += 1;
            high = high.max(lift);
            floating += usize::from(lift > 0.004);
        }
        if mesh.vertices.iter().step_by(4).any(|v| {
            let [u, y, w] = placed(p, [v[0], v[1], v[2]]);
            y > plan.height(u, -w) + 0.042
        }) {
            unique.insert([x.to_bits(), z.to_bits()]);
            grass.push([x, -z]);
        }
    }
    let mut distance: Vec<_> = sample_points(east)
        .into_iter()
        .map(|[a, b]| {
            grass
                .iter()
                .fold(f32::INFINITY, |best, &[x, d]| {
                    best.min((a - x) * (a - x) + (b - d) * (b - d))
                })
                .sqrt()
        })
        .collect();
    distance.sort_by(f32::total_cmp);
    let n = distance.len();
    let covered = distance.iter().filter(|&&d| d < 0.7).count() as f32 / n as f32;
    assert_eq!(floating, 0, "floating root, maximum clearance {high}m");
    println!("physical supports: {floating}/{contacts} over 4mm above grade, highest={high:.4}m");
    Coverage {
        grass: grass.len(),
        median: distance[n / 2],
        p95: distance[n * 95 / 100],
        max: distance[n - 1],
        covered,
    }
}

#[test]
fn climb_and_east_branch() {
    let plan = Country::new(514263, &upland);
    let seed = b"groundcover".iter().fold(plan.seed ^ 0x811c9dc5, |s, c| {
        (s ^ u32::from(*c)).wrapping_mul(16777619)
    });
    let mut lib = MeshLibrary::default();
    let mut verge = Verge::grow(&mut lib, seed).unwrap();
    verge.survey(&plan);
    for &(x, d, east) in &[
        (50.0608, 9.1379, true),
        (31., 4., true),
        (22.1, 4.5067, true),
        (14.7334, 4.5371, true),
        (0., 7.3667, false),
        (0., 8., false),
    ] {
        let player = [x, plan.height(x, d), -d];
        let mut out = vec![];
        let started = std::time::Instant::now();
        verge.around(&mut out, &plan, [0.; 3], player);
        let hydration = started.elapsed();
        let triangles: u64 = out
            .iter()
            .map(|p| u64::from(lib.get(p.mesh).unwrap().triangles()))
            .sum();
        let c = measure(&out, &verge, &lib, &plan, east);
        assert!(
            c.covered > 0.94 && c.p95 < 0.7 && c.max < 1.17,
            "missing shoulder plants {c:?}"
        );
        let started = std::time::Instant::now();
        for _ in 0..5 {
            out.clear();
            verge.around(&mut out, &plan, [0.; 3], player);
        }
        println!(
            "x={x} d={d} visible={} median={:.3}m p95={:.3}m max={:.3}m within70cm={:.1}% parts={} triangles={triangles} cold={hydration:?} warm={:?}",
            c.grass,
            c.median,
            c.p95,
            c.max,
            c.covered * 100.,
            out.len(),
            started.elapsed() / 5
        );
    }
}

#[test]
fn hills_keep_both_sides_of_the_walk_clear() {
    let plan = Country::new(514263, &upland);
    // Test the actual interpolated ground, not a smoothed visual proxy.
    for i in 0..=330 {
        let x = 3. + i as f32 * 0.1;
        let z = Verge::branch(x);
        for shoulder_offset in [-0.31, 0., 0.31] {
            let d = -z + shoulder_offset;
            assert!(clearance(&plan, x, d) < 0.);
            assert!(plan.road_y(x, d).is_some() && !plan.blocked(x, d));
        }
    }
    for i in 0..=120 {
        let d = i as f32 * 0.1;
        let x = trail(d).0;
        assert!(clearance(&plan, x, d) < 0.);
        assert!(plan.road_y(x, d).is_some() && !plan.blocked(x, d));
    }
    let mut kinds = BTreeSet::new();
    let mut ends = BTreeSet::new();
    let mut patches = 0;
    for (i, j) in [
        (0, 1),
        (3, 0),
        (6, 2),
        (-2, 16),
        (-5, 7),
        (3, 21),
        (11, 32),
        (-17, 41),
    ] {
        let roots = sward::cell(&plan, i, j);
        assert_eq!(roots, sward::cell(&plan, i, j));
        if !roots.is_empty() {
            patches += 1;
        }
        for r in roots {
            let [x, y, z] = r.at;
            assert!(eligible(&plan, x, -z));
            assert!(y <= plan.height(x, -z));
            assert!(!plan.water(x, -z));
            assert!(clearance(&plan, x, -z) >= 0.12);
            ends.insert(r.extent.round() as i32);
            kinds.insert(r.kind);
        }
    }
    assert!(patches >= 6 && kinds.len() >= 8 && ends.len() >= 16);
}

#[test]
fn low_sward_blades_carry_stable_shading_and_do_not_slide() {
    let mut lib = MeshLibrary::default();
    let mut rng = Rng(334);
    let at = [17., -3., -4.];
    for kind in 0..sward::FORMS {
        let form = sward::model(83, kind).install(&mut lib).unwrap();
        let m = lib.get(form[0].mesh).unwrap();
        assert!(m.vertices.iter().filter(|v| v[4] > 0.36).count() > m.vertices.len() / 2);
        let root = Root::new(&mut rng, at, UP, 14 + kind, 1., 68., false);
        let mut parts = vec![];
        root.emit(&mut parts, &form, [0.; 3], at);
        let full = parts[0];
        parts.clear();
        root.emit(&mut parts, &form, [0.; 3], add(at, [56., 0., 0.]));
        let short = parts[0];
        assert!(short.scale[1] < full.scale[1]);
        for k in [0, 2] {
            assert_eq!(short.scale[k], full.scale[k]);
            assert_eq!(short.position[k], full.position[k]);
        }
    }
}
