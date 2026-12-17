//! Carved side casements and hanging signs. Carve through the same lattice
//! as the walls so the jambs and the underside of each sill remain visible.
use super::*;

pub(super) fn joinery(g: &mut Yard, half: i32, tiers: u8) {
    // Foundation runs are laid just above the market pavers in the square.
    // In the countryside, take them down into the soil instead.
    g.b(STONE[0], [0, -1, 0], [half * 2 + 2, 2, 56]);
    g.b(STONE[2], [half / 4, -1, -33], [18, 2, 6]);
    // The survey owns the new stand on this corner. Cut the old
    // freestanding trough and keep the masonry behind it intact.
    if tiers < 3 {
        g.b(AIR, [-half + 7, 1, -36], [18, 11, 14]);
    }
    for s in [-1, 1] {
        let x = half * s;
        for z in [-8, 8] {
            for storey in 0..tiers {
                let y = 18 + i32::from(storey) * 15;
                g.b(OAK, [x, y - 2, z], [4, 14, 12]);
                g.b(BARK, [x, y - 1, z], [4, 12, 10]);
                g.b(
                    if storey == 0 && z == 8 { FIRE } else { IVORY },
                    [x, y, z],
                    [4, 10, 8],
                );
                g.b(BARK, [x + 2 * s, y, z], [2, 11, 1]);
                g.b(BARK, [x + 2 * s, y + 5, z], [2, 1, 9]);
                g.b(CEDAR, [x, y - 2, z], [6, 2, 13]);
                g.b(BOARD, [x, y + 11, z], [6, 2, 12]);
            }
        }
    }
    if tiers == 2 {
        // Candy-striped weather hood with a stepped lower edge.
        for j in -4i32..=4 {
            let x = j * 4 - half / 2;
            let cloth = if j % 2 == 0 { RED } else { IVORY };
            for k in 0..5 {
                g.b(cloth, [x, 36 - k, -29 - k * 2], [4, 2, 2]);
            }
            g.b(cloth, [x, 30, -38], [4, 4, 1]);
            g.b(cloth, [x, 29, -38], [2, 1, 1]);
        }
        for x in [-half / 2 - 16, -half / 2 + 16] {
            g.b(BARK, [x, 31, -32], [2, 1, 11]);
        }
    } else if tiers == 3 {
        for sign in [-1, 1] {
            shops::banner(g, [sign * 14, 37, -31]);
            g.b(OAK, [sign * 14, 54, -29], [4, 2, 6]);
        }
    }
}
