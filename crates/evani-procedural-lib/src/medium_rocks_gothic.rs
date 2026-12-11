//! Fractured blue slate, painted in directional ink and cool grey wash.

use evani_procedural::geo::{self, MeshBuilder, normalize};
use evani_procedural::surface::{self, presets};
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, Values, shapes};

pub const STYLE: &str = "WK16";

pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::REALISM, STYLE]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == STYLE {
            FnAsset { make, ..self.0 }.generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

type V3 = [f32; 3];
type Plane = (V3, f32);

const INK: V3 = [0.012, 0.015, 0.023];
const HATCH: V3 = [0.049, 0.059, 0.083];
const SLATE: [V3; 5] = [
    [0.040, 0.047, 0.062],
    [0.066, 0.077, 0.101],
    [0.105, 0.119, 0.151],
    [0.145, 0.163, 0.202],
    [0.205, 0.224, 0.270],
];

struct Rock {
    // Positions, half widths and heights are relative to the typical rock length.
    at: [f32; 2],
    half: [f32; 2],
    height: f32,
    dip: V3,
    seams: &'static [f32],
}

const ROCKS: [Rock; 13] = [
    Rock {
        at: [-0.56, -0.22],
        half: [0.98, 0.62],
        height: 1.65,
        dip: [-0.55, 1.0, 0.49],
        seams: &[-0.64, -0.03],
    },
    Rock {
        at: [0.86, 0.02],
        half: [0.53, 0.55],
        height: 0.90,
        dip: [-0.27, 1.0, 0.44],
        seams: &[0.02],
    },
    Rock {
        at: [-0.24, 0.86],
        half: [0.66, 0.49],
        height: 0.48,
        dip: [-0.22, 1.0, 0.51],
        seams: &[-0.03],
    },
    Rock {
        at: [0.58, -0.59],
        half: [0.45, 0.36],
        height: 0.93,
        dip: [-0.36, 1.0, 0.38],
        seams: &[],
    },
    Rock {
        at: [-1.23, 0.69],
        half: [0.36, 0.29],
        height: 0.28,
        dip: [-0.48, 1.0, 0.35],
        seams: &[],
    },
    Rock {
        at: [0.58, 1.02],
        half: [0.47, 0.33],
        height: 0.25,
        dip: [-0.45, 1.0, 0.43],
        seams: &[],
    },
    Rock {
        at: [1.32, 0.53],
        half: [0.31, 0.23],
        height: 0.23,
        dip: [-0.22, 1.0, 0.45],
        seams: &[],
    },
    Rock {
        at: [-1.54, 0.34],
        half: [0.24, 0.25],
        height: 0.24,
        dip: [-0.28, 1.0, 0.32],
        seams: &[],
    },
    Rock {
        at: [1.48, -0.17],
        half: [0.27, 0.23],
        height: 0.33,
        dip: [-0.32, 1.0, 0.38],
        seams: &[],
    },
    Rock {
        at: [-0.91, 1.02],
        half: [0.13, 0.12],
        height: 0.12,
        dip: [-0.35, 1.0, 0.55],
        seams: &[],
    },
    Rock {
        at: [0.15, 1.36],
        half: [0.15, 0.12],
        height: 0.11,
        dip: [-0.25, 1.0, 0.48],
        seams: &[],
    },
    Rock {
        at: [1.11, 0.89],
        half: [0.16, 0.13],
        height: 0.14,
        dip: [-0.40, 1.0, 0.20],
        seams: &[],
    },
    Rock {
        at: [-1.62, 0.62],
        half: [0.10, 0.13],
        height: 0.09,
        dip: [-0.22, 1.0, 0.35],
        seams: &[],
    },
];

fn add(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn scale(v: V3, x: f32) -> V3 {
    v.map(|c| c * x)
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(v: V3) -> f32 {
    dot(v, v).sqrt()
}

fn rock_planes(rock: &Rock, roughness: f32, seed: u32) -> Vec<Plane> {
    let [x, z] = rock.half;
    let h = rock.height;
    let nick = shapes::range(seed, 0, 0, 0.76, 1.07) - 0.13 * roughness;
    vec![
        ([0.0, -1.0, 0.0], 0.0),
        (rock.dip, h),
        ([-1.0, 0.39, 0.05], x * 1.03),
        ([1.0, -0.18, 0.04], x),
        ([0.14, 0.21, 1.0], z),
        ([-0.12, 0.09, -1.0], z),
        ([-0.77, -0.28, 0.74], 0.67 * (x + z)),
        ([0.85, 0.15, 0.61], 0.67 * (x + z) * nick),
        ([-0.82, 0.18, -0.69], 0.64 * (x + z)),
        ([0.62, 0.34, -0.58], (0.50 * (x + z) + h * 0.25) * nick),
        ([-0.16, 0.81, 0.98], h * 0.79 + z * 0.57),
        ([0.33, 0.67, -0.74], h * 0.68 + z * 0.55),
        ([0.62, -0.57, 0.52], (0.57 * x + 0.44 * z) * nick),
    ]
}

/// Intersections of three boundary planes give the vertices of each solid seam piece.
fn corners(planes: &[Plane]) -> Vec<V3> {
    const EPS: f32 = 0.00002;
    let mut points = Vec::<V3>::new();
    for (i, &(a, da)) in planes.iter().enumerate() {
        for (j, &(b, db)) in planes.iter().enumerate().skip(i + 1) {
            for &(c, dc) in &planes[j + 1..] {
                let bc = cross(b, c);
                let det = dot(a, bc);
                if det.abs() < EPS {
                    continue;
                }
                let p = scale(
                    add(
                        scale(bc, da),
                        add(scale(cross(c, a), db), scale(cross(a, b), dc)),
                    ),
                    det.recip(),
                );
                if planes.iter().all(|&(n, d)| dot(n, p) <= d + EPS)
                    && points.iter().all(|&q| length(sub(q, p)) > EPS)
                {
                    points.push(p);
                }
            }
        }
    }
    points
}

fn face_points(points: &[V3], (n, d): Plane) -> Vec<V3> {
    let mut face: Vec<_> = points
        .iter()
        .copied()
        .filter(|&p| (dot(p, n) - d).abs() < 0.00004)
        .collect();
    if face.len() >= 3 {
        let centre = scale(
            face.iter().copied().fold([0.0; 3], add),
            (face.len() as f32).recip(),
        );
        let u = normalize(sub(face[0], centre));
        let v = cross(normalize(n), u);
        let angle = |p| {
            let q = sub(p, centre);
            dot(v, q).atan2(dot(u, q))
        };
        face.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
    }
    face
}

/// Chip selected exposed arrises. Tilting the cut along its edge makes one
/// end deeper and leaves the other end sharp.
fn chip_arrises(planes: &[Plane], points: &[V3], wear: f32, seed: u32) -> Vec<Plane> {
    let mut chipped = planes.to_vec();
    if wear <= 0.01 {
        return chipped;
    }
    let on = |p, (n, d): Plane| (dot(p, n) - d).abs() < 0.00004;
    for (i, &a) in planes.iter().enumerate().skip(1) {
        for (j, &b) in planes.iter().enumerate().skip(i + 1) {
            let edge_key = (i * planes.len() + j) as u32;
            if shapes::rnd(seed, edge_key, 0) > 0.48 {
                continue;
            }
            let mut end = points.iter().copied().filter(|&p| on(p, a) && on(p, b));
            let (Some(first), Some(last)) = (end.next(), end.next()) else {
                continue;
            };
            let edge = sub(last, first);
            let span = length(edge);
            let na = normalize(a.0);
            let nb = normalize(b.0);
            if span < 0.07 || dot(na, nb).abs() > 0.91 {
                continue;
            }
            let bevel_n = normalize(add(
                add(na, scale(nb, shapes::range(seed, edge_key, 1, 0.52, 1.5))),
                scale(
                    normalize(edge),
                    shapes::range(seed, edge_key, 2, -0.15, 0.15),
                ),
            ));
            let depth = span.min(0.52) * wear * shapes::range(seed, edge_key, 3, 0.018, 0.084);
            chipped.push((bevel_n, dot(bevel_n, scale(add(first, last), 0.5)) - depth));
            if chipped.len() == planes.len() + 6 {
                return chipped;
            }
        }
    }
    chipped
}

fn stroke(mesh: &mut MeshBuilder, at: V3, along: V3, n: V3, half_width: f32) {
    let side = scale(normalize(cross(n, along)), half_width);
    let a = mesh.vertex(sub(at, along), n);
    let b = mesh.vertex(sub(at, side), n);
    let c = mesh.vertex(add(at, along), n);
    let d = mesh.vertex(add(at, side), n);
    mesh.quad(a, b, c, d);
}

/// Small marks stay on their fracture face even at the edge of a triangular fan.
fn grain(ink: &mut [MeshBuilder; 2], points: [V3; 3], n: V3, density: f32, seed: u32) {
    let [a, b, c] = points;
    let twice_area = length(cross(sub(b, a), sub(c, a)));
    if twice_area < 0.001 {
        return;
    }
    let altitude =
        [length(sub(b, c)), length(sub(a, c)), length(sub(a, b))].map(|edge| twice_area / edge);
    let count = (twice_area * (88.0 + 420.0 * density) * (1.0 - n[1] * 0.44)).round() as u32;
    let raised = scale(n, 0.00065);
    let cleavage = [0.42, 0.79, 0.32];
    let along = normalize(sub(cleavage, scale(n, dot(cleavage, n))));
    let across = cross(n, along);
    for i in 0..count {
        let r = shapes::rnd(seed, i, 1).sqrt();
        let s = shapes::rnd(seed, i, 2);
        let weights = [1.0 - r, r * (1.0 - s), r * s];
        let margin = (0..3)
            .map(|k| altitude[k] * weights[k])
            .fold(f32::INFINITY, f32::min);
        let half = margin.min(shapes::range(seed, i, 3, 0.004, 0.046));
        if half < 0.003 {
            continue;
        }
        let at = add(
            raised,
            add(
                scale(a, weights[0]),
                add(scale(b, weights[1]), scale(c, weights[2])),
            ),
        );
        let fleck = shapes::rnd(seed, i, 4) < 0.18;
        let dir = normalize(add(
            along,
            scale(across, shapes::range(seed, i, 5, -0.39, 0.39)),
        ));
        let width = if fleck {
            half.min(0.0024)
        } else {
            half.min(0.0015)
        };
        let half = if fleck { half.min(0.006) } else { half };
        stroke(
            &mut ink[usize::from(!fleck)],
            at,
            scale(dir, half * 0.91),
            n,
            width,
        );
    }
}

fn draw_piece(
    planes: &[Plane],
    at: V3,
    stone: &mut [MeshBuilder; 5],
    ink: &mut [MeshBuilder; 2],
    density: f32,
    wear: f32,
    seed: u32,
) {
    let planes = chip_arrises(planes, &corners(planes), wear, seed);
    let vertices = corners(&planes);
    for (i, &plane) in planes.iter().enumerate() {
        let mut face = face_points(&vertices, plane);
        if face.len() < 3 {
            continue;
        }
        let n = normalize(plane.0);
        for v in &mut face {
            *v = add(*v, at);
        }
        let lighting = dot(n, [-0.38, 0.80, 0.44]);
        let grain_shift = shapes::range(seed, i as u32, 0, -0.21, 0.18);
        let tone = ((lighting + grain_shift + 0.54) * 2.95)
            .floor()
            .clamp(0.0, 4.0) as usize;
        let mesh = &mut stone[tone];
        let first = mesh.vertex(face[0], n);
        for &p in &face[1..] {
            mesh.vertex(p, n);
        }
        for j in 1..face.len() - 1 {
            mesh.tri(first, first + j as u32, first + j as u32 + 1);
            if n[1] > -0.48 {
                grain(
                    ink,
                    [face[0], face[j], face[j + 1]],
                    n,
                    density,
                    seed ^ (i as u32 * 73 + j as u32 * 719),
                );
            }
        }
        // Broken ink on bright arrises leaves the broad faces open.
        if tone >= 2 && n[1] > 0.05 {
            for (j, (&a, &b)) in face.iter().zip(face.iter().cycle().skip(1)).enumerate() {
                let edge = sub(b, a);
                let side = normalize(cross(n, edge));
                let width = 0.0035_f32.min(length(edge) * 0.13);
                let offset = add(scale(side, width * 0.8), scale(n, 0.00075));
                let middle = shapes::range(seed, i as u32 + j as u32, 6, 0.39, 0.61);
                let extent = shapes::range(seed, i as u32 + j as u32, 7, 0.18, 0.37);
                stroke(
                    &mut ink[0],
                    add(add(a, scale(edge, middle)), offset),
                    scale(edge, extent),
                    n,
                    width,
                );
            }
        }
    }
}

fn make(values: &Values, seed: u32) -> Output {
    let mut stone = std::array::from_fn(|_| MeshBuilder::new());
    let mut ink = std::array::from_fn(|_| MeshBuilder::new());
    let count = values.f("count").round() as usize;
    let count = if count >= 5 { count + 8 } else { count };
    let size = values.f("size");
    let roughness = values.f("roughness");
    let wear = values.f("wear");
    let density = values.density();
    for (i, rock) in ROCKS.iter().take(count).enumerate() {
        let key = seed.wrapping_add(i as u32 * 197);
        let base = rock_planes(rock, roughness, key);
        let seams = if wear > 0.01 { rock.seams } else { &[] };
        for j in 0..=seams.len() {
            let mut planes = base.clone();
            let cleavage = [1.0, -0.46, 0.16];
            let gap = wear * 0.0065;
            if j > 0 {
                planes.push((scale(cleavage, -1.0), -seams[j - 1] - gap));
            }
            if j < seams.len() {
                planes.push((cleavage, seams[j] - gap));
            }
            let piece_key = key.wrapping_add(j as u32 * 1013);
            let at = [rock.at[0], 0.0, rock.at[1]];
            if i > 1 || seams.is_empty() {
                draw_piece(&planes, at, &mut stone, &mut ink, density, wear, piece_key);
                continue;
            }
            // Stagger the cross-joints across the near face. The upper shards
            // retreat by different amounts and expose sloping fracture ledges.
            let cut = [-0.39 + 0.09 * j as f32, 1.0, 0.26];
            let level = rock.height * (0.39 + 0.115 * j as f32);
            let mut upper = planes.clone();
            upper.push((scale(cut, -1.0), -level - gap));
            upper.push((
                [0.32 - 0.21 * j as f32, 0.62, 0.91],
                rock.height * 0.61 + rock.half[1] * (0.64 + 0.09 * j as f32),
            ));
            planes.push((cut, level - gap));
            draw_piece(&planes, at, &mut stone, &mut ink, density, wear, piece_key);
            let retreat = shapes::range(piece_key, 0, 9, 0.018, 0.085) * wear;
            let moved = add(at, [retreat * (j as f32 - 0.85), 0.0, -retreat]);
            draw_piece(
                &upper,
                moved,
                &mut stone,
                &mut ink,
                density,
                wear,
                piece_key ^ 0x9521,
            );
        }
    }
    let finish = |builder: MeshBuilder| {
        let mut mesh = builder.finish();
        geo::transform(&mut mesh, [size; 3], [0.0; 3]);
        mesh
    };
    let custom = values.color("color");
    let default = crate::medium_rocks::COLOR;
    let mix = values.f("mix");
    let mut parts = Vec::new();
    for (i, (builder, tone)) in stone.into_iter().zip(SLATE).enumerate() {
        let tint = std::array::from_fn(|axis| {
            let shift = (custom[axis] - default[axis]) * 0.85;
            (tone[axis] + shift + (tone[1] - tone[axis]) * (1.0 - mix)).clamp(0.005, 1.0)
        });
        let wash = surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
            .tint(tint)
            .extras(32)
            .set_colour(1, scale(tint, 0.76))
            .set_colour(2, scale(tint, 1.24))
            .number(5, 0.25)
            .number(7, 0.15)
            .number(8, 0.62)
            .seed(seed ^ i as u32)
            .scale(size * 0.55);
        parts.push(Part::surfaced(finish(builder), wash));
    }
    for (builder, tint) in ink.into_iter().zip([INK, HATCH]) {
        parts.push(Part::new(finish(builder), tint).material("stone"));
    }
    parts.retain(|part| !part.mesh.indices.is_empty());
    Output::Parts(parts)
}
