//! Merged runs of fine cubes. Coordinates are bottom centres in sixteenths
//! of a metre, relative to each assembly's pivot.
use super::{MeshId, MeshInstance, Parts, R};

pub(super) fn run(
    o: &mut Parts,
    role: R,
    [x, y, z]: [i32; 3],
    size: [i32; 3],
) -> &mut MeshInstance {
    let scale = size.map(|v| v as f32 / 16.);
    o.push(MeshInstance {
        material: role as u32,
        scale,
        ..MeshInstance::new(
            MeshId::CUBE,
            [
                x as f32 / 16.,
                y as f32 / 16. + scale[1] * 0.5,
                z as f32 / 16.,
            ],
        )
    });
    let last = o.len() - 1;
    &mut o[last]
}

pub(super) fn lantern(o: &mut Parts, [x, y, z]: [i32; 3]) {
    run(o, R::Ink, [x, y, z], [8, 1, 8]);
    run(o, R::Glow, [x, y + 1, z], [6, 6, 6]);
    for s in [-1, 1] {
        for t in [-1, 1] {
            run(o, R::Wood, [x + 3 * s, y + 1, z + 3 * t], [1, 6, 1]);
        }
    }
    run(o, R::Trim, [x, y + 7, z], [8, 1, 8]);
    run(o, R::Ink, [x, y + 8, z], [6, 1, 6]);
    run(o, R::Trim, [x, y + 9, z], [2, 1, 2]);
}

pub(super) fn explorer(o: &mut Parts) {
    // Layered leather cap, goggles, ear flaps and a neckerchief.
    run(o, R::Ink, [0, 20, -3], [8, 5, 2]);
    run(o, R::Roof, [0, 25, 0], [10, 2, 9]);
    run(o, R::Cloth, [0, 27, 0], [8, 1, 7]);
    run(o, R::Wood, [0, 28, 0], [6, 1, 5]);
    run(o, R::Trim, [0, 24, 4], [10, 1, 3]);
    run(o, R::Ink, [0, 25, 5], [8, 1, 1]);
    run(o, R::Accent, [0, 18, 0], [8, 2, 7]).color = [1.0, 0.27, 0.19, 1.];
    for s in [-1, 1] {
        run(o, R::Trim, [s * 2, 25, 6], [3, 3, 1]);
        run(o, R::Glass, [s * 2, 26, 7], [2, 1, 1]);
        run(o, R::Wood, [s * 4, 22, 0], [2, 3, 3]);
        run(o, R::Trim, [s * 5, 23, 0], [1, 1, 2]);
        run(o, R::Roof, [s * 3, 13, 2], [1, 5, 2]);
        run(o, R::Trim, [s * 3, 14, 3], [1, 1, 1]);
        run(o, R::Wood, [s * 3, 11, 0], [2, 2, 5]);
    }
    run(o, R::Trim, [0, 12, 3], [3, 2, 1]);
    run(o, R::Roof, [0, 11, -4], [8, 8, 4]);
    run(o, R::Cloth, [0, 19, -4], [9, 2, 4]);
    run(o, R::Glow, [0, 13, -7], [6, 5, 2]);
    for x in [-3, 0, 3] {
        run(o, R::Ink, [x, 13, -8], [1, 5, 1]);
    }
    for y in [12, 15, 18] {
        run(o, R::Trim, [0, y, -8], [8, 1, 2]);
    }
}

pub(super) fn cart(o: &mut Parts) {
    run(o, R::Wood, [0, 6, 0], [20, 4, 34]);
    run(o, R::Roof, [0, 10, -11], [16, 1, 12]);
    run(o, R::Ink, [0, 10, 0], [9, 1, 10]);
    run(o, R::Cloth, [0, 10, 12], [16, 2, 10]);
    // Contrasting enamel stripes on tailboard and rear deck.
    for s in [-1, 1] {
        run(o, R::Trim, [s * 9, 10, 0], [2, 2, 34]);
        run(o, R::Wood, [s * 8, 12, 5], [2, 1, 19]);
        run(o, R::Wall, [s * 3, 11, -11], [3, 1, 12]);
        run(o, R::Wall, [s * 3, 6, -18], [3, 6, 2]);
        run(o, R::Trim, [s * 8, 5, -18], [5, 6, 2]);
        run(o, R::Ink, [s * 8, 5, -19], [4, 5, 1]);
        run(o, R::Glow, [s * 8, 6, -20], [3, 3, 1]);
        run(o, R::Glass, [s * 4, 3, -18], [4, 3, 3]);
        run(o, R::Ink, [s * 4, 4, -20], [2, 1, 1]);
        run(o, R::Trim, [s * 10, 8, 0], [2, 2, 11]);
        run(o, R::Glow, [s * 7, 8, 18], [3, 3, 2]);
        // Four independent wheel arches above the kit's block tyres.
        for z in [-11, 11] {
            run(o, R::Ink, [s * 12, 11, z], [5, 1, 8]);
            run(o, R::Trim, [s * 12, 12, z], [5, 1, 6]);
            for offset in [-5, 5] {
                run(o, R::Wood, [s * 12, 10, z + offset], [5, 1, 2]);
            }
        }
    }
    run(o, R::Trim, [0, 5, -18], [10, 1, 2]);
    run(o, R::Wood, [0, 6, -18], [3, 5, 2]);
    run(o, R::Trim, [0, 9, -19], [2, 2, 1]);
}

pub(super) fn pine(o: &mut Parts, s: f32, seed: u32) {
    let rise = 22 + (seed % 4) as i32 * 3;
    let spread = 14 + (seed % 3) as i32 * 2;
    run(o, R::Wood, [0, -4, 0], [8, rise + 4, 8]);
    let shade = 0.80 + (seed.wrapping_mul(7) % 11) as f32 * 0.036;
    // Keep clean stepped silhouettes on far trees. Near trees also get
    // interrupted lower boughs, exposed roots and a clump of ground cover.
    for j in 0..5 {
        let w = spread - j * 3;
        let y = rise + j * 7;
        let role = if j < 4 { R::Leaf } else { R::Ground };
        let tone = shade * (0.78 + j as f32 * 0.095);
        let mut bough = |pos, size| {
            run(o, role, pos, size).color = [tone * 1.12, tone, tone * 0.76, 1.];
        };
        bough([0, y, 0], [w * 2, 7, w]);
        if j < 4 {
            for sign in [-1, 1] {
                bough([0, y, sign * w], [w, 7, w]);
            }
        }
        if s > 0.85 && j < 3 {
            let side = if (seed + j as u32) & 1 == 0 { 1 } else { -1 };
            bough([side * (w - 2), y - 3, 0], [4, 3, 6]);
        }
    }
    run(o, R::Ground, [0, rise + 35, 0], [4, 5, 4]);
    if s > 0.9 {
        for d in [-1, 1] {
            run(o, R::Wood, [d * 5, -2, 0], [3, 8, 5]);
            run(o, R::Leaf, [d * 8, -2, 4], [5, 6, 5]);
            run(o, R::Ground, [d * 10, -1, 6], [3, 8, 3]);
        }
    }
}

pub(super) fn well(o: &mut Parts) {
    run(o, R::Rock, [0, 0, 0], [30, 3, 30]);
    run(o, R::Water, [0, 3, 0], [20, 6, 20]);
    for s in [-1, 1] {
        run(o, R::Rock, [s * 12, 3, 0], [4, 7, 28]);
        run(o, R::Rock, [0, 3, s * 12], [20, 7, 4]);
        run(o, R::Wall, [s * 12, 10, 0], [6, 2, 30]);
        run(o, R::Wall, [0, 10, s * 12], [18, 2, 6]);
        run(o, R::Wood, [s * 12, 12, 0], [4, 23, 4]);
        run(o, R::Trim, [s * 12, 14, 0], [5, 2, 5]);
        run(o, R::Wood, [s * 12, 32, 0], [5, 3, 24]);
        for j in 0..4 {
            let x = s * (16 - j * 4);
            let y = 35 + j * 3;
            run(o, R::Roof, [x, y, 0], [6, 3, 28]);
            for t in [-1, 1] {
                run(o, R::Cloth, [x, y, t * 15], [6, 3, 2]);
            }
        }
    }
    run(o, R::Wood, [0, 47, 0], [6, 3, 32]);
    run(o, R::Wood, [0, 30, 0], [20, 2, 3]);
    run(o, R::Trim, [0, 28, 0], [1, 2, 1]);
    lantern(o, [0, 18, 0]);
}
