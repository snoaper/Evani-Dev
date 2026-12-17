use super::paths::Routes;
use super::*;
use evani_world_engram::relief::Formation;
use evani_world_engram::uplands::{ease, mix, noise};

const SEDGE: &[u32] = &[0x4c5931, 0x596335, 0x686f39, 0x74793e, 0x82854a];
const HARVEST: &[u32] = &[0x777542, 0x878249, 0x969152, 0xa2985a, 0xb19a61];
const SHALE: &[u32] = &[0x685f54, 0x81796a, 0x988d77, 0xb0a38b];
const PEAKS: &[u32] = &[0x455356, 0x536062, 0x647174, 0x758080];
const FAR: &[u32] = &[0x344735, 0x40513b, 0x4c5c43, 0x5d694d, 0x6a764f];

/// Anchor both sides of each joint explicitly. Increasing the field density
/// cannot move the edge of the mill pit, the town apron or the road bank.
fn axis(start: f32, segments: &[(f32, f32)]) -> Vec<f32> {
    let mut list = vec![start];
    let mut lo = start;
    for &(high, spacing) in segments {
        let n = ((high - lo) / spacing).ceil() as i32;
        for i in 1..n {
            list.push(mix(lo, high, i as f32 / n as f32));
        }
        list.push(high);
        lo = high;
    }
    list
}

pub(super) fn market(x: f32, z: f32, pad: f32) -> bool {
    x > 33. - pad && x < 77. + pad && z > 41. - pad && z < 83. + pad
}
pub(super) fn mill(x: f32, z: f32, pad: f32) -> bool {
    x.abs() < 9.36 + pad && z > 42. - pad && z < 81. + pad
}
pub(super) fn road(x: f32, z: f32, pad: f32) -> bool {
    (x > 36. - pad && z < 40. + pad) || (x > 78. - pad && z < 82. + pad)
}
pub(super) fn owns(x: f32, z: f32) -> bool {
    let west = x < -48. && z >= -38.;
    let circuit = x >= 36. && (z >= -17.15 || x >= 55.67);
    (west || circuit || z >= 16.) && !mill(x, z, 0.)
}

fn location(axis: &[f32], p: f32) -> (usize, f32) {
    let i = axis
        .partition_point(|v| *v <= p)
        .saturating_sub(1)
        .min(axis.len() - 2);
    (i, ((p - axis[i]) / (axis[i + 1] - axis[i])).clamp(0., 1.))
}

/// The old survey joins only control the protected footprint. Ridge
/// elevations are sampled in continuous world space across districts.
fn uplifts(x: f32, z: f32) -> (f32, f32) {
    let west = (-x - 48. + 11. * ease(16., 43., z)).max(0.);
    let apron = 2.2 * ease(24., 32., x) * ease(87., 77., x);
    let south = (z - 82. - apron).max(0.);
    let d = west.hypot(south);
    (d, ease(-38., -3., z) * ease(148., 97., x))
}

fn elevation(x: f32, z: f32, formation: &Formation, ground: &dyn Fn(f32, f32) -> f32) -> f32 {
    // At the western joint the caller supplies the adjoining survey height.
    // The circuit keeps its existing lowered soil underlay all the way north.
    let mut level = ground(x, z);
    if x > 36. && z <= 31. {
        return level - 0.058;
    }
    let roadbed = ease(36., 37., x) * ease(40., 31., z).max(ease(78., 82., x));
    level -= 0.058 * roadbed;

    // Match the raised deck. Its blend only reaches the first few metres on
    // the east bank. It never stretches across the whole southern valley.
    if (9.36..16.25).contains(&x) && (42. ..=81.).contains(&z) {
        level += 0.26 * ease(16.25, 10.25, x);
    }
    let (d, weight) = uplifts(x, z);
    if d > 0. {
        let seam = ease(82., 94., z) * ease(117., 148., x);
        let edge = if x >= 135. && z >= 82. {
            mix(level, -0.058, ease(135., 148., x))
        } else {
            level
        };
        level = mix(edge, -1., seam) + weight * formation.highland(x.into(), z.into(), d, 0.);
    }
    level
}

pub(super) struct Survey {
    pub seed: u32,
    pub phase: f32,
    east: Vec<f32>,
    south: Vec<f32>,
    heights: Vec<f32>,
    northern_joint: Vec<P>,
    western_joint: Vec<P>,
}
impl Survey {
    pub fn new(seed: u32, ground: &dyn Fn(f32, f32) -> f32) -> Self {
        let east = axis(
            -400.,
            &[
                (-126., 2.45),
                (-48., 0.49),
                (-37., 0.394),
                (-9.36, 0.282),
                (9.36, 0.285),
                (10.25, 0.211),
                (16.25, 0.258),
                (31.5, 0.262),
                (33., 0.254),
                (36., 0.297),
                (55.67, 0.412),
                (77., 0.442),
                (78., 0.4),
                (113., 0.517),
                (135., 0.531),
                (148., 0.537),
            ],
        );
        let south = axis(
            -93.,
            &[
                (-38., 0.55),
                (-17.15, 0.481),
                (16., 0.462),
                (31., 0.31),
                (33., 0.29),
                (39., 0.269),
                (40., 0.28),
                (40.25, 0.251),
                (41., 0.254),
                (42., 0.259),
                (64.45, 0.284),
                (67.55, 0.254),
                (81., 0.273),
                (82., 0.281),
                (83., 0.291),
                (83.5, 0.25),
                (94., 0.341),
                (126., 0.561),
                (187., 0.926),
                (266., 1.45),
                (380., 2.04),
            ],
        );
        let phase = stream(seed, 4).range(-96., 165.);
        let formation = Formation::from_trail_seed(seed);
        let mut heights = Vec::with_capacity(east.len() * south.len());
        for &z in &south {
            for &x in &east {
                heights.push(elevation(x, z, &formation, ground));
            }
        }
        // Match the exact Cambria boundary knots. The interior rows can
        // then vary in density independently of the adjacent district.
        let northern_joint = axis(
            -48.,
            &[
                (-17., 0.34),
                (-6., 0.19),
                (7., 0.061),
                (17., 0.2),
                (36., 0.31),
            ],
        )
        .into_iter()
        .map(|x| [x, ground(x, 16.), 16.])
        .collect();
        let western_joint = axis(
            -16.,
            &[
                (-3., 0.38),
                (1., 0.18),
                (8., 0.056),
                (12., 0.11),
                (38., 0.29),
            ],
        )
        .into_iter()
        .rev()
        .map(|d| [-48., ground(-48., -d), -d])
        .collect();
        Self {
            seed,
            phase,
            east,
            south,
            heights,
            northern_joint,
            western_joint,
        }
    }
    fn node(&self, i: usize, j: usize) -> P {
        [
            self.east[i],
            self.heights[i + j * self.east.len()],
            self.south[j],
        ]
    }
    /// The diagonal is identical to emit(). Every small prop can sit on
    /// the actual triangle instead of interpolating through both halves.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (i, u) = location(&self.east, x);
        let (j, v) = location(&self.south, z);
        let k = i + j * self.east.len();
        let lower = k + self.east.len();
        let p = &self.heights;
        if u + v <= 1. {
            p[k] + (p[k + 1] - p[k]) * u + (p[lower] - p[k]) * v
        } else {
            p[lower + 1]
                + (p[lower] - p[lower + 1]) * (1. - u)
                + (p[k + 1] - p[lower + 1]) * (1. - v)
        }
    }
    pub fn at(&self, x: f32, z: f32) -> P {
        [x, self.height(x, z), z]
    }
    pub fn normal(&self, x: f32, z: f32) -> P {
        unit([
            self.height(x - 0.17, z) - self.height(x + 0.17, z),
            0.34,
            self.height(x, z - 0.17) - self.height(x, z + 0.17),
        ])
    }
    pub fn meadow(&self, x: f32, z: f32) -> f32 {
        let u = x * 0.073 + self.phase;
        let v = z * 0.069 - self.phase * 0.86;
        let wood = noise(u * 0.36, v * 0.49) + 0.39 * noise(u * 1.54, v * 1.64);
        let shade = 0.19 * noise(u * 3.1, v * 3.2);
        wood + shade
    }
    fn colour(&self, x: f32, y: f32, z: f32, n: P, dirt: f32) -> (Mat, u32) {
        if cfg!(feature = "surface") {
            return (Mat::Meadow, 0x85805c);
        }
        if road(x, z, 0.) {
            return (Mat::Meadow, 0x797548);
        }
        let tint = |p: &[u32], t: f32| p[(t.clamp(0., 0.9999) * p.len() as f32) as usize];
        let broad = noise(x * 0.137, z * 0.141);
        let grain = 0.108 * noise(x * 0.51, z * 0.49) + 0.062 * noise(x * 1.57, z * 1.93);
        let sun = (-n[0] * 0.15 - n[2] * 0.214).clamp(-0.23, 0.23);
        let (outside, _) = uplifts(x, z);
        if outside > 123. && y > 35. {
            let mineral = 0.36
                + sun
                + grain * 0.66
                + 0.167 * broad
                + 0.156 * (n[1] - 0.51)
                + 0.104 * noise(x * 0.04, z * 0.031);
            return (Mat::Rock, tint(PEAKS, mineral));
        }
        if n[1] < 0.747 || (y > 24. && n[1] < 0.82) {
            return (Mat::Rock, tint(SHALE, 0.48 + sun + grain + 0.17 * broad));
        }
        let habitat = self.meadow(x, z);
        let baked = 0.49 + grain * 0.78 + 0.116 * broad + sun + 0.185 * habitat;
        if outside > 51. || y > 21. {
            (Mat::Meadow, tint(FAR, baked))
        } else if dirt < 1.17 + 0.28 * grain {
            (Mat::Meadow, tint(HARVEST, baked - 0.213))
        } else if habitat < -0.226 {
            (Mat::Meadow, tint(HARVEST, baked + 0.151))
        } else {
            (Mat::Meadow, tint(SEDGE, baked - 0.064))
        }
    }
    // The survey to the north uses a different, non-uniform sample interval.
    // Stitch a single row of triangles between the two edge polylines. Each
    // vertex is shared geometrically even at the sharply incised west bank.
    fn seam(&self, batch: &mut Batch, routes: &Routes, edge: &[P], first: &[P], component: usize) {
        let (mut i, mut j) = (0, 0);
        while i + 1 < edge.len() || j + 1 < first.len() {
            let a = edge[i];
            let d = first[j];
            let t = if j + 1 == first.len()
                || i + 1 < edge.len() && edge[i + 1][component] < first[j + 1][component]
            {
                i += 1;
                edge[i]
            } else {
                j += 1;
                first[j]
            };
            let [x, y, z] = mul(add(add(a, d), t), 1. / 3.);
            let (kind, col) = self.colour(x, y, z, self.normal(x, z), routes.distance(x, z));
            batch.tri(kind, col, a, d, t);
        }
    }
    pub fn emit(&self, batch: &mut Batch, routes: &Routes) {
        let north = location(&self.south, 16.).0;
        let west = location(&self.east, -48.).0;
        let plate = location(&self.east, 36.).0;
        let notch = location(&self.south, -38.).0;
        let edge: Vec<_> = (west..=plate).map(|i| self.node(i, north + 1)).collect();
        self.seam(batch, routes, &self.northern_joint, &edge, 0);
        let edge: Vec<_> = (notch..=north).map(|j| self.node(west - 1, j)).collect();
        self.seam(batch, routes, &self.western_joint, &edge, 2);
        let w = self.east.len();
        let h = self.south.len();
        let mut ns = Vec::with_capacity(w * h);
        for j in 0..h {
            for i in 0..w {
                let dx = sub(
                    self.node((i + 1).min(w - 1), j),
                    self.node(i.saturating_sub(1), j),
                );
                let dz = sub(
                    self.node(i, (j + 1).min(h - 1)),
                    self.node(i, j.saturating_sub(1)),
                );
                ns.push(unit(cross(dz, dx)));
            }
        }
        // A two-row cache is sufficient for all shared corners. Pigments
        // change across the field while the geometric normal stays continuous.
        let mut cache = vec![(usize::MAX, 0u32, 0u32); 2 * w];
        for j in 0..h - 1 {
            for i in 0..w - 1 {
                let k = i + j * w;
                let [x, y, z] = lerp(self.node(i, j), self.node(i + 1, j + 1), 0.5);
                if !owns(x, z)
                    || (j == north && (west..plate).contains(&i))
                    || (i + 1 == west && (notch..north).contains(&j))
                {
                    continue;
                }
                let margin = if (-39. ..36.).contains(&x) && (16. ..80.).contains(&z) {
                    routes.distance(x, z)
                } else {
                    10.
                };
                let (kind, col) = self.colour(x, y, z, ns[k], margin);
                let mesh = batch.mesh(kind, col);
                let [a, b, c, d] = [k, k + 1, k + w, k + w + 1].map(|idx| {
                    let id = &mut cache[idx % (2 * w)];
                    if id.0 != idx || id.1 != col {
                        *id = (idx, col, mesh.vertices.len() as u32);
                        let [x, y, z] = self.node(idx % w, idx / w);
                        let [nx, ny, nz] = ns[idx];
                        mesh.vertices.push([x, y, z, nx, ny, nz]);
                    }
                    id.2
                });
                mesh.indices.extend([a, c, b, b, c, d]);
            }
        }
    }
}
