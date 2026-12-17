//! The surveyed catchment around the takeoff ledge and wheel trestles.
//! Coordinates are local to MILL. The old spillways, water and animation
//! stay in race.rs. One continuously triangulated basin fills the entire
//! cut in the surrounding terrain, including under the deck and outfall.
use super::*;
use evani_procedural::noise::{fbm2, perlin2};
use evani_world_engram::uplands::{ease, mix};

const EDGE: f32 = 9.36;
const HEAD: f32 = -24.;
const TAIL: f32 = 15.;
const RIVER: f32 = -8.874;
const PORTAL: f32 = 0.426;
const MOUTH: f32 = 10.724;
const SIDE: f32 = 7.35;
const END: f32 = 13.55;
// Three samples in each of the 66 terrain cells on the adjoining end
// boundaries. This lands the narrow east grade change on an exact node.
const NX: usize = 66 * 3;
const STEP: f32 = 2. * EDGE / (NX as f32);
const CORNER: f32 = STEP * 3.;
const GRANITE: &[u32] = &[0x514f47, 0x656159, 0x746e63, 0x857a69, 0x907f6b];
const LOW: &[u32] = &[0x343e3b, 0x434945, 0x4c5050, 0x595c5c, 0x64645f];
const MASONRY: &[u32] = &[0x857f72, 0x8c867c, 0x988d7d, 0x716f64, 0x807d72];
const TURF: &[u32] = &[0x49552b, 0x586133, 0x676f38, 0x767942, 0x86834a];
const LIME: &[u32] = &[0x52632b, 0x6a792d, 0x839339, 0x91a048];
const WATER: u32 = 0x45656f;
const FOAM: u32 = 0x9ab3bb;
const SHADE: u32 = 0x323836;

fn grade(x: f32, z: f32) -> f32 {
    let right = ease(4.5, SIDE, x);
    let taper = ((x - (EDGE - CORNER)) / CORNER).clamp(0., 1.);
    // The northeast and southeast corners meet the last eastern triangle
    // of the survey. Keep a continuous landing under the approach to town.
    let ends = ease(13., TAIL, z).max(ease(-22., HEAD, z));
    0.26 * right * mix(1., taper, ends)
}

/// Wet rock immediately under a given feeder. The flat seat and battered
/// sides form part of the continuous rock mass all the way to the riverbed.
fn shelf(x: f32, z: f32, from: P, to: P, widths: [f32; 2]) -> (f32, f32) {
    let u = ((z - from[2]) / (to[2] - from[2])).clamp(0., 1.);
    let inner = mix(widths[0], widths[1], u) * 0.5;
    let dx = (x - mix(from[0], to[0], u)).abs();
    let falloff = ease(from[2] - 0.924, from[2], z)
        * ease(to[2] + 0.32, to[2] - 0.042, z)
        * ease(inner + 0.653, inner - 0.054, dx);
    (mix(from[1], to[1], u) - 0.238, falloff)
}

fn spring_z(seed: u32, x: f32) -> f32 {
    7.037 + 0.376 * (1.71 * x).sin() + 0.183 * perlin2(x * 0.99, 1.27, seed)
}

fn bed(seed: u32, x: f32, z: f32) -> f32 {
    let edge = grade(x, z);
    if x.abs() >= EDGE - 0.0001 || z <= HEAD + 0.0001 || z >= TAIL - 0.0001 {
        return edge;
    }
    let toe = x.abs();
    let jump = ease(1.55, 1.423, z.abs()) * ease(EDGE, 8.819, toe);
    let walking = (toe >= SIDE && z >= 2.8) || (toe >= 8.18 && z >= 1.55) || z >= END;
    if walking {
        return edge;
    }

    let broad = fbm2(x * 0.311, z * 0.239, seed, 3, 2.03, 0.453);
    let shards = perlin2(x * 1.637 + z * 0.237, z * 2.118, seed ^ 0x62ac_a6d3);
    let bend = perlin2(0.037, z * 0.237, seed ^ 0x56de_1aca);
    let middle = mix(0.47 * bend - 0.14, PORTAL, ease(6., 10., z));
    let offset = (x - middle).abs();
    let core = RIVER - 1.446 + broad * 0.419 + 0.093 * shards;
    let inner = 2.432 + 0.348 * bend + 0.276 * broad;
    let bank = ease(inner, 6.973 + 0.174 * shards, offset);
    let upstream = ease(-8.859, -18.095, z);
    // The lower mouth stays deeply incised until the water has passed
    // inside the stone vault. Shoulders rise sooner on either side.
    let downstream = ease(mix(11.589, 8.571, ease(1.298, 3.319, offset)), 13.406, z);
    let q = bank.max(upstream).max(downstream);
    let contact = ease(7.295, 6.481, toe) * ease(13.461, 12.771, z) * ease(-23.81, -21.806, z);
    let layering = (q * 28.44 + 1.79 * broad + 0.614 * x + 0.259 * z).sin();
    let crag = (broad * 0.547 + shards * 0.129 + layering * 0.154)
        * ease(0.025, 0.19, q)
        * ease(0.996, 0.766, q);
    let mut y = mix(core, edge, q) + crag;
    if z < -4.43 {
        // Match the four source channels. Leave each free jet and the
        // pocket receiving it at full depth.
        for (start, end, width) in [
            (
                [-5.478, 5.862, -8.329],
                [-5.171, 5.786, -6.196],
                [1.739, 1.153],
            ),
            ([4.89, 3.519, -16.58], [4.726, 3.429, -13.251], [3.25, 3.55]),
            (
                [3.983, -2.523, -12.171],
                [1.257, -3.021, -9.364],
                [3.91, 2.433],
            ),
            (
                [-4.82, -2.17, -6.322],
                [-3.223, -2.209, -4.697],
                [2.133, 2.178],
            ),
        ]
        .into_iter()
        .rev()
        {
            let (top, t) = shelf(x, z, start, end, width);
            let stop = top + 0.077 * broad + 0.052 * shards;
            y = mix(y, stop, t);
        }
    }
    let distance = (z - spring_z(seed, x)).abs();
    let cut = ease(-7.058, -6.849, x) * ease(-3.026, -3.397, x) * ease(0.607, 0.343, distance);
    let flow = feed(x) - 0.141 + 0.303 * ease(0.091, 0.299, distance);
    y = mix(y, flow, cut);
    // The raised walkway and launch slab already have real top surfaces.
    // Recess our substrate beneath their outermost boards and bedding.
    mix(edge, y, contact) - 0.313 * jump
}

struct Basin {
    z: Vec<f32>,
    points: Vec<P>,
    seed: u32,
}

impl Basin {
    fn new(seed: u32) -> Self {
        let mut z = vec![HEAD];
        for (top, n) in [(-1.55, 240), (1.55, 39), (2.8, 15), (END, 120), (TAIL, 18)] {
            let low = z[z.len() - 1];
            for i in 1..n {
                z.push(mix(low, top, i as f32 / n as f32));
            }
            z.push(top);
        }
        let mut points = Vec::with_capacity((NX + 1) * z.len());
        for &d in &z {
            for i in 0..=NX {
                let x = mix(-EDGE, EDGE, i as f32 / NX as f32);
                points.push([x, bed(seed, x, d), d]);
            }
        }
        Self { z, points, seed }
    }

    /// Interpolate on the same pair of triangles used by the renderer.
    fn height(&self, x: f32, z: f32) -> f32 {
        let u = ((x + EDGE) / STEP).clamp(0., NX as f32);
        let i = (u as usize).min(NX - 1);
        let j = self
            .z
            .partition_point(|a| *a <= z)
            .saturating_sub(1)
            .min(self.z.len() - 2);
        let t = u - i as f32;
        let s = ((z - self.z[j]) / (self.z[j + 1] - self.z[j])).clamp(0., 1.);
        let k = i + j * (NX + 1);
        let h = |d: usize| self.points[k + d][1];
        if s + t <= 1. {
            h(0) + t * (h(1) - h(0)) + s * (h(NX + 1) - h(0))
        } else {
            h(NX + 2) + (1. - t) * (h(NX + 1) - h(NX + 2)) + (1. - s) * (h(1) - h(NX + 2))
        }
    }
    fn at(&self, x: f32, z: f32) -> P {
        [x, self.height(x, z), z]
    }
    fn normal(&self, x: f32, z: f32) -> P {
        unit([
            self.height(x - 0.104, z) - self.height(x + 0.104, z),
            0.208,
            self.height(x, z - 0.104) - self.height(x, z + 0.104),
        ])
    }
    fn emit(&self, b: &mut Batch) {
        let w = NX + 1;
        let mut normals = Vec::with_capacity(self.points.len());
        for (k, &p) in self.points.iter().enumerate() {
            let east = if k % w < NX { self.points[k + 1] } else { p };
            let west = if k % w > 0 { self.points[k - 1] } else { p };
            let south = if k + w < self.points.len() {
                self.points[k + w]
            } else {
                p
            };
            let north = if k >= w { self.points[k - w] } else { p };
            normals.push(unit(cross(sub(south, north), sub(east, west))));
        }
        let mut cache = vec![(usize::MAX, 0u32, 0u32); w * 2];
        for j in 0..self.z.len() - 1 {
            for i in 0..NX {
                let k = i + j * w;
                let [x, y, z] = lerp(self.points[k], self.points[k + w + 1], 0.5);
                let n = normals[k];
                let stain = perlin2(x * 0.717, z * 0.816, self.seed) * 0.171
                    + perlin2(x * 1.918, z * 1.223, self.seed ^ 0x13d3) * 0.116;
                let grassy = n[1] > 0.812 && y > -0.74 && z > 1.514;
                let (mat, tones) = if grassy {
                    (Mat::Meadow, TURF)
                } else if y < -4.1 + stain || (z < -2. && y < -0.92) {
                    (Mat::Rock, LOW)
                } else {
                    (Mat::Rock, GRANITE)
                };
                let t =
                    (0.285 + n[1] * 0.242 + stain - 0.116 * n[0] - 0.086 * n[2]).clamp(0., 0.999);
                let colour = tones[(t * tones.len() as f32) as usize];
                let m = b.mesh(mat, colour);
                let [a, d, c, e] = [k, k + 1, k + w, k + w + 1].map(|idx| {
                    let slot = &mut cache[idx % (2 * w)];
                    if slot.0 != idx || slot.1 != colour {
                        *slot = (idx, colour, m.vertices.len() as u32);
                        let [x, y, z] = self.points[idx];
                        let [nx, ny, nz] = normals[idx];
                        m.vertices.push([x, y, z, nx, ny, nz]);
                    }
                    slot.2
                });
                m.indices.extend([a, c, d, d, c, e]);
            }
        }
    }
}

/// The tailrace drains into a masonry vault beneath the southern footpath.
/// The barrel continues into the bank until it meets the buried rock bed.
fn outfall(b: &mut Batch, r: &mut Rng) {
    let spring = -7.412;
    let radius = 1.414;
    let roof = -5.378;
    let depth = 1.763;
    let outer = radius + 0.287;
    let at = |x, y, d| [PORTAL + x, y, MOUTH + d];
    let ring = |a: f32, d: f32, z: f32| at(d * a.cos(), spring + d * a.sin(), z);
    for j in 0..27 {
        let a = PI * j as f32 / 27.;
        let t = PI * (j + 1) as f32 / 27.;
        let z = if j == 13 {
            -0.229
        } else {
            r.range(-0.153, -0.088)
        };
        let d = if j == 13 {
            outer + 0.083
        } else {
            outer + r.range(-0.023, 0.018)
        };
        let col = r.pick(MASONRY);
        let face = [
            ring(a + 0.002, radius, z),
            ring(t - 0.002, radius, z),
            ring(t - 0.002, d, z),
            ring(a + 0.002, d, z),
        ];
        b.quad(Mat::Rock, col, face[0], face[1], face[2], face[3]);
        for i in 0..4 {
            let p = face[i];
            let q = face[(i + 1) % 4];
            b.quad(
                Mat::Rock,
                col,
                [p[0], p[1], MOUTH + 0.016],
                [q[0], q[1], MOUTH + 0.016],
                q,
                p,
            );
        }
        let p = ring(a, radius, 0.);
        let q = ring(t, radius, 0.);
        b.quad(
            Mat::Rock,
            LOW[1],
            p,
            q,
            at(radius * t.cos(), roof, 0.),
            at(radius * a.cos(), roof, 0.),
        );
        for k in 0..6 {
            let v = depth * k as f32 / 6.;
            let w = depth * (k + 1) as f32 / 6.;
            b.quad(
                Mat::Rock,
                r.pick(&LOW[..3]),
                ring(a, radius, v),
                ring(a, radius, w),
                ring(t, radius, w),
                ring(t, radius, v),
            );
        }
    }
    for s in [-1., 1.] {
        let width = 1.893;
        let x = (radius + width * 0.5) * s;
        b.block(
            Mat::Rock,
            SHADE,
            at(x, (roof - 10.56) * 0.5, depth * 0.5),
            [width, roof + 10.56, depth],
            0.,
        );
        let n = 15;
        let gauge = (roof + 9.32) / n as f32;
        for row in 0..n {
            let y = roof - gauge * (row as f32 + 0.5);
            let mut u = radius;
            let end = radius + width;
            while u < end - 0.047 {
                let v = if end - u < 0.701 {
                    end
                } else {
                    u + r.range(0.323, 0.597)
                };
                let p = at(s * (u + v) * 0.5, y, 0.019);
                let col = if y < -8.13 {
                    r.pick(LOW)
                } else {
                    r.pick(MASONRY)
                };
                ravine::stone(b, r, col, p, [(v - u) * 0.565, 0.146, 0.148], 4);
                u = v;
            }
        }
        b.block(
            Mat::Rock,
            MASONRY[1],
            at(s * (radius + 0.157), spring - 0.052, -0.038),
            [0.426, 0.137, 0.446],
            0.013,
        );
    }
    b.block(
        Mat::Rock,
        SHADE,
        at(0., roof + 0.069, depth * 0.5),
        [6.62, 0.175, depth],
        0.,
    );
    for i in 0..16 {
        let x = (i as f32 - 7.5) * 0.406;
        let pigment = r.pick(MASONRY);
        ravine::stone(
            b,
            r,
            pigment,
            at(x, roof + 0.131, -0.027),
            [0.224, 0.146, 0.334],
            4,
        );
    }
    // The earthen fill above the crown descends across successive rock
    // shelves, with joints offset between layers and a hanging moss fringe.
    for j in 0..5 {
        for i in 0..8 {
            let x = (i as f32 - 3.5) * 0.805 + r.range(-0.153, 0.125);
            let p = at(x, roof + 0.509 + j as f32 * 0.739, 0.356 + j as f32 * 0.306);
            let d = [
                r.range(0.467, 0.691),
                r.range(0.412, 0.738),
                r.range(0.553, 0.899),
            ];
            let pigment = r.pick(GRANITE);
            ravine::stone(b, r, pigment, p, d, 6);
        }
    }
}

fn feed(x: f32) -> f32 {
    -0.118 - 9.948 * ease(-6.923, -2.671, x)
}

/// The main river mesh is owned by race::water. Match its seed and its
/// triangle diagonal when placing lines of entrained air on the current.
fn river(x: f32, z: f32, seed: u32) -> f32 {
    let u = ((x + 0.16) / 17.761 + 0.5) * 86.;
    let v = (0.5 - (z + 2.552) / 33.23) * 74.;
    let h = |i: f32, j: f32| {
        let x = -0.16 + 17.761 * (i / 86. - 0.5);
        let z = -2.552 + 33.23 * (0.5 - j / 74.);
        RIVER
            + 0.067 * perlin2(x * 3.193, z * 2.319, seed ^ 0x81d2_79ab)
            + 0.033 * (3. * x - 4. * z).sin()
    };
    let i = u.floor();
    let j = v.floor();
    let t = u - i;
    let s = v - j;
    let a = h(i, j);
    let b = h(i + 1., j);
    let c = h(i + 1., j + 1.);
    let d = h(i, j + 1.);
    if s < t {
        a + (b - a) * t + (c - b) * s
    } else {
        a + (d - a) * s + (c - d) * t
    }
}

fn resurgence(b: &mut Batch, basin: &Basin, r: &mut Rng) {
    let course = |u: f32, v: f32| {
        let x = mix(-6.823, -3.428, v);
        let d = (u - 0.5) * 0.49;
        let y = feed(x) + 0.019 * perlin2(d * 12., x * 7., basin.seed) - 0.195 * d * d;
        [x, y, spring_z(basin.seed, x) + d]
    };
    patch(b, Mat::Water, WATER, [13, 109], false, course);
    for j in 0..43 {
        let u = r.range(0.127, 0.867);
        let v = r.range(0.024, 0.891);
        let span = r.range(0.013, 0.117);
        let width = r.range(0.007, 0.047);
        let col = if j % 3 == 0 { FOAM } else { 0x668488 };
        patch(b, Mat::Water, col, [2, 7], false, |t, s| {
            let p = course(u + width * (t - 0.5), v + span * s);
            add(p, [0., 0.013 * (s * PI).sin() + 0.007, 0.])
        });
    }
    for j in 0..73 {
        let impact = j < 36;
        let z = if impact {
            r.range(6.76, 8.118)
        } else {
            r.range(7.965, 10.959)
        };
        let x = if impact {
            r.range(-3.149, -1.45)
        } else {
            r.range(-0.781, 1.568)
        };
        let extent = r.range(0.142, 0.817);
        let width = r.range(0.009, 0.058);
        let shear = if impact {
            r.range(0.721, 1.227)
        } else {
            r.range(-0.126, 0.165)
        };
        let colour = r.pick(&[0x678990, 0x89a6aa, 0x9ab3bb, 0x597781]);
        patch(b, Mat::Water, colour, [2, 9], false, |v, u| {
            let z = z + u * extent;
            let x = x
                + u * shear * extent
                + width * (0.5 - v) * (0.086 + (u * PI).sin())
                + 0.032 * (z * 8. + x * 3.).sin();
            [x, river(x, z, basin.seed) + 0.016, z]
        });
    }
    for j in 0..42 {
        let x = r.range(-3.491, -2.774);
        let z = spring_z(basin.seed, x) + r.range(-0.417, 0.42);
        let radius = r.range(0.031, 0.162);
        let y = river(x, z, basin.seed) + 0.031;
        let h = if j % 4 == 0 { 0.093 } else { 0.039 };
        b.ellipsoid(
            Mat::Water,
            FOAM,
            [x, y, z],
            [2. * radius, h, radius * 1.453],
            8,
        );
    }
}

/// The banks expose staggered bedding planes. Place every shelf from its
/// supporting triangle, leaving room above the grass walks and the wheel.
fn shelves(b: &mut Batch, basin: &Basin, r: &mut Rng) {
    for s in [-1., 1.] {
        for column in 0..6 {
            for j in 0..14 {
                let z = 2.611 + j as f32 * 0.689 + r.range(-0.133, 0.182);
                let x = s * (3.348 + column as f32 * 0.583 + r.range(-0.197, 0.182));
                if x < 0. && (z - spring_z(basin.seed, x)).abs() < 0.676 {
                    continue;
                }
                let p = basin.at(x, z);
                let reach = (z - 1.719).min(13.403 - z).min(SIDE - x.abs());
                let d = r.range(0.398, 0.683).min(reach * 0.49);
                let w = d * r.range(0.612, 1.123);
                let colour = if p[1] < -4. {
                    r.pick(LOW)
                } else {
                    r.pick(GRANITE)
                };
                let size = [w, r.range(0.61, 1.645) * d, d];
                ravine::stone(b, r, colour, p, size, 6);
            }
        }
        // Low broken blocks carry the grass at the lip of the gorge.
        for j in 0..25 {
            let z = 2.615 + j as f32 * 0.409;
            let x = s * r.range(6.301, 6.735);
            if s < 0. && (z - spring_z(basin.seed, x)).abs() < 0.55 {
                continue;
            }
            let p = basin.at(x, z);
            let d = r.range(0.169, 0.282);
            let col = r.pick(GRANITE);
            ravine::stone(b, r, col, p, [d, d * 0.841, d * 1.061], 5);
        }
    }
    // A rough threshold around the spring's source, including the recess
    // under the broad cap rock out of which the stream falls.
    let z = spring_z(basin.seed, -6.69);
    for side in [-1., 1.] {
        let col = r.pick(LOW);
        ravine::stone(
            b,
            r,
            col,
            [-6.719, 0.03, z + 0.327 * side],
            [0.223, 0.281, 0.174],
            6,
        );
    }
    ravine::stone(
        b,
        r,
        GRANITE[1],
        [-6.731, 0.303, z],
        [0.237, 0.119, 0.539],
        6,
    );
    for _ in 0..177 {
        let x = r.range(-6.793, 6.793);
        let z = r.range(3.128, 13.119);
        let p = basin.at(x, z);
        if p[1] < RIVER - 0.23 || (x < 0. && (z - spring_z(basin.seed, x)).abs() < 0.463) {
            continue;
        }
        let size = r.range(0.053, 0.184);
        let col = r.pick(LOW);
        ravine::stone(b, r, col, p, [size, size * 0.713, size * 0.909], 3);
    }
}

fn leaf(b: &mut Batch, r: &mut Rng, start: P, end: P, width: f32) {
    let axis = unit(sub(end, start));
    let side = unit(cross(axis, [0.391, 0.668, 0.322]));
    let mid = lerp(start, end, 0.476);
    let centre = add(mid, mul(UP, 0.428 * width));
    let col = r.pick(LIME);
    for s in [-1., 1.] {
        let p = add(mid, mul(side, width * s));
        b.tri(Mat::Leaf, col, start, p, centre);
        b.tri(Mat::Leaf, col, centre, p, end);
    }
}

fn fronds(b: &mut Batch, r: &mut Rng, origin: P, height: f32) {
    for j in 0..8 {
        let a = 2.399 * j as f32 + r.range(-0.19, 0.175);
        let axis = [a.cos(), 0., a.sin()];
        let side = cross(UP, axis);
        let h = height * r.range(0.578, 1.08);
        let distance = h * r.range(0.774, 1.163);
        let point = |u: f32| {
            add(
                origin,
                add(mul(axis, distance * u), mul(UP, h * (1.598 * u - u * u))),
            )
        };
        for i in 0..7 {
            let u = i as f32 / 7.;
            let v = (i + 1) as f32 / 7.;
            let a = point(u);
            let d = point(v);
            b.quad(
                Mat::Leaf,
                LIME[1],
                sub(a, mul(side, 0.003)),
                add(a, mul(side, 0.003)),
                add(d, mul(side, 0.002)),
                sub(d, mul(side, 0.002)),
            );
            if i == 0 {
                continue;
            }
            for s in [-1., 1.] {
                let q = point(u + (s + 1.) * 0.023);
                let width = h * (1. - u * 0.816) * r.range(0.231, 0.348);
                let end = add(q, add(mul(side, s * width), mul(axis, width * 0.645)));
                leaf(b, r, q, end, width * 0.212);
            }
        }
    }
}

fn sedge(b: &mut Batch, r: &mut Rng, base: P, h: f32) {
    for j in 0..16 {
        let a = j as f32 * 2.39;
        let side = [a.cos(), 0., a.sin()];
        let s = mul(cross(UP, side), r.range(0.008, 0.015));
        let p = add(base, mul(side, r.range(0.003, 0.051)));
        let lift = h * r.range(0.61, 1.253);
        let end = add(add(p, mul(UP, lift)), mul(side, r.range(0.05, 0.268)));
        let centre = add(lerp(p, end, 0.527), mul(UP, 0.167 * lift));
        let col = r.pick(TURF);
        b.quad(
            Mat::Leaf,
            col,
            sub(p, mul(s, 0.378)),
            add(p, mul(s, 0.378)),
            add(centre, s),
            sub(centre, s),
        );
        b.tri(Mat::Leaf, col, sub(centre, s), add(centre, s), end);
        if j == 2 && h > 0.546 {
            let top = add(p, [0.023, h * 1.31, -0.015]);
            b.rod(Mat::Leaf, TURF[1], p, top, 0.005, 5);
            b.rod(
                Mat::Wood,
                0x765533,
                sub(top, [0., 0.122, 0.]),
                top,
                0.017,
                8,
            );
        }
    }
}

fn plants(b: &mut Batch, basin: &Basin, r: &mut Rng) {
    // Shoreline plants grow from accumulated silt. Their stems emerge
    // through the existing rippling water at its real height.
    for s in [-1., 1.] {
        for j in 0..28 {
            let z = 2.879 + j as f32 * 0.298 + r.range(-0.095, 0.139);
            let (mut l, mut h) = (1.21, 6.3);
            for _ in 0..10 {
                let mid = (l + h) * 0.5;
                if basin.height(s * mid, z) < RIVER - 0.053 {
                    l = mid;
                } else {
                    h = mid;
                }
            }
            let x = s * h;
            if s < 0. && (z - spring_z(basin.seed, x)).abs() < 0.742 {
                continue;
            }
            if r.unit() > 0.373 {
                let tall = r.range(0.404, 0.871);
                sedge(b, r, add(basin.at(x, z), [0., -0.084, 0.]), tall);
            }
        }
        for j in 0..78 {
            let x = r.range(6.398, 6.977) * s;
            let z = r.range(2.633, 12.773);
            let p = add(basin.at(x, z), [0., -0.093, 0.]);
            if s < 0. && (z - spring_z(basin.seed, x)).abs() < 0.371 {
                continue;
            }
            let wide = r.range(0.163, 0.341).min((7.269 - x.abs()) * 0.707);
            if j % 4 == 0 {
                fronds(b, r, p, wide);
            } else {
                sedge(b, r, p, wide);
            }
        }
    }
    // Traces of ivy follow the damp face of the vault rather than hanging
    // as a flat screen across the water.
    for i in 0..23 {
        let x = PORTAL - 3.011 + i as f32 * 0.273;
        let h = r.range(0.311, 1.584);
        let root = [x, -5.251, MOUTH - 0.14];
        let node = |t: f32| add(root, [0.118 * (t * 6.342 + x).sin(), -h * t, -0.127 * t]);
        for k in 0..12 {
            let p = node(k as f32 / 12.);
            let q = node((k + 1) as f32 / 12.);
            b.rod(Mat::Leaf, TURF[0], p, q, 0.006, 5);
            let s = if k % 2 == 0 { 1. } else { -1. };
            let end = add(q, [s * r.range(0.053, 0.137), -0.111, -0.032]);
            leaf(b, r, q, end, 0.059);
        }
    }
    for _ in 0..92 {
        let x = r.range(-5.141, 5.326);
        let z = r.range(12.311, 13.228);
        let p = basin.at(x, z);
        if basin.normal(x, z)[1] > 0.285 {
            let h = r.range(0.146, 0.253);
            sedge(b, r, add(p, [0., -0.064, 0.]), h);
        }
    }
}

/// Seal the mill cut after building the machinery. Use the same district
/// seed for both calls so the current follows the river mesh.
pub fn tailrace(b: &mut Batch, seed: u32) {
    let basin = Basin::new(seed);
    basin.emit(b);
    outfall(b, &mut Rng(seed ^ 0x25d1_8833));
    shelves(b, &basin, &mut Rng(seed ^ 0xa7cd_1658));
    resurgence(b, &basin, &mut Rng(seed ^ 0x953e_7b13));
    plants(b, &basin, &mut Rng(seed ^ 0x4290_d3c9));
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: usize = 40;
    const H: usize = 80;

    // Index the actual submitted triangles by their horizontal projection.
    // A ray test must include both sides, including the arch intrados.
    struct Probe {
        cells: Vec<Vec<[P; 3]>>,
    }
    fn column(x: f32) -> usize {
        (((x + EDGE) / (2. * EDGE) * W as f32) as usize).min(W - 1)
    }
    fn row(z: f32) -> usize {
        (((z - HEAD) / (TAIL - HEAD) * H as f32) as usize).min(H - 1)
    }

    impl Probe {
        fn build(seed: u32) -> Self {
            let mut batch = Batch::new();
            tailrace(&mut batch, seed);
            let mut library = MeshLibrary::default();
            let parts = batch.install(&mut library).unwrap();
            let mut cells = vec![vec![]; W * H];
            let mut faces = 0;
            let mut vertices = 0;
            for part in &parts {
                let m = library.get(part.mesh).unwrap();
                vertices += m.vertices.len();
                for &[x, y, z, nx, ny, nz] in &m.vertices {
                    assert!([x, y, z].iter().all(|v| v.is_finite()));
                    assert!(
                        (nx * nx + ny * ny + nz * nz - 1.).abs() < 0.002,
                        "bad normal {nx} {ny} {nz}"
                    );
                    assert!(
                        x.abs() <= EDGE + 0.0001 && (HEAD - 0.0001..=TAIL + 0.0001).contains(&z),
                        "outside region {x},{z}"
                    );
                    if z.abs() < 1.55 && x.abs() < EDGE - 0.01 {
                        assert!(y <= grade(x, z) + 0.0001, "object in jump {x},{y},{z}");
                    }
                    if z > END || z >= 2.8 && x.abs() >= SIDE || z >= 1.55 && x.abs() >= 8.18 {
                        assert!(y < grade(x, z) + 0.04, "walkable rim blocked {x},{y},{z}");
                    }
                }
                for indices in m.indices.as_chunks::<3>().0 {
                    let [a, b, c] = indices.map(|i| {
                        let p = m.vertices[i as usize];
                        add(part.position, [p[0], p[1], p[2]])
                    });
                    let n = cross(sub(b, a), sub(c, a));
                    assert!(dot(n, n) > 1.0e-20, "degenerate {a:?} {b:?} {c:?}");
                    faces += 1;
                    let x0 = column(a[0].min(b[0]).min(c[0]));
                    let x1 = column(a[0].max(b[0]).max(c[0]));
                    let z0 = row(a[2].min(b[2]).min(c[2]));
                    let z1 = row(a[2].max(b[2]).max(c[2]));
                    for j in z0..=z1 {
                        for i in x0..=x1 {
                            cells[j * W + i].push([a, b, c]);
                        }
                    }
                }
            }
            eprintln!(
                "tailrace {seed} {} mesh slots, {vertices} vertices, {faces} triangles",
                library.live_count()
            );
            Self { cells }
        }

        fn cell_hit(&self, index: usize, origin: P, ray: P) -> f32 {
            let mut nearest = f32::INFINITY;
            for &[a, b, c] in &self.cells[index] {
                let u = sub(b, a);
                let v = sub(c, a);
                let p = cross(ray, v);
                let det = dot(p, u);
                if det.abs() < 1.0e-10 {
                    continue;
                }
                let offset = sub(origin, a);
                let s = dot(p, offset) / det;
                if !(-0.00001..=1.00001).contains(&s) {
                    continue;
                }
                let q = cross(offset, u);
                let t = dot(ray, q) / det;
                if t < -0.00001 || t + s > 1.00001 {
                    continue;
                }
                let distance = dot(q, v) / det;
                if distance > 0. {
                    nearest = nearest.min(distance);
                }
            }
            nearest
        }

        fn down(&self, x: f32, z: f32) -> f32 {
            let value = self.cell_hit(row(z) * W + column(x), [x, 14., z], [0., -1., 0.]);
            14. - value
        }

        fn first(&self, eye: P, target: P) -> f32 {
            let dir = sub(target, eye);
            let mut steps = vec![0., 1.];
            // Traverse every cell intersected by the ray, including those
            // crossed near an exact diagonal.
            for (k, a, d, n) in [(0, -EDGE, EDGE, W), (2, HEAD, TAIL, H)] {
                if dir[k].abs() < 1.0e-8 {
                    continue;
                }
                for i in 1..n {
                    let t = (mix(a, d, i as f32 / n as f32) - eye[k]) / dir[k];
                    if t > 0. && t < 1. {
                        steps.push(t);
                    }
                }
            }
            steps.sort_by(f32::total_cmp);
            let mut hit = f32::INFINITY;
            for interval in steps.windows(2) {
                if interval[0] > hit {
                    break;
                }
                let p = lerp(eye, target, (interval[0] + interval[1]) * 0.5);
                hit = hit.min(self.cell_hit(row(p[2]) * W + column(p[0]), eye, dir));
            }
            hit
        }

        fn sweep(&self, eye: P) {
            for i in 0..360 {
                let (s, c) = (TAU * i as f32 / 360.).sin_cos();
                let dx = if s >= 0. {
                    EDGE - eye[0]
                } else {
                    -EDGE - eye[0]
                };
                let dz = if c >= 0. {
                    TAIL - eye[2]
                } else {
                    HEAD - eye[2]
                };
                let distance = (dx / s).abs().min((dz / c).abs());
                // Rays escaping below the adjoining terrain are a hole.
                // Aim 10 cm below that seam from each elevated viewpoint.
                let end = [
                    eye[0] + s * distance,
                    eye[1].min(-0.10),
                    eye[2] + c * distance,
                ];
                assert!(
                    self.first(eye, end) <= 1.0001,
                    "escape {i}° from {eye:?} to {end:?}"
                );
            }
        }
    }

    #[test]
    fn continuous_bed_walks_and_escape_rays() {
        // WorldSpec::stream("gorge") for seeds 514263 and 24.
        for seed in [0x7cf2_4212, 0xb24e_c17b] {
            let scene = Probe::build(seed);
            // A jittered probe in each 10 cm square catches cracks between
            // courses. Include exact contact on both external boundaries.
            let mut jitter = Rng(seed);
            for j in 0..390 {
                for i in 0..188 {
                    let x = mix(-EDGE, EDGE, (i as f32 + jitter.unit()) / 188.);
                    let z = mix(HEAD, TAIL, (j as f32 + jitter.unit()) / 390.);
                    let y = scene.down(x, z);
                    assert!(y.is_finite() && y > -11.9, "open bed {x},{z}");
                    if z > END || x.abs() >= SIDE && z >= 2.8 || x.abs() >= 8.18 && z >= 1.55 {
                        assert!((y - grade(x, z)).abs() < 0.049, "rim {x} {z} grade {y}");
                    }
                    if z.abs() < 1.46 && x.abs() < 1.22 {
                        assert!(y < -9.1, "jump shortened {x} {z} {y}");
                    }
                }
            }
            // The arc of water terminates inside the masonry drain.
            for x in [-0.413, 0., 0.387] {
                let origin = [x, -8.311, 9.96];
                assert!(
                    scene.first(origin, [x, -8.311, 11.43]) > 1.0,
                    "culvert blocked at {x}"
                );
                assert!(
                    scene.first(origin, [x, -8.311, 14.01]) < 1.0,
                    "culvert open at {x}"
                );
            }
            for i in 0..=66 {
                let x = mix(-EDGE, EDGE, i as f32 / 66.);
                for z in [HEAD, TAIL] {
                    assert!(
                        (scene.down(x, z) - grade(x, z)).abs() < 0.004,
                        "end {x} {z}"
                    );
                }
            }
            for j in 0..=390 {
                let z = mix(HEAD, TAIL, j as f32 / 390.);
                for x in [-EDGE, EDGE] {
                    assert!(
                        (scene.down(x, z) - grade(x, z)).abs() < 0.004,
                        "bank {x} {z}"
                    );
                }
            }
            for eye in [
                [-0.26, 1.20, 9.20],
                [8.788, 1.91, 0.013],
                [-8.724, 1.655, 0.20],
                [8.073, 1.912, 8.35],
                [-8.369, 1.651, 7.77],
                [0.36, 1.69, 14.53],
                [0., -0.603, 0.],
                [0.47, -5.382, 6.266],
                [-0.25, -2.698, -4.952],
            ] {
                scene.sweep(eye);
            }
            // The new walls cannot intercept existing falls or the animated
            // jumping figure. Sample the live camera and both offset views.
            for x in [-0.26, -0.97, 0.41] {
                let p = [x, 1.20, 9.20];
                for target in [
                    [3.621, 3.456, -13.216],
                    [5.386, 3.439, -13.313],
                    [1.267, -3.031, -9.382],
                    [0.778, -8.874, -7.348],
                    [-4.543, 1.401, -5.549],
                    [-2.228, -8.874, -3.395],
                    [-1.22, 0., 0.],
                    [0.02, 0.46, 0.],
                    [1.22, 0.26, 0.],
                    [3.76, 1.97, -1.56],
                    [6.112, 5.56, -18.741],
                ] {
                    let fraction = scene.first(p, target);
                    assert!(
                        fraction >= 0.995,
                        "new obstruction to {target:?} from {p:?} at {fraction}"
                    );
                }
            }
        }
    }
}
