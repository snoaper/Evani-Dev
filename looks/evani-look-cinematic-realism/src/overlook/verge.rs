//! Small plants grow from deterministic stands spread across the land.
//! Spatial cells index the seeds only. Each family spills beyond its parent
//! cell, follows the slope and keeps its roots when the player moves.
use super::botany::{self, lift, radial};
use super::*;
use evani_render::math::{quat_axis_angle, quat_mul};
use evani_world_engram::uplands::{BELL, BRIDGE, WATER};
use std::collections::BTreeMap;
use std::sync::Mutex;
mod contact;
mod sward;
mod turf;

/// Signed world Z of the eastbound spur, in metres relative to Cambria.
pub fn branch(x: f32) -> f32 {
    -4. - 0.16 * (x * 0.5).sin()
}

const STEP: f32 = 3.2;
const EXTENT: f32 = 28.5;

pub struct Verge {
    canopy: trees::Canopy,
    turf: turf::Turf,
    grass: Vec<Parts>,
    grass_feet: Vec<contact::Footprint>,
    stone_feet: Vec<contact::Footprint>,
    pebbles: Vec<Parts>,
    reeds: Vec<Parts>,
    bank: Vec<Root>,
    cache: Mutex<GroundCache>,
}

#[derive(Default)]
struct GroundCache {
    seed: Option<u32>,
    sites: BTreeMap<(i32, i32), Vec<Root>>,
    fields: BTreeMap<(i32, i32), Vec<Root>>,
    turf: BTreeMap<(i32, i32), Vec<turf::LivingStand>>,
}

/// A rooted plant or a small spill of gravel. Orientations are computed on
/// survey, not reconstructed every frame or relative to a viewer.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Root {
    at: P,
    rotation: [f32; 4],
    scale: P,
    brightness: f32,
    kind: usize,
    extent: f32,
    gravel: bool,
}

impl Root {
    fn new(
        r: &mut Rng,
        at: P,
        normal: P,
        kind: usize,
        scale: f32,
        extent: f32,
        gravel: bool,
    ) -> Self {
        let side = cross(UP, normal);
        let yaw = quat_axis_angle(UP, r.range(-PI, PI));
        let rotation = if dot(side, side) < 1.0e-8 {
            yaw
        } else {
            let tilt = quat_axis_angle(unit(side), normal[1].clamp(-1., 1.).acos());
            quat_mul(tilt, yaw)
        };
        Self {
            at,
            rotation,
            scale: [
                scale * r.range(0.76, 1.21),
                scale,
                scale * r.range(0.85, 1.17),
            ],
            brightness: r.range(0.86, 1.025),
            kind,
            extent,
            gravel,
        }
    }

    fn emit(&self, out: &mut Parts, model: &Parts, origin: P, local: P) {
        let dx = local[0] - self.at[0];
        let dz = local[2] - self.at[2];
        let dist2 = dx * dx + dz * dz;
        if dist2 >= self.extent * self.extent {
            return;
        }
        // A broad, staggered fade keeps the lower field present as the
        // narrow blades thin out. The basal footprint never slides laterally.
        let start = if self.extent > 48. { 0.56 } else { 0.61 };
        let growth = ease(self.extent, start * self.extent, dist2.sqrt());
        if growth < 0.005 {
            return;
        }
        self.grown(out, model, origin, growth);
    }

    fn grown(&self, out: &mut Parts, model: &[MeshInstance], origin: P, growth: f32) {
        let scale = [self.scale[0], self.scale[1] * growth, self.scale[2]];
        let sink = if self.gravel {
            0.027
        } else if self.extent > 48. {
            0.061
        } else {
            0.047
        };
        let position = lift(add(origin, self.at), -sink * self.scale[1] * (1. - growth));
        for &source in model {
            let [r, g, b, a] = source.color;
            let v = self.brightness;
            out.push(MeshInstance {
                position,
                rotation: self.rotation,
                scale,
                color: [r * v, g * v, b * v, a],
                ..source
            });
        }
    }
}

fn patch(r: &mut Rng, kind: usize) -> Batch {
    let mut b = Batch::new();
    let colors = match kind {
        0..=2 => [0x586730, 0x809047],
        3..=5 => [0x737638, 0x96934a],
        6..=8 => [0x766c38, 0x9d8a4c],
        9..=10 => [0x516331, 0x76834a],
        _ => [0x606a35, 0x899751],
    };
    let base = r.range(-PI, PI);
    let sweep = radial(base);
    let tangent = cross(sweep, UP);
    let tall = match kind {
        0..=2 => r.range(0.137, 0.215),
        3..=5 => r.range(0.15, 0.31),
        6..=8 => r.range(0.209, 0.324),
        _ => r.range(0.14, 0.271),
    };
    let count = if kind >= 9 { 3 } else { 3 + kind % 3 };
    for i in 0..count {
        let phase = base + i as f32 * 2.39;
        let sideways = mul(tangent, r.range(0.012, 0.091) * phase.sin());
        let aligned = mul(sweep, r.range(0.019, 0.139) * phase.cos());
        let root = lift(add(sideways, aligned), -0.018);
        let size = tall * r.range(0.58, 1.21);
        if (9..=10).contains(&kind) && i % 2 == 0 {
            flora::dock(&mut b, r, root, size, colors);
        } else {
            flora::tuft(&mut b, r, root, size, colors, kind.is_multiple_of(3));
        }
        if (4..=8).contains(&kind) && i == 0 {
            let height = size * r.range(1.05, 1.48);
            flora::barley(&mut b, r, root, height, colors[0], colors[1]);
        }
        if kind >= 11 && i < 2 {
            let hue = [0xcebfa2, 0xb89444, 0xa1849e][kind - 11];
            flora::flower(&mut b, r, root, size * 1.35, hue, colors[0]);
        }
    }
    b
}

/// Gravel follows the track in broken little drifts. Angular flattened
/// chips replace the uniform dressed blocks used on the earlier verge.
fn stones(r: &mut Rng, kind: usize) -> Batch {
    let mut b = Batch::new();
    let col = [0x98846a, 0x70634f, 0x938776, 0xb49c7a][kind];
    let mesh = b.mesh(Mat::Rock, col);
    let count = 1 + kind % 3;
    for i in 0..count {
        let u = r.range(-PI, PI);
        let scatter = if i == 0 { 0. } else { r.range(0.023, 0.062) };
        let p = [scatter * u.sin(), -0.002, scatter * u.cos()];
        let length = r.range(0.008, 0.047) * if i == 0 { 1.27 } else { 1. };
        let h = length * r.range(0.27, 0.61);
        let w = length * r.range(0.51, 0.91);
        let start = mesh.vertices.len() as u32;
        let n = 7;
        for row in 0..3 {
            let broad = [0.78, 1., 0.61][row];
            for j in 0..n {
                let t = u + (j as f32 + r.range(-0.15, 0.15)) * TAU / n as f32;
                let x = t.cos() * broad * r.range(0.77, 1.14);
                let z = -t.sin() * broad * r.range(0.75, 1.23);
                let rise = [-0.81, 0.31, 0.85][row] + r.range(-0.098, 0.15);
                let pos = add(p, [x * length, rise * h, z * w]);
                let idx = vertex(mesh, pos, unit([x, rise * 1.66, z]));
                if row > 0 {
                    let next = start + row as u32 * n + (j + 1) % n;
                    mesh.indices
                        .extend([idx - n, next - n, idx, idx, next - n, next]);
                }
            }
        }
        let centre = vertex(mesh, lift(p, h), UP);
        for j in 0..n {
            mesh.indices
                .extend([centre, start + 2 * n + j, start + 2 * n + (j + 1) % n]);
        }
    }
    b
}

/// Limit the lean of live plants. Gravity pulls new blades skyward, while
/// stones lie directly along the surveyed surface normal.
fn ground_normal(plan: &Country, x: f32, d: f32, gravel: bool) -> (P, f32) {
    let dx = (plan.height(x + 0.125, d) - plan.height(x - 0.125, d)) * 4.;
    let dz = (plan.height(x, d - 0.125) - plan.height(x, d + 0.125)) * 4.;
    let slope = dx.hypot(dz);
    let lean = if gravel {
        1.
    } else {
        0.91 / (1. + slope * 0.095)
    };
    (unit([-dx * lean, 1., -dz * lean]), slope)
}

fn territory(x: f32, d: f32) -> bool {
    (-15.8..478.).contains(&d)
        && x > -398.
        && (x > -47.9 || d > 38.1)
        && (x < 35.9 || d >= 150. && x < 111.9)
}

fn shoulder(plan: &Country, x: f32, d: f32) -> f32 {
    if d < 14. {
        return tread(x, d);
    }
    let half = if plan.terrace(x, d) { 1.29 } else { 0.83 };
    let route = plan.road_distance(x, d) / half;
    if d < 29. {
        route.min(tread(x, d))
    } else {
        route
    }
}

/// Signed distance outside the occupied walking strip, including the
/// winding branch to the road. Keep low rosettes out of the worn centre
/// even where high-frequency variation briefly narrows the painted tread.
fn clearance(plan: &Country, x: f32, d: f32) -> f32 {
    let (centre, half) = trail(d);
    let primary = (x - centre).abs() - half;
    let spur = if x >= 0.0 {
        (d + branch(x)).abs() - (0.68 + 0.38 * ease(3., 11., x))
    } else {
        f32::INFINITY
    };
    let route = plan.road_distance(x, d) - if plan.terrace(x, d) { 1.29 } else { 0.83 };
    if d < 14. {
        primary.min(spur)
    } else if d < 29. {
        route.min(primary)
    } else {
        route
    }
}

fn eligible(plan: &Country, x: f32, d: f32) -> bool {
    territory(x, d)
        && !((d - BRIDGE).abs() < 1.25 && (0.0..16.).contains(&x))
        && (x - BELL[0]).hypot(d - BELL[1]) >= 1.78
        && !plan.houses.iter().any(|home| {
            (home.centre[0] - x).abs() < 6.
                && (home.centre[2] + d).abs() < 6.
                && home.contains(x, d, 0.37)
        })
}

fn site(plan: &Country, r: &mut Rng, x: f32, d: f32, stand: usize, spread: f32) -> Option<Root> {
    if !eligible(plan, x, d) {
        return None;
    }
    let y = plan.height(x, d);
    if y < WATER + 0.014 {
        return None;
    }
    let margin = shoulder(plan, x, d);
    let dry = noise(0.228 * x + 13., d * 0.17) + 0.53 * noise(x * 0.92, d * 0.98);
    let edge = clearance(plan, x, d);
    let crossed = margin < 0.98 + r.range(-0.12, 0.19) || edge < 0.121;
    let gravel = crossed || dry < -0.75 || r.unit() < 0.053;
    if gravel && r.unit() < if crossed { 0.80 } else { 0.64 } {
        return None;
    }
    if !gravel && margin < 1.09 {
        return None;
    }
    let (normal, slope) = ground_normal(plan, x, d, gravel);
    if slope > if gravel { 1.15 } else { 1.76 } {
        return None;
    }
    let height = if gravel {
        y - 0.001
    } else {
        y - 0.009 - 0.012 * slope * slope
    };
    let p = [x, height, -d];
    if gravel {
        let k = r.range(0., 4.) as usize;
        let scale = r.range(0.44, 1.23);
        return Some(Root::new(r, p, normal, k, scale, 13.7, true));
    }
    let short = if stand >= 9 { 0.91 } else { 1. };
    let grazed = 0.62 + 0.38 * ease(0.11, 0.91, edge);
    let altitude = (0.89 + 0.24 * dry).clamp(0.44, 1.19);
    let size = spread * r.range(0.58, 1.19) * grazed * altitude * short;
    if size < 0.26 {
        return None;
    }
    let variant = if r.unit() < 0.26 {
        r.range(0., 9.) as usize
    } else {
        stand
    };
    let extent = EXTENT - r.range(0., 8.4);
    let mut grass = Root::new(r, p, normal, variant, size, extent, false);
    grass.scale[0] = grass.scale[0].min(edge * 3.);
    grass.scale[2] = grass.scale[2].min(edge * 3.);
    Some(grass)
}

fn cell(plan: &Country, i: i32, j: i32) -> Vec<Root> {
    let seed = botany::hash(
        plan.seed ^ (i as u32).wrapping_mul(0x9e37_79b9) ^ (j as u32).wrapping_mul(0xc2b2_ae35),
    );
    let r = &mut Rng(seed);
    let mut roots = Vec::new();
    let stands = r.range(4., 10.) as usize;
    for _ in 0..stands {
        let x = (i as f32 + r.unit()) * STEP;
        let d = (j as f32 + r.unit()) * STEP;
        let field = noise(x * 0.129, d * 0.16) + noise(x * 0.391, d * 0.31) * 0.43;
        let slope = noise(x * 0.231 + 4., d * 0.194);
        let rotate = TAU * slope + r.range(-0.62, 0.62);
        let dir = radial(rotate);
        let width = r.range(0.112, 0.84);
        let reach = r.range(0.49, 1.82);
        let nutrition = r.range(0.83, 1.31);
        let species = r.unit();
        let kind = if species < 0.078 {
            r.range(11., 14.) as usize
        } else if species < 0.191 {
            r.range(9., 11.) as usize
        } else if field < -0.22 {
            r.range(6., 9.) as usize
        } else if field > 0.31 {
            r.range(0., 3.) as usize
        } else {
            r.range(3., 6.) as usize
        };
        let many = (r.range(5., 15.) * (1. + 0.26 * field)) as usize;
        for _ in 0..many {
            let theta = r.range(0., TAU);
            let rho = r.unit().sqrt();
            let a = reach * theta.cos() * rho;
            let c = width * theta.sin() * rho;
            let u = x + a * dir[0] - c * dir[2];
            let v = d + a * dir[2] + c * dir[0];
            let scatter = noise(u * 0.74, v * 0.73);
            let inhabited = 0.928 + 0.21 * field + 0.20 * scatter - 0.33 * flora::shelf_cover(u, v);
            let tolerated = if plan.terrace(u, v) {
                inhabited * 0.64
            } else {
                inhabited
            };
            if r.unit() > tolerated {
                continue;
            }
            if let Some(root) = site(plan, r, u, v, kind, nutrition) {
                roots.push(root);
            }
        }
    }
    roots
}

impl Verge {
    /// A reusable two-pigment turf stand. Local +Y is the terrain normal.
    /// The roots fill a 44cm disc and begin 14mm below grade. Use positive
    /// scales near one and stagger centres about 28cm apart on both axes.
    pub fn short_turf(seed: u32, variant: u32) -> Batch {
        Self::short_turf_lod(seed, variant, 0)
    }

    /// Build a related stand at level 0 (full), 1 (middle) or 2 (outer).
    /// Use identical seed and variant for all three. Every level has two
    /// surface parts in the same pigment order, and the same local datum.
    pub fn short_turf_lod(seed: u32, variant: u32, level: usize) -> Batch {
        turf::specimen(seed, variant, level)
    }

    /// Select a whole stand by horizontal distance and stable world-site
    /// key. Prefer [Self::short_turf_bands] for independent pigment phases.
    pub fn short_turf_profile(distance: f32, site_key: u32) -> Option<(usize, f32)> {
        Self::short_turf_bands(distance, site_key).map(|(levels, growth)| (levels[0], growth))
    }

    /// Exact profile used in Cambria. For part i, place models[levels[i]][i]
    /// at the unchanged root and yaw, multiplying only Y scale by growth.
    /// Sink the root by 0.047 * unscaled_height * (1 - growth) metres. A
    /// missing result means this site is fully concealed. Pass horizontal
    /// metres and a stable site hash, independent of any origin rebasing.
    pub fn short_turf_bands(distance: f32, site_key: u32) -> Option<([usize; 2], f32)> {
        turf::Gates::new(site_key).profile(distance)
    }

    /// Road centre used by the walking surface and the planting survey.
    pub fn branch(x: f32) -> f32 {
        branch(x)
    }

    pub fn grow(lib: &mut MeshLibrary, seed: u32) -> Result<Self, String> {
        let mut r = Rng(seed);
        let mut grass = (0..14)
            .map(|k| patch(&mut r, k).install(lib))
            .collect::<Result<Vec<_>, _>>()?;
        for variant in 0..sward::FORMS {
            grass.push(sward::model(seed, variant).install(lib)?);
        }
        let reeds = (0..9)
            .map(|k| wetland::stand(&mut r, k).install(lib))
            .collect::<Result<Vec<_>, _>>()?;
        let pebbles = (0..4)
            .map(|k| stones(&mut r, k).install(lib))
            .collect::<Result<Vec<_>, _>>()?;
        let canopy = trees::Canopy::grow(lib)?;
        let grass_feet = grass
            .iter()
            .map(|m| contact::Footprint::measure(lib, m, -0.016))
            .collect();
        let stone_feet = pebbles
            .iter()
            .map(|m| contact::Footprint::measure(lib, m, -0.002))
            .collect();
        Ok(Self {
            turf: turf::Turf::grow(lib, seed)?,
            grass,
            grass_feet,
            stone_feet,
            pebbles,
            reeds,
            canopy,
            bank: Vec::new(),
            cache: Mutex::new(GroundCache::default()),
        })
    }

    /// Survey once after the landscape has been planted. Repeating the survey
    /// after a seed change replaces all previous plant positions and samples.
    pub fn survey(&mut self, plan: &Country) {
        self.canopy.survey(plan);
        self.bank.clear();
        wetland::beds(plan, |r, p, kind| {
            let size = r.range(0.67, 1.38);
            self.bank.push(Root::new(r, p, UP, kind, size, 28.7, false));
        });
        self.cache = Mutex::new(GroundCache::default());
    }

    pub fn around(&self, out: &mut Parts, plan: &Country, origin: P, player: P) {
        self.canopy.around(out, origin, player);
        let local = sub(player, origin);
        for root in &self.bank {
            root.emit(out, &self.reeds[root.kind], origin, local);
        }
        // Outside the generated Country the neighbouring districts own
        // their own vegetation. Do not retain or query cells at huge origins.
        let halo = sward::EXTENT + 6.;
        if local[0] < -400. - halo
            || local[0] > 112. + halo
            || -local[2] < -16. - halo
            || -local[2] > 480. + halo
        {
            return;
        }
        let i = (local[0] / STEP).floor() as i32;
        let j = (-local[2] / STEP).floor() as i32;
        let reach = ((EXTENT + 2.) / STEP).ceil() as i32 + 1;
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if cache.seed != Some(plan.seed) {
            cache.seed = Some(plan.seed);
            cache.sites.clear();
            cache.fields.clear();
            cache.turf.clear();
        }
        self.turf.emit(&mut cache, out, plan, origin, local);
        sward::emit(&mut cache, self, out, plan, origin, local);
        // Keep only an extra ring of recently crossed land. No time-based
        // seed, accumulated drift or unbounded streaming cache.
        cache
            .sites
            .retain(|&(u, v), _| (i - u).abs() <= reach + 2 && (j - v).abs() <= reach + 2);
        for u in i - reach..=i + reach {
            for v in j - reach..=j + reach {
                let dx = (u as f32 + 0.5) * STEP - local[0];
                let dz = (v as f32 + 0.5) * STEP + local[2];
                if dx * dx + dz * dz > (EXTENT + STEP + 2.).powi(2) {
                    continue;
                }
                let roots = cache.sites.entry((u, v)).or_insert_with(|| {
                    let mut plants = cell(plan, u, v);
                    for plant in &mut plants {
                        let footprint = if plant.gravel {
                            &self.stone_feet[plant.kind]
                        } else {
                            &self.grass_feet[plant.kind]
                        };
                        footprint.anchor(plan, plant);
                    }
                    plants
                });
                for root in roots {
                    let list = if root.gravel {
                        &self.pebbles
                    } else {
                        &self.grass
                    };
                    root.emit(out, &list[root.kind], origin, local);
                }
            }
        }
    }
}

#[cfg(test)]
mod coverage;
#[cfg(test)]
mod turf_test;

#[cfg(test)]
mod tests {
    use super::*;
    use evani_world_engram::uplands::{river, west};
    fn shelf(x: f32, z: f32) -> f32 {
        let d = -z;
        -0.058 * d + 0.0007 * d * d + 0.30 * smooth(x.abs() / 6.) - 0.98 * ease(6., 12., d)
    }

    #[test]
    fn walking_survey_is_stable_and_roots_stay_clear_of_paths_and_water() {
        let plan = Country::new(514263, &shelf);
        let mut lib = MeshLibrary::default();
        let seed = b"groundcover".iter().fold(plan.seed ^ 0x811c9dc5, |s, c| {
            (s ^ u32::from(*c)).wrapping_mul(16777619)
        });
        let mut verge = Verge::grow(&mut lib, seed).unwrap();
        verge.survey(&plan);
        let origin = [0., 16., 0.];
        let now = |x: f32, d: f32| {
            let player = add(origin, [x, plan.height(x, d), -d]);
            let mut out = Vec::new();
            verge.around(&mut out, &plan, origin, player);
            assert!(out.iter().all(
                |p| p.position.iter().chain(&p.rotation).all(|x| x.is_finite())
                    && p.scale.iter().all(|x| x.is_finite() && *x > 0.)
            ));
            let submitted = out
                .iter()
                .map(|p| u64::from(lib.get(p.mesh).unwrap().triangles()))
                .sum::<u64>();
            println!(
                "site x={x:.2}, d={d:.2}, placements={}, submitted triangles={submitted}",
                out.len()
            );
            assert!(!out.is_empty());
            out
        };
        let mut banks = [0; 2];
        for root in &verge.bank {
            let [x, y, z] = root.at;
            let d = -z;
            banks[usize::from(x > river(d).0)] += 1;
            assert_eq!(y, plan.height(x, d));
            assert!((WATER - 0.37..=WATER + 0.30).contains(&y));
            assert!((d - BRIDGE).abs() > 1.78);
            assert!(plan.road_distance(x, d) >= 1.17);
        }
        assert!(banks.iter().all(|&n| n > 0));
        let vertices = lib.meshes().iter().map(|m| m.vertices.len()).sum::<usize>();
        println!(
            "verge slots={}, vertices={vertices}, bank stands={banks:?}",
            lib.live_count()
        );
        for mesh in lib.meshes() {
            for &[x, y, z, u, v, w] in &mesh.vertices {
                assert!(x.is_finite() && y.is_finite() && z.is_finite());
                assert!((u * u + v * v + w * w - 1.).abs() < 0.001);
            }
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.vertices.len())
            );
        }
        let start = now(0., 0.);
        let _ = now(west(plan.seed, 86.), 86.);
        let _ = now(8., BRIDGE);
        let _ = now(64., 159.);
        let _ = now(86.4, 167.5);
        let _ = now(-47., 182.);
        let _ = now(-62., 211.);
        assert_eq!(start, now(0., 0.), "re-entered plant sites moved");
        let cells = verge.cache.lock().unwrap();
        let mut azimuth = [0; 4];
        let mut over_edge = 0;
        for (&(i, j), sites) in &cells.sites {
            for root in sites {
                let [x, y, z] = root.at;
                assert!(y <= plan.height(x, -z));
                if !root.gravel {
                    assert!(shoulder(&plan, x, -z) >= 1.09);
                }
                if (x / STEP).floor() as i32 != i || (-z / STEP).floor() as i32 != j {
                    over_edge += 1;
                }
                azimuth[usize::from(x > 0.) + 2 * usize::from(z > 0.)] += 1;
            }
        }
        println!("seed-cell crossings={over_edge}, quadrant samples={azimuth:?}");
        assert!(over_edge > 0 && azimuth.iter().all(|&v| v > 0));
    }
}
