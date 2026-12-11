// evani-block mod: feature = "trees-birch-trees"
//! Five silver birches in Gothic Hand-Drawn. The trunk paths set the grove's
//! silhouette, while a seeded hierarchy draws the boughs, twigs and leaves.
//! Lenticels, torn paper edges and the folded leaves are part of the mesh.

use evani_core::rng::Pcg32;
use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, Values, shapes};
use std::f32::consts::TAU;

type Point = [f32; 3];
const UP: Point = [0.0, 1.0, 0.0];
pub(crate) const STYLE: &str = "WK16";

pub(crate) struct Birch(pub FnAsset);

impl ProcAsset for Birch {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::style::REALISM, STYLE]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == STYLE {
            grove(values.f("height"), values.f("lean"), values.density(), seed)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

fn add(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

fn scale(a: Point, k: f32) -> Point {
    a.map(|v| v * k)
}

fn mix(a: Point, b: Point, t: f32) -> Point {
    add(a, scale(sub(b, a), t))
}

fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn heading(angle: f32) -> Point {
    [angle.cos(), 0.0, angle.sin()]
}

#[derive(Clone, Copy)]
struct Tree {
    foot: Point,
    height: f32,
    radius: f32,
    lean: f32,
    sway: f32,
    phase: f32,
}

// Coordinates relative to the tallest tree. The sapling behind the opening
// has a small crown, and the two outside trees lean away from the group.
const TREES: [Tree; 5] = [
    Tree { foot: [-0.29, 0.0, 0.13], height: 0.68, radius: 0.021, lean: -0.105, sway: 0.045, phase: 2.0 },
    Tree { foot: [-0.18, 0.0, -0.11], height: 0.87, radius: 0.022, lean: 0.012, sway: -0.043, phase: 0.2 },
    Tree { foot: [-0.05, 0.0, -0.18], height: 0.51, radius: 0.013, lean: 0.032, sway: -0.022, phase: 3.6 },
    Tree { foot: [0.10, 0.0, 0.14], height: 1.0, radius: 0.037, lean: 0.113, sway: -0.032, phase: 0.8 },
    Tree { foot: [0.31, 0.0, -0.045], height: 0.73, radius: 0.021, lean: 0.137, sway: 0.032, phase: -0.9 },
];

impl Tree {
    fn stem(self, t: f32, bend: f32) -> Point {
        add(self.foot, [
            bend * (self.lean * t + self.sway * (TAU * t).sin() * t.sqrt()),
            t * self.height,
            0.035 * t * (self.phase + 5.0 * t).sin(),
        ])
    }

    fn trunk_radius(self, t: f32) -> f32 {
        self.radius * (0.008 + 0.90 * (1.0 - t).powf(1.12) + 0.95 * (-34.0 * t).exp())
    }
}

const INK: usize = 0;
const WOOD: usize = 1;
const ROOT: usize = 2;
const PAPER: usize = 3;
const PEEL: usize = 4;
const SHADE_LEAF: usize = 5;
const LEAF: usize = 6;
const PALE_LEAF: usize = 7;
const VEIN: usize = 8;
const SOIL: usize = 9;
const STONE: usize = 10;

const PALETTE: [[f32; 3]; 11] = [
    [0.024, 0.025, 0.034], // ink flecks, knotholes and the finest twigs
    [0.063, 0.067, 0.080], // charcoal boughs
    [0.090, 0.093, 0.108], // rough root ridges
    [0.64, 0.66, 0.71],    // cold silver bark
    [0.81, 0.82, 0.86],    // raised edges catching the light
    [0.32, 0.34, 0.39],    // foliage in shade
    [0.67, 0.69, 0.75],    // silver leaf face
    [0.89, 0.91, 0.95],    // pale outer sprays
    [0.22, 0.23, 0.27],    // spine on a silver leaf
    [0.091, 0.095, 0.11],  // ground under roots
    [0.23, 0.24, 0.28],    // broken slate
];

fn grove(height: f32, lean: f32, density: f32, seed: u64) -> Output {
    let mut rng = Pcg32::seeded(seed);
    let mut meshes: [MeshBuilder; PALETTE.len()] = std::array::from_fn(|_| MeshBuilder::new());
    let bend = 0.86 + lean * 0.35;
    for (i, tree) in TREES.into_iter().enumerate() {
        let mut tree_rng = rng.fork(i as u64);
        bark(&mut meshes, tree, bend, density, &mut tree_rng);
        crown(&mut meshes, tree, bend, density, &mut tree_rng);
        roots(&mut meshes, tree, &mut tree_rng);
    }
    floor_cover(&mut meshes, &mut rng);
    Output::Parts(meshes.into_iter().zip(PALETTE).filter_map(|(b, color)| {
        let mut mesh = b.finish();
        if mesh.indices.is_empty() {
            return None;
        }
        for v in &mut mesh.vertices {
            v[0] *= height;
            v[1] = v[1].max(0.0) * height;
            v[2] *= height;
        }
        Some(Part::new(mesh, color).material("stone"))
    }).collect())
}

fn vertex([x, y, z, nx, ny, nz]: [f32; 6]) -> (Point, Point) {
    ([x, y, z], [nx, ny, nz])
}

/// Interpolate along the *facets* of the trunk so every ink mark follows
/// the same surface as the tube, including its bends and flared foot.
fn bark_point(tube: &Mesh, rings: usize, sides: usize, t: f32, angle: f32, lift: f32) -> (Point, Point) {
    let y = t.clamp(0.0, 1.0) * rings as f32;
    let x = angle.rem_euclid(TAU) / TAU * sides as f32;
    let row = y.floor() as usize;
    let col = (x.floor() as usize).min(sides - 1);
    let at = |r: usize, c: usize| vertex(tube.vertices[r * (sides + 1) + c]);
    let (a, na) = at(row, col);
    let (b, nb) = at(row, col + 1);
    let (c, nc) = at((row + 1).min(rings), col);
    let (d, nd) = at((row + 1).min(rings), col + 1);
    let n = normalize(mix(mix(na, nb, x.fract()), mix(nc, nd, x.fract()), y.fract()));
    let p = mix(mix(a, b, x.fract()), mix(c, d, x.fract()), y.fract());
    (add(p, scale(n, lift)), n)
}

fn bark(meshes: &mut [MeshBuilder], tree: Tree, bend: f32, density: f32, rng: &mut Pcg32) {
    let rings = 34;
    let sides = 18;
    let path: Vec<_> = (0..=rings).map(|i| tree.stem(i as f32 / rings as f32, bend)).collect();
    let tube = shapes::tube(&path, |t| tree.trunk_radius(t), sides as u32);
    let seam_seed = rng.next_u32();
    for (face, tri) in tube.indices.as_chunks::<3>().0.iter().enumerate() {
        let [a, b, c] = tri.map(|i| i as usize);
        let ring = a.min(b).min(c) / (sides + 1);
        let side = a.min(b).min(c) % (sides + 1);
        // Ragged transition up from the dark buttress bark and down from
        // the charcoal tips. Stagger the seam round each individual tree.
        let low = 2 + (3.0 * shapes::rnd(seam_seed, side as u32, 3)) as usize;
        let tone = if ring < low || (ring == low && face % 2 == 0) || ring > rings {
            ROOT
        } else if ring > 26 + side % 3 {
            WOOD
        } else {
            PAPER
        };
        let ids = [a, b, c].map(|i| {
            let (p, n) = vertex(tube.vertices[i]);
            meshes[tone].vertex(p, n)
        });
        meshes[tone].tri(ids[0], ids[1], ids[2]);
    }
    let marks = (104.0 * density.clamp(0.40, 1.0)) as usize;
    for i in 0..marks {
        let angle = rng.range_f32(0.0, TAU);
        let t = rng.range_f32(0.024, 0.80);
        let fissure = i % 8 == 0;
        let peel = i % 9 == 0 && t > 0.10;
        let span = rng.range_f32(0.12, if peel { 1.65 } else { 0.92 });
        let max_width = if peel { 0.019 } else if fissure { 0.035 } else { 0.006 };
        let width = rng.range_f32(0.0015, max_width);
        let base = tree.radius * 0.09;
        let paint = if peel { PEEL } else if t < 0.13 { WOOD } else { INK };
        let strip = &mut meshes[paint];
        let mut prev: Option<[u32; 2]> = None;
        for j in 0..=6 {
            let f = j as f32 / 6.0;
            let feather = (0.12 + 0.88 * (std::f32::consts::PI * f).sin()).max(0.05);
            let a = angle + (f - 0.5) * span;
            let edge = t + (f - 0.5) * width * 0.8;
            let rag = width * feather * rng.range_f32(0.35, 1.0);
            let curl = if peel { 0.008 * feather * rng.range_f32(0.5, 1.4) } else { 0.0 };
            let (top, nt) = bark_point(&tube, rings, sides, edge + rag * 0.35, a, base);
            let (bottom, nb) = bark_point(&tube, rings, sides, edge - rag, a, base + curl);
            let pair = [strip.vertex(top, nt), strip.vertex(bottom, nb)];
            if let Some([l, r]) = prev {
                strip.quad(l, r, pair[1], pair[0]);
            }
            prev = Some(pair);
        }
    }
}

fn tapered(mesh: &mut MeshBuilder, path: &[Point], radius: f32, sides: u32) {
    let tube = shapes::tube(path, |t| radius * (0.04 + 0.96 * (1.0 - t).powf(1.22)), sides);
    geo::merge(&mut mesh.mesh, &tube);
}

/// Ease the elbows of a bough while keeping its start and tip in place.
fn eased<const N: usize>(path: [Point; N]) -> Vec<Point> {
    let mut points = Vec::with_capacity(N * 2 - 2);
    points.push(path[0]);
    for [before, center, after] in path.windows(3).map(|p| [p[0], p[1], p[2]]) {
        points.push(mix(center, before, 0.12));
        points.push(mix(center, after, 0.12));
    }
    points.push(path[N - 1]);
    points
}

fn roots(meshes: &mut [MeshBuilder], tree: Tree, rng: &mut Pcg32) {
    for i in 0..8 {
        let dir = heading(tree.phase + i as f32 * TAU / 8.0 + rng.range_f32(-0.2, 0.2));
        let length = tree.radius * rng.range_f32(2.6, 6.1);
        let tip = add(tree.foot, scale(dir, length));
        let stem = add(tree.foot, [0.0, tree.radius * rng.range_f32(1.5, 2.9), 0.0]);
        let shoulder = add(tree.foot, add(scale(dir, length * 0.34), [0.0, tree.radius * 0.6, 0.0]));
        let heel = add(tree.foot, add(scale(dir, length * 0.65), [0.0, tree.radius * 0.21, 0.0]));
        tapered(&mut meshes[ROOT], &[stem, shoulder, heel, tip], tree.radius * rng.range_f32(0.30, 0.57), 8);
        let fork = add(heel, scale(heading(tree.phase + (i as f32 + 0.8) * TAU / 8.0), length * 0.40));
        tapered(&mut meshes[WOOD], &[shoulder, heel, fork], tree.radius * 0.23, 5);
    }
}

fn crown(meshes: &mut [MeshBuilder], tree: Tree, bend: f32, density: f32, rng: &mut Pcg32) {
    let h = tree.height;
    let boughs = if h > 0.8 { 13 } else { 10 };
    for i in 0..boughs {
        let t = 0.43 + 0.52 * i as f32 / (boughs - 1) as f32 + rng.range_f32(-0.018, 0.018);
        let angle = tree.phase + i as f32 * 2.40 + rng.range_f32(-0.27, 0.27);
        let dir = heading(angle);
        let start = tree.stem(t, bend);
        let reach = h * (0.32 - 0.22 * ((t - 0.58) * 2.05).abs()) * rng.range_f32(0.72, 1.16);
        let rise = h * (0.23 - 0.165 * ((t - 0.43) / 0.52)) * rng.range_f32(0.75, 1.18);
        let p1 = add(start, add(scale(dir, reach * 0.23), scale(UP, rise * 0.34)));
        let p2 = add(start, add(scale(heading(angle + 0.17), reach * 0.56), scale(UP, rise * 0.70)));
        let p3 = add(start, add(scale(heading(angle + 0.07), reach * 0.83), scale(UP, rise * 0.9)));
        let end = add(start, add(scale(heading(angle - 0.10), reach), scale(UP, rise)));
        tapered(&mut meshes[WOOD], &eased([start, p1, p2, p3, end]), tree.trunk_radius(t) * 0.60, 8);
        for (j, base) in [mix(p1, p2, 0.44), p2, mix(p2, p3, 0.66), end].into_iter().enumerate() {
            let side = [-1.0, 1.0, -1.0, 1.0][j];
            let twig_angle = angle + side * rng.range_f32(0.62, 1.25);
            let len = h * (0.13 - j as f32 * 0.014) * rng.range_f32(0.63, 1.20);
            let twig_end = add(base, add(scale(heading(twig_angle), len), scale(UP, len * rng.range_f32(0.35, 0.9))));
            let knuckle = add(mix(base, twig_end, 0.59), scale(UP, len * 0.15));
            tapered(&mut meshes[WOOD], &eased([base, knuckle, twig_end]), h * (0.0033 - j as f32 * 0.00048), 5);
            spray(meshes, knuckle, twig_angle - 0.48 * side, len * 0.66, h, density, rng);
            spray(meshes, twig_end, twig_angle + 0.32 * side, len * 0.59, h, density * 0.8, rng);
        }
    }
    for i in 0..5 {
        let angle = i as f32 * 2.4 + tree.phase;
        spray(meshes, tree.stem(0.91 + 0.014 * i as f32, bend), angle, h * 0.086, h, density, rng);
    }
}

fn spray(meshes: &mut [MeshBuilder], start: Point, angle: f32, length: f32, h: f32, density: f32, rng: &mut Pcg32) {
    let dir = heading(angle);
    let middle = add(start, add(scale(dir, length * 0.50), scale(UP, length * 0.22)));
    let end = add(start, add(scale(dir, length), scale(UP, -length * 0.36)));
    tapered(&mut meshes[INK], &eased([start, middle, end]), h * 0.0014, 3);
    let leaves = (5.0 * density.clamp(0.46, 1.0)).round() as usize;
    for i in 0..leaves {
        let t = (i as f32 + rng.range_f32(0.45, 0.95)) / leaves as f32;
        let at = if t < 0.5 { mix(start, middle, t * 2.0) } else { mix(middle, end, t * 2.0 - 1.0) };
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let bearing = angle + side * rng.range_f32(0.52, 1.72);
        let direction = normalize(add(heading(bearing), scale(UP, rng.range_f32(-1.35, 0.17))));
        let width = rng.range_f32(0.28, 0.44);
        let len = rng.range_f32(0.019, 0.038) * h.powf(0.6);
        let paint = [SHADE_LEAF, LEAF, PALE_LEAF, LEAF, PALE_LEAF][rng.below(5) as usize];
        leaf(meshes, at, direction, len, width, paint, rng.range_f32(-0.95, 0.95));
    }
}

fn leaf(meshes: &mut [MeshBuilder], at: Point, direction: Point, length: f32, width: f32, paint: usize, roll: f32) {
    let side = normalize(cross(direction, UP));
    let flat = normalize(cross(side, direction));
    let across = add(scale(side, roll.cos()), scale(flat, roll.sin()));
    let normal = cross(across, direction);
    let point = |t: f32, w: f32, lift: f32| {
        add(at, scale(add(add(scale(direction, t), scale(across, w * width)), scale(normal, lift)), length))
    };
    // Broad lower shoulders, toothed margins and an extended tip.
    const HALF: [(f32, f32); 4] = [(0.24, 0.75), (0.38, 1.0), (0.46, 0.68), (0.61, 0.75)];
    let mid = point(0.45, 0.0, 0.09);
    for (sign, color) in [(-1.0, paint), (1.0, if paint == PALE_LEAF { LEAF } else { paint })] {
        let n = normalize(add(normal, scale(across, sign * 0.28)));
        for facing in [1.0, -1.0] {
            let b = &mut meshes[color];
            let n = scale(n, facing);
            let center = b.vertex(mid, n);
            let mut last = b.vertex(at, n);
            for (t, w) in HALF.into_iter().chain([(1.0, 0.0)]) {
                let edge = b.vertex(point(t, sign * w, -(t * t) * 0.12), n);
                if sign * facing > 0.0 { b.tri(center, last, edge); } else { b.tri(center, edge, last); }
                last = edge;
            }
        }
    }
    // An engraved midrib lying just proud of the fold.
    let b = &mut meshes[VEIN];
    let a = b.vertex(point(0.09, 0.0, 0.024), normal);
    let l = b.vertex(point(0.45, -0.045, 0.101), normal);
    let r = b.vertex(point(0.45, 0.045, 0.101), normal);
    let tip = b.vertex(point(0.84, 0.0, -0.040), normal);
    b.tri(a, r, l);
    b.tri(l, r, tip);
}

fn floor_cover(meshes: &mut [MeshBuilder], rng: &mut Pcg32) {
    // Five overlapping ragged patches of low litter, broken into bare
    // spaces by the roots, pebbles and a few small plants.
    for (i, tree) in TREES.into_iter().enumerate() {
        let r = tree.radius * 7.2;
        let b = &mut meshes[SOIL];
        let c = b.vertex(add(tree.foot, [0.0, 0.013 + 0.001 * i as f32, 0.0]), UP);
        let mut rim = [0; 28];
        for (j, v) in rim.iter_mut().enumerate() {
            let offset = scale(heading(j as f32 * TAU / 28.0), r * rng.range_f32(0.66, 1.16));
            *v = b.vertex(add(tree.foot, [offset[0], 0.0007 + i as f32 * 0.0003, offset[2] * 0.72]), UP);
        }
        for j in 0..rim.len() {
            b.tri(c, rim[(j + 1) % rim.len()], rim[j]);
        }
        for j in 0..42 {
            let angle = rng.range_f32(0.0, TAU);
            let d = r * rng.range_f32(0.36, 1.07);
            let at = add(tree.foot, [d * angle.cos(), 0.005, d * angle.sin() * 0.74]);
            if j < 11 {
                let w = rng.range_f32(0.009, if j < 3 { 0.076 } else { 0.042 });
                let rock = shapes::rock([w, w * rng.range_f32(0.35, 0.63), w * 0.78], rng.next_u32(), 0.63, true);
                let paint = if j % 3 == 0 { ROOT } else { STONE };
                geo::merge(&mut meshes[paint].mesh, &shapes::place(&rock, 1.0, angle, 0.0, at));
            } else {
                for k in 0..3 {
                    let bearing = angle + k as f32 * 1.9;
                    let dir = normalize(add(heading(bearing), scale(UP, rng.range_f32(0.60, 2.1))));
                    let size = rng.range_f32(0.012, 0.040);
                    if j % 5 == 0 {
                        leaf(meshes, at, dir, size, 0.32, LEAF, 0.6);
                    } else {
                        grass(&mut meshes[SHADE_LEAF], at, dir, size);
                    }
                }
            }
        }
    }
}

fn grass(b: &mut MeshBuilder, at: Point, dir: Point, size: f32) {
    let side = normalize(cross(dir, UP));
    let n = cross(side, dir);
    let shoulder = add(at, scale(dir, size * 0.54));
    let tip = add(at, add(scale(dir, size), scale(UP, -size * 0.28)));
    let corners = [
        at,
        add(shoulder, scale(side, size * 0.054)),
        tip,
        add(shoulder, scale(side, -size * 0.054)),
    ];
    let [a, l, t, r] = corners.map(|p| b.vertex(p, n));
    b.quad(a, l, t, r);
    let [a, l, t, r] = corners.map(|p| b.vertex(p, scale(n, -1.0)));
    b.quad(a, r, t, l);
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::params::ParamRegistry;

    #[test]
    fn gothic_birches_are_style_specific_deterministic_and_under_budget() {
        const KEY: &str = "trees-birch-trees";
        let lib = crate::registry();
        let reg = ParamRegistry::new();
        let gothic = lib.generate(&reg, KEY, STYLE).unwrap();
        let realism = lib.generate(&reg, KEY, "WK24").unwrap();
        assert_eq!(gothic.style, STYLE);
        assert_eq!(gothic.output, lib.generate(&reg, KEY, STYLE).unwrap().output);
        assert!(gothic.output.triangles() < 100_000);
        assert!(gothic.output.triangles() > realism.output.triangles());
        let (min, max) = gothic.output.bounds().unwrap();
        assert_eq!(min[1], 0.0);
        assert!(max[1] > 8.0 && max[1] < 11.0);
    }
}
