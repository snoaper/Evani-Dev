//! The mill wheel track and its side paths. Roads and the two ends of the
//! crossing are survey anchors. The paths in the meadows wind with the seed.
use super::terrain::{Survey, market, mill, road};
use super::*;
use evani_world_engram::uplands::{ease, noise};
use std::f32::consts::PI;

type Knot = [f32; 2];
const BEND: &[Knot] = &[
    [0., 0.],
    [2.5, -4.],
    [12., -4.],
    [18., -3.1],
    [27., -5.],
    [36., -4.],
    [46., -4.],
    [56.5, -5.],
];
const DESCENT: &[Knot] = &[
    [55., -4.],
    [47., 4.],
    [41., 11.],
    [36., 20.],
    [30., 27.],
    [22., 32.],
    [9., 34.],
    [-5., 34.],
    [-13., 36.],
    [-16., 43.],
    [-16., 53.],
    [-14., 62.],
    [-12.6, 65.35],
    [-10.89, 66.],
    [-9.37, 66.],
];
const MARKET: &[Knot] = &[
    [9.37, 66.],
    [11.55, 66.],
    [17., 66.2],
    [24., 69.],
    [30.4, 72.1],
    [32.5, 73.],
    [33.38, 73.],
];
const ORCHARD: &[Knot] = &[
    [-13., 36.],
    [-20., 37.4],
    [-28., 42.],
    [-31., 50.],
    [-30., 56.],
    [-33., 64.],
    [-29., 72.],
    [-22., 74.8],
    [-17., 70.8],
    [-12.6, 65.35],
];
const QUARRY: &[Knot] = &[
    [22., 32.],
    [22.87, 38.39],
    [25.78, 44.47],
    [25.12, 49.94],
    [27.49, 53.35],
    [33.37, 53.8],
];
const UPPER: &[Knot] = &[[27.49, 53.35], [22., 56.1], [20.56, 61.57], [17., 66.2]];
const SUNKEN: &[Knot] = &[
    [17., 66.2],
    [18.19, 71.9],
    [21.5, 77.87],
    [26.5, 79.18],
    [30.15, 78.5],
    [33.33, 78.39],
];
const TRACK: &[u32] = &[0x8e7554, 0xa48a67, 0xb49971, 0xbca077];
const MARGIN: &[u32] = &[0x887453, 0x776442, 0x987f5b];

#[derive(Clone, Copy)]
struct Station {
    p: P,
    lateral: P,
    width: f32,
}

struct Lane {
    line: Vec<Station>,
    bounds: [f32; 4],
    chords: Vec<[f32; 5]>,
    main: bool,
    end_on_stone: bool,
}
impl Lane {
    fn new(nodes: &[Knot], index: usize, r: &mut Rng) -> Self {
        let axis = |k: usize| [nodes[k][0], 0., nodes[k][1]];
        let mut knots = Vec::new();
        let phase = r.range(-50., 50.);
        let main = index < 3;
        let width = match index {
            0 => 0.79,
            1 => 0.924,
            2 => 1.104,
            _ => 0.593,
        };
        for i in 0..nodes.len() - 1 {
            let a = axis(i);
            let d = axis(i + 1);
            let length = dot(sub(d, a), sub(d, a)).sqrt();
            let start = mul(unit(sub(d, axis(i.saturating_sub(1)))), length);
            let end = mul(unit(sub(axis((i + 2).min(nodes.len() - 1)), a)), length);
            let steps = (length / 0.151).ceil() as usize;
            let drift = if main { 0.224 } else { 0.649 };
            let bend = if index == 0 || a[2] < 16. || length < 3. {
                0.
            } else {
                r.range(-drift, drift)
            };
            let side = unit(cross(UP, sub(d, a)));
            for j in 0..steps {
                let u = j as f32 / steps as f32;
                if index == 0 || a[2] < 16. {
                    knots.push(lerp(a, d, u));
                    continue;
                }
                let basis = lerp(a, d, u * u * (3. - 2. * u));
                let tangent = mul(sub(mul(start, 1. - u), mul(end, u)), u * (1. - u));
                knots.push(add(
                    add(basis, tangent),
                    mul(side, bend * (PI * u).sin().powi(2)),
                ));
            }
        }
        knots.push(axis(nodes.len() - 1));
        let mut bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        let mut line = Vec::with_capacity(knots.len());
        for (i, &p) in knots.iter().enumerate() {
            let prev = knots[i.saturating_sub(1)];
            let next = knots[(i + 1).min(knots.len() - 1)];
            let lateral = unit(cross(UP, sub(next, prev)));
            let [x, _, z] = p;
            let wide = if z <= 16. || x >= 36. {
                0.792 / 1.11
            } else {
                width
                    * (1.
                        + 0.117 * noise(x * 0.334, z * 0.451 + phase)
                        + 0.055 * noise(x * 1.14, z * 1.26))
            };
            line.push(Station {
                p,
                lateral,
                width: wide,
            });
            bounds = [
                bounds[0].min(x),
                bounds[1].min(z),
                bounds[2].max(x),
                bounds[3].max(z),
            ];
        }
        let mut chords = Vec::new();
        for j in (0..knots.len() - 1).step_by(6) {
            let p = knots[j];
            let u = sub(knots[(j + 6).min(knots.len() - 1)], p);
            chords.push([p[0], p[2], u[0], u[2], dot(u, u).max(0.0001).recip()]);
        }
        Self {
            line,
            bounds,
            chords,
            main,
            end_on_stone: matches!(index, 2 | 4 | 6),
        }
    }
    fn distance_squared(&self, x: f32, z: f32) -> f32 {
        let [l, a, h, d] = self.bounds;
        if x < l - 6. || x > h + 6. || z < a - 6. || z > d + 6. {
            return 100.;
        }
        let mut best = 100.;
        for &[x0, z0, u, v, inv] in &self.chords {
            let dx = x - x0;
            let dz = z - z0;
            let t = ((dx * u + dz * v) * inv).clamp(0., 1.);
            let a = dx - u * t;
            let b = dz - v * t;
            let square = a * a + b * b;
            if square < best {
                best = square;
            }
        }
        best
    }
    fn point(&self, land: &Survey, index: usize, edge: f32) -> P {
        let Station { p, lateral, width } = self.line[index];
        let [x, _, z] = add(p, mul(lateral, width * edge));
        land.at(x, z)
    }
}
pub(super) struct Routes(Vec<Lane>);
impl Routes {
    pub fn new(seed: u32) -> Self {
        let mut r = stream(seed, 7);
        Self(
            [BEND, DESCENT, MARKET, ORCHARD, QUARRY, UPPER, SUNKEN]
                .into_iter()
                .enumerate()
                .map(|(i, k)| Lane::new(k, i, &mut r))
                .collect(),
        )
    }
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        self.0
            .iter()
            .fold(100f32, |d, l| d.min(l.distance_squared(x, z)))
            .sqrt()
    }
    pub(super) fn edge(&self, x: f32, z: f32) -> f32 {
        self.0
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 0 || x >= 35.0)
            .map(|(_, lane)| {
                lane.distance_squared(x, z).sqrt() - if lane.main { 0.862 } else { 0.54 }
            })
            .fold(4., f32::min)
    }
    fn meeting(&self, id: usize, x: f32, z: f32) -> bool {
        self.0
            .iter()
            .enumerate()
            .any(|(i, l)| i != id && l.distance_squared(x, z) < 2.79)
    }
}

fn tread(b: &mut Batch, r: &mut Rng, land: &Survey, lane: &Lane) {
    let cross_section = [
        -1.11, -0.974, -0.771, -0.538, -0.338, 0., 0.338, 0.538, 0.771, 0.974, 1.11,
    ];
    let mut previous = None;
    for (i, station) in lane.line.iter().enumerate() {
        let mut now = [[0.; 3]; 11];
        for (k, &side) in cross_section.iter().enumerate() {
            let irregular = if (k == 0 || k == 10) && station.p[2] > 16. && station.p[0] < 36. {
                r.range(-0.089, 0.094)
            } else {
                0.
            };
            let [x, y, z] = lane.point(land, i, side + irregular);
            let profile = match k {
                0 | 10 => -0.013,
                1 | 9 => 0.009,
                3 | 7 => 0.008,
                5 => 0.024,
                _ => 0.015,
            };
            let mut h = y + profile + r.range(-0.0038, 0.0038);
            if road(x, z, 0.) {
                // Both paths meet the established bank at wheel-track level.
                h = y + 0.033 + 0.058 * ease(36., 37., x) * ease(40., 31., z);
            }
            if lane.end_on_stone {
                let ramp = ease(31.52, 33.19, x);
                h = h * (1. - ramp) + (0.003 + profile * 0.123) * ramp;
            }
            now[k] = [x, h, z];
        }
        if let Some(last) = previous {
            let last: [P; 11] = last;
            for k in 0..10 {
                let p = station.p;
                let colour = if k == 0 || k == 9 {
                    r.pick(MARGIN)
                } else {
                    let n = noise(p[0] * 2.19 + k as f32 * 0.39, p[2] * 1.61);
                    let light = if k == 2 || k == 7 { 1.96 } else { 1.24 };
                    TRACK[(light + n * 0.892 + r.range(-0.24, 0.41)).clamp(0., 3.99) as usize]
                };
                // The spatial shader paints lanes on the actual terrain.
                // Only the raised ramp into the stone square needs a second mesh.
                if !cfg!(feature = "surface") || (lane.end_on_stone && p[0] >= 31.52) {
                    b.quad(Mat::Rock, colour, last[k], now[k], now[k + 1], last[k + 1]);
                }
            }
        }
        previous = Some(now);
    }
}

fn edging(
    b: &mut Batch,
    r: &mut Rng,
    land: &Survey,
    routes: &Routes,
    id: usize,
    contacts: &mut Vec<P>,
) {
    let lane = &routes.0[id];
    let n = lane.line.len();
    for i in 0..n {
        let [x, _, z] = lane.line[i].p;
        if z < 16. || road(x, z, 0.42) || market(x, z, 0.62) || mill(x, z, 0.59) {
            continue;
        }
        for s in [-1., 1.] {
            let p = lane.point(land, i, s * r.range(0.81, 1.19));
            if r.unit() < 0.294 && !routes.meeting(id, p[0], p[2]) {
                let size = r.range(0.052, 0.154);
                let col = r.pick(stone::LIME);
                let yaw =
                    lane.line[i].lateral[0].atan2(lane.line[i].lateral[2]) + r.range(-0.29, 0.34);
                let depth = size * r.range(0.466, 0.819);
                stone::limestone(b, r, p, [size, 0.46 * size, depth], yaw, col);
            }
            for _ in 0..3 {
                let p = lane.point(land, i, s * r.range(0.32, 1.427));
                let size = r.range(0.011, 0.063);
                stone::grit(b, r, add(p, [0., 0.009, 0.]), size);
            }
        }
    }
    if id == 0 {
        return;
    }
    let mut i = 9;
    let mut side = if r.unit() > 0.5 { 1. } else { -1. };
    while i < n {
        let span = r.range(22., 67.) as usize;
        let mut line = Vec::new();
        for j in i..(i + span).min(n) {
            let f = lane.line[j];
            let gap = if lane.main { 1.59 } else { 1.325 };
            let p = add(
                f.p,
                mul(f.lateral, side * (gap + 0.06 * (j as f32 * 0.097).sin())),
            );
            let [x, _, z] = p;
            if road(x, z, 0.67)
                || market(x, z, 1.42)
                || mill(x, z, 1.11)
                || z < 17.
                || routes.meeting(id, x, z)
                || routes.distance(x, z) < 1.238
            {
                break;
            }
            line.push(land.at(x, z));
        }
        if line.len() > 13 {
            if r.unit() < 0.314 {
                stone::rails(b, r, &line, contacts);
            } else {
                stone::wall(b, r, land, &line, contacts);
            }
            i += line.len() + r.range(13., 48.) as usize;
            side = -side;
        } else {
            i += 10;
        }
    }
}

pub(super) fn lanes(b: &mut Batch, land: &Survey, routes: &Routes, contacts: &mut Vec<P>) {
    for (i, lane) in routes.0.iter().enumerate() {
        let mut r = stream(land.seed, 77 + i as u32);
        tread(b, &mut r, land, lane);
        edging(b, &mut r, land, routes, i, contacts);
    }
    let mut r = stream(land.seed, 98);
    for (x, z, theta) in [
        (-14.18, 38.82, -0.277),
        (-15.27, 65.137, 1.24),
        (20.19, 69.26, -0.197),
        (24.41, 32.83, 1.741),
        (30.19, 51.984, 0.267),
    ] {
        if routes.distance(x, z) > 1.111 {
            stone::guide(b, &mut r, land.at(x, z), theta, contacts);
        }
    }
}
