// evani-block mod: feature = "rocks-rock-walls"

//! Jointed limestone beds. The wall supplies the relief while the linked
//! limestone material supplies the stone finish.

use evani_procedural::geo::{Mesh, MeshBuilder, normalize, smooth_normals};
use evani_procedural::noise::value3;
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, Values, shapes};

pub(crate) const STYLE: &str = "WK16";
pub(crate) struct Styled(pub FnAsset);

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
        if style != STYLE {
            return self.0.generate(values, seed, style);
        }
        wall(values, seed as u32)
    }
}

// Coordinates in metres for a ten-metre section. Thin, weak beds alternate
// with thicker beds that can sustain a projecting lip.
const BEDS: [f32; 14] = [
    -0.85, -0.23, 0.02, 0.68, 0.91, 1.48, 1.63, 2.45, 2.64, 3.38, 3.61, 4.38, 4.71, 5.57,
];
const JOINTS: [f32; 7] = [-5.0, -3.25, -1.84, -0.22, 1.43, 3.11, 5.0];
const PROFILES: [f32; 9] = [0.0, 0.07, 0.16, 0.29, 0.43, 0.63, 0.79, 0.93, 1.0];

fn wall(values: &Values, seed: u32) -> Output {
    let scale_x = values.f("length") / 4.0;
    let scale_y = values.f("height");
    let grain = values.f("stone_size") / 0.35;
    let finish = crate::limestone::surface();
    let stain = (0..3).fold(finish, |paint, k| {
        paint.set_colour(k, finish.colour(k).map(|c| c * 0.66))
    });
    let columns = (7.0 + 29.0 * values.density()).round().clamp(7.0, 36.0) as u32;
    let mut parts = Vec::new();
    for (bed, bounds) in BEDS.windows(2).enumerate() {
        for (joint, edges) in JOINTS.windows(2).enumerate() {
            let id = (bed * (JOINTS.len() - 1) + joint) as u32;
            let rng = |lane, low, high| shapes::range(seed, id, lane, low, high);
            let width = edges[1] - edges[0];
            let thick = bounds[1] - bounds[0];
            let projection = rng(4, -0.18, 0.35) + if thick > 0.35 { 0.15 } else { -0.10 };
            let face_tilt = rng(5, -0.28, 0.28);
            let edge_shift = rng(6, -0.19, 0.19);
            let interval = rng(8, 0.24, 0.51);
            let seam_lean = rng(9, 0.08, 0.30);
            let mut slab = MeshBuilder::new();
            for (row, &v) in PROFILES.iter().enumerate() {
                for col in 0..=columns {
                    let u = col as f32 / columns as f32;
                    let h = bounds[0] + thick * v;
                    let corner = (1.0 - 6.0 * u.min(1.0 - u)).max(0.0);
                    let chip = value3([u * 20.0, v * 13.0, id as f32], seed) - 0.5;
                    let x = edges[0] + 0.025 + (width - 0.05) * u
                        + 0.24 * h
                        + 0.10 * (h * 2.5 + joint as f32).sin()
                        + edge_shift + 0.10 * corner * chip;
                    let block_offset = (joint as f32 * 2.3).sin() * 0.18;
                    let y = h + 0.135 * x + block_offset
                        + 0.031 * (x * 2.8 + bed as f32 * 0.32).sin()
                        + chip * 0.044;
                    let ledge = match row {
                        0 => -0.55,
                        1 => 0.04,
                        7 => 0.22,
                        8 => -0.21,
                        _ => 0.0,
                    };
                    let cleavage = (u - seam_lean * v + 0.028 * chip + joint as f32 * 0.083)
                        .rem_euclid(interval);
                    let seam = (1.0 - cleavage.min(interval - cleavage) * 32.0).max(0.0);
                    let seam_depth = value3([u * 4.0, v * 3.0, id as f32], seed + 3);
                    let flakes = value3([(x - y * 0.56) * 11.0 / grain, y * 10.1, 0.0], seed + 2);
                    let z = projection + face_tilt * (u - 0.5) + ledge * thick
                        + 0.075 * (x * 0.80 + 0.39 * y).sin()
                        - 0.12 * corner - (0.024 + 0.068 * seam_depth) * seam
                        + 0.047 * flakes + chip * 0.026;
                    slab.vertex([x * scale_x, y * scale_y, z], [0.0, 0.0, 1.0]);
                }
            }
            let stride = columns + 1;
            for row in 0..(PROFILES.len() as u32 - 1) {
                for col in 0..columns {
                    let a = row * stride + col;
                    slab.quad(a, a + 1, a + stride + 1, a + stride);
                }
            }
            smooth_normals(&mut slab.mesh);
            if thick > 0.35 && rng(7, 0.0, 1.0) > 0.32 {
                let dark = weathering(&mut slab.mesh, columns, seed, id);
                if !dark.indices.is_empty() {
                    parts.push(Part::surfaced(dark, stain));
                }
            }
            let top = (PROFILES.len() as u32 - 1) * stride;
            for col in 0..columns {
                close_edge(&mut slab, col, col + 1);
                close_edge(&mut slab, top + col + 1, top + col);
            }
            for row in 0..(PROFILES.len() as u32 - 1) {
                let a = row * stride;
                let b = a + stride;
                close_edge(&mut slab, b, a);
                close_edge(&mut slab, a + columns, b + columns);
            }
            parts.push(Part::surfaced(slab.finish(), finish));
        }
    }

    // The parent rock continues behind the fissures, so no sky shows through
    // and the gaps read as dark recesses from any of the studio views.
    let mut core = MeshBuilder::new();
    for [x, y] in [[-6.0, -1.9], [6.8, -1.9], [6.8, 6.7], [-6.0, 6.7]] {
        core.vertex([x * scale_x, y * scale_y, -0.67], [0.0, 0.0, 1.0]);
    }
    core.quad(0, 1, 2, 3);
    parts.push(Part::surfaced(core.finish(), finish));
    Output::Parts(parts)
}

// Runoff collects below the lip in short groups of narrow, irregular stains.
// The stained triangles are part of the face itself, sharing its normals.
fn weathering(face: &mut Mesh, columns: u32, seed: u32, id: u32) -> Mesh {
    let middle = shapes::range(seed, id, 11, 0.24, 0.73);
    let runs = [
        (middle - 0.09, shapes::range(seed, id, 12, 0.14, 0.52), 0.019),
        (middle, shapes::range(seed, id, 13, 0.22, 0.5), 0.027),
        (middle + 0.08, shapes::range(seed, id, 14, 0.37, 0.64), 0.013),
    ];
    let mut dark = Mesh::default();
    let mut plain = Vec::with_capacity(face.indices.len());
    for (i, tri) in face.indices.as_chunks::<3>().0.iter().enumerate() {
        let fraction = if i % 2 == 0 { 1.0 / 3.0 } else { 2.0 / 3.0 };
        let column = ((i / 2) % columns as usize) as f32 + 1.0 - fraction;
        let u = column / columns as f32;
        let row = (i / 2) / columns as usize;
        let v = PROFILES[row] + (PROFILES[row + 1] - PROFILES[row]) * fraction;
        let stained = runs.iter().any(|&(x, bottom, width)| {
            let waviness = (17.0 * v + x * 25.0).sin() * 0.012 - 0.04 * v;
            let taper = ((v - bottom) / 0.24).clamp(0.0, 1.0);
            (u - x - waviness).abs() < width * taper && v < 0.93
        });
        if stained {
            let offset = dark.vertices.len() as u32;
            dark.vertices.extend(tri.iter().map(|&vertex| face.vertices[vertex as usize]));
            dark.indices.extend([offset, offset + 1, offset + 2]);
        } else {
            plain.extend_from_slice(tri);
        }
    }
    face.indices = plain;
    dark
}

fn close_edge(slab: &mut MeshBuilder, a: u32, b: u32) {
    let [ax, ay, az, ..] = slab.mesh.vertices[a as usize];
    let [bx, by, bz, ..] = slab.mesh.vertices[b as usize];
    let normal = normalize([by - ay, ax - bx, 0.0]);
    let upper_b = slab.vertex([bx, by, bz], normal);
    let upper_a = slab.vertex([ax, ay, az], normal);
    let lower_a = slab.vertex([ax, ay, -0.68], normal);
    let lower_b = slab.vertex([bx, by, -0.68], normal);
    slab.quad(upper_b, upper_a, lower_a, lower_b);
}
