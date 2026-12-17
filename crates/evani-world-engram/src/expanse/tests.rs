use super::*;

const SEEDS: [u32; 5] = [0, 1, 514263, 0xdeadbeef, u32::MAX];

#[test]
fn starting_carriageway_is_exactly_level_and_seven_metres_wide() {
    for seed in SEEDS {
        let map = Expanse::new(seed);
        for i in -128..=128 {
            let x = f64::from(i) * 0.25;
            assert_eq!(map.road_center(x), 0.);
            for z in [-3.5, -3.49, -1., 0., 1., 3.49, 3.5] {
                let ground = map.sample(x, z);
                assert_eq!(ground.height, 0., "seed={seed}, x={x}, z={z}");
                assert!((ground.road - (z.abs() - 3.5) as f32).abs() < 0.00001);
            }
            assert!(map.sample(x, 3.51).road > 0.);
            assert!(map.sample(x, -3.51).road > 0.);
        }
        for sign in [-1., 1.] {
            assert!(map.road_center(sign * 32.1).abs() < 0.001);
            assert!(map.road_center(sign * 160.).abs() > 3.);
        }
    }
}

#[test]
fn roads_intersect_and_remain_driveable_across_the_world() {
    let mut steepest = 0.0f32;
    let mut dirt = 0.0f32;
    let mut spot = [0.; 2];
    let mut dirt_spot = [0.; 2];
    for seed in SEEDS {
        let world = Expanse::new(seed);
        for lane in [-12, -1, 0, 1, 7, 1_000_011] {
            for axis in [Axis::East, Axis::North, Axis::Trail] {
                let route = world.curve(axis, lane);
                let mut last: Option<f32> = None;
                for i in -260..=260 {
                    let along = i as f64 * 2.7;
                    let p = route.at(along);
                    let [x, z] = if axis == Axis::East {
                        [along, p.value]
                    } else {
                        [p.value, along]
                    };
                    let surface = world.sample(x, z);
                    assert!(p.slope.abs() < 0.57 && surface.height.is_finite());
                    if axis == Axis::Trail {
                        assert!(
                            surface.path.min(surface.road) <= 0.001,
                            "broken trail at ({x},{z})"
                        );
                    } else {
                        assert!(surface.road <= -3.49, "missing road at ({x},{z})");
                        let w = 3.5 / norm(1., p.slope);
                        let (u, v) = if axis == Axis::East {
                            (x - w * p.slope, z + w)
                        } else {
                            (x + w, z - w * p.slope)
                        };
                        let other = if axis == Axis::East {
                            world.nearest_for_test(u, v, false)
                        } else {
                            world.nearest_for_test(u, v, true)
                        };
                        if other > 9. {
                            let profile = world.sample(u, v);
                            assert!(
                                profile.road.abs() < 0.002,
                                "edge {} at {u},{v}",
                                profile.road
                            );
                        }
                    }
                    if let Some(y) = last {
                        let grade = (surface.height - y).abs() / 2.7;
                        if axis == Axis::Trail {
                            if grade > dirt {
                                dirt = grade;
                                dirt_spot = [x, z];
                            }
                        } else if grade > steepest {
                            steepest = grade;
                            spot = [x, z];
                        }
                    }
                    last = Some(surface.height);
                }
            }
        }
        for col in [-4, -1, 0, 1, 6, 1_000_011] {
            for row in [-5, -1, 0, 1, 12, -2_000_122] {
                let [x, z] = world.junction(col, row);
                assert!((world.east_west(row, x) - z).abs() < 1e-5);
                assert!((world.north_south(col, z) - x).abs() < 1e-5);
                assert!(world.sample(x, z).road < -3.5);
            }
        }
    }
    println!("steepest paved route: {steepest} at {spot:?}, trail: {dirt} at {dirt_spot:?}");
    assert!(steepest < 0.24);
    assert!(dirt < 0.46);
}

fn check_seam(world: &Expanse, x: f64, z: f64) {
    let a = world.sample(x, z);
    assert!(a.height.is_finite());
    for v in [a.woods, a.village, a.moisture, a.field] {
        assert!((0.0..=1.).contains(&v));
    }
    for (u, v) in [(0.0015, 0.), (0., -0.0015)] {
        let b = world.sample(x + u, z + v);
        for (lhs, rhs) in [
            (a.height, b.height),
            (a.road, b.road),
            (a.path, b.path),
            (a.pavement, b.pavement),
        ] {
            assert!(
                (lhs - rhs).abs() < 0.013,
                "seam at x={x},z={z}: {a:?} -> {b:?}"
            );
        }
    }
}

#[test]
fn horizontal_and_vertical_borders_are_continuous_even_far_from_zero() {
    for seed in SEEDS {
        let map = Expanse::new(seed);
        for i in [
            -4294967313,
            -1_000_001,
            -9,
            -3,
            -2,
            -1,
            0,
            1,
            2,
            3,
            7,
            116,
            1_717_359,
            4294967313i64,
        ] {
            let x = i as f64 * TILE;
            for k in -39..=39 {
                let t = k as f64 * 5.25;
                check_seam(&map, x - 0.0008, -x + t);
                check_seam(&map, -x + t, x + 0.0008);
                check_seam(
                    &map,
                    t,
                    network::ROW * i as f64 + network::ROW * 0.5 + 0.0008,
                );
                check_seam(
                    &map,
                    network::COL * i as f64 + network::COL * 0.5 - 0.0008,
                    t,
                );
            }
        }
    }
}

#[test]
fn request_order_large_coordinates_and_seed_changes() {
    let world = Expanse::new(514263);
    let indices = [
        (-1, -1),
        (0, 0),
        (1, 1),
        (-7, 9),
        (1_000_071, -2_000_083),
        (4_294_967_413, -4_294_967_931),
        (-4_294_967_413, 4_294_967_931),
    ];
    let first = indices.map(|(i, j)| world.sites(i, j));
    for k in (0..indices.len()).rev() {
        let (i, j) = indices[k];
        assert_eq!(world.sites(i, j), first[k]);
        for s in &first[k] {
            assert_eq!((s.x / TILE).floor() as i64, i);
            assert_eq!((s.z / TILE).floor() as i64, j);
            assert_eq!(world.sample(s.x, s.z).height, s.y);
        }
    }
    assert_ne!(first[5], first[6]);
    let other = Expanse::new(514264);
    assert_ne!(world.road_center(370.), other.road_center(370.));
    assert_ne!(world.north_south(-5, 620.), other.north_south(-5, 620.));
    assert_ne!(world.sample(-53., 69.).woods, other.sample(-53., 69.).woods);
    assert_ne!(world.sites(1, 1), other.sites(1, 1));
    let west = world.sites(-1, -1);
    let east = world.sites(1, 1);
    assert_ne!(west, east);
}

fn check_area(world: &Expanse, ix: i64, iz: i64, span: i64) -> (usize, usize, usize) {
    let mut area = Vec::new();
    for j in iz..iz + span {
        for i in ix..ix + span {
            for site in world.sites(i, j) {
                assert_eq!((site.x / TILE).floor() as i64, i);
                assert_eq!((site.z / TILE).floor() as i64, j);
                let g = world.sample(site.x, site.z);
                assert_eq!(g.height, site.y);
                assert!(g.road.min(g.path).min(g.pavement) > site.radius);
                assert!(site.contains(site.x, site.z, 0.));
                area.push(site);
            }
        }
    }
    area.sort_by(|a, b| a.x.total_cmp(&b.x));
    let (mut trees, mut houses, mut towers) = (0, 0, 0);
    for (i, p) in area.iter().enumerate() {
        for q in &area[i + 1..] {
            if q.x - p.x > 13. {
                break;
            }
            assert!(
                norm(p.x - q.x, p.z - q.z) > f64::from(p.radius + q.radius),
                "overlap: {p:?} {q:?}"
            );
        }
        match p.kind {
            Kind::Tree => {
                trees += 1;
                continue;
            }
            Kind::House => houses += 1,
            Kind::Tower => towers += 1,
        }
        let [a, b] = p.door().unwrap();
        let [u, v] = p.street.unwrap();
        let street = world.sample(u, v);
        assert!(street.path.min(street.road) < 0.);
        let (s, c) = f64::from(p.yaw).sin_cos();
        assert!(((u - a) * c - (v - b) * s).abs() < 0.001);
        assert!((u - a) * s + (v - b) * c > 0.);
        for t in 0..=10 {
            let f = t as f64 * 0.1;
            let x = mix(a, u, f);
            let z = mix(b, v, f);
            for (k, q) in area.iter().enumerate() {
                if k != i && (q.x - x).abs() < 8. {
                    assert!(!q.contains(x, z, 0.41), "door obstructed: {p:?} {q:?}");
                }
            }
        }
        for j in [-0.5, 0.5] {
            for k in [-0.5, 0.5] {
                let x = p.x + j * c * p.width as f64 + k * s * p.depth as f64;
                let z = p.z - j * s * p.width as f64 + k * c * p.depth as f64;
                let foot = world.sample(x, z);
                assert!(
                    (foot.height - p.y).abs() < 0.0001,
                    "unlevel foundation: {p:?}"
                );
                assert!(foot.road.min(foot.path).min(foot.pavement) > 0.);
            }
        }
    }
    (trees, houses, towers)
}

#[test]
fn villages_and_neighbouring_woods_leave_open_frontages() {
    let mut populations = std::collections::BTreeSet::new();
    for seed in SEEDS {
        let world = Expanse::new(seed);
        let (trees, houses, towers) = check_area(&world, -2, -2, 7);
        println!("seed {seed}: {trees} trees, {houses} houses, {towers} towers");
        assert!(trees > 0 && houses >= 3 && towers > 0);
        populations.insert(houses);
        let _ = check_area(&world, -9, -9, 4);
        let _ = check_area(&world, 1_017_391, -1_793_022, 3);
    }
    assert!(populations.len() > 1);
}

#[test]
fn sampling_cost_and_diversity() {
    let world = Expanse::new(514263);
    let start = std::time::Instant::now();
    let mut counters = [0; 5];
    let mut total = 0.;
    let n = 257;
    for i in 0..n {
        for j in 0..n {
            let g = world.sample(i as f64 * 2.41 - 207., j as f64 * 1.95 - 183.);
            total += g.height;
            for (k, condition) in [
                g.road < 0.,
                g.path < 0.,
                g.pavement < 0.,
                g.woods > 0.67,
                g.field > 0.72,
            ]
            .into_iter()
            .enumerate()
            {
                if condition {
                    counters[k] += 1;
                }
            }
        }
    }
    println!(
        "{} vertices in {:?}, signed field coverage {counters:?}, datum sum={total}",
        n * n,
        start.elapsed()
    );
    assert!(total.is_finite() && counters.iter().all(|&n| n > 0));
}
