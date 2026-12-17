//! Geometry-only audit. At the centre of each one-centimetre square, solve
//! the triangle's vertical intersection and compare to the triangulated ground.
//! This measures the projection of actual leaves, not plant root proximity.
use super::*;

const STEP: f32 = 0.01;
const N: usize = 416;
const BAND: usize = 15;

fn plateau(x: f32, z: f32) -> f32 {
    let original = coverage::upland(x, z);
    let margin = (z - branch(x)).abs();
    let apron = (1. - smooth((margin - 1.42) / 6.7))
        * smooth((x - 2.) / 5.)
        * (1. - smooth((x - 34.) / 2.));
    let road = -0.16 - 10.84 * smooth((x - 2.) / 34.)
        + 0.18 * (x * 0.45).sin() * smooth((x - 3.) / 5.) * (1. - smooth((x - 27.) / 7.))
        + 0.042 * margin.min(1.6).powi(2);
    mix(original, road, apron)
}

#[derive(Clone, Copy, Default)]
struct Samples {
    count: usize,
    hit: [usize; 4],
}
impl Samples {
    fn record(&mut self, dist2: usize) {
        self.count += 1;
        for (i, d) in [0, 5, 10, 15].into_iter().enumerate() {
            self.hit[i] += usize::from(dist2 <= d * d);
        }
    }
    fn percent(self) -> [f32; 4] {
        self.hit.map(|v| 100. * v as f32 / self.count.max(1) as f32)
    }
}

struct Area {
    west: f32,
    north: f32,
    ground: Vec<f32>,
    contact: Vec<bool>,
}

impl Area {
    fn new(plan: &Country, x: f32, d: f32) -> Self {
        let west = x - 0.5 * (N - 1) as f32 * STEP;
        let north = d - 0.5 * (N - 1) as f32 * STEP;
        let ground = (0..N * N)
            .map(|k| plan.height(west + (k % N) as f32 * STEP, north + (k / N) as f32 * STEP))
            .collect();
        Self {
            west,
            north,
            ground,
            contact: vec![false; N * N],
        }
    }
    fn include(&mut self, mesh: &Mesh, instance: &MeshInstance) {
        let vertex = |v: &[f32; 6]| {
            let [x, y, z] = placed(instance, [v[0], v[1], v[2]]);
            [(x - self.west) / STEP, y, (-z - self.north) / STEP]
        };
        let points: Vec<_> = mesh.vertices.iter().map(vertex).collect();
        for [a, b, c] in mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|tri| tri.map(|k| points[k as usize]))
        {
            let left = a[0].min(b[0]).min(c[0]).ceil().max(0.) as usize;
            let right = a[0].max(b[0]).max(c[0]).floor().min((N - 1) as f32) as usize;
            let low = a[2].min(b[2]).min(c[2]).ceil().max(0.) as usize;
            let high = a[2].max(b[2]).max(c[2]).floor().min((N - 1) as f32) as usize;
            if left > right || low > high {
                continue;
            }
            let (u, v) = (sub(b, a), sub(c, a));
            let det = u[0] * v[2] - u[2] * v[0];
            if det.abs() < 1e-10 {
                continue;
            }
            for j in low..=high {
                for i in left..=right {
                    let k = j * N + i;
                    if self.contact[k] {
                        continue;
                    }
                    let (dx, dz) = (i as f32 - a[0], j as f32 - a[2]);
                    let s = (dx * v[2] - dz * v[0]) / det;
                    let t = (dz * u[0] - dx * u[2]) / det;
                    if s >= 0.
                        && t >= 0.
                        && s + t <= 1.
                        && a[1] + u[1] * s + v[1] * t > self.ground[k] + 0.008
                    {
                        self.contact[k] = true;
                    }
                }
            }
        }
    }
    fn audit(&self, plan: &Country) -> [Samples; 3] {
        let mut dx = vec![N; N * N];
        for j in 0..N {
            let mut last = N;
            for i in 0..N {
                let k = j * N + i;
                last = if self.contact[k] { 0 } else { last + 1 };
                dx[k] = last;
            }
            last = N;
            for i in (0..N).rev() {
                let k = j * N + i;
                last = if self.contact[k] { 0 } else { last + 1 };
                dx[k] = dx[k].min(last);
            }
        }
        let mut groups = [Samples::default(); 3];
        for j in BAND..N - BAND {
            for i in BAND..N - BAND {
                let x = self.west + i as f32 * STEP;
                let d = self.north + j as f32 * STEP;
                let edge = clearance(plan, x, d);
                let mut dist2 = N * N;
                for v in j - BAND..=j + BAND {
                    let horizontal = dx[v * N + i];
                    let vertical = v.abs_diff(j);
                    dist2 = dist2.min(horizontal * horizontal + vertical * vertical);
                }
                if edge >= 0.15 {
                    groups[0].record(dist2);
                } else if edge >= 0. {
                    groups[1].record(dist2);
                } else if edge < -0.26 {
                    groups[2].record(dist2);
                }
            }
        }
        groups
    }
}

#[test]
fn turf_footprint() {
    let plan = Country::new(514263, &plateau);
    let mut lib = MeshLibrary::default();
    let seed = b"groundcover".iter().fold(plan.seed ^ 0x811c9dc5, |s, c| {
        (s ^ u32::from(*c)).wrapping_mul(16777619)
    });
    let mut verge = Verge::grow(&mut lib, seed).unwrap();
    verge.survey(&plan);
    let original: std::collections::BTreeSet<_> =
        verge.grass.iter().flatten().map(|p| p.mesh.0).collect();
    let turf: std::collections::BTreeSet<_> = verge
        .turf
        .models
        .iter()
        .flatten()
        .map(|p| p.mesh.0)
        .collect();
    let mut old_hits = 0;
    let mut filled = 0;
    let mut gaps = 0;
    let mut samples = 0;
    for &(x, d, u, v) in &[
        (22.1, 4.5067, 18.3, 5.35),
        (14.7334, 4.5371, 11.3, 2.69),
        (0., 7.3667, -1.34, 4.13),
        (22.1, 4.5067, 20.7, 7.1),
        (26., 4., 21., -0.03),
        (-7.15, 65., -10.24, 66.1),
    ] {
        let mut out = vec![];
        let eye = [x, plan.height(x, d), -d];
        verge.around(&mut out, &plan, [0.; 3], eye);
        let mut area = Area::new(&plan, u, v);
        let mut before = Area::new(&plan, u, v);
        let mut floating = 0;
        let mut peak = 0.0f32;
        let mut roots = 0;
        let mut triangles = 0u64;
        for p in &out {
            let is_turf = turf.contains(&p.mesh.0);
            if !is_turf && !original.contains(&p.mesh.0) {
                continue;
            }
            let mesh = lib.get(p.mesh).unwrap();
            triangles += mesh.triangles() as u64;
            if (p.position[0] - u).abs() < 2.86 && (p.position[2] + v).abs() < 2.86 {
                area.include(mesh, p);
                if is_turf {
                    for &vertex in mesh.vertices.iter().filter(|v| v[1] < -0.012) {
                        let [x, y, z] = placed(p, [vertex[0], vertex[1], vertex[2]]);
                        let delta = y - plan.height(x, -z);
                        floating += usize::from(delta > 0.004);
                        peak = peak.max(delta);
                        roots += 1;
                    }
                } else {
                    before.include(mesh, p);
                }
            }
        }
        let [bank, fringe, worn] = area.audit(&plan);
        let (_, slope) = ground_normal(&plan, u, v, true);
        let mut local_blank = 0;
        let mut local_fill = 0;
        for j in BAND..N - BAND {
            for i in BAND..N - BAND {
                let x = area.west + i as f32 * STEP;
                let d = area.north + j as f32 * STEP;
                if clearance(&plan, x, d) < 0.15 {
                    continue;
                }
                let k = j * N + i;
                old_hits += usize::from(before.contact[k]);
                if !before.contact[k] {
                    local_blank += 1;
                    local_fill += usize::from(area.contact[k]);
                }
            }
        }
        gaps += local_blank;
        filled += local_fill;
        samples += bank.count;
        println!(
            "roots {floating}/{roots} high={peak:.5}  previously blank soil filled={:.2}%",
            100. * local_fill as f32 / local_blank as f32
        );
        println!(
            "at {u},{v} slope={slope:.2} sampled={} overhead/5/10/15cm {:?} fringe {:?} path {:?} instances={} grass triangles={triangles}",
            bank.count,
            bank.percent(),
            fringe.percent(),
            worn.percent(),
            out.len()
        );
        assert_eq!(floating, 0, "floating turf root, high={peak}");
        assert!(
            bank.percent()[0] > 65.
                && bank.percent()[1] > 98.
                && bank.percent()[2] > 99.5
                && bank.percent()[3] > 99.9
        );
        if fringe.count > 1000 {
            assert!(fringe.percent()[0] > 45. && fringe.percent()[1] > 96.);
        }
        assert_eq!(worn.hit[0], 0);
        assert!(local_fill as f32 > 0.65 * local_blank as f32);
    }
    println!(
        "total area probes={samples} direct before={old_hits} blank patches={gaps} filled={filled}"
    );
}

#[test]
fn reusable_turf_mats_are_small_3d_membranes_with_distinct_forms() {
    let mut library = MeshLibrary::default();
    let mut silhouettes = std::collections::BTreeSet::new();
    for variant in 0..18 {
        let model = Verge::short_turf(514263, variant)
            .install(&mut library)
            .unwrap();
        assert_eq!(model.len(), 2);
        let mut occupied = std::collections::HashSet::new();
        let mut top = 0.0f32;
        let mut bottom = 0.0f32;
        let mut reach = 0.0f32;
        for part in model {
            assert_eq!(part.material, Mat::Leaf.slot());
            let mesh = library.get(part.mesh).unwrap();
            for &[x, y, z, nx, ny, nz] in &mesh.vertices {
                assert!((nx * nx + ny * ny + nz * nz - 1.).abs() < 0.001);
                top = top.max(y);
                bottom = bottom.min(y);
                reach = reach.max(x.hypot(z));
            }
            for tri in mesh.indices.as_chunks::<3>().0 {
                let mut key = tri.map(|k| {
                    let v = mesh.vertices[k as usize];
                    [v[0].to_bits(), v[1].to_bits(), v[2].to_bits()]
                });
                key.sort_unstable();
                assert!(occupied.insert(key), "mirrored or repeated membrane");
            }
        }
        assert!(top > 0.066 && top < 0.24 && bottom < -0.011 && (0.195..0.43).contains(&reach));
        silhouettes.insert((top.to_bits(), reach.to_bits()));
    }
    assert_eq!(silhouettes.len(), 18);
    println!(
        "reusable turf slots={} vertices={} triangles={}",
        library.live_count(),
        library
            .meshes()
            .iter()
            .map(|m| m.vertices.len())
            .sum::<usize>(),
        library.meshes().iter().map(Mesh::triangles).sum::<u32>()
    );
}

fn gallery_seed(seed: u32) -> u32 {
    b"groundcover".iter().fold(seed ^ 0x811c9dc5, |s, c| {
        (s ^ u32::from(*c)).wrapping_mul(16777619)
    })
}

#[test]
fn short_turf_distance_budget_and_gaps() {
    let plan = Country::new(514263, &plateau);
    let mut lib = MeshLibrary::default();
    let grass = turf::Turf::grow(&mut lib, gallery_seed(plan.seed)).unwrap();
    let mut cache = GroundCache::default();
    let mut band = std::collections::BTreeMap::new();
    for (id, m) in grass.models.iter().enumerate() {
        for p in m {
            band.insert(p.mesh.0, id / 18);
        }
    }
    let mut peak = 0;
    for &(u, v) in &[(20.7, 7.1), (21., -0.03), (-10.24, 66.1)] {
        let mut reference = 0.;
        for distance in [0., 5., 12.] {
            let mut out = vec![];
            grass.emit(&mut cache, &mut out, &plan, [0.; 3], [u + distance, 0., -v]);
            let mut area = Area::new(&plan, u, v);
            let mut totals = [0u64; 3];
            for p in &out {
                let mesh = lib.get(p.mesh).unwrap();
                totals[band[&p.mesh.0]] += u64::from(mesh.triangles());
                if (p.position[0] - u).abs() < 2.86 && (p.position[2] + v).abs() < 2.86 {
                    area.include(mesh, p);
                }
            }
            let total = totals.iter().sum::<u64>();
            let measurements = area.audit(&plan)[0].percent();
            println!(
                "short turf [{u},{v}] at {distance}m: {totals:?} total={total} cover={measurements:?}"
            );
            if distance == 0. {
                reference = measurements[0];
            }
            assert!(measurements[0] >= 65. && (measurements[0] - reference).abs() < 10.);
            assert!(measurements[1] >= 98. && measurements[2] >= 99.5 && measurements[3] >= 99.9);
            peak = peak.max(total);
        }
    }
    // Count before frustum culling, including the two-tone patch courts
    // out to their individually seeded outer limits.
    for &(x, d) in &[
        (0., 0.),
        (22.1, 4.5067),
        (14.7334, 4.5371),
        (0., 7.3667),
        (-47., 182.),
        (-62., 211.),
        (12., 144.),
        (64., 159.),
        (86.4, 167.5),
        (-90., 246.),
    ] {
        let mut out = vec![];
        grass.emit(&mut cache, &mut out, &plan, [0.; 3], [x, 0., -d]);
        let total = out
            .iter()
            .map(|p| u64::from(lib.get(p.mesh).unwrap().triangles()))
            .sum::<u64>();
        println!("short turf x={x} north={d} pre-cull {total}");
        peak = peak.max(total);
    }
    println!("maximum requested short grass triangles = {peak}");
    assert!(peak <= 10_000_000);
}

#[test]
fn short_turf_phases_change_one_at_a_time_without_a_fixed_ring() {
    let mut transitions = [0; 300];
    let mut disappear = [0; 300];
    for key in 0..4096 {
        assert_eq!(Verge::short_turf_bands(3., key), Some(([0, 0], 1.)));
        assert_eq!(Verge::short_turf_bands(5., key), Some(([1, 1], 1.)));
        assert_eq!(Verge::short_turf_bands(12., key), Some(([2, 2], 1.)));
        assert_eq!(Verge::short_turf_bands(26., key), None);
        let mut previous = [0usize, 0];
        let mut height = 1.;
        for i in 0..=260 {
            let distance = i as f32 * 0.1;
            let Some((levels, h)) = Verge::short_turf_bands(distance, key) else {
                assert!(height < 0.022);
                disappear[i] += 1;
                break;
            };
            assert_eq!(
                Some((levels[0], h)),
                Verge::short_turf_profile(distance, key)
            );
            assert!(h <= height && height - h <= 0.05);
            let moved =
                usize::from(previous[0] != levels[0]) + usize::from(previous[1] != levels[1]);
            assert!(moved <= 1 && previous[0] <= levels[0] && previous[1] <= levels[1]);
            transitions[i] += moved;
            previous = levels;
            height = h;
        }
    }
    let active = transitions.iter().filter(|&&n| n > 0).count();
    let falling = disappear.iter().filter(|&&n| n > 0).count();
    assert!(active >= 43 && falling >= 96);
    assert!(transitions.iter().all(|&n| n < 600));
}

#[test]
fn short_turf_shares_leaf_tips_and_balances_projected_pigments() {
    let mut lib = MeshLibrary::default();
    let seed = gallery_seed(514263);
    let mut area = [[0f64; 2]; 3];
    let mut light = [[0f64; 2]; 3];
    let mut counts = [0usize; 3];
    for variant in 0..18 {
        let mut full = std::collections::BTreeSet::new();
        let mut pigments = [[0.; 4]; 2];
        for level in 0..3 {
            let template = Verge::short_turf_lod(seed, variant, level)
                .install(&mut lib)
                .unwrap();
            assert_eq!(template.len(), 2);
            let mut matching = 0;
            let mut vertices = 0;
            for (i, p) in template.iter().enumerate() {
                if level == 0 {
                    pigments[i] = p.color;
                } else {
                    assert_eq!(pigments[i], p.color);
                }
                let mesh = lib.get(p.mesh).unwrap();
                counts[level] += mesh.triangles() as usize;
                for &[x, y, z, ..] in &mesh.vertices {
                    let key = [x.to_bits(), y.to_bits(), z.to_bits(), i as u32];
                    if level == 0 {
                        full.insert(key);
                    } else {
                        matching += usize::from(full.contains(&key));
                    }
                    vertices += 1;
                }
                for tri in mesh.indices.as_chunks::<3>().0 {
                    let [a, b, c] = tri.map(|k| {
                        let v = mesh.vertices[k as usize];
                        [v[0], v[1], v[2]]
                    });
                    let normal = cross(sub(b, a), sub(c, a));
                    for (k, axis) in [UP, unit([1., 0.19, 0.6])].into_iter().enumerate() {
                        let cross_section = f64::from(dot(normal, axis).abs());
                        area[level][k] += cross_section;
                        light[level][k] += cross_section * f64::from(p.color[1]);
                    }
                }
            }
            // Each bundled shoot is five vertices; its terminal point
            // retains the exact position and pigment of the full blade.
            if level != 0 {
                assert!(matching * 6 > vertices);
            }
        }
    }
    println!(
        "short-turf template triangles {counts:?}; projected areas {area:?}; projected green {light:?}"
    );
    for level in 1..=2 {
        for k in 0..2 {
            let relative = area[level][k] / area[0][k];
            assert!((0.72..1.26).contains(&relative));
            let ratio = (light[level][k] / area[level][k]) / (light[0][k] / area[0][k]);
            assert!((0.93..1.07).contains(&ratio));
        }
    }
    assert!(counts[2] < counts[1] && counts[1] < counts[0]);
}
