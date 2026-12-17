use super::*;

const RED: u32 = 0x9f4b39;
const CANVAS: u32 = 0xd6c4a3;
const CORD: u32 = 0xa27b51;

mod cloth;
mod produce;
#[cfg(test)]
mod tests;

fn table(b: &mut Batch, r: &mut Rng, f: Frame, length: f32, h: f32) {
    let x = length * 0.5;
    for s in [-1., 1.] {
        for u in [-1., 1.] {
            f.timber(
                b,
                r.pick(OAK),
                [s * (x - 0.077), h * 0.5, 0.29 * u],
                [0.073, h, 0.073],
            );
        }
        f.timber(
            b,
            OAK[1],
            [s * (x - 0.084), h - 0.109, 0.],
            [0.057, 0.115, 0.724],
        );
        for y in [0.174, h - 0.11] {
            f.timber(
                b,
                r.pick(OAK),
                [0., y, 0.302 * s],
                [length - 0.044, 0.072, 0.062],
            );
        }
    }
    for i in 0..5 {
        f.timber(
            b,
            r.pick(OAK),
            [0., h - 0.024, (i as f32 - 2.) * 0.147],
            [length, 0.048, 0.144],
        );
    }
    // A knee, a stretcher and pegs on both faces carry the weight of the trays.
    for side in [-1., 1.] {
        f.timber(
            b,
            OAK[2],
            [side * (x - 0.085), 0.178, 0.],
            [0.061, 0.065, 0.589],
        );
        f.rail(
            b,
            OAK[0],
            [side * (x - 0.091), h - 0.373, 0.256],
            [side * (x - 0.436), h - 0.117, 0.256],
            0.057,
            0.062,
        );
        for end in [-1., 1.] {
            for y in [0.174, h - 0.107] {
                b.rod(
                    Metal,
                    IRON,
                    f.at(end * (x - 0.079), y, side * 0.325),
                    f.at(end * (x - 0.079), y, side * 0.342),
                    0.009,
                    7,
                );
            }
        }
    }
    f.rail(
        b,
        UMBER,
        [-x + 0.072, 0.132, -0.269],
        [0., h - 0.067, -0.269],
        0.034,
        0.076,
    );
}

pub(super) fn jar(b: &mut Batch, p: P, h: f32, col: u32, wide: bool) {
    let neck = if wide { 0.323 } else { 0.194 };
    let section = [
        [0.24, 0.],
        [0.29, 0.032],
        [0.36, 0.18],
        [0.404, 0.446],
        [0.384, 0.638],
        [0.319, 0.77],
        [neck, 0.875],
        [neck, 0.919],
        [neck + 0.045, 0.936],
        [neck + 0.043, 0.981],
        [neck, 1.],
        [neck - 0.037, 0.98],
        [neck - 0.035, 0.86],
        [0.266, 0.707],
        [0.341, 0.594],
    ];
    let section = section.map(|[x, y]| [x * h, h * y]);
    turned(b, Tile, col, p, &section, 24);
    b.rod(
        Dark,
        DARK,
        add(p, [0., 0.645 * h, 0.]),
        add(p, [0., 0.687 * h, 0.]),
        0.298 * h,
        20,
    );
    if !wide {
        for s in [-1., 1.] {
            let q = |x: f32, y: f32| add(p, [s * h * x, h * y, 0.]);
            b.tube(
                Tile,
                col,
                &[
                    (q(neck, 0.893), 0.026 * h),
                    (q(0.384, 0.897), 0.042 * h),
                    (q(0.455, 0.747), 0.037 * h),
                    (q(0.357, 0.582), 0.035 * h),
                ],
                7,
            );
        }
    }
}

fn apothecary(b: &mut Batch, r: &mut Rng, shelf: Frame) {
    table(b, r, shelf, 2.26, 0.924);
    for s in [-1., 1.] {
        shelf.timber(b, OAK[2], [1.052 * s, 1.407, -0.312], [0.051, 0.972, 0.055]);
        shelf.rail(
            b,
            OAK[4],
            [1.052 * s, 1.628, -0.303],
            [1.052 * s, 1.889, -0.057],
            0.037,
            0.036,
        );
        shelf.timber(b, OAK[1], [1.052 * s, 1.886, -0.167], [0.061, 0.048, 0.358]);
    }
    b.rod(
        Wood,
        UMBER,
        shelf.at(-1.126, 1.88, -0.025),
        shelf.at(1.126, 1.88, -0.025),
        0.022,
        9,
    );
    let mut detail = Rng(r.0 ^ 0x7d436423);
    for i in 0..4 {
        let h = r.range(0.188, 0.307);
        jar(
            b,
            shelf.at(-0.385 + i as f32 * 0.256, 0.925, -0.141),
            h,
            r.pick(TILE),
            i % 2 == 0,
        );
    }
    for s in [-1., 1.] {
        produce::tray(
            b,
            &mut detail,
            shelf.shifted(s * 0.809, 0.924, 0.045, s * 0.059),
            if s > 0. { 1 } else { 3 },
        );
    }
    // Drying fennel and sweet peppers hang from the rail, in the deep
    // shade behind the fruit and outside the light's sightline.
    for i in 0..6 {
        let x = 0.308 * (i as f32 - 2.5) + detail.range(-0.048, 0.048);
        let neck = shelf.at(x, detail.range(1.644, 1.794), -0.022);
        b.rod(Cloth, CORD, shelf.at(x, 1.89, -0.025), neck, 0.005, 5);
        for j in 0..9 {
            let a = 2.4 * j as f32;
            let stem = add(
                neck,
                [a.sin() * 0.06, detail.range(-0.18, -0.064), a.cos() * 0.06],
            );
            let tip = add(
                stem,
                [
                    0.052 * a.sin(),
                    -detail.range(0.076, 0.152),
                    0.052 * a.cos(),
                ],
            );
            let col = detail.pick(HERBS);
            b.rod(Leaf, col, neck, stem, 0.003, 4);
            if i % 3 == 0 {
                let colour = detail.pick(&[0xcb4321, 0xb92721, 0x8e2018]);
                b.tube(
                    Paint,
                    colour,
                    &[(stem, 0.016), (lerp(stem, tip, 0.41), 0.019), (tip, 0.004)],
                    7,
                );
            } else {
                produce::blade(b, stem, tip, 0.025, col);
            }
        }
        b.rod(Cloth, CORD, add(neck, [0., -0.023, 0.]), neck, 0.014, 7);
    }
}

pub(super) fn stalls(b: &mut Batch, r: &mut Rng) {
    cloth::canopy(b, r);
    let front = Frame::new([3.78, 0., -6.769], -0.225);
    table(b, r, front, 1.70, 0.755);
    cloth::runner(b, front.shifted(-0.174, 0.755, 0., 0.), 0.459, RED);
    cloth::runner(b, front.shifted(-0.614, 0.755, 0., 0.), 0.361, LINEN);
    for (i, x) in [-0.571, -0.074, 0.446].into_iter().enumerate() {
        let y = if i < 2 { 0.763 } else { 0.755 };
        produce::tray(
            b,
            r,
            front.shifted(x, y, 0.109, [0.017, -0.031, 0.056][i]),
            [4, 0, 2][i],
        );
    }
    for i in 0..6 {
        let x = -0.668 + i as f32 * 0.261;
        let h = r.range(0.173, 0.285);
        jar(
            b,
            front.at(x, if i < 4 { 0.763 } else { 0.755 }, -0.223),
            h,
            r.pick(TILE),
            i % 2 == 0,
        );
    }
    let side = Frame::new([3.199, 0., -9.489], -1.506);
    table(b, r, side, 2.584, 0.727);
    cloth::runner(b, side.shifted(-0.765, 0.727, 0., 0.), 0.893, CANVAS);
    for i in 0..5 {
        let shelf = [0., 0., 0.045, 0.016, 0.][i];
        let base = if i < 2 { 0.735 } else { 0.727 };
        let x = i as f32 * 0.506 - 1.014;
        if shelf > 0. {
            side.timber(
                b,
                OAK[2],
                [x, base + shelf * 0.5, 0.058],
                [0.456, shelf, 0.382],
            );
        }
        produce::tray(
            b,
            r,
            side.shifted(
                x,
                base + shelf,
                [0.086, 0.012, 0.106, -0.028, 0.074][i],
                [0.052, -0.035, 0.024, -0.011, 0.069][i],
            ),
            i + 1,
        );
    }
    for (x, z, radius) in [
        (3.398, -7.638, 0.282),
        (4.013, -7.608, 0.258),
        (4.929, -6.622, 0.25),
        (4.116, -10.477, 0.287),
        (3.904, -9.591, 0.246),
    ] {
        well::tub(b, r, [x, 0., z], radius, 0.763, true);
    }
    for (x, z, h) in [
        (3.537, -5.519, 0.348),
        (4.429, -5.951, 0.418),
        (4.61, -5.589, 0.378),
        (4.115, -9.018, 0.62),
    ] {
        jar(
            b,
            [x, 0., z],
            h,
            r.pick(&[0x966444, 0x9f866b, 0x7d563c]),
            false,
        );
    }
    let p = [3.946, 0., -5.54];
    well::tub(b, r, p, 0.194, 0.384, false);
    produce::planter(b, r, add(p, [0., 0.364, 0.]));
    apothecary(b, r, Frame::new([4.951, 0., -9.314], -1.516));
    buildings::lamp(b, Frame::new([4.32, 1.29, -6.90], -0.5), false);
}
