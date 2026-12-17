//! The road is cut into a folded bed of limestone. Height varies along
//! strike as well as across the layers, exposing shelves, seams and talus.
use super::*;

const CLIFF: &[u32] = &[
    0x443d33, 0x554937, 0x635846, 0x726655, 0x807667, 0x908679, 0xa09685, 0xb1a692,
];
const MEADOW: &[u32] = &[0x64643b, 0x67673e, 0x696941, 0x706b3e];

/// An individual jointed fragment, with an inclined shear plane, eroded
/// corners and different fracture heights around its circumference.
pub(super) fn fracture(b: &mut Batch, r: &mut Rng, at: P, right: P, size: P) {
    let [rx, h, rz] = size;
    let col = r.pick(&CLIFF[2..6]);
    let tangent = cross(right, UP);
    let count = if h > 0.3 { 9 } else { 5 };
    let phase = r.unit() * TAU;
    let rake = r.range(-0.36, 0.36);
    let step = r.range(-0.18, 0.18);
    let drift = mul(tangent, r.range(-0.24, 0.24) * rz);
    let mut rim = [[at; 4]; 9];
    for (i, p) in rim.iter_mut().take(count).enumerate() {
        let a = phase + (i as f32 + r.range(-0.16, 0.16)) * TAU / count as f32;
        let v = add(mul(right, rx * a.cos()), mul(tangent, rz * a.sin()));
        let cut = step * a.sin() + rake * a.cos();
        let k = r.range(0.79, 1.08);
        let point = |y: f32, rad: f32| {
            rise(
                add(at, add(mul(v, k * rad), mul(drift, y))),
                h * (y + cut * rad),
            )
        };
        p[0] = point(-0.36, 0.69);
        p[1] = point(r.range(-0.14, 0.13), 1.);
        p[2] = point(r.range(0.31, 0.52), r.range(0.82, 1.1));
        p[3] = point(r.range(0.70, 0.84), r.range(0.45, 0.76));
    }
    let top = rise(add(at, drift), h * r.range(0.84, 0.99));
    let bottom = rise(at, -0.5 * h);
    for i in 0..count {
        let x = rim[i];
        let z = rim[(i + 1) % count];
        for j in 0..3 {
            b.tri(Mat::Rock, col, x[j], x[j + 1], z[j]);
            b.tri(Mat::Rock, col, z[j], x[j + 1], z[j + 1]);
        }
        b.tri(Mat::Rock, col, top, z[3], x[3]);
        b.tri(Mat::Rock, col, bottom, x[0], z[0]);
    }
}

pub(super) fn scree(b: &mut Batch, r: &mut Rng, p: P, size: f32) {
    let x = direction(r.unit() * TAU);
    let z = cross(x, UP);
    let top = rise(add(p, mul(x, size * 0.18)), size * r.range(0.31, 0.69));
    let low = rise(p, -size * 0.16);
    let ring = [0., 1.26, 2.1, 3.66, 4.76].map(|a: f32| {
        let h = r.range(0.05, 0.22) * size;
        rise(
            add(
                low,
                add(mul(x, size * a.cos()), mul(z, size * 0.63 * a.sin())),
            ),
            h,
        )
    });
    let col = r.pick(&CLIFF[2..6]);
    for j in 0..5 {
        b.tri(Mat::Rock, col, top, ring[(j + 1) % 5], ring[j]);
    }
}

// The road cut is a continuous surface through several tilted groups
// of limestone beds. Structural joints split the groups. Bedding planes
// terminate at those joints instead of repeating around the entire loop.
const BEDS: usize = 84;
const LIMESTONE: u32 = 0x817a6e;

struct Cut {
    face: Vec<P>,
    skin: Vec<P>,
    normals: Vec<P>,
    right: P,
}

#[derive(Clone, Copy)]
struct Slab {
    bottom: f32,
    setback: f32,
    pitch: f32,
    bevel: f32,
    fracture: f32,
    edge: f32,
}

struct Outcrop {
    start: f32,
    width: f32,
    strike: f32,
    dip: f32,
    batter: f32,
    recess: f32,
    notch: f32,
    bevel: f32,
    broken_edge: f32,
    offset: f32,
    slabs: Vec<Slab>,
}
struct Formation {
    length: f32,
    groups: Vec<Outcrop>,
    noise: valley::Relief,
}

impl Formation {
    fn new(seed: u32, length: f32) -> Self {
        let mut r = Rng(seed.rotate_left(17));
        let mut groups = Vec::new();
        let mut start = 0.;
        while start < length {
            let width = r.range(1.09, 4.27) + r.unit().powi(3) * 2.87;
            let mut bottom = -3.1;
            let mut slabs = Vec::new();
            while bottom < 11. {
                slabs.push(Slab {
                    bottom,
                    setback: r.range(-0.253, 0.294),
                    pitch: r.range(-0.258, 0.29),
                    bevel: r.range(0.064, 0.194),
                    fracture: r.range(0.13, 0.49),
                    edge: r.range(-0.13, 0.12),
                });
                bottom += r.range(0.42, 1.42) + r.unit().powi(3) * 1.01;
            }
            groups.push(Outcrop {
                start,
                width,
                slabs,
                strike: r.range(-0.17, 0.19),
                dip: r.range(-0.30, 0.39),
                batter: r.range(0.052, 0.256),
                recess: r.range(0.52, 0.88),
                notch: r.range(0.15, 0.68),
                bevel: r.range(0.083, 0.258),
                broken_edge: r.range(0.51, 0.91),
                offset: r.range(-0.24, 0.37),
            });
            start += width;
        }
        // Keep the last joint as well formed as the rest, including the
        // small course with a short remainder at the loop seam.
        let rescale = length / start;
        for g in &mut groups {
            g.start *= rescale;
            g.width *= rescale;
        }
        Self {
            length,
            groups,
            noise: valley::Relief(seed),
        }
    }
    fn depth(&self, station: Station, angle: f32, y: f32) -> f32 {
        let [x, _, z] = station.p;
        let n = self.noise;
        let fault = n.noise(x * 0.059 + 0.12 * y, z * 0.068 - 0.085 * y);
        let bedding = n.noise(x * 0.28 + 0.31 * y, z * 0.24 - 0.39 * y);
        let fissure = n.noise(x * 1.76 + y * 1.21, z * 1.43 - y * 1.36);
        let grit = n.noise(x * 8.02 + y * 5.16, z * 7.42 - y * 4.85);
        let along = angle * self.length / TAU;
        // A broad shear zone can lean the joints in either direction.
        // Fine breakage perturbs the joint a few centimetres, leaving the
        // slabs between cracks planar over most of their visible area.
        let station =
            (along + (0.21 + 0.43 * fault) * (y - 1.6) + 0.091 * bedding + 0.042 * fissure)
                .rem_euclid(self.length);
        let idx = self
            .groups
            .partition_point(|g| g.start <= station)
            .saturating_sub(1);
        let group = &self.groups[idx];
        let u = station - group.start;
        let width = group.width;
        let next = &self.groups[(idx + 1) % self.groups.len()];
        let joint = if u < width * 0.5 { group } else { next };
        let distance = u.min(width - u);
        let split = (1. - distance / joint.bevel).clamp(0., 1.);
        let flake = (1. - distance / (joint.bevel * 2.83)).clamp(0., 1.);
        let reveal = joint.notch * (0.66 * split + 0.34 * flake);
        let lateral = u - width * 0.5;
        let h = y + group.offset + lateral * group.dip + 0.076 * bedding + 0.018 * fissure;
        let cell = group
            .slabs
            .partition_point(|s| s.bottom <= h)
            .saturating_sub(1);
        let slab = group.slabs[cell];
        let upper = group.slabs.get(cell + 1).map_or(12., |s| s.bottom);
        let level = (h - slab.bottom).max(0.);
        let margin = level.min(upper - h);
        let opening = (1. - margin / slab.bevel).clamp(0., 1.);
        let shelf = (slab.fracture + 0.099 * fissure) * opening;
        // The secondary joint dies into each bed at a different angle.
        // This leaves a chipped wedge, not a row of parallel grooves.
        let break_at = group.broken_edge * width + slab.edge * 3.1 + slab.pitch * level;
        let chip = (0.105 - (u - break_at + 0.023 * fissure).abs()).max(0.);
        let missing = (slab.edge + 0.088 - 0.23 * margin - 0.097 * distance).max(0.);
        let body = group.recess
            + group.batter * y
            + lateral * group.strike
            + slab.setback
            + slab.pitch * (level - 0.44)
            + 0.12 * fault
            + 0.044 * bedding;
        // Widen the return faces at fractures. Neighbouring groups share
        // the same open joint even when the exposed planes change pitch.
        let cut = body.max(0.35 + 0.04 * bedding) + reveal + shelf + chip + missing;
        cut + 0.018 * fissure + 0.011 * grit
    }
}

// Broad, grass-covered recesses in the cutting. The toe and its physical
// barrier both move back by the same amount, leaving the full lawn usable.
fn recess(s: Station) -> f32 {
    let [x, _, z] = s.p;
    let cove = |v: f32, center: f32, span: f32| ease((span - (v - center).abs()) / (span * 0.52));
    let west = 5.45 * cove(z, 12.8, 9.3) * ease((7. - x) / 5.);
    let north = 6.25 * cove(x, 35., 21.) * ease((-z - 26.) / 7.);
    let east = 7.65 * cove(z, 0., 20.2) * ease((x - 59.) / 8.);
    let south = 6.86 * cove(x, 32., 19.8) * ease((z - 27.) / 7.);
    west.max(north).max(east).max(south)
}

fn lawns(b: &mut Batch, r: &mut Rng, road: &[Station], w: f32, barriers: &mut Vec<[f32; 4]>) {
    const ROW: usize = 22;
    let soil = valley::Relief(r.0);
    let point = |s: Station, i: usize| {
        let t = i as f32 / (ROW - 1) as f32;
        let width = recess(s);
        let mut p = s.at(w + 0.46 + (width + 0.22) * t, 0.);
        let wave =
            soil.noise(p[0] * 0.26, p[2] * 0.23) + 0.146 * soil.noise(p[0] * 1.24, p[2] * 1.13);
        p[1] = -0.036 - 0.022 * t + ease(width / 2.) * 4. * t * (1. - t) * (0.16 + 0.091 * wave);
        p
    };
    let mut placed: Vec<P> = vec![];
    let mut flora = Rng(r.0.rotate_left(11));
    for (i, &here) in road.iter().enumerate() {
        let next = road[(i + 1) % road.len()];
        if recess(here) + recess(next) < 0.001 {
            continue;
        }
        let a: [P; ROW] = std::array::from_fn(|k| point(here, k));
        let c: [P; ROW] = std::array::from_fn(|k| point(next, k));
        for k in 0..ROW - 1 {
            let at = a[k];
            let across = sub(a[k + 1], at);
            let along = sub(c[k], at);
            let n = unit(cross(across, along));
            let c1 = unit(cross(sub(c[k + 1], c[k]), sub(c[k + 1], a[k + 1])));
            let mid = unit(add(n, c1));
            let tone = soil.noise(at[0] * 0.34, at[2] * 0.34);
            let col = if k == 0 {
                LOAM
            } else if tone > 0.33 {
                0x827749
            } else if tone < -0.51 {
                0x5c6235
            } else {
                0x716f41
            };
            surface_cell(
                b,
                Mat::Meadow,
                col,
                [(at, n), (a[k + 1], mid), (c[k + 1], c1), (c[k], mid)],
            );
            if recess(here) < 0.66 || k < 1 {
                continue;
            }
            if flora.unit() < 0.19 {
                let h = flora.range(0.055, 0.18);
                trees::tuft(b, &mut flora, at, n, h);
            }
            if k > 17 && flora.unit() < 0.04 {
                let h = flora.range(0.34, 0.73);
                trees::brush(b, &mut flora, at, h);
            }
        }
        let p = a[15];
        if recess(here) < 4.4 || placed.iter().any(|&v| dot(sub(p, v), sub(p, v)) < 68.) {
            continue;
        }
        let h = r.range(3.78, 5.08);
        let kind = if i % 3 == 0 {
            trees::Species::Orchard
        } else {
            trees::Species::Pine
        };
        trees::plant(b, r, p, h, kind);
        barriers.push([p[0] - 0.14, p[2], p[0] + 0.14, p[2]]);
        placed.push(p);
    }
}

fn profile(s: Station, w: f32, a: f32, formation: &Formation) -> Cut {
    let rise = 0.65 + 0.28 * (a * 3. + 0.62).cos().powi(2) + 0.13 * (a * 7.).sin();
    let height =
        (4.5 + 0.82 * (a * 6.).cos() + 0.48 * (a * 19.).sin() + 0.13 * (a * 47.).cos()) * rise;
    let mut face = Vec::with_capacity(BEDS + 1);
    let mut skin = Vec::with_capacity(BEDS + 1);
    let retreat = 1.48 + 0.4 * formation.noise.noise(s.p[0] * 0.26, s.p[2] * 0.26);
    for j in 0..=BEDS {
        let t = j as f32 / BEDS as f32;
        let y = height * t;
        let strata = formation.depth(s, a, y);
        let apron = 0.24 + (strata - 0.24) * ease(t * 15.);
        let x = apron + retreat * ease((t - 0.78) / 0.22);
        let p = s.at(w + x + recess(s), y - 0.108);
        face.push(p);
        // Keep the survey intact for roots, the collision trace and summit.
        // Overlapping hard ribs and softer flakes wear at different rates.
        let [u, _, v] = s.p;
        let n = formation.noise;
        let rib = n.noise(u * 0.94 + v * 1.33 - y * 0.52, v * 0.47 + y * 0.97);
        let flint = n.noise(u * 2.84 - v * 1.83 + y * 0.63, v * 1.22 + y * 3.26);
        let shale = n.noise(
            u * 0.64 - v * 0.49,
            y * 2.87 + u * 0.91 - v * 0.53 + rib * 0.38,
        );
        let crack = (0.23 - (shale + 0.14 * flint).abs()).max(0.);
        let flaking = 0.15 * (rib.abs() - 0.34) + 0.074 * shale + 0.39 * crack + 0.046 * flint;
        let worn = ease(12. * t) * ease((1. - t) * 4.);
        skin.push(add(p, mul(s.right, worn * flaking.max(0.24 - x))));
    }
    Cut {
        face,
        skin,
        normals: vec![UP; BEDS + 1],
        right: s.right,
    }
}

// Moss grows as low cushions with a real underside embedded in a ledge.
// The continuous weathering of the rock itself belongs to the material.
fn cushion(b: &mut Batch, r: &mut Rng, ground: P, n: P) {
    let tangent = unit(cross([0.03, 0., 1.], n));
    let binormal = cross(n, tangent);
    let width = r.range(0.046, 0.138);
    let length = width * r.range(0.67, 1.65);
    let height = width * r.range(0.29, 0.62);
    let col = r.pick(&[0x4c5129, 0x59622a, 0x686b37, 0x6a7337]);
    let foot = sub(ground, mul(n, 0.013));
    let top = add(foot, mul(n, height));
    let mut rim = [[foot; 2]; 9];
    for (j, p) in rim.iter_mut().enumerate() {
        let a = (j as f32 + r.range(-0.14, 0.14)) * TAU / 9.;
        let u = add(
            mul(tangent, width * a.cos()),
            mul(binormal, length * a.sin()),
        );
        p[0] = sub(add(foot, mul(u, r.range(0.83, 1.07))), mul(n, 0.035));
        p[1] = add(
            add(foot, mul(u, r.range(0.44, 0.79))),
            mul(n, height * r.range(0.46, 0.83)),
        );
    }
    for j in 0..9 {
        let a = rim[j];
        let d = rim[(j + 1) % 9];
        b.tri(Mat::Leaf, col, a[0], d[0], a[1]);
        b.tri(Mat::Leaf, col, d[0], d[1], a[1]);
        b.tri(Mat::Leaf, col, a[1], d[1], top);
    }
    for _ in 0..5 {
        let axis = unit(add(n, mul(direction(r.unit() * TAU), 0.74)));
        let p = add(foot, mul(axis, height * 0.87));
        trees::leaf(b, p, axis, tangent, 0.014, col);
    }
}

// A colony of spleenwort follows the open side of a wet bedding
// plane. Leaflets alternate on arched stems and shorten at the tips.
fn spleenwort(b: &mut Batch, r: &mut Rng, at: P, right: P) {
    let root = rise(add(at, mul(right, 0.012)), -0.013);
    let tangent = cross(right, UP);
    let length = r.range(0.16, 0.37);
    for j in 0..6 {
        let turn = j as f32 * 0.51 - 1.28 + r.range(-0.15, 0.15);
        let axis = sub(mul(tangent, turn.sin()), mul(right, turn.cos()));
        let side = cross(axis, UP);
        let span = length * r.range(0.58, 1.13);
        let droop = r.range(0.19, 1.02);
        let point = |t: f32| {
            rise(
                add(root, mul(axis, span * t)),
                span * t * (0.76 - droop * t),
            )
        };
        let path: [(P, f32); 6] = std::array::from_fn(|i| {
            let t = i as f32 * 0.2;
            (point(t), span * (0.0076 - 0.005 * t))
        });
        trees::limb(b, Mat::Leaf, 0x7d793a, &path, 3);
        let green = r.pick(&[0x4f6128, 0x627336, 0x7b8436, 0x86964d]);
        for i in 0..17 {
            let t = 0.17 + i as f32 * 0.051;
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let dir = unit(rise(
                add(mul(side, sign), mul(axis, 0.31 + t * t)),
                r.range(-0.27, 0.37),
            ));
            let size = span * (0.027 + 0.078 * (t * 3.13).sin());
            let col = if i >= 13 { 0x9ca74e } else { green };
            trees::leaf(b, add(point(t), mul(dir, 0.92 * size)), dir, UP, size, col);
        }
    }
}

/// Index continuous rock once per survey point. Duplicate a vertex only
/// at a sharp return where the shared normal faces away from the facet.
fn cliff_mesh(b: &mut Batch, cuts: &[Cut]) {
    let dst = b.mesh(Mat::Rock, LIMESTONE);
    let base = dst.vertices.len() as u32;
    let stride = BEDS + 1;
    dst.vertices.reserve(cuts.len() * stride);
    dst.indices.reserve(cuts.len() * BEDS * 6);
    for (i, cut) in cuts.iter().enumerate() {
        let prev = &cuts[(i + cuts.len() - 1) % cuts.len()].skin;
        let next = &cuts[(i + 1) % cuts.len()].skin;
        for (k, &p) in cut.skin.iter().enumerate() {
            let up = sub(cut.skin[(k + 1).min(BEDS)], cut.skin[k.saturating_sub(1)]);
            let n = unit(cross(up, sub(next[k], prev[k])));
            dst.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        }
    }
    for i in 0..cuts.len() {
        let next = (i + 1) % cuts.len();
        for k in 0..BEDS {
            let a = base + (i * stride + k) as u32;
            let d = base + (next * stride + k) as u32;
            for tri in [[a, a + 1, d + 1], [a, d + 1, d]] {
                let [p, q, s] = tri.map(|idx| {
                    let v = dst.vertices[idx as usize];
                    [v[0], v[1], v[2]]
                });
                let plane = unit(cross(sub(q, p), sub(s, p)));
                for idx in tri {
                    let [x, y, z, u, v, w] = dst.vertices[idx as usize];
                    let n = [u, v, w];
                    let facing = dot(n, plane);
                    if facing > 0.035 {
                        dst.indices.push(idx);
                    } else {
                        let n = unit(add(n, mul(plane, 0.16 - facing)));
                        dst.indices.push(dst.vertices.len() as u32);
                        dst.vertices.push([x, y, z, n[0], n[1], n[2]]);
                    }
                }
            }
        }
    }
}

fn wall(
    b: &mut Batch,
    r: &mut Rng,
    road: &[Station],
    w: f32,
    barriers: &mut Vec<[f32; 4]>,
) -> Vec<P> {
    let length = road
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let v = sub(s.p, road[(i + 1) % road.len()].p);
            dot(v, v).sqrt()
        })
        .sum::<f32>()
        .max(1.);
    let formation = Formation::new(r.0, length);
    let mut cushions = Rng(r.0.rotate_left(23));
    let mut ferns = Rng(r.0.rotate_left(26));
    let mut cuts = Vec::new();
    let mut anchors = Vec::new();
    for (i, &here) in road.iter().enumerate() {
        let next = road[(i + 1) % road.len()];
        anchors.push(cuts.len());
        let n = 7;
        for j in 0..n {
            let t = j as f32 / n as f32;
            let a = TAU * (i as f32 + t) / road.len() as f32;
            cuts.push(profile(here.between(next, t), w, a, &formation));
        }
    }
    let count = cuts.len();
    for i in 0..count {
        let a = cuts[i].face[0];
        let q = cuts[(i + 1) % count].face[0];
        barriers.push([a[0], a[2], q[0], q[2]]);
    }
    for i in 0..count {
        let prev = (i + count - 1) % count;
        let next = (i + 1) % count;
        for k in 0..=BEDS {
            let across = sub(cuts[next].face[k], cuts[prev].face[k]);
            let up = sub(
                cuts[i].face[(k + 1).min(BEDS)],
                cuts[i].face[k.saturating_sub(1)],
            );
            let n = unit(cross(up, across));
            cuts[i].normals[k] = n;
        }
    }
    cliff_mesh(b, &cuts);
    let mut flora = Rng(r.0.rotate_left(17));
    for (i, cut) in cuts.iter().enumerate() {
        for k in 0..BEDS {
            let p = cut.face[k];
            let n = cut.normals[k];
            let moisture = formation
                .noise
                .noise(p[2] * 1.24 + p[0] * 0.67, p[1] * 1.46);
            let moss = n[1] > 0.48 && moisture > 0.065 && k > 4;
            if moss
                && moisture > 0.24
                && k > 8
                && ferns.unit() < 0.047
                && dot(sub(p, cut.face[0]), cut.right) > 0.49
            {
                spleenwort(b, &mut ferns, cut.skin[k], cut.right);
            }
            if moss && cushions.unit() < 0.086 {
                cushion(b, &mut cushions, cut.skin[k], n);
            }
            if moss && flora.unit() < 0.042 {
                let h = flora.range(0.04, 0.18);
                trees::grass(b, &mut flora, sub(cut.skin[k], mul(n, 0.016)), h);
            }
            if moss && k > 30 && flora.unit() < 0.004 && dot(sub(p, cut.face[0]), cut.right) > 0.52
            {
                let h = flora.range(0.22, 0.56);
                trees::brush(b, &mut flora, cut.skin[k], h);
            }
        }
        if i % 2 == 0 || flora.unit() < 0.33 {
            let shift = flora.range(0.13, 0.41);
            let px = rise(add(cut.face[0], mul(cut.right, shift - 0.24)), 0.089);
            let size = flora.range(0.018, 0.094);
            scree(b, &mut flora, px, size);
        }
    }
    // Roots track the local rock relief all the way down into the cracks.
    // Thicker ones join to a leader, smaller ones disappear under the lip.
    for (idx, h) in [(31, 6.6), (43, 7.3), (57, 5.85), (77, 4.7)] {
        let Some(&j) = anchors.get(idx) else {
            continue;
        };
        // The root flare can be over a metre wide. Seat it far enough
        // inside the outcrop to leave the full white-line clearance.
        let cut = &cuts[j];
        let lateral = dot(sub(cut.face[39], cut.face[0]), cut.right);
        let root = add(cut.face[39], mul(cut.right, (1.39 - lateral).max(0.21)));
        trees::crag_oak(b, r, root, h);
        root_fan(b, &cuts, j, 39, root);
    }
    for idx in (9..anchors.len()).step_by(13) {
        let k = 59 + (idx * 17) % 19;
        if let Some(&j) = anchors.get(idx) {
            let p = cuts[j].face[k];
            let h = flora.range(1.6, 2.4);
            let kind = if idx % 3 == 0 {
                trees::Species::Orchard
            } else {
                trees::Species::Pine
            };
            trees::plant(b, &mut flora, p, h, kind);
            root_fan(b, &cuts, j, k, p);
        }
    }
    cuts.iter().map(|cut| cut.face[BEDS]).collect()
}

fn root_fan(b: &mut Batch, cuts: &[Cut], base: usize, height: usize, foot: P) {
    for branch in 0..6 {
        let mut path = vec![(foot, 0.084)];
        let reach = height - 6 - branch * 3;
        for step in (2..reach).step_by(2) {
            let t = step as f32 / reach as f32;
            let drift = (branch as f32 - 2.5) * t * 6.4 + 1.4 * (t * 10. + branch as f32).sin();
            let index =
                (base as isize + drift.round() as isize).rem_euclid(cuts.len() as isize) as usize;
            let layer = &cuts[index];
            let rad = 0.063 * (1. - t) + 0.006;
            let p = sub(layer.skin[height - step], mul(layer.right, rad * 0.75));
            path.push((p, rad));
        }
        // Relax kinks where a large eroded step changes the direction
        // too quickly for a root of this diameter to turn cleanly.
        for _ in 0..5 {
            let raw = path.clone();
            for i in 1..path.len() - 1 {
                path[i].0 = lerp(raw[i].0, lerp(raw[i - 1].0, raw[i + 1].0, 0.5), 0.61);
            }
        }
        // Keep adjacent cross sections clear on a tight inside bend.
        for k in 1..path.len() {
            let d = sub(path[k].0, path[k - 1].0);
            let limit = dot(d, d).sqrt() * 0.35;
            path[k - 1].1 = path[k - 1].1.min(limit);
            path[k].1 = path[k].1.min(limit);
        }
        trees::limb(b, Mat::Wood, BARK, &path, 7);
    }
}

fn summit(b: &mut Batch, r: &mut Rng, edge: &[P]) {
    // Radial terraces have the same continuous outer rim as the road cut.
    // The rolling crown closes the entire island within the circuit.
    let crown = [34., 8.35, 1.];
    let forms = valley::Relief(r.0.rotate_left(21));
    let point = |i: usize, t: f32| {
        let [x, y, z] = lerp(edge[i], crown, t);
        let folds = 0.94 * (x * 0.39 + z * 0.116).sin()
            + 0.53 * (z * 0.65 - x * 0.22).sin()
            + 0.21 * (x * 1.83 - z * 0.74).cos()
            + 0.87 * forms.noise(x * 0.28, z * 0.23);
        [x, y + 4. * t * (1. - t) * (2.58 + folds), z]
    };
    let ring = |k: usize| {
        let t = k as f32 / 30.;
        (0..edge.len())
            .map(|i| {
                let p = point(i, t);
                let across = sub(
                    point((i + 1) % edge.len(), t),
                    point((i + edge.len() - 1) % edge.len(), t),
                );
                let inward = sub(point(i, (t + 0.017).min(1.)), point(i, (t - 0.017).max(0.)));
                (p, unit(cross(inward, across)))
            })
            .collect::<Vec<_>>()
    };
    let mut previous = ring(0);
    let mut forest = Rng(r.0.rotate_left(11));
    let mut planted: Vec<P> = vec![];
    for k in 1..30 {
        let current = ring(k);
        for (i, &a) in previous.iter().enumerate() {
            let j = (i + 1) % current.len();
            let (p, n) = current[i];
            let f = forms.noise(p[0] * 0.26, p[2] * 0.26);
            let pigment = MEADOW[((f + 1.) * 1.98) as usize];
            surface_cell(
                b,
                Mat::Meadow,
                pigment,
                [a, current[i], current[j], previous[j]],
            );
            if k <= 4 && i % 4 == 0 && r.unit() < 0.42 {
                let h = r.range(0.13, 0.41);
                trees::tuft(b, r, p, n, h);
            }
            if k <= 4 && i % 21 == 0 && r.unit() < 0.31 {
                let h = r.range(0.46, 1.02);
                trees::brush(b, r, p, h);
            }
            if k >= 17 || i % 13 != 0 || forest.unit() > 0.082 + 0.035 * f {
                continue;
            }
            if planted.iter().any(|&v| dot(sub(p, v), sub(p, v)) < 6.45) {
                continue;
            }
            let ht = forest.range(3.35, 8.35);
            let species = match (i + k) % 7 {
                0 => trees::Species::Oak,
                1 => trees::Species::Larch,
                2 | 3 => trees::Species::Pine,
                _ => trees::Species::Fir,
            };
            trees::plant(b, &mut forest, p, ht, species);
            planted.push(p);
        }
        previous = current;
    }
    for (i, &(p, _)) in previous.iter().enumerate() {
        b.tri(
            Mat::Meadow,
            0x645f33,
            p,
            crown,
            previous[(i + 1) % edge.len()].0,
        );
    }
}

pub(super) fn headland(
    b: &mut Batch,
    r: &mut Rng,
    road: &[Station],
    w: f32,
    barriers: &mut Vec<[f32; 4]>,
) {
    lawns(b, &mut Rng(r.0.rotate_left(9)), road, w, barriers);
    let edge = wall(b, r, road, w, barriers);
    summit(b, r, &edge);
    for (i, &s) in road.iter().enumerate() {
        let next = road[(i + 1) % road.len()];
        for _ in 0..5 {
            let station = s.between(next, r.unit());
            let side = if r.unit() < 0.61 { -1. } else { 1. };
            if side < 0. && station.p[0] < 4. && (3.8..13.4).contains(&station.p[2]) {
                continue;
            }
            let off = r.range(0.245, 0.451);
            if side < 0. && junction::clearance(station.at(-w - off, 0.)) < 0.42 {
                continue;
            }
            let soil = -0.017 - (off - 0.12) * 0.019 / 0.34;
            let p = station.at(side * (w + off), soil);
            let sz = r.range(0.054, 0.215);
            trees::tuft(b, r, p, UP, sz);
        }
    }
}

#[test]
fn weathering_preserves_the_toe_crown_and_road_clearance() {
    for seed in [0, 781, u32::MAX] {
        let formation = Formation::new(seed, 222.);
        let mut relief = 0_f32;
        for i in 0..96 {
            let a = TAU * i as f32 / 96.;
            let s = Station {
                p: mul(direction(a), 35.),
                right: direction(a + 0.064),
            };
            let cut = profile(s, 4., a, &formation);
            assert_eq!(cut.skin[0], cut.face[0]);
            assert_eq!(cut.skin[BEDS], cut.face[BEDS]);
            for (&p, &q) in cut.face.iter().zip(&cut.skin) {
                let lateral = dot(sub(q, s.p), s.right);
                assert!(lateral >= 4.2399 + recess(s));
                let depth = dot(sub(q, p), s.right);
                assert!(depth.abs() < 0.32);
                assert_eq!(q[1], p[1]);
                relief = relief.max(depth.abs());
            }
        }
        assert!(relief > 0.08);
    }
}
