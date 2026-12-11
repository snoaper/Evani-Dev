// evani-block mod: feature = "material-limestone"
// evani-block material: material-limestone 22600
// evani-block seed: limestone::SEED
// evani-block heap: limestone::piece(seed)

//! A Gothic limestone specimen with fractured beds and solution pits.

use evani_procedural::Part;
use evani_procedural::geo::{segmented_box, smooth_normals};
use evani_procedural::noise::{fbm3, value3};
use evani_procedural::surface::{Surface, presets};

/// The default seed: what studio and Evani.commons captures build.
pub const SEED: u32 = 226;
const CENTRE_Y: f32 = 1.02;

// Each plane clips a ray from the middle of the stone. The tilted crown,
// oblique sides and steeper toe survive the smaller changes to the faces.
const FACES: [([f32; 3], f32); 13] = [
    ([0.24, 1.0, 0.10], 0.89),
    ([-0.08, 0.07, 1.0], 0.89),
    ([0.13, 0.10, -1.0], 0.85),
    ([1.0, -0.07, 0.17], 1.42),
    ([-1.0, 0.33, -0.08], 1.53),
    ([0.0, -1.0, 0.0], CENTRE_Y),
    ([-0.84, 0.65, 0.38], 1.18),
    ([-0.77, -0.43, 0.39], 1.24),
    ([0.75, -0.48, 0.33], 1.20),
    ([0.62, 0.53, 0.29], 1.14),
    ([-0.14, 0.62, 0.86], 1.12),
    ([-0.14, -0.74, 0.75], 1.18),
    ([0.22, -0.63, -0.64], 1.04),
];

// Pits sit in groups around the most weathered ledges. Other stretches of
// the same face keep their exposed flat bedding. Each row is u, v, radius
// and depth on one of the rock's projected faces, in metres.
const FRONT_PITS: [[f32; 4]; 14] = [
    [-0.92, -0.57, 0.17, 0.15],
    [-0.70, -0.76, 0.15, 0.12],
    [-0.55, -0.64, 0.10, 0.09],
    [-0.45, -0.83, 0.07, 0.07],
    [-0.68, -0.46, 0.07, 0.06],
    [-0.57, -0.85, 0.06, 0.06],
    [-0.87, -0.80, 0.07, 0.07],
    [-0.37, -0.56, 0.05, 0.045],
    [-1.01, 0.49, 0.14, 0.14],
    [-0.70, 0.56, 0.17, 0.16],
    [-0.40, 0.55, 0.075, 0.07],
    [-0.49, 0.34, 0.07, 0.065],
    [0.81, -0.24, 0.12, 0.13],
    [0.63, -0.40, 0.07, 0.06],
];
const TOP_PITS: [[f32; 4]; 11] = [
    [-1.03, -0.22, 0.10, 0.08],
    [-0.85, -0.46, 0.13, 0.13],
    [-0.71, -0.49, 0.11, 0.12],
    [-0.82, 0.13, 0.10, 0.07],
    [-0.43, 0.04, 0.085, 0.085],
    [-0.16, -0.13, 0.14, 0.11],
    [0.06, -0.20, 0.08, 0.09],
    [0.27, -0.14, 0.14, 0.12],
    [0.72, 0.56, 0.12, 0.12],
    [0.91, 0.54, 0.13, 0.11],
    [1.01, 0.17, 0.08, 0.09],
];
const SIDE_PITS: [[f32; 4]; 4] = [
    [0.19, -0.21, 0.13, 0.11],
    [0.45, -0.45, 0.10, 0.11],
    [-0.16, 0.18, 0.075, 0.065],
    [-0.52, -0.21, 0.08, 0.06],
];

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pits(u: f32, v: f32, centres: &[[f32; 4]], warp: f32) -> f32 {
    let mut carved = 0.0_f32;
    for &[x, y, radius, depth] in centres {
        let a = (u - x + 0.014 * warp) / radius;
        let b = (v - y - 0.022 * warp) / (0.77 * radius);
        let distance = a * a + b * b;
        carved = carved.max(depth * (1.0 - smooth(0.14, 1.15, distance)));
    }
    carved
}

fn specimen(ray: [f32; 3], seed: u32) -> [f32; 3] {
    let mut reach = f32::INFINITY;
    for (normal, offset) in FACES {
        let facing = dot(ray, normal);
        if facing > 0.0 {
            reach = reach.min(offset / facing);
        }
    }
    let p = ray.map(|axis| axis * reach);
    let [x, y, z] = p;
    let warp = fbm3(p.map(|axis| axis * 5.2), seed, 3);
    let broken = fbm3([x * 4.7, y * 10.0, z * 5.7], seed.wrapping_add(1), 4);
    let bedding = y - 0.33 * x + 0.10 * z + 0.075 * warp;
    // Two major partings and several weaker beds. The steeper side of
    // each notch catches the key while its lip throws a shadow into it.
    let mut seams = 0.0;
    for (height, depth, width) in [
        (-0.78, 0.023, 0.065),
        (-0.53, 0.036, 0.075),
        (-0.18, 0.129, 0.105),
        (-0.02, 0.053, 0.062),
        (0.42, 0.078, 0.102),
        (0.70, 0.023, 0.068),
    ] {
        let d = bedding - height;
        let width = if d < 0.0 { width * 0.46 } else { width };
        let fade = 0.52 + 0.48 * value3([x * 2.6, y, z * 3.3], seed.wrapping_add(2));
        seams += depth * fade * (1.0 - smooth(0.006, width, d.abs()));
    }

    let front = pits(x, y, &FRONT_PITS, warp) * smooth(0.34, 0.71, z);
    let roof = 0.89 - (0.24 * x + y + 0.10 * z);
    let top = pits(x, z, &TOP_PITS, warp) * (1.0 - smooth(0.03, 0.17, roof));
    let side = pits(z, y, &SIDE_PITS, warp) * smooth(0.91, 1.30, x);
    // Break the beds with irregular crossing joints and expose narrow
    // flakes where a joint widens. The bed faces stay broad between cuts.
    let joint = x + 0.41 * y - 0.55 * z + 0.24 * warp;
    let flake = 1.0 - smooth(0.016, 0.092, (joint - 0.44).abs());
    let fissure = 1.0 - smooth(0.008, 0.052, (joint + 0.39).abs());
    let broken_joints =
        0.079 * flake * smooth(-0.74, 0.1, y) + 0.051 * fissure * (1.0 - smooth(-0.13, 0.58, y));
    let breakup = 0.082 * broken + 0.091 * warp.abs() - 0.025;
    let wear = breakup - seams - broken_joints - front.max(top).max(side);
    let amount = smooth(-CENTRE_Y, -0.88, y) * wear;
    [
        x + ray[0] * amount,
        0.92 * (CENTRE_Y + y + ray[1] * amount),
        z + ray[2] * amount,
    ]
}

/// Cool ink-grey limestone. This uses the catalogue's porous stone
/// recipe, with the larger pits and the bedding cut into the sample.
pub fn surface() -> Surface {
    surface_seeded(SEED)
}

/// [`surface`] at the caller's seed.
pub fn surface_seeded(seed: u32) -> Surface {
    presets::ROCK_LIMESTONE
        .set_colour(0, [0.33, 0.35, 0.40])
        .set_colour(1, [0.48, 0.49, 0.54])
        .set_colour(2, [0.62, 0.64, 0.69])
        .number(0, 0.91)
        .number(2, 0.44)
        .number(3, 0.56)
        .number(7, 0.25)
        .seed(seed)
}

/// The specimen built to `seed` ([`SEED`] by default).
pub fn piece(seed: u32) -> Vec<Part> {
    let mut mesh = segmented_box([2.0; 3], 64);
    for vertex in &mut mesh.vertices {
        let ray = [vertex[0], vertex[1] - 1.0, vertex[2]];
        vertex[..3].copy_from_slice(&specimen(ray, seed));
    }
    smooth_normals(&mut mesh);
    vec![Part::surfaced(mesh, surface_seeded(seed))]
}
