//! Ember Reach scenery, assembled around the playable route.
use super::{
    District, Parts, R,
    models::{lantern, run},
};
use evani_world_engram::Definition;

pub(super) fn build(o: &mut Parts, d: District, w: &Definition) {
    match d {
        District::Overlook => {}
        District::Bend => bend(o),
        District::Crossing => mine(o, w.stream("mine")),
        District::Market => market(o),
    }
}

fn crystals(o: &mut Parts, [x, y, z]: [i32; 3], warm: bool) {
    for (dx, dz, h, width) in [(-5, 1, 6, 3), (0, 0, 11, 5), (5, 2, 4, 4)] {
        let role = if warm { R::Glow } else { R::Mist };
        let body = run(o, role, [x + dx, y, z + dz], [width, h, width]);
        if !warm {
            body.color = if dx == 0 {
                [0.16, 1.35, 1.98, 1.]
            } else {
                [0.12, 0.86, 1.32, 1.]
            };
        }
        let tip = run(o, role, [x + dx, y + h, z + dz], [width - 2, 2, width - 2]);
        if !warm {
            tip.color = [0.89, 1.84, 2.38, 1.];
        }
    }
}

fn mine(o: &mut Parts, seed: u32) {
    // The terraced back cliff, broken into courses of different depths.
    // The wider, paler recess between the shafts frames the silhouette.
    for i in 0i32..13 {
        let x = -184 + 16 * i;
        let deep = (4..=8).contains(&i);
        let mut y = -12;
        let mut k = seed.wrapping_add(i as u32);
        while y < 80 {
            k = k.wrapping_mul(1664525).wrapping_add(1013904223);
            let h = (12 + 4 * ((k >> 26) % 3) as i32).min(80 - y);
            let depth = (if deep { 12 } else { 24 }) + 4 * ((k >> 20) % 4) as i32;
            let tone = 0.8 + ((k >> 12) % 9) as f32 * 0.04;
            let slab = run(o, R::Rock, [x, y, 208 + depth / 2], [16, h, depth]);
            slab.color = if deep {
                [0.72 * tone, 1.23 * tone, 1.74 * tone, 1.]
            } else {
                [0.47 * tone, 0.62 * tone, 0.94 * tone, 1.]
            };
            y += h;
        }
    }
    // A spill through a fissure and its froth at the bottom of the shaft.
    for (x, y) in [(-77, 53), (-73, 62), (-69, 50)] {
        run(o, R::Water, [x, 0, 234], [4, y, 4]).color = [0.48, 1.1, 1.46, 1.];
        run(o, R::Mist, [x, 6, 237], [4, 3, 4]).color = [0.61, 0.9, 1.13, 1.];
    }
    run(o, R::Rock, [-73, 62, 233], [22, 5, 12]);
    // Dark outriggers and brackets carrying the lights. All structures stop
    // short of z=17.46, the back edge of the walkable ledges.
    for (x, side) in [(-164, 1), (-16, -1)] {
        run(o, R::Rock, [x, -12, 263], [14, 31, 14]);
        run(o, R::Wood, [x, 19, 263], [7, 50, 7]);
        for y in [21, 57, 66] {
            run(o, R::Ink, [x, y, 263], [9, 2, 9]);
        }
        run(o, R::Wood, [x + side * 11, 69, 263], [35, 6, 8]);
        run(o, R::Wood, [x, 75, 263], [9, 5, 9]);
        run(o, R::Cloth, [x + side * 11, 70, 268], [33, 2, 2]);
        for j in 0..4 {
            run(
                o,
                R::Wood,
                [x + side * (4 + j * 3), 57 + j * 3, 263],
                [4, 3, 5],
            );
        }
        let end = x + side * 23;
        run(o, R::Trim, [end, 52, 263], [1, 17, 1]);
        lantern(o, [end, 42, 263]);
        // Stepped overhang and moss roots above each support.
        for j in 0..4 {
            let tx = x + side * (j * 8 - 4);
            let h = 8 + (3 - j) * 4;
            run(o, R::Rock, [tx, 80 - h, 251], [8, h, 12]).color = [0.51, 0.59, 0.8, 1.];
            let dy = if j % 2 == 0 { 9 } else { 5 };
            run(o, R::Leaf, [tx, 80 - h - dy, 256], [3, dy, 3]);
            run(o, R::Ground, [tx + 2, 82 - h - dy, 257], [2, 3, 2]);
        }
    }
    for (x, y, z, w, warm) in [
        (-165, 26, 250, 30, false),
        (-127, 15, 254, 26, true),
        (-102, 6, 261, 23, false),
        (-72, 3, 263, 18, true),
        (-50, 16, 254, 20, false),
        (-13, 25, 250, 23, true),
        (-109, 44, 237, 19, true),
        (-54, 49, 240, 23, false),
    ] {
        let base = if y > 36 { y - 5 } else { -12 };
        run(o, R::Rock, [x, base, z], [w, y - base, 12]).color = [0.69, 0.79, 1.09, 1.];
        if y > 36 {
            run(o, R::Rock, [x, y - 8, z - 14], [w - 6, 3, 24]);
        }
        crystals(o, [x, y, z], warm);
    }
    // Edge tufts and hanging tendrils identify the lip of each bank.
    for (x, side) in [(-116, -1), (-62, 1)] {
        for j in 0..6 {
            let tx = x + side * (4 + j * 7);
            run(o, R::Leaf, [tx, 9, 323], [4, 3 + (j % 3), 4]);
            run(o, R::Ground, [tx + 2, 10, 324], [2, 4 + (j % 2), 2]);
            if j % 2 == 1 {
                run(o, R::Ground, [tx, 10, 327], [2, 1, 7]);
                run(o, R::Leaf, [tx, -6, 330], [2, 16, 2]);
                run(o, R::Ground, [tx + 1, 0, 331], [3, 4, 2]);
            }
        }
    }
}

fn market(o: &mut Parts) {
    for (x, z) in [(129, 448), (117, 453), (284, 469)] {
        run(o, R::Wood, [x, 1, z], [10, 14, 10]);
        for y in [2, 11] {
            run(o, R::Ink, [x, y, z], [11, 2, 11]);
        }
        run(o, R::Cloth, [x, 15, z], [9, 1, 9]);
        run(o, R::Trim, [x + 2, 16, z], [2, 1, 2]);
    }
    for (x, z) in [(184, 471), (244, 498)] {
        run(o, R::Rock, [x, 1, z], [22, 4, 13]);
        run(o, R::Wall, [x, 5, z], [24, 2, 15]);
        for j in -2..=2 {
            let u = x + j * 4;
            run(o, R::Leaf, [u, 7, z], [4, 4, 9]);
            run(o, R::Ground, [u, 11, z], [2, 3, 2]);
            run(o, R::Accent, [u, 14, z], [3, 2, 3]).color = if j % 2 == 0 {
                [1.21, 0.17, 0.19, 1.]
            } else {
                [1.24, 1.17, 0.65, 1.]
            };
        }
    }
}

// Ochre and ivory waymarkers planted beyond the circuit fence. The
// oncoming driver sees the arrows pointing into the right-hand bend.
fn bend(o: &mut Parts) {
    for (x, z) in [(468, -213), (452, -126), (405, -46)] {
        run(o, R::Wood, [x, 0, z], [4, 20, 4]);
        run(o, R::Roof, [x, 20, z], [28, 14, 3]);
        run(o, R::Accent, [x, 21, z - 2], [26, 12, 1]).color = [1.29, 1.10, 0.84, 1.];
        for s in [-1, 1] {
            for j in -2i32..=2 {
                let u = x + s * 6 - 3 + j.abs() * 2;
                run(o, R::Cloth, [u, 26 + j * 2, z - 3], [5, 2, 1]).color = [1.32, 0.46, 0.35, 1.];
            }
        }
        run(o, R::Trim, [x, 34, z], [30, 1, 4]);
    }
}
