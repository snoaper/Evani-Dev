//! The Valdora shoreline circuit. All positions are in metres relative to the
//! road anchor, including the relief and planting on the inside of the loop.
use crate::atelier::*;
use std::f32::consts::TAU;

mod fields;
mod forest;
mod inlet;
pub use inlet::{inlet, submerged_inlet};
mod junction;
mod terrace;
pub use junction::{SOUTH_EXIT, south_exit_height};
mod geology;
mod trees;
mod valley;
mod verge;

const UP: P = [0., 1., 0.];
const LOAM: u32 = 0x665238;
const BARK: u32 = 0x4d402e;
const FOLIAGE: &[u32] = &[0x424727, 0x58572a, 0x727034, 0x89803e, 0x998245, 0x79502a];
const LITTER: &[u32] = &[0x855133, 0xa86839, 0xbd8643, 0xcc9d58, 0x755338, 0x9d7132];

fn rise(p: P, y: f32) -> P {
    [p[0], p[1] + y, p[2]]
}

fn ease(t: f32) -> f32 {
    let a = t.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

fn direction(angle: f32) -> P {
    [angle.cos(), 0., angle.sin()]
}

/// Filter installed B parts for tyre and foot contact. Only actual road,
/// earth and field triangles qualify. Paint is millimetres above the track,
/// while loose rubble, roofs and overhanging cut faces are obstacles.
pub fn drive_surface(part: &MeshInstance) -> bool {
    let uses = |palette: &[u32]| palette.iter().any(|&hex| part.color == rgb(hex));
    if terrace::surface(part) {
        return true;
    }
    if part.material == Mat::Asphalt.slot() {
        uses(&[
            0x444344, 0x494848, 0x4d4b4b, 0x504e4c, 0x545150, 0x575451, 0x51463d,
        ])
    } else if part.material == Mat::Meadow.slot() {
        true
    } else {
        part.material == Mat::Rock.slot()
            && uses(&[
                0x514f48, 0x666054, 0x766d5c, 0x89816f, 0x858075, 0x736d61, 0x787468,
            ])
    }
}

/// A tree's trunk centre uses the same coordinate system as its placement.
/// The controller can deduplicate identical XZ centres on multipart trees.
/// Underbrush has an isotropic transform. Non-instanced veteran trunks
/// and timber rails are already recorded in the road barrier list.
pub fn trunk_contact(part: &MeshInstance) -> Option<[f32; 3]> {
    if part.material != Mat::Wood.slot() || part.scale[0] == part.scale[2] {
        return None;
    }
    Some([
        part.position[0],
        part.position[2],
        0.205 * part.scale[0].max(part.scale[2]),
    ])
}

/// Compute a shared tangent field for connected landforms. Adjacent cells
/// can have different pigments without breaking the smooth surface normals.
fn surface_cell(b: &mut Batch, mat: Mat, pigment: u32, points: [(P, P); 4]) {
    // Keep the shared tangent field across gentle folds. At a sharp
    // undercut the interpolated normal must stay on the lit hemisphere of
    // both adjacent facets. Split only the edge of such a crease.
    let [a, u, v, d] = points.map(|corner| corner.0);
    let first = unit(cross(sub(u, a), sub(v, a)));
    let second = unit(cross(sub(v, a), sub(d, a)));
    let dst = b.mesh(mat, pigment);
    if points
        .iter()
        .any(|&(_, n)| dot(n, first).min(dot(n, second)) < 0.035)
    {
        for (tri, face) in [([0, 1, 2], first), ([0, 2, 3], second)] {
            let base = dst.vertices.len() as u32;
            for k in tri {
                let (p, n) = points[k];
                let n = unit(add(n, mul(face, (0.16 - dot(n, face)).max(0.))));
                dst.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
            }
            dst.indices.extend([base, base + 1, base + 2]);
        }
        return;
    }
    let base = dst.vertices.len() as u32;
    for (p, n) in points {
        dst.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
    }
    dst.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// The same Frenet frame as the driving simulation, including the seam.
#[derive(Clone, Copy)]
struct Station {
    p: P,
    right: P,
}

impl Station {
    fn new([x, z, dx, dz]: [f32; 4]) -> Self {
        Self {
            p: [x, 0., z],
            right: unit([-dz, 0., dx]),
        }
    }
    fn at(self, offset: f32, y: f32) -> P {
        rise(add(self.p, mul(self.right, offset)), y)
    }
    fn between(self, other: Self, t: f32) -> Self {
        Self {
            p: lerp(self.p, other.p, t),
            right: unit(lerp(self.right, other.right, t)),
        }
    }
}

pub fn build(b: &mut Batch, seed: u32, samples: &[[f32; 4]], half_width: f32) {
    build_walkable(b, seed, samples, half_width, &mut Vec::new());
}

/// Record each physical barrier where it was emitted, in the same local XZ
/// space as the track. The pedestrian controller can share these segments.
pub fn build_walkable(
    b: &mut Batch,
    seed: u32,
    samples: &[[f32; 4]],
    half_width: f32,
    barriers: &mut Vec<[f32; 4]>,
) {
    // Standalone callers can use a flat shelf. The game supplies its
    // walking survey so the banks continue down toward the village.
    build_surveyed(b, seed, samples, half_width, barriers, &|_, _| 5.);
}

/// Assemble a complete road from local stations and a world elevation
/// sampler, registering every physical barrier in track-local coordinates.
pub fn build_surveyed(
    b: &mut Batch,
    seed: u32,
    samples: &[[f32; 4]],
    half_width: f32,
    barriers: &mut Vec<[f32; 4]>,
    land: &dyn Fn(f32, f32) -> f32,
) {
    if samples.len() < 3 {
        return;
    }
    build_roadbed(b, seed, samples, half_width, barriers);
    build_cut(b, seed, samples, half_width, barriers);
    build_north(b, seed);
    build_verges(b, seed, samples, half_width, barriers, land);
    build_east(b, seed, land);
}

// These stages can also be emitted into independent batches. Every stage
// accepts the same original road seed as build_surveyed. A caller installing
// parts separately supplies each stage its own local barrier registry.
fn stations(samples: &[[f32; 4]]) -> Vec<Station> {
    samples.iter().copied().map(Station::new).collect()
}

/// Drivable asphalt, markings, repairs, drainage and registered timber rails.
pub fn build_roadbed(
    b: &mut Batch,
    seed: u32,
    samples: &[[f32; 4]],
    half_width: f32,
    barriers: &mut Vec<[f32; 4]>,
) {
    if samples.len() < 3 {
        return;
    }
    let road = stations(samples);
    let mut random = Rng(seed);
    paving(b, &mut random, &road, half_width);
    palisade(b, &mut random, &road, half_width, barriers);
}

/// Limestone cut, its planted summit and the collision trace at the toe.
pub fn build_cut(
    b: &mut Batch,
    seed: u32,
    samples: &[[f32; 4]],
    half_width: f32,
    barriers: &mut Vec<[f32; 4]>,
) {
    if samples.len() < 3 {
        return;
    }
    geology::headland(
        b,
        &mut Rng(seed.rotate_left(9)),
        &stations(samples),
        half_width,
        barriers,
    );
}

/// Grounded banks, forest edges and tree contacts on the lake side.
pub fn build_verges(
    b: &mut Batch,
    seed: u32,
    samples: &[[f32; 4]],
    half_width: f32,
    barriers: &mut Vec<[f32; 4]>,
    land: &dyn Fn(f32, f32) -> f32,
) {
    if samples.len() < 3 {
        return;
    }
    terrace::build(b, &mut Rng(seed.rotate_left(27)), land, barriers);
    verge::banks(
        b,
        &mut Rng(seed.rotate_left(15)),
        &stations(samples),
        half_width,
        land,
        barriers,
    );
}

/// Reservoir, the alpine divide and the villages on the far shore.
pub fn build_north(b: &mut Batch, seed: u32) {
    valley::basin(b, &mut Rng(seed.rotate_left(21)));
}

/// Eastern farms, orchards and foothills meeting the southern watershed.
pub fn build_east(b: &mut Batch, seed: u32, land: &dyn Fn(f32, f32) -> f32) {
    verge::eastern_country(b, &mut Rng(seed.rotate_left(19)), land);
}

// Wheel paths compact the aggregate unevenly. An irregular strip of
// adjoining ribbons gives the bitumen a coherent wear pattern around
// corners, with a level datum shared with the tyre contact patches.
fn asphalt(
    b: &mut Batch,
    here: Station,
    next: Station,
    w: f32,
    ends: [[P; 2]; 2],
    field: valley::Relief,
) {
    let offsets = [
        -3.45, -3.03, -2.78, -2.62, -2.47, -2.26, -1.29, -1.07, -0.91, -0.75, -0.53, 0., 0.53,
        0.75, 0.91, 1.07, 1.29, 2.26, 2.47, 2.62, 2.78, 3.03, 3.45,
    ];
    let row = |s: Station, edge: [P; 2]| {
        let [x, _, z] = s.p;
        let drift = 0.114 * field.noise(x * 0.168, z * 0.17);
        std::array::from_fn::<_, 23, _>(|k| {
            if k == 0 {
                return (edge[0], UP);
            }
            if k == 22 {
                return (edge[1], UP);
            }
            let u = offsets[k];
            let scuff = field.noise(x * 0.65 + u * 3.1, z * 0.49 - u * 0.76);
            let at = s.at((u + drift + scuff * 0.034) * w / 3.45, 0.);
            let angle = match k {
                3 | 8 | 14 | 19 => 0.012,
                4 | 9 | 15 | 20 => -0.011,
                _ => 0.,
            };
            (at, unit(add(UP, mul(s.right, angle + 0.006 * scuff))))
        })
    };
    let a = row(here, ends[0]);
    let c = row(next, ends[1]);
    let base = [0x444344, 0x494848, 0x4d4b4b, 0x504e4c, 0x545150, 0x575451];
    for k in 0..22 {
        let p = lerp(a[k].0, c[k + 1].0, 0.5);
        let streak = match k {
            3 | 8 | 13 | 18 => -1.32,
            2 | 4 | 7 | 9 | 12 | 14 | 17 | 19 => -0.52,
            0 | 21 => -1.47,
            _ => 0.,
        };
        let weather = field.noise(p[0] * 0.26, p[2] * 0.22) * 1.13
            + 0.61 * field.noise(p[0] * 0.82, p[2] * 0.85);
        let shade = (3.47 + streak + weather).clamp(0., 5.) as usize;
        surface_cell(
            b,
            Mat::Asphalt,
            base[shade],
            [a[k], a[k + 1], c[k + 1], c[k]],
        );
    }
}

fn repairs(b: &mut Batch, r: &mut Rng, course: &[Station], w: f32) {
    let mut i = 4;
    while i + 9 < course.len() {
        let sign = if r.unit() < 0.5 { -1. } else { 1. };
        let x = sign * r.range(0.65, w - 0.64);
        let width = r.range(0.18, 0.54);
        let run = r.range(3., 11.) as usize;
        let pigment = r.pick(&[0x404040, 0x464445, 0x494443]);
        let mut last = None;
        for k in 0..=run {
            let frame = course[(i + k) % course.len()];
            let s = k as f32 / run as f32;
            let d = width * (0.59 + 0.37 * (s * std::f32::consts::PI).sin());
            let left = frame.at(x - d * r.range(0.86, 1.09), 0.002);
            let right = frame.at(x + d * r.range(0.84, 1.12), 0.002);
            if let Some((a, c)) = last {
                b.quad(Mat::Asphalt, pigment, a, c, right, left);
                // Bituminous seal around the sawn edge.
                let side = mul(frame.right, 0.022);
                b.quad(
                    Mat::Asphalt,
                    0x363333,
                    sub(a, side),
                    a,
                    left,
                    sub(left, side),
                );
                b.quad(
                    Mat::Asphalt,
                    0x363333,
                    c,
                    add(c, side),
                    add(right, side),
                    right,
                );
            }
            last = Some((left, right));
        }
        i += run + r.range(17., 41.) as usize;
    }
}

fn paving(b: &mut Batch, r: &mut Rng, road: &[Station], w: f32) {
    // Vary the torn edge of the tar once per station so that every section
    // shares its boundary and there are no gaps on the insides of curves.
    let field = valley::Relief(r.0.rotate_left(11));
    let seams: Vec<_> = road
        .iter()
        .map(|_| [r.range(0.009, 0.038), r.range(0.008, 0.046)])
        .collect();
    let openings = junction::pave(b, road, w, &seams, r.0);
    for (i, &here) in road.iter().enumerate() {
        let j = (i + 1) % road.len();
        let next = road[j];

        let edge = |k: usize, s: usize| {
            road[k].at(
                if s == 0 {
                    -w - seams[k][s]
                } else {
                    w + seams[k][s]
                },
                0.,
            )
        };
        asphalt(
            b,
            here,
            next,
            w,
            [[edge(i, 0), edge(i, 1)], [edge(j, 0), edge(j, 1)]],
            field,
        );
        // Faded ochre passing marks with worn ends. The stretch on the
        // approach to the footpath crossing is unmarked.
        if (23..road.len().saturating_sub(12)).contains(&i) && (i - 23) % 14 < 5 {
            let paint = r.pick(&[0xb69256, 0xac874a, 0xcba363]);
            let hw = r.range(0.043, 0.053);
            b.quad(
                Mat::Asphalt,
                paint,
                here.at(-hw, 0.004),
                here.at(hw, 0.004),
                next.at(hw, 0.004),
                next.at(-hw, 0.004),
            );
        }
        for (s, sign) in [-1., 1.].into_iter().enumerate() {
            if s == 0 && openings[i] {
                continue;
            }
            let strip = |b: &mut Batch, m, c, inside: P, outside: P, far_out: P, far_in: P| {
                if sign > 0. {
                    b.quad(m, c, inside, outside, far_out, far_in);
                } else {
                    b.quad(m, c, outside, inside, far_in, far_out);
                }
            };
            let shoulder = |p: Station| p.at(sign * (w + 0.12), -0.017);
            let ditch = |p: Station| p.at(sign * (w + 0.46), -0.036);
            strip(
                b,
                Mat::Asphalt,
                0x51463d,
                edge(i, s),
                shoulder(here),
                shoulder(next),
                edge(j, s),
            );
            strip(
                b,
                Mat::Meadow,
                LOAM,
                shoulder(here),
                ditch(here),
                ditch(next),
                shoulder(next),
            );
            if sign > 0. {
                strip(
                    b,
                    Mat::Meadow,
                    0x635236,
                    ditch(here),
                    here.at(w + 0.82, -0.17),
                    next.at(w + 0.82, -0.17),
                    ditch(next),
                );
            }
            let line = (w - 0.23) * sign;
            let col = r.pick(&[0xd7d3c7, 0xd7d3c7, 0xcac6b9, 0xc8c5bd]);
            let from = |p: Station, offset| p.at(line + sign * offset, 0.0045);
            let a = r.range(0.055, 0.068);
            let d = r.range(0.052, 0.067);
            strip(
                b,
                Mat::Asphalt,
                col,
                from(here, -a),
                from(here, a),
                from(next, d),
                from(next, -d),
            );
            for _ in 0..6 {
                let t = r.unit();
                let offset = r.range(-0.065, 0.065);
                let base = lerp(from(here, offset), from(next, offset), t);
                let size = r.range(0.003, 0.018);
                let right = mul(here.right, size);
                let long = mul(cross(UP, here.right), size * 2.);
                let base = rise(base, 0.0015);
                b.tri(
                    Mat::Asphalt,
                    0x6a6561,
                    sub(base, right),
                    add(base, right),
                    add(base, long),
                );
            }
            // Wind piles loose leaves under the fence and in the drainage
            // strip. The tyre paths only get the occasional stray one.
            let count = r.range(8., 18.) as usize;
            for _ in 0..count {
                let lane = here.between(next, r.unit());
                let x = w + r.range(0.05, 0.42) - r.unit().powi(5) * 1.82;
                let y = if x < w {
                    0.009
                } else {
                    -0.005 - 0.052 * (x - w)
                };
                let p = lane.at(sign * x, y);
                let size = r.range(0.025, 0.082);
                let angle = TAU * r.unit();
                let color = r.pick(LITTER);
                trees::leaf(b, p, direction(angle), [0., 1., 0.], size, color);
            }
            if r.unit() < 0.35 {
                let p = here.at(r.range(0.28, w - 0.4) * sign, 0.004);
                let mut a = p;
                let drift = direction(1.2 + r.range(-0.8, 0.8));
                for _ in 0..6 {
                    let end = add(
                        add(a, mul(drift, r.range(0.043, 0.16))),
                        mul(direction(r.unit() * TAU), 0.045),
                    );
                    let off = mul(unit(cross(sub(end, a), UP)), r.range(0.002, 0.006));
                    b.quad(
                        Mat::Asphalt,
                        0x363333,
                        sub(a, off),
                        add(a, off),
                        add(end, off),
                        sub(end, off),
                    );
                    a = end;
                }
            }
        }
    }
    repairs(b, r, road, w);
}

// Sawn chestnut crash rail with a chamfer catching light on its upper lip.
// A separate cross section at each support gives the rail real mitred joins.
fn palisade(b: &mut Batch, r: &mut Rng, road: &[Station], w: f32, barriers: &mut Vec<[f32; 4]>) {
    let mut previous: Option<[P; 8]> = None;
    let mut last = [0., 0., 0.];
    let mut spacing = 0.;
    let rail = -(w + 0.35);
    let wood = [0x67513a, 0x59432f, 0x69543e, 0x554331];
    let sides = [
        0x443423, 0x52402c, 0x786447, 0x9a815e, 0x967f60, 0x6b573c, 0x4b3829, 0x403022,
    ];
    // Walkers reach the road west of the car. Never close this opening.
    let guarded = |s: Station| {
        let lake = s.p[0] <= 59. && s.p[2] <= 3.35;
        let drop = s.p[2] > 32. && s.p[0] > 8.;
        (lake || drop) && junction::clearance(s.at(rail, 0.)) >= -0.56
    };
    let start = road.len().saturating_sub(6);
    for i in (0..road.len()).map(|k| (start + k) % road.len()) {
        let s = road[i];
        if !guarded(s) {
            if let Some(end) = previous.take() {
                for k in 1..7 {
                    b.tri(Mat::Wood, 0x70573c, end[0], end[k + 1], end[k]);
                }
            }
            continue;
        }
        let post = s.at(rail - 0.134, 0.);
        let step = if guarded(road[(i + 1) % road.len()]) {
            spacing
        } else {
            0.38
        };
        if previous.is_some() && dot(sub(post, last), sub(post, last)) < step * step {
            continue;
        }
        last = post;
        spacing = r.range(1.88, 2.18);
        let height = r.range(0.908, 0.996);
        let post_yaw = (-s.right[2]).atan2(s.right[0]);
        b.block_yaw(
            Mat::Wood,
            r.pick(&wood),
            rise(post, (height - 0.29) * 0.5),
            [0.17, height + 0.29, 0.184],
            0.,
            post_yaw,
        );
        b.block_yaw(
            Mat::Wood,
            0x8c7557,
            rise(post, height + 0.005),
            [0.168, 0.01, 0.18],
            0.,
            post_yaw,
        );
        let y = 0.712 + r.range(-0.013, 0.013);
        let ring = [
            (-0.054, -0.099),
            (0.054, -0.099),
            (0.067, -0.083),
            (0.067, 0.08),
            (0.051, 0.099),
            (-0.051, 0.099),
            (-0.067, 0.081),
            (-0.067, -0.087),
        ]
        .map(|(x, dy)| s.at(rail + x, y + dy));
        if let Some(prev) = previous {
            let a = lerp(prev[0], prev[4], 0.5);
            let d = lerp(ring[0], ring[4], 0.5);
            barriers.push([a[0], a[2], d[0], d[2]]);
            for k in 0..8 {
                let n = (k + 1) % 8;
                b.quad(Mat::Wood, sides[k], prev[k], ring[k], ring[n], prev[n]);
            }
        } else {
            for k in 1..7 {
                b.tri(Mat::Wood, 0x70573c, ring[0], ring[k], ring[k + 1]);
            }
        }
        previous = Some(ring);
        // Dark steel square washers and raised hexagon bolt heads.
        b.block_yaw(
            Mat::Metal,
            0x5d5041,
            s.at(rail + 0.071, y),
            [0.009, 0.068, 0.068],
            0.,
            post_yaw,
        );
        trees::limb(
            b,
            Mat::Metal,
            0x807766,
            &[
                (s.at(rail + 0.074, y), 0.021),
                (s.at(rail + 0.093, y), 0.019),
            ],
            6,
        );
    }
    if let Some(end) = previous {
        for k in 1..7 {
            b.tri(Mat::Wood, 0x70573c, end[0], end[k + 1], end[k]);
        }
    }
}
