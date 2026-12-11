// evani-block mod: feature = "rocks-scree-slopes"
//! A slate talus sheet. Every loose stone comes from the Gothic Medium
//! rocks block. The slope supplies the bed, sorting and rock placements.

use evani_procedural::geo::{self, Mesh};
use evani_procedural::surface::presets;
use evani_procedural::{
    AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, Value, Values, noise, shapes,
};

use crate::scree::{BUDGET, COLOR, Slope};

pub(crate) const STYLE: &str = crate::medium_rocks_gothic::STYLE;
const ROCK: &str = "rocks-medium-rocks";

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
        if style == STYLE {
            generate(values, seed as u32)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

struct Rock {
    parts: Vec<Part>,
    center: [f32; 2],
    width: f32,
    triangles: usize,
}

impl Rock {
    fn generate(
        source: &dyn ProcAsset,
        color: [f32; 3],
        seed: u32,
        detailed: bool,
    ) -> Option<Self> {
        let mut values =
            Values::defaults(source.params()).with_density(if detailed { 0.65 } else { 0.1 });
        values.set("count", Value::F32(1.0));
        values.set("size", Value::F32(1.0));
        values.set("color", Value::Color(color));
        values.set("wear", Value::F32(if detailed { 0.9 } else { 0.0 }));
        let output = source.generate(&values, u64::from(seed), STYLE);
        let (lo, hi) = output.bounds()?;
        let Output::Parts(mut parts) = output else {
            return None;
        };
        if !detailed {
            // Drop subpixel ink strokes from the medium and distant LODs.
            parts.retain(|p| p.surface.is_some());
        }
        let triangles = parts.iter().map(|p| p.mesh.indices.len() / 3).sum();
        Some(Self {
            parts,
            center: [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5],
            width: hi[0] - lo[0],
            triangles,
        })
    }

    fn place(
        &self,
        batch: &mut [Part],
        slope: &Slope,
        at: [f32; 2],
        width: f32,
        yaw: f32,
        flatness: f32,
    ) {
        let [x, z] = at;
        let scale = width / self.width;
        let (s, c) = yaw.sin_cos();
        let n = slope.normal(x, z);
        let [dx, dz] = [-n[0] / n[1] * 0.8, -n[2] / n[1] * 0.8];
        let y = slope.ground(x, z) - width * 0.08;
        for (src, dst) in self.parts.iter().zip(batch) {
            let mut mesh = src.mesh.clone();
            for v in &mut mesh.vertices {
                let a = (v[0] - self.center[0]) * scale;
                let b = (v[2] - self.center[1]) * scale;
                let [rx, rz] = [a * c + b * s, -a * s + b * c];
                let ny = v[4] / flatness;
                let normal = geo::normalize([
                    v[3] * c + v[5] * s - dx * ny,
                    ny,
                    -v[3] * s + v[5] * c - dz * ny,
                ]);
                *v = [
                    x + rx,
                    y + v[1] * scale * flatness + dx * rx + dz * rz,
                    z + rz,
                    normal[0],
                    normal[1],
                    normal[2],
                ];
            }
            geo::merge(&mut dst.mesh, &mesh);
        }
    }
}

struct Band {
    near: f32,
    far: f32,
    pitch: f32,
    widths: [f32; 2],
    detailed: bool,
    budget_share: usize,
}

fn generate(values: &Values, seed: u32) -> Output {
    let slope = Slope::new(values, seed);
    let mut bed = slope.grid();
    slope.bend(&mut bed);
    let base = values.color("color");
    let grey = |v: [f32; 3]| {
        std::array::from_fn(|axis| (v[axis] + (base[axis] - COLOR[axis]) * 0.6).clamp(0.005, 1.0))
    };
    let grit = presets::GROUND_GRAVEL_SCREE
        .set_colour(0, grey([0.027, 0.033, 0.044]))
        .set_colour(1, grey([0.069, 0.079, 0.098]))
        .set_colour(2, grey([0.137, 0.155, 0.184]))
        .number(1, 0.053)
        .number(2, 0.72)
        .seed(seed);
    let budget = ((BUDGET as f32 * values.density().clamp(0.3, 1.0)) as usize)
        .saturating_sub(bed.indices.len() / 3);
    let mut parts = vec![Part::surfaced(bed, grit)];
    let amount = values.f("stones").clamp(0.0, 2.0);
    if amount == 0.0 {
        return Output::Parts(parts);
    }
    let registry = crate::registry();
    let Some(source) = registry
        .get(ROCK)
        .filter(|rock| rock.styles().contains(&STYLE))
    else {
        // The build's graph reports an unavailable linked block.
        return Output::Parts(parts);
    };
    let focus = [values.f("focus_x"), values.f("focus_z")];
    let heading = values.f("focus_heading").to_radians();
    let forward = [-heading.cos(), heading.sin()];
    let cone = values.f("focus_cone");
    let edge = (0.5 * cone.to_radians()).cos();
    let radius = values
        .f("focus_radius")
        .min(values.f("length") + values.f("apron"));
    let density = amount.sqrt() * values.density().sqrt();
    let block = values.f("block");
    let bands = [
        Band {
            near: 0.0,
            far: 5.0,
            pitch: 0.96,
            widths: [0.58, 1.74],
            detailed: true,
            budget_share: 25,
        },
        Band {
            near: 0.0,
            far: 5.0,
            pitch: 0.23,
            widths: [0.13, 0.40],
            detailed: false,
            budget_share: 25,
        },
        Band {
            near: 5.0,
            far: 14.0,
            pitch: 0.45,
            widths: [0.22, 0.82],
            detailed: false,
            budget_share: 24,
        },
        Band {
            near: 14.0,
            far: 28.0,
            pitch: 0.76,
            widths: [0.26, 0.94],
            detailed: false,
            budget_share: 16,
        },
        Band {
            near: 28.0,
            far: 48.0,
            pitch: 1.22,
            widths: [0.29, 1.17],
            detailed: false,
            budget_share: 10,
        },
    ];
    let mut available = 0;
    for (i, band) in bands.iter().enumerate() {
        available += budget * band.budget_share / 100;
        let far = band.far.min(radius * 1.7);
        let pitch = band.pitch / density.max(0.3);
        let mut batches: Vec<_> = (0..5)
            .filter_map(|variant| {
                let key = seed.wrapping_add(variant * 769 + i as u32 * 67);
                let rock = Rock::generate(source, base, key, band.detailed)?;
                let meshes: Vec<_> = rock
                    .parts
                    .iter()
                    .map(|p| Part {
                        mesh: Mesh::default(),
                        ..p.clone()
                    })
                    .collect();
                Some((rock, meshes))
            })
            .collect();
        if batches.is_empty() || far <= band.near {
            continue;
        }
        let cells = (far / pitch).ceil() as i32;
        let mut sites = Vec::new();
        for row in -cells..=cells {
            for column in -cells..=cells {
                let key = (column as u32).wrapping_mul(0x9e37_79b9)
                    ^ (row as u32).wrapping_mul(0x85eb_ca6b);
                let random = |channel, lo, hi| shapes::range(seed ^ i as u32, key, channel, lo, hi);
                let d = [
                    (column as f32 + random(0, -0.46, 0.46)) * pitch,
                    (row as f32 + random(1, -0.46, 0.46)) * pitch,
                ];
                let r = d[0].hypot(d[1]);
                let [x, z] = [focus[0] + d[0], focus[1] + d[1]];
                if r < band.near
                    || r >= far
                    || x < -slope.length * 0.5
                    || x > slope.length * 0.5 + slope.apron
                    || z.abs() >= slope.size * 0.5
                {
                    continue;
                }
                // Open the cone behind the eye so the lower corners are covered.
                let along = d[0] * forward[0] + d[1] * forward[1] + 3.2;
                let across = d[0] * forward[1] - d[1] * forward[0];
                if cone < 359.0 && along < edge * along.hypot(across) {
                    continue;
                }
                sites.push((key, x, z));
            }
        }
        // Thin evenly if this distance band needs more triangles than its share.
        // Traversal order would otherwise leave a bare stripe across the slope.
        sites.sort_unstable_by_key(|&(key, _, _)| noise::hash(key ^ seed));
        for (key, x, z) in sites {
            let random = |channel, lo, hi| shapes::range(seed ^ i as u32, key, channel, lo, hi);
            let sorted = slope.band(x, z) * 0.74 + slope.runout(x, z) * 0.26;
            // A few cobbles span the sorting bands and interrupt their edges.
            let size_fraction = (random(2, -0.22, 0.36) + sorted).clamp(0.0, 1.0);
            let width = (band.widths[0] + (band.widths[1] - band.widths[0]) * size_fraction)
                * random(3, 0.83, 1.28)
                * (block / 1.6).sqrt();
            let variant = ((key >> 12) as usize) % batches.len();
            let (rock, meshes) = &mut batches[variant];
            if rock.triangles <= available {
                rock.place(
                    meshes,
                    &slope,
                    [x, z],
                    width,
                    random(4, -3.1, 3.1),
                    random(5, 0.32, 0.64),
                );
                available -= rock.triangles;
            }
        }
        for (_, meshes) in batches {
            parts.extend(meshes.into_iter().filter_map(|mut p| {
                if p.mesh.indices.is_empty() {
                    return None;
                }
                slope.bend(&mut p.mesh);
                Some(p)
            }));
        }
    }
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gothic_scree_adds_linked_rock_geometry_within_budget() {
        let mut values = Values::defaults(&crate::scree::PARAMS);
        let scree = generate(&values, 37);
        assert!(scree.is_valid());
        assert!(scree.triangles() <= BUDGET as u32);
        values.set("stones", Value::F32(0.0));
        let bed = generate(&values, 37);
        assert!(scree.triangles() > bed.triangles() * 2);
    }
}
