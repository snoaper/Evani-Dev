//! Low islands of Gothic moss and dwarf shrubs on the meadow's square cut.
use super::photoreal::{self, GRID, Ground, Laid, Lay};
use evani_procedural::geo::{self, Mesh, MeshBuilder};
use evani_procedural::shapes;
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Registry, Value, Values};

pub const STYLE: &str = "WK16";

fn wash(rgb: [f32; 3]) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .extras(0)
        .set_colour(0, rgb)
        .set_colour(1, rgb)
        .set_colour(2, rgb)
}

// The long hooked stem and the scalloped lower lip read separately against
// the grass. Share one mesh per paint across all the bell clumps.
fn flower_heads(g: &Ground, half: f32) -> Vec<Part> {
    let mut stalks = Mesh::default();
    let mut petals = MeshBuilder::new();
    for (x, z, h, reach) in [
        (-0.68, 0.64, 0.38, 0.11),
        (-0.56, 0.72, 0.31, 0.095),
        (-0.78, 0.51, 0.26, -0.072),
        (0.50, -0.62, 0.42, 0.10),
        (0.37, -0.61, 0.34, -0.075),
        (0.73, 0.41, 0.32, -0.09),
    ] {
        let (x, z) = (x * half, z * half);
        let y = g.top(x, z);
        let mut path = Vec::new();
        for i in 0..=12 {
            let t = i as f32 / 12.0;
            path.push([
                x + reach * t * t,
                y + h * (1.0 - (1.0 - t * 1.35).powi(2)),
                z - 0.017 * t,
            ]);
        }
        geo::merge(&mut stalks, &shapes::tube(&path, |t| 0.0065 - 0.003 * t, 6));
        let tip = path[12];
        let start = petals.mesh.vertices.len() as u32;
        const N: u32 = 20;
        for (row, (radius, drop)) in [(0.007, 0.0), (0.020, 0.012), (0.024, 0.052), (0.039, 0.064)]
            .into_iter()
            .enumerate()
        {
            for j in 0..N {
                let a = j as f32 * shapes::TAU / N as f32;
                let flute = (5.0 * a).cos();
                let r = radius * (1.0 + 0.12 * flute);
                let lip = if row == 3 { 0.010 * flute } else { 0.0 };
                petals.vertex(
                    [
                        tip[0] + r * a.cos(),
                        tip[1] - drop - lip,
                        tip[2] + r * a.sin(),
                    ],
                    [a.cos(), 0.18, a.sin()],
                );
                if row > 0 {
                    let k = start + (row as u32 - 1) * N;
                    let next = (j + 1) % N;
                    petals.quad(k + j, k + next, k + next + N, k + j + N);
                }
            }
        }
    }
    vec![
        Part::surfaced(stalks, wash([0.025, 0.035, 0.055])),
        Part::surfaced(petals.finish(), wash([0.34, 0.54, 0.78])),
    ]
}

fn native(reg: &Registry, key: &str, values: &[(&str, f32)], seed: u32) -> Vec<Part> {
    let Some(asset) = reg.get(key) else {
        return Vec::new();
    };
    let mut params = Values::defaults(&Registry::specs(asset)).with_density(0.30);
    for &(name, value) in values {
        params.set(name, Value::F32(value));
    }
    match asset.generate(&params, u64::from(seed), STYLE) {
        Output::Parts(parts) => parts,
        _ => Vec::new(),
    }
}

pub fn laid(lay: Lay) -> Laid {
    let reg = crate::registry();
    let ground = Ground::new(lay);
    let half = photoreal::half(&lay);
    let mut result = photoreal::laid(Lay {
        shrubs: 0.0,
        moss: 0.0,
        flowers: lay.flowers * 0.45,
        ..lay
    });
    // Cool the exposed earth, granite and small flowers. Keep the three
    // tonal layers of each recipe so that its grain survives the wash.
    for part in &mut result.parts {
        if let Some(mut surface) = part.surface {
            for slot in 0..3 {
                let [r, g, b] = surface.colour(slot);
                let l = 0.24 * r + 0.66 * g + 0.10 * b;
                surface = surface.set_colour(slot, [l * 0.65, l * 0.72, l * 0.86]);
            }
            part.surface = Some(surface);
            part.color[..3].copy_from_slice(&surface.base_rgb());
        }
    }
    let mut place = |parts: Vec<Part>, pos: [f32; 2], scale: f32, yaw: f32, sink: f32| {
        let [x, z] = pos.map(|v| v * half);
        for mut p in parts {
            p.mesh = shapes::place(&p.mesh, scale, yaw, 0.0, [x, 0.0, z]);
            for v in &mut p.mesh.vertices {
                let rise = v[1] - sink;
                v[1] = rise + ground.top(v[0], v[2]);
                let grid = |f: f32| {
                    (((f / half + 1.0) * 0.5 * (GRID - 1) as f32).round() as usize).min(GRID - 1)
                };
                let cell = grid(v[2]) * GRID + grid(v[0]);
                result.rise[cell] = result.rise[cell].max(rise);
            }
            if p.surface.is_none() {
                let [r, g, b, _] = p.color;
                p.surface = Some(wash([r * 0.68, g * 0.73, b * 0.82]));
            }
            result.parts.push(p);
        }
    };
    // Bury each patch's bed so its moss, broken slate and bells emerge
    // naturally between the blades. Vary heading to break up repetition.
    for (i, (at, scale, yaw)) in [([-0.58, 0.55], 0.27, 0.2), ([0.50, -0.62], 0.23, 2.4)]
        .into_iter()
        .take(lay.moss as usize)
        .enumerate()
    {
        let parts = native(
            &reg,
            super::MOSS,
            &[("patches", 5.0), ("plants", 0.85)],
            evani_procedural::seed::shifted(236).wrapping_add(i as u32),
        );
        place(parts, at, scale, yaw, scale * 0.13);
        result.counts[1] += 1;
    }
    for (i, (at, yaw)) in [
        ([-0.62, -0.60], 0.5),
        ([0.60, 0.08], 2.7),
        ([-0.28, 0.74], 4.8),
        ([-0.69, 0.02], 1.2),
    ]
    .into_iter()
    .take(lay.shrubs as usize)
    .enumerate()
    {
        let parts = native(
            &reg,
            super::SHRUBS,
            &[
                ("height", 0.68),
                ("spread", 0.95),
                ("stems", 3.0),
                ("undergrowth", 0.0),
            ],
            evani_procedural::seed::shifted(1236).wrapping_add(i as u32),
        );
        place(parts, at, 0.34, yaw, 0.012);
        result.counts[0] += 1;
    }
    // Outcrops show through the sward at the cut and on the rear ridge.
    let mut slate = Mesh::default();
    for (i, (x, z, size, yaw)) in [
        (0.72, 0.85, 0.43, 0.8),
        (-0.78, -0.60, 0.47, 1.3),
        (-0.82, 0.01, 0.35, 2.1),
        (0.55, -0.81, 0.29, 0.4),
        (0.35, 0.35, 0.33, 2.6),
        (-0.15, -0.27, 0.27, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        let rock = shapes::rock(
            [size, size * 0.66, size * 0.8],
            10236 + i as u32,
            0.84,
            true,
        );
        let at = [x * half, ground.top(x * half, z * half) - 0.02, z * half];
        geo::merge(&mut slate, &shapes::place(&rock, 1.0, yaw, 0.16, at));
    }
    for i in 0..14 {
        let u = (i as f32 + 0.5) / 14.0 * 2.0 - 1.0;
        let x = u * half;
        let z = half - 0.045;
        let width = shapes::range(236, i, 7, 0.12, 0.22);
        let rock = shapes::rock([width, width * 0.72, 0.13], 3236 + i, 0.8, true);
        geo::merge(
            &mut slate,
            &shapes::place(&rock, 1.0, u, 0.22, [x, ground.top(x, z) * 0.45, z]),
        );
    }
    result
        .parts
        .push(Part::surfaced(slate, wash([0.13, 0.14, 0.17])));
    // Interlocking cushions soften the exposed ground in shallow bands.
    let mut cushions = Mesh::default();
    for (i, (x, z)) in [
        (-0.67, 0.86),
        (-0.66, 0.12),
        (0.46, 0.52),
        (0.03, -0.46),
        (0.69, -0.60),
        (-0.31, -0.35),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..5 {
            let seed = evani_procedural::seed::shifted(2236).wrapping_add(5 * i as u32 + j);
            let cx = x * half + (j as f32 - 2.0) * 0.060;
            let cz = z * half + shapes::range(seed, 0, 1, -0.05, 0.05);
            let r = shapes::range(seed, 0, 2, 0.072, 0.115);
            geo::merge(
                &mut cushions,
                &shapes::blob(
                    [r, 0.065, r * 0.77],
                    [cx, ground.top(cx, cz) + 0.02, cz],
                    0.42,
                    seed,
                    1,
                ),
            );
        }
    }
    result.parts.push(Part::surfaced(
        cushions,
        presets::GROUND_MOSS_CARPET
            .set_colour(0, [0.095, 0.110, 0.102])
            .set_colour(1, [0.185, 0.195, 0.169])
            .set_colour(2, [0.040, 0.050, 0.055])
            .scale(0.095),
    ));
    result.parts.extend(flower_heads(&ground, half));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_layout_has_moss_shrubs_and_room_in_the_high_tier_budget() {
        let laid = laid(Lay::default());
        assert_eq!(&laid.counts[..2], &[4, 2]);
        let triangles: u32 = laid.parts.iter().map(|p| p.mesh.triangles()).sum();
        assert!((1..=100_000).contains(&triangles), "{triangles} triangles");
        assert!(laid.parts.iter().all(|p| p.surface.is_some()));
    }
}
