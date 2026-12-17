//! Terrain elevations in metres above or below a surveyed datum. Both the
//! starter district and streamed regions sample absolute east/south coordinates.
//! No tile index, camera distance or history participates in the height field.
//!
//! Build one [Formation] per world for bulk queries. To retain exact support,
//! query the rendered triangles for contacts after tessellating these samples.

#[inline]
fn hash(mut h: u64) -> u64 {
    h ^= h >> 29;
    h = h.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 32;
    h = h.wrapping_mul(0xd6e8_feb8_6659_fd93);
    h ^ (h >> 31)
}

#[inline]
fn cell(key: u64, i: i64, j: i64) -> u64 {
    hash(
        key ^ (i as u64).wrapping_mul(0x91e1_0da5_c79e_7b1d)
            ^ (j as u64).wrapping_mul(0xa24b_aed4_963e_e407),
    )
}

#[inline]
fn unit(x: u64) -> f64 {
    (x >> 11) as f64 * (1. / 9007199254740992.)
}

#[inline]
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
#[inline]
fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[inline]
fn ramp(a: f64, b: f64, t: f64) -> f64 {
    smooth((t - a) / (b - a))
}

/// Smooth variation for long folds. Lattice coordinates remain signed and
/// 64-bit until the local fractions have been computed.
#[inline]
fn fold(key: u64, x: f64, z: f64) -> f64 {
    let i = x.floor() as i64;
    let j = z.floor() as i64;
    let a = smooth(x - i as f64);
    let b = smooth(z - j as f64);
    let east = i.wrapping_add(1);
    let south = j.wrapping_add(1);
    let p = mix(unit(cell(key, i, j)), unit(cell(key, east, j)), a);
    let q = mix(unit(cell(key, i, south)), unit(cell(key, east, south)), a);
    2. * mix(p, q, b) - 1.
}

/// A triangular interpolation preserves sharp changes of slope without a
/// step in elevation. It supplies the broken planes of the exposed rock.
#[inline]
fn split(key: u64, x: f64, z: f64) -> f64 {
    let i = x.floor() as i64;
    let j = z.floor() as i64;
    let a = x - i as f64;
    let b = z - j as f64;
    let east = i.wrapping_add(1);
    let south = j.wrapping_add(1);
    let (u, v, corner) = if a + b <= 1. {
        (a, b, unit(cell(key, i, j)))
    } else {
        (1. - b, 1. - a, unit(cell(key, east, south)))
    };
    let side = unit(cell(key, east, j));
    let end = unit(cell(key, i, south));
    2. * (corner + u * (side - corner) + v * (end - corner)) - 1.
}

/// An isolated, jointed outcrop. The cap, broken upright faces and rubble
/// apron all descend to zero before the containing cell ends. The same
/// surface supports a wheel or a boot approaching from any direction.
#[inline]
fn tor(key: u64, x: f64, z: f64) -> f64 {
    let i = x.floor() as i64;
    let j = z.floor() as i64;
    let h = cell(key, i, j);
    let fragment = |shift: u32| ((h >> shift) & 255) as f64 / 255.;
    if h & 7 < 3 {
        return 0.;
    }
    let u = x - i as f64 - 0.385 - 0.23 * fragment(8);
    let v = z - j as f64 - 0.375 - 0.25 * fragment(16);
    let dx = u * (3.25 + 1.05 * fragment(24));
    let dz = v * (3.44 + 1.46 * fragment(32));
    let side = (dx + dz * (fragment(40) - 0.5) * 0.48).abs();
    let face = dz.abs();
    let bevel = (0.69 * dx - 0.74 * dz).abs();
    let r = side.max(face).max(bevel);
    if r >= 1. {
        return 0.;
    }
    let lip = (0.59 + 0.22 * fragment(48) - 0.19 * dx + 0.086 * dz).min(1.02);
    let fracture = (0.14 - (dx + 0.27 * dz + 0.09).abs()).max(0.);
    let cap = (lip - 1.6 * fracture).min((0.69 - r) * 2.84).max(0.);
    let debris = 0.39 * (1. - r) * (1. - r);
    (cap + debris) * (1.56 + 1.84 * fragment(56))
}

/// Parameters of a region's stratigraphy. Copying these values is sufficient
/// to construct independent tiles on different worker threads.
#[derive(Clone, Copy, Debug)]
pub struct Formation {
    key: u64,
    east: f64,
    south: f64,
    width: f64,
    bed: f64,
    tilt: f64,
    resistance: f64,
    lift: f64,
}

impl Formation {
    /// Prepare a world from its original WorldSpec seed.
    pub fn new(seed: u32) -> Self {
        let trail = b"trail".iter().fold(seed ^ 0x811c9dc5, |s, c| {
            (s ^ u32::from(*c)).wrapping_mul(16777619)
        });
        Self::from_trail_seed(trail)
    }

    /// The starter district already receives WorldSpec::stream("trail").
    pub fn from_trail_seed(seed: u32) -> Self {
        let key = hash(u64::from(seed) ^ 0x3d27_65b5_4ccc_901a);
        let sample = |domain: u64| unit(hash(key ^ domain));
        let orientation = 0.38 + sample(1) * 0.99;
        let length = (1. + orientation * orientation).sqrt();
        Self {
            key,
            east: 1. / length,
            south: orientation.copysign(sample(2) - 0.5) / length,
            width: 0.83 + 0.35 * sample(3),
            bed: 2.6 + 3.1 * sample(4),
            tilt: 0.37 * (sample(5) - 0.5),
            resistance: 0.73 + 0.42 * sample(6),
            lift: 0.92 + 0.19 * sample(7),
        }
    }

    #[inline]
    fn strike(&self, x: f64, z: f64) -> (f64, f64) {
        (
            (x * self.east + z * self.south) * self.width,
            (z * self.east - x * self.south) * self.width,
        )
    }

    /// Canopy suitability (0–1) at a known terrain point. Broad woods
    /// follow sheltered folds; smaller hillside openings vary independently.
    /// Apply road, settlement and local slope exclusions after sampling.
    pub fn woodland(&self, x: f64, z: f64) -> f32 {
        let (u, v) = self.strike(x, z);
        let shelter = fold(self.key ^ 0x52, u / 68., v / 41.);
        let openings = fold(self.key ^ 0x95, (u + v * 0.36) / 13., (v - u * 0.36) / 19.);
        let scree = split(self.key ^ 0x21, u / 5.1, v / 8.4).abs();
        smooth(0.57 + 0.61 * shelter + 0.29 * openings - 0.16 * scree) as f32
    }

    /// Signed offset in metres. Clearance is the shortest distance to an
    /// asphalt or trail edge; village is settlement influence in [0,1].
    /// The five-metre exclusion includes both traffic and verge clearance.
    pub fn highland(&self, x: f64, z: f64, clearance: f32, village: f32) -> f32 {
        if clearance <= 5. || village >= 0.95 {
            return 0.;
        }
        let (u, v) = self.strike(x, z);
        let k = self.key;

        // A broad chain is intersected by shorter, oblique spurs. Troughs
        // in either fold lower the ridge to a saddle between summits.
        let province = fold(
            k ^ 0x9517,
            (u + 0.59 * v) / 228. + 0.34,
            (v - 0.59 * u) / 314. - 0.27,
        );
        let drag = fold(k ^ 0x3371, u / 96., v / 121.);
        let shift = fold(k ^ 0x1973, (u - 0.45 * v) / 58., (v + 0.45 * u) / 68.);
        let p = u + 17. * drag + 3.25 * shift;
        let q = v + 28. * province + 6. * drag;
        let divide = fold(k ^ 0x22f3, p / 163. + 0.72, q / 86. - 0.14);
        let spur = fold(k ^ 0x3129, (p + 0.57 * q) / 59., (q - 0.57 * p) / 117.);
        let spine = (1. - 1.16 * divide.abs()).max(0.);
        let shoulder = (1. - 1.24 * spur.abs()).max(0.);
        let uplift = 0.63 + 0.54 * ramp(-0.74, 0.64, province + 0.43 * drag);
        let crest =
            (57. * spine * (0.39 + 0.61 * spine) + 24. * shoulder + 16. * drag + 8.) * uplift;

        // Drainage cuts back into the spurs. Branches join the dominant
        // gully and their walls expose successive tilted beds of stone.
        let channel = fold(k ^ 0x9752, (p - 0.19 * q) / 32., q / 83.);
        let plane = split(k ^ 0xd125, (p + 0.41 * q) / 15., (q - 0.41 * p) / 24.);
        let rill = split(k ^ 0x76f2, p / 7.9 + 0.65 * channel, q / 13.6);
        let floor = (1. - (channel + 0.102 * plane).abs() * 1.8).max(0.);
        let head = (1. - (plane + 0.17 * rill).abs() * 2.2).max(0.);
        let watershed = 0.38 + 0.62 * spine;
        let incision = watershed * (13.4 * floor * floor + 4.8 * head * head);
        // A second, older thrust cuts obliquely through the main divide.
        // Round the exposed lip but retain a broken angular core. The two
        // folds share uplift at their intersection instead of forming spikes.
        let crosscut = split(k ^ 0x9971, (p - 0.31 * q) / 77., (q + 0.53 * p) / 63.);
        let softened = (crosscut * crosscut + 0.28 * 0.28).sqrt() - 0.28;
        let edge = 0.34 * crosscut.abs() + 0.66 * softened;
        let counter = (1. - 1.35 * edge).max(0.);
        let thrust = 48. * counter * counter * (1.18 - 0.68 * spine);
        let massif = crest + thrust + 8.7 * shift + 5.9 * plane - incision - 10.2;

        // Broad shear, narrow fissures and a weathered lip. A bedding
        // plane can break into an adjoining gully at a different angle;
        // it does not wrap the world's centre or the perimeter of a town.
        let joint = split(k ^ 0x3b0d, (p - q * 0.67) / 3.96, (q + p * 0.67) / 6.94);
        let chips = split(k ^ 0x16a8, (p + 0.16 * q) / 1.21, (q - 0.16 * p) / 1.75);
        let strata = (massif + self.tilt * p + 0.36 * q + 1.25 * plane) / self.bed;
        let band = strata - strata.floor();
        let notch = (1. - (band - 0.32).abs() * 3.125).max(0.);
        let exposure = ramp(-0.38, 0.66, shift - 0.42 * channel + 0.34 * spur);
        let rock = self.resistance
            * (1.72 * rill
                + 0.64 * joint
                + 0.147 * chips
                + exposure * (0.57 - 0.84 * notch - 0.44 * (1. - joint.abs())));
        let outcrop = tor(
            k ^ 0x1935,
            p / 17.83 + 0.13 * shift,
            q / 15.12 + 0.14 * plane,
        );

        // A graded transition into the existing survey, with shallow
        // foothills nearest roads and full relief only beyond the apron.
        let d = f64::from(clearance) - 5.;
        let reach = 83. + 28. * province + 13. * shift;
        let broad = smooth(d / reach);
        let near = smooth(d / 18.);
        let apron = near * (1. - broad) * (1.6 * drag + 1.85 * shift + 1.08 * rill);
        // Weather the high exposed spines. Cap the very steep intersection
        // of two thrusts and cut narrow, uneven facets through the cap.
        // Fall lines drift with the fault instead of radiating from a peak.
        let shear = split(k ^ 0xea8b, (p + q * 0.14) / 11.3, (q - 0.18 * p) / 27.7);
        let facets = split(
            k ^ 0x299e,
            (q - 0.53 * p) / 7.6 + 0.74 * joint,
            (p + 0.53 * q) / 18.3,
        );
        let top = (massif - 54.).max(0.);
        let worn = massif - 0.73 * top + 0.73 * top / (1. + top / 49.);
        let tooth = 4.8 * shear + 1.86 * facets + 1.43 * joint;
        let split_crest = worn + tooth * ramp(18., 67., massif);
        let landscape = split_crest * self.lift * broad + apron + near * (rock + outcrop);
        (landscape * (1. - ramp(0., 0.95, f64::from(village)))) as f32
    }
}

/// One-off signed height query. Prefer a cached [Formation] when sampling
/// a full mesh. Share the sampled vertices with the contact mesh.
#[inline]
pub fn highland(seed: u32, x: f64, z: f64, clearance: f32, village: f32) -> f32 {
    if clearance <= 5. || village >= 0.95 {
        return 0.;
    }
    Formation::new(seed).highland(x, z, clearance, village)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDS: [u32; 6] = [0, 1, 24, 541, 514263, u32::MAX];

    #[test]
    fn prepared_queries_match_the_trail_stream_and_single_samples() {
        let a = Formation::new(514263);
        let b = Formation::from_trail_seed(0xb889_4106);
        for (x, z) in [
            (0., 0.),
            (-413., -517.),
            (154.7, 128.2),
            (1_000_000_013.7, -544.5),
        ] {
            for d in [0., 5., 8., 52., 87., 221.] {
                let h = highland(514263, x, z, d, 0.);
                assert_eq!(a.highland(x, z, d, 0.), h);
                assert_eq!(b.highland(x, z, d, 0.), h);
                assert_eq!(a.woodland(x, z), b.woodland(x, z));
            }
        }
    }

    #[test]
    fn road_and_settlement_levels_are_unchanged() {
        for seed in SEEDS {
            let f = Formation::new(seed);
            for i in -32..=32 {
                let x = f64::from(i) * 518.9;
                let z = f64::from(i) * 114.7;
                for d in [-61., -0.1, 0., 1.61, 4.999, 5.] {
                    assert_eq!(f.highland(x, z, d, 0.), 0.);
                }
                for v in [0.95, 0.999, 1.] {
                    assert_eq!(f.highland(x, z, 500., v), 0.);
                }
                // The displacement and its first derivative vanish on
                // the road reserve. A centimetre off it should stay flush.
                assert!(f.highland(x, z, 5.01, 0.).abs() < 1e-4);
                assert!(f.highland(x, z, 100., 0.9499).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn shoulders_and_crest_faces_have_no_tile_step() {
        for seed in SEEDS {
            let f = Formation::new(seed);
            for i in [-2_000_013, -165, -1, 0, 9, 715, 9_123_453] {
                let x = 64. * f64::from(i);
                for j in -9..=9 {
                    let z = 16.04 * f64::from(j);
                    for (x, z) in [(x, z), (z, x)] {
                        for d in [5., 16., 48., 104.] {
                            let a = f.highland(x, z, d, 0.);
                            assert!(a.is_finite());
                            for (u, v) in [(0.0001, 0.), (0., 0.0001)] {
                                let low = f.highland(x - u, z - v, d, 0.);
                                let high = f.highland(x + u, z + v, d, 0.);
                                assert!(
                                    (high - low).abs() < 0.004,
                                    "step at {x},{z}: {low} to {high}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn signed_cuts_woodland_and_slopes_change_with_seed() {
        let mut previous: Option<Vec<f32>> = None;
        for seed in SEEDS {
            let f = Formation::new(seed);
            let mut offsets = Vec::new();
            let mut grades = Vec::new();
            let mut canopy = Vec::new();
            let mut min = f32::INFINITY;
            let mut max = f32::NEG_INFINITY;
            for i in -55..=55 {
                for j in -55..=55 {
                    let x = 27.47 * f64::from(i);
                    let z = 22.36 * f64::from(j);
                    let y = f.highland(x, z, 192., 0.);
                    min = min.min(y);
                    max = max.max(y);
                    offsets.push(y);
                    let north = f.highland(x, z - 1., 192., 0.);
                    let east = f.highland(x + 1., z, 192., 0.);
                    grades.push((north - y).hypot(east - y));
                    canopy.push(f.woodland(x, z));
                }
            }
            grades.sort_by(f32::total_cmp);
            let p10 = grades[grades.len() / 10];
            let p90 = grades[grades.len() * 9 / 10];
            let steep = grades[grades.len() - 1];
            eprintln!(
                "seed={seed} signed={min:.1}..{max:.1}m, 1m grade p10={p10:.3} p90={p90:.3} max={steep:.3}"
            );
            assert!(min < 0. && max > 51.);
            assert!(p10 < 0.7 && p90 > 1. && steep.is_finite());
            assert!(canopy.iter().all(|v| (0.0..=1.0).contains(v)));
            assert!(canopy.iter().any(|&v| v > 0.8) && canopy.iter().any(|&v| v < 0.2));
            if let Some(prior) = previous {
                let different = prior
                    .iter()
                    .zip(&offsets)
                    .filter(|(a, b)| (*a - *b).abs() > 1.)
                    .count();
                assert!(different > offsets.len() / 2);
            }
            previous = Some(offsets);
        }
    }

    #[test]
    fn outcrops_close_into_talus_and_neighbouring_rock() {
        let mut caps = 0;
        for i in -8..=8 {
            let x = f64::from(i);
            let mut profile = Vec::new();
            for j in 0..=64 {
                let z = f64::from(j) / 64.;
                let y = tor(23, x + 0.5, z);
                assert!(y.is_finite() && y >= 0.);
                assert_eq!(tor(23, x, z), 0.);
                profile.push(y);
            }
            assert_eq!(profile[0], 0.);
            assert_eq!(profile[64], 0.);
            if profile[32] > 1. {
                caps += 1;
                assert!(profile[32] > profile[11] && profile[32] > profile[53]);
                assert!(profile.windows(2).all(|p| (p[1] - p[0]).abs() < 1.));
            }
        }
        assert!(caps > 0);
    }

    #[cfg(feature = "expanse")]
    #[test]
    fn actual_streamed_routes_keep_every_surveyed_grade() {
        use crate::expanse::Expanse;
        for seed in SEEDS {
            let f = Formation::new(seed);
            let world = Expanse::new(seed);
            for row in [-101, -1, 0, 1, 71] {
                for i in -50..=50 {
                    let d = f64::from(i) * 15.23;
                    let highway = world.east_west(row, d);
                    let road = world.north_south(row, d);
                    let trail = world.trail_center(row, d);
                    for (x, z) in [
                        (d, highway),
                        (d, highway + 3.45),
                        (road, d),
                        (road - 3.45, d),
                        (trail, d),
                        (trail + 1.12, d),
                    ] {
                        let g = world.sample(x, z);
                        let offset = f.highland(x + 192., z, g.path.min(g.road), g.village);
                        assert_eq!(offset, 0., "route displaced at {x},{z}");
                    }
                }
            }
        }
    }
}
