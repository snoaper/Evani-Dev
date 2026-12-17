//! Small trades. Each piece stands on the one-cell cobble course.
use super::*;

fn tufts(g: &mut Yard, x: i32, z: i32) {
    for k in -3..4 {
        let q = fleck(g.seed, x + k, z) as i32;
        g.b(MOSS, [x + k, 1, z + q], [2, 1, 3]);
        if k % 2 != 0 {
            g.b(
                if q < 2 { HERB } else { MOSS },
                [x + k, 2, z + q],
                [1, 1 + q, 1],
            );
        }
    }
}

fn barrel(g: &mut Yard, [x, y, z]: [i32; 3], w: i32) {
    // Chamfer the stave ends, swell the belly and bind it with two
    // continuous iron hoops. Nested rings leave a proper open mouth.
    for (a, b, extra, metal) in [
        (0, 2, 0, false),
        (2, 1, 1, true),
        (3, 5, 1, false),
        (8, 1, 1, true),
        (9, 2, 0, false),
    ] {
        let r = w + extra;
        for i in -r..r {
            let taper = (i.abs().max((i + 1).abs()) - r + 2).max(0);
            let d = 2 * (r - taper);
            let tone = if metal {
                COAL
            } else {
                [BOARD, OAK, CEDAR, OAK][fleck(g.seed, x + i, z)]
            };
            g.b(tone, [x + i, y + a, z], [1, b, d]);
        }
    }
    g.b(BARK, [x, y + 10, z], [w * 2 - 4, 1, w * 2 - 4]);
    g.b(COAL, [x, y + 10, z], [w * 2 - 6, 1, w * 2 - 6]);
    for s in [-1, 1] {
        g.b(CEDAR, [x, y + 11, z + s * (w - 1)], [w * 2 - 5, 1, 1]);
    }
}

fn crate_box(g: &mut Yard, [x, y, z]: [i32; 3]) {
    g.b(BARK, [x, y, z], [8, 7, 8]);
    for i in [-3, -1, 1, 3] {
        g.b(
            if i > 0 { CEDAR } else { BOARD },
            [x + i, y, z - 4],
            [2, 7, 1],
        );
    }
    for i in [-4, 3] {
        g.b(OAK, [x + i, y, z], [1, 8, 9]);
        g.b(CEDAR, [x, y + 7, z + i], [8, 1, 1]);
    }
    for a in 0..6 {
        g.b(END, [x + a - 3, y + a + 1, z - 5], [2, 1, 1]);
    }
}

fn post(g: &mut Yard, [x, z]: [i32; 2], side: i32) {
    for a in 0..3 {
        for s in [-1, 1] {
            let q = (a % 2) * 2;
            g.b(
                STONE[fleck(g.seed, x + s, z + a)],
                [x + s * (2 - q), 1 + a * 3, z + s * q],
                [4 + q * 2, 3, 8 - q * 2],
            );
        }
    }
    g.b(CURB, [x, 10, z], [9, 1, 9]);
    let height = if side == 0 { 6 } else { 15 };
    g.b(OAK, [x, 11, z], [3, height, 3]);
    g.b(BOARD, [x, 12, z - 2], [1, height - 2, 1]);
    for y in [11, 7 + height, 10 + height] {
        g.b(if y == 22 { COAL } else { BARK }, [x, y, z], [4, 2, 4]);
    }
    if side == 0 {
        lantern(g, [x, 17, z]);
    } else {
        g.b(BOARD, [x + side * 2, 23, z], [9, 2, 3]);
        g.b(BARK, [x + side * 6, 22, z], [2, 4, 4]);
        g.b(BRASS, [x + side * 5, 20, z], [1, 3, 1]);
        lantern(g, [x + side * 5, 13, z]);
    }
    tufts(g, x - 4, z - 6);
    tufts(g, x + 3, z - 6);
}

pub(super) fn well(g: &mut Yard, [x, z]: [i32; 2]) {
    // Four offset rings of ashlar around an open water-filled shaft.
    for layer in 0..4 {
        let y = 1 + layer * 2;
        let outer: i32 = if layer == 3 { 12 } else { 11 };
        for r in -outer..outer {
            let d = outer - (r.abs().max((r + 1).abs()) - outer + 3).max(0);
            for s in [-1, 1] {
                let v = ((r + outer + layer * 3) / 5) * 5;
                let dye = if layer == 3 {
                    CURB
                } else {
                    STONE[fleck(g.seed, x + v, z + layer + s)]
                };
                g.b(dye, [x + r, y, z + s * d - i32::from(s > 0)], [1, 2, 1]);
                g.b(dye, [x + s * d - i32::from(s > 0), y, z + r], [1, 2, 1]);
            }
        }
        for r in -outer + 1..outer - 1 {
            let d = outer - 1 - (r.abs().max((r + 1).abs()) - outer + 4).max(0);
            g.b(
                if layer == 3 { CURB } else { STONE[1] },
                [x + r, y, z],
                [1, 2, 2 * d],
            );
        }
        g.b(AIR, [x, y, z], [15, 2, 15]);
    }
    g.b(Dye(R::Water, 0x567690), [x, 2, z], [15, 3, 15]);
    for side in [-1, 1] {
        let u = x + side * 9;
        g.b(OAK, [u, 9, z], [3, 14, 4]);
        g.b(CEDAR, [u, 10, z - 2], [1, 12, 1]);
        g.b(BARK, [u, 20, z], [4, 3, 13]);
        g.b(COAL, [u, 17, z], [4, 2, 4]);
        for s in [-1, 1] {
            for j in 0..3 {
                g.b(BOARD, [u, 17 + j, z + s * (j + 2)], [3, 2, 2]);
            }
        }
        tufts(g, u, z - 10);
        tufts(g, u + side * 3, z - 2);
    }
    g.b(OAK, [x, 17, z], [25, 2, 2]);
    g.b(BRASS, [x, 16, z], [4, 4, 4]);
    g.b(OAK, [x - 13, 15, z], [2, 5, 2]);
    g.b(CEDAR, [x - 14, 15, z], [3, 1, 2]);
    // Bucket suspended on a forked hemp handle.
    g.b(END, [x, 13, z], [1, 5, 1]);
    for s in [-1, 1] {
        g.b(END, [x + s, 13, z], [2, 1, 1]);
        g.b(END, [x + s * 2, 11, z], [1, 3, 1]);
        for j in 0..4 {
            let a = z + s * (9 - j * 2);
            let y = 22 + j * 2;
            g.b(BARK, [x, y, a], [27, 2, 3]);
            for k in -3..=3 {
                g.b(
                    ROOF[fleck(g.seed, x + k, z + j + s)],
                    [x + 4 * k, y + 1, a],
                    [4, 2, 3],
                );
            }
            g.b(BOARD, [x, y + 1, a + s * 2], [28, 1, 1]);
            for t in [-1, 1] {
                g.b(CEDAR, [x + t * 14, y, a], [1, 2, 3]);
            }
        }
    }
    g.b(OAK, [x, 8, z], [6, 4, 5]);
    for y in [8, 11] {
        g.b(COAL, [x, y, z], [6, 1, 6]);
    }
    g.b(BARK, [x, 11, z], [4, 1, 4]);
    g.b(BARK, [x, 29, z], [30, 2, 5]);
    g.b(BOARD, [x, 31, z], [30, 2, 3]);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Trade {
    Greengrocer,
    Porter,
    Baker,
    Customer,
}

fn resident(g: &mut Yard, [x, z]: [i32; 2], trade: Trade) {
    let apron = matches!(trade, Trade::Greengrocer | Trade::Baker);
    let hair = if apron { BARK } else { OAK };
    let shirt = if apron { PLUM } else { BOARD };
    let dir = if matches!(trade, Trade::Customer | Trade::Porter) {
        1
    } else {
        -1
    };
    for side in [-1, 1] {
        let u = x + 2 * side;
        let stride = if trade == Trade::Greengrocer { 0 } else { side };
        g.b(COAL, [u, 1, z + stride], [3, 3, 5]);
        g.b(BARK, [u, 3, z + stride], [3, 4, 3]);
        g.b(OAK, [u, 4, z + stride], [3, 1, 4]);
        g.b(COAL, [u, 6, z], [3, 3, 3]);
    }
    g.b(shirt, [x, 8, z], [7, 7, 5]);
    g.b(if apron { IVORY } else { CEDAR }, [x, 13, z], [8, 2, 4]);
    g.b(BARK, [x, 9, z], [8, 1, 6]);
    g.b(BRASS, [x, 9, z - 3], [2, 1, 1]);
    if apron {
        g.b(PLUM, [x, 4, z], [9, 5, 6]);
        g.b(PLASTER, [x, 5, z - 3], [7, 6, 2]);
        g.b(IVORY, [x, 10, z - 3], [4, 4, 1]);
        g.b(CEDAR, [x, 6, z - 4], [7, 1, 1]);
    }
    for s in [-1, 1] {
        let u = x + 4 * s;
        g.b(PLASTER, [u, 10, z], [2, 4, 4]);
        g.b(IVORY, [u, 10, z - 1], [2, 2, 4]);
        g.b(PEACH, [u, 8, z - 2], [2, 3, 2]);
        g.b(PEACH, [x + s * 3, 16, z], [2, 2, 2]);
    }
    g.b(PEACH, [x, 15, z], [7, 6, 6]);
    g.b(hair, [x, 20, z], [8, 2, 7]);
    g.b(hair, [x, 16, z + 2], [8, 5, 2]);
    g.b(hair, [x - dir * 3, 18, z - 1], [2, 3, 5]);
    g.b(hair, [x + dir, 19, z - 3], [3, 2, 1]);
    for s in [-1, 1] {
        g.b(COAL, [x + 2 * s, 17, z - 3], [1, 2, 1]);
        g.b(IVORY, [x + 2 * s, 18, z - 3], [1, 1, 1]);
    }
    g.b(PEACH, [x, 16, z - 4], [1, 1, 1]);
    if trade == Trade::Baker {
        g.b(IVORY, [x, 21, z], [9, 2, 8]);
        g.b(PLASTER, [x, 23, z], [7, 2, 6]);
        g.b(END, [x, 9, z - 5], [9, 4, 5]);
        for j in -1..=1 {
            g.b(CEDAR, [x + 3 * j, 12, z - 5], [2, 2, 4]);
            g.b(GOLD, [x + 3 * j, 14, z - 5], [1, 1, 3]);
        }
    } else if trade == Trade::Porter {
        g.b(BARK, [x, 14, z + 4], [6, 1, 2]);
        g.b(BOARD, [x, 9, z + 4], [7, 5, 4]);
        g.b(BARK, [x, 16, z], [7, 1, 7]);
    } else if trade == Trade::Customer {
        g.b(OAK, [x, 21, z], [9, 1, 7]);
        g.b(BOARD, [x, 22, z], [7, 1, 6]);
    }
}

pub(super) fn stall(g: &mut Yard, [x, z]: [i32; 2]) {
    let x = x - 3;
    resident(g, [x + 3, z + 2], Trade::Greengrocer);
    for s in [-1, 1] {
        for t in [-1, 1] {
            let u = x + s * 13;
            let v = z + t * 8;
            g.b(OAK, [u, 1, v], [3, 27, 3]);
            g.b(BOARD, [u, 2, v - 1], [1, 23, 1]);
            for j in 0..5 {
                g.b(BOARD, [u - j * s, 18 + j, v], [2, 2, 2]);
            }
            g.b(BARK, [u, 1, v], [4, 2, 4]);
        }
        g.b(OAK, [x, 24, z + s * 8], [29, 2, 3]);
        g.b(OAK, [x + s * 13, 28, z], [2, 4, 3]);
    }
    // Sun-faded striped canvas with a folded scallop on both hems. The
    // curved profile is stepped in the depth axis to keep the stripes
    // continuous over the ridge and down both sides.
    for i in -4i32..=4 {
        let u = x + 4 * i;
        let red = i % 2 == 0;
        let cloth = if red { RED } else { IVORY };
        let fold = if red {
            RED_FOLD
        } else {
            Dye(R::Cloth, 0xdeccad)
        };
        for s in [-1, 1] {
            for j in 0..6 {
                let h = 32 - [0, 1, 2, 3, 4, 6][j];
                let v = z + s * (j as i32 * 2 + 1);
                g.b(cloth, [u, h, v], [4, 2, 2]);
                g.b(fold, [u - 2, h, v], [1, 2, 2]);
            }
            g.b(cloth, [u, 24, z + s * 12], [4, 4, 2]);
            g.b(fold, [u, 23, z + s * 12], [3, 1, 2]);
        }
    }
    // Wooden counter, slatted front, three deep produce trays.
    g.b(BARK, [x, 1, z - 8], [26, 7, 7]);
    for i in -6..=6 {
        let u = x + 2 * i;
        g.b(
            if i % 2 == 0 { BOARD } else { OAK },
            [u, 2, z - 11],
            [2, 6, 1],
        );
    }
    g.b(CEDAR, [x, 8, z - 8], [29, 2, 9]);
    for i in -1..=1 {
        let u = x + i * 8;
        g.b(BARK, [u, 10, z - 8], [8, 1, 6]);
        g.b(END, [u, 10, z - 11], [8, 1, 1]);
        for j in -1..=1 {
            for k in [-1, 1] {
                let color = match i {
                    1 => RED,
                    0 => Dye(R::Cloth, 0xd95411),
                    _ => HERB,
                };
                let a = u + j * 2;
                let h = 11 + i32::from(j == 0);
                g.b(color, [a, h, z - 8 + k], [2, 2, 2]);
                if j == 0 {
                    g.b(
                        if i < 0 { LIME } else { GOLD },
                        [a, h + 1, z - 8 + k],
                        [1, 1, 1],
                    );
                    g.b(LEAF, [a + 1, h + 2, z - 8 + k], [1, 1, 1]);
                }
            }
        }
    }
    crate_box(g, [x + 11, 1, z - 14]);
    crate_box(g, [x + 12, 9, z - 13]);
    crate_box(g, [x - 10, 1, z + 4]);
    barrel(g, [x + 15, 1, z + 9], 5);
    tufts(g, x - 13, z - 11);
}

pub(super) fn square(g: &mut Yard) {
    post(g, [239, 440], 0);
    post(g, [161, 435], -1);
    post(g, [254, 517], -1);
    post(g, [101, 511], 1);
    barrel(g, [177, 1, 435], 5);
    barrel(g, [186, 1, 427], 4);
    flowers(g, [225, 1, 459], 5, true);
    tufts(g, 214, 454);
    tufts(g, 231, 453);
    resident(g, [235, 511], Trade::Customer);
    resident(g, [249, 524], Trade::Porter);
    resident(g, [181, 477], Trade::Baker);
    for (x, z) in [(101, 520), (283, 514), (297, 483), (121, 509), (229, 527)] {
        tufts(g, x, z);
        tufts(g, x + 2, z - 3);
    }
}
