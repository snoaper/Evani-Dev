//! Timber frames and the square's connected inn and guild porch.
use super::*;
use evani_world_engram::building::House;

/// Cross roof with a carved verge on both ends. The roof can also run
/// across the street front, leaving a broad shingled slope behind dormers.
fn roof(g: &mut Yard, [x, y, z]: [i32; 3], half: i32, length: i32, across: bool) {
    let pos = |a, b, c| {
        if across {
            [x + c, y + b, z + a]
        } else {
            [x + a, y + b, z + c]
        }
    };
    let size = |a, b, c| if across { [c, b, a] } else { [a, b, c] };
    let pitch = if across { 3 } else { 4 };
    let count = half / 4;
    for k in 0..count {
        let span = half - k * 4;
        let h = k * pitch;
        // Stepped gable infill, stopped just short of the rake.
        g.b(
            PLASTER,
            pos(0, h, 0),
            size((2 * span - 8).max(2), pitch, length - 10),
        );
        for s in [-1, 1] {
            let t = s * (span - 2);
            g.b(BARK, pos(t, h, 0), size(4, pitch, length));
            g.b(OAK, pos(t, h + 1, 0), size(4, pitch - 1, length));
            // Overlapping courses with staggered butt joints and a lip.
            let mut start = -length / 2;
            while start < length / 2 {
                let w = if start == -length / 2 && k % 2 != 0 {
                    3
                } else {
                    6
                };
                let w = w.min(length / 2 - start);
                let tint = fleck(g.seed, x + t + start, z + k);
                let a = start + w / 2;
                g.b(ROOF[tint], pos(t, h + 1, a), size(5, pitch, w));
                g.b(
                    if tint == 0 { OAK } else { BOARD },
                    pos(t + 2 * s, h + pitch, a),
                    size(1, 1, w),
                );
                start += w;
            }
            for end in [-1, 1] {
                let q = end * (length / 2 - 1);
                g.b(BARK, pos(t - s * 2, h - 2, q), size(5, 3, 4));
                g.b(BOARD, pos(t, h, q), size(5, pitch + 1, 4));
                g.b(CEDAR, pos(t + s, h + pitch, q), size(4, 1, 4));
                if k % 2 == 0 {
                    g.b(OAK, pos(t, h + 1, q + 2 * end), size(2, 2, 2));
                }
            }
        }
    }
    let top = count * pitch;
    g.b(BARK, pos(0, top - 1, 0), size(9, 3, length + 3));
    g.b(BOARD, pos(0, top + 2, 0), size(7, 2, length + 4));
    for e in [-1, 1] {
        g.b(
            ROOF[1],
            pos(0, top + 3, e * (length / 2 + 1)),
            size(7, 3, 5),
        );
        g.b(CEDAR, pos(0, top + 6, e * (length / 2 + 1)), size(5, 1, 4));
    }
}

fn chimney(g: &mut Yard, [x, y, z]: [i32; 3]) {
    for k in 0..8 {
        for s in [-1, 1] {
            let (p, r) = if k % 2 == 0 {
                ([x + 2 * s, y + k * 4, z], [4, 4, 8])
            } else {
                ([x, y + k * 4, z + 2 * s], [8, 4, 4])
            };
            g.b(STONE[fleck(g.seed, x + k, z + s)], p, r);
        }
    }
    g.b(STONE[0], [x, y + 27, z], [10, 2, 10]);
    g.b(CURB, [x, y + 29, z], [11, 3, 11]);
    g.b(COAL, [x, y + 32, z], [6, 1, 6]);
}

fn pane(g: &mut Yard, [x, y, z]: [i32; 3], flower_box: bool) {
    // Mortised frame and recessed four-light casement.
    g.b(OAK, [x, y - 2, z], [14, 15, 4]);
    g.b(BARK, [x, y - 1, z - 1], [12, 12, 4]);
    g.b(AIR, [x, y, z - 3], [10, 10, 5]);
    g.b(FIRE, [x, y, z - 1], [10, 10, 1]);
    for s in [-1, 1] {
        g.b(BOARD, [x + 6 * s, y - 1, z - 3], [2, 12, 2]);
        g.b(BARK, [x + 7 * s, y + 8, z - 3], [2, 3, 3]);
    }
    g.b(OAK, [x, y, z - 2], [1, 10, 1]);
    g.b(OAK, [x, y + 5, z - 2], [10, 1, 1]);
    g.b(BRASS, [x, y + 5, z - 3], [1, 1, 1]);
    g.b(BARK, [x, y + 11, z - 2], [16, 2, 5]);
    g.b(BOARD, [x, y + 13, z - 2], [16, 1, 6]);
    g.b(CEDAR, [x, y - 2, z - 3], [16, 2, 6]);
    if flower_box {
        flowers(g, [x, y - 7, z - 5], 4, false);
    }
}

pub(super) fn banner(g: &mut Yard, [x, y, z]: [i32; 3]) {
    g.b(CEDAR, [x, y + 17, z], [15, 1, 2]);
    for sign in [-1, 1] {
        g.b(GOLD, [x + sign * 7, y + 16, z], [2, 3, 3]);
        g.b(PLUM, [x + sign * 3, y + 15, z - 1], [2, 4, 1]);
    }
    for i in -5i32..=5 {
        let q = i.abs();
        let depth = z - 1 - i32::from(q == 3 || q == 2);
        let edge = q / 2;
        g.b(GOLD, [x + i, y + edge, depth], [1, 16 - edge, 1]);
        if q < 5 {
            g.b(
                if q < 3 { PURPLE } else { PLUM },
                [x + i, y + edge + 1, depth],
                [1, 15 - edge, 1],
            );
        }
    }
    // Woven wheat sheaf in the lower field.
    g.b(GOLD, [x, y + 4, z - 3], [1, 7, 1]);
    for s in [-1, 1] {
        g.b(GOLD, [x + s, y + 5, z - 3], [1, 3, 1]);
        g.b(GOLD, [x + s * 2, y + 7, z - 3], [1, 2, 1]);
    }
    g.b(BRASS, [x, y - 1, z - 1], [1, 2, 1]);
}

fn foundation(g: &mut Yard, x: i32, z: i32, w: i32) {
    for k in 0..3 {
        let mut a = 0;
        while a < w + 2 {
            let len = if k == 1 && a == 0 { 4 } else { 8 };
            let len = len.min(w + 2 - a);
            let u = x - w / 2 - 1 + a + len / 2;
            g.b(
                STONE[fleck(g.seed, u, z + k)],
                [u, 1 + 3 * k, z],
                [len, 3, 56],
            );
            a += len;
        }
    }
    g.b(CURB, [x, 10, z], [w + 3, 1, 57]);
    g.b(BARK, [x, 11, z], [w + 2, 3, 56]);
}

fn frame(g: &mut Yard, [x, y, z]: [i32; 3], height: i32) {
    g.b(BARK, [x, y, z], [5, height, 5]);
    g.b(OAK, [x, y, z - 2], [3, height, 2]);
    for h in [y, y + height - 5] {
        g.b(BOARD, [x, h, z], [6, 2, 6]);
        g.b(BARK, [x, h + 2, z], [7, 1, 7]);
        g.b(BRASS, [x, h + 1, z - 4], [1, 1, 1]);
    }
    for s in [-1, 1] {
        for j in 0..4 {
            g.b(
                OAK,
                [x + s * (j * 2 + 2), y + height - 11 + j * 2, z],
                [3, 4, 3],
            );
        }
    }
}

fn guild_entry(g: &mut Yard, [x, z]: [i32; 2]) {
    // The oak double doors are set at the back of a real barrel-vaulted
    // opening. Cut the side cheeks successively narrower towards its crown.
    g.b(PLASTER, [x, 1, z + 8], [57, 48, 22]);
    g.b(BARK, [x, 40, z - 3], [59, 4, 6]);
    g.b(CEDAR, [x, 43, z - 6], [60, 1, 2]);
    for (delta, rise, w) in [(0, 28, 30), (28, 3, 26), (31, 3, 22), (34, 2, 14)] {
        g.b(AIR, [x, 9 + delta, z], [w, rise, 30]);
    }
    g.b(BARK, [x, 9, z + 11], [28, 32, 4]);
    for k in -6i32..6 {
        let y = if k.abs() > 4 { 26 } else { 30 };
        g.b(
            if k % 3 == 0 { BOARD } else { OAK },
            [x + k * 2 + 1, 9, z + 8],
            [2, y, 2],
        );
    }
    for y in [12, 22, 32] {
        for s in [-1, 1] {
            g.b(BARK, [x + s * 6, y, z + 6], [11, 2, 2]);
            for i in [3, 9] {
                g.b(BRASS, [x + s * i, y + 1, z + 5], [1, 1, 1]);
            }
        }
    }
    g.b(BARK, [x, 9, z + 6], [1, 30, 1]);
    for s in [-1, 1] {
        g.b(GOLD, [x + s * 2, 21, z + 5], [2, 2, 2]);
        frame(g, [x + s * 17, 9, z - 4], 29);
        g.b(BARK, [x + s * 15, 9, z + 3], [2, 28, 13]);
        for j in 0..4 {
            let a = x + s * (15 - 3 * j);
            let y = 35 + 3 * j;
            g.b(OAK, [a, y, z - 4], [6, 4, 8]);
            g.b(BOARD, [a, y, z - 9], [5, 4, 3]);
            g.b(CEDAR, [a, y + 3, z - 10], [5, 1, 2]);
            g.b(BRASS, [a, y + 1, z - 11], [1, 1, 1]);
        }
        g.b(BARK, [x + s * 25, 11, z - 4], [4, 30, 4]);
        g.b(OAK, [x + s * 25, 37, z - 8], [2, 2, 8]);
        banner(g, [x + s * 25, 19, z - 11]);
        g.b(IRON, [x + s * 11, 34, z - 1], [1, 6, 1]);
        lantern(g, [x + s * 11, 27, z - 1]);
        flowers(g, [x + s * 26, 1, z - 11], 4, false);
    }
    g.b(OAK, [x, 44, z - 6], [11, 4, 9]);
    g.b(CEDAR, [x, 47, z - 10], [11, 1, 3]);
    g.b(BRASS, [x, 43, z - 11], [3, 5, 2]);
    g.b(COAL, [x, 37, z - 6], [1, 7, 1]);
    lantern(g, [x, 31, z - 6]);
    // Three ashlar steps with slightly wider coping, stone newels and a
    // full landing up to the threshold.
    for j in 0..3 {
        let width = 36 - j * 2;
        let y = 1 + j * 3;
        let end = z - 20 + j * 4;
        g.b(STONE[1], [x, y, end + 14], [width, 2, 28]);
        g.b(CURB, [x, y + 2, end + 14], [width, 1, 29]);
        for s in [-1, 1] {
            g.b(STONE[2], [x + s * 18, y, end + 3], [4, 5, 5]);
            g.b(CURB, [x + s * 18, y + 5, end + 3], [5, 1, 5]);
        }
    }
}

fn guild(g: &mut Yard, [cx, z]: [i32; 2], half: i32, extra: i32) {
    let left = cx + half + extra;
    let right = cx - half;
    let mid = (left + right) / 2;
    let width = left - right;
    let f = z - 27;
    let gate = (mid + 14).min(left - 34);
    g.b(PLASTER, [mid, 9, z], [width, 37, 54]);
    foundation(g, mid, z, width);
    g.b(BARK, [mid, 38, z], [width + 2, 4, 56]);
    for x in [right + 2, left - 2, gate - 31] {
        frame(g, [x, 10, f], 31);
    }
    roof(g, [mid, 41, z], 36, width + 12, true);
    for s in [-1, 1] {
        let wx = if s < 0 { right + 12 } else { left - 9 };
        let bay_z = f - 3;
        g.b(PLASTER, [wx, 11, bay_z], [21, 27, 10]);
        for a in [-1, 1] {
            frame(g, [wx + a * 10, 10, bay_z - 5], 28);
        }
        g.b(BARK, [wx, 36, bay_z - 5], [25, 3, 9]);
        pane(g, [wx, 18, bay_z - 5], false);
        for j in 0..5 {
            g.b(
                ROOF[(j % 4) as usize],
                [wx, 38 + j * 3, bay_z - 11 + j * 4],
                [28, 3, 5],
            );
            g.b(BOARD, [wx, 39 + j * 3, bay_z - 13 + j * 4], [28, 1, 2]);
        }
        flowers(g, [wx, 1, bay_z - 12], 4, false);
    }
    // Small loft over the west shop. Its cheek walls penetrate the roof
    // and its own ridge runs back into the main roof at right angles.
    if gate - right >= 60 {
        let attic = right + 15;
        g.b(PLASTER, [attic, 46, f + 9], [18, 16, 24]);
        g.b(BARK, [attic, 49, f - 3], [20, 3, 4]);
        for s in [-1, 1] {
            g.b(OAK, [attic + s * 8, 49, f - 3], [3, 15, 4]);
        }
        roof(g, [attic, 62, f + 8], 12, 32, false);
        pane(g, [attic, 52, f - 4], false);
    }
    // The high transverse gable and its returned eaves stand forward of
    // the lower roof. Knees flank the attic casement.
    let porch = f - 5;
    roof(g, [gate, 48, porch + 13], 32, 48, false);
    let face = porch - 6;
    for sign in [-1, 1] {
        g.b(BARK, [gate + sign * 10, 48, face], [3, 18, 4]);
        for k in 0..5 {
            g.b(
                OAK,
                [gate + sign * (10 + 2 * k), 49 + 2 * k, face],
                [3, 4, 3],
            );
        }
    }
    g.b(OAK, [gate, 65, face], [3, 12, 4]);
    pane(g, [gate, 53, face], false);
    chimney(g, [gate - 20, 57, z + 2]);
    chimney(g, [left - 10, 46, z + 11]);
    guild_entry(g, [gate, porch]);
}

fn cottage(g: &mut Yard, [x, z]: [i32; 2], h: i32, tiers: i32) {
    let front = z - 27;
    let eaves = if tiers == 1 {
        39
    } else {
        47 + (tiers - 2) * 16
    };
    foundation(g, x, z, 2 * h);
    g.b(PLASTER, [x, 12, z], [2 * h, eaves - 10, 54]);
    for sign in [-1, 1] {
        frame(g, [x + sign * (h - 2), 11, front], eaves - 10);
        frame(g, [x + sign * (h - 2), 11, z + 26], eaves - 10);
    }
    for y in [eaves - 3, 12] {
        g.b(BARK, [x, y, z], [h * 2 + 1, 3, 56]);
    }
    roof(g, [x, eaves, z], (h + 5) / 4 * 4, 68, false);
    chimney(g, [x + h / 2, eaves + 3, z + 3]);
    let attic = front - 2;
    g.b(BARK, [x, eaves + 9, attic], [3, (h - 12).max(4), 3]);
    g.b(OAK, [x, eaves - 2, attic], [h * 2, 3, 4]);
    for sign in [-1, 1] {
        for j in 0..(h / 6) {
            g.b(
                BARK,
                [x + sign * (9 + 2 * j), eaves + j * 2, attic],
                [3, 4, 3],
            );
        }
    }
    if h >= 23 {
        pane(g, [x, eaves + 4, attic], true);
    }
    let door = x + h / 4;
    g.b(BARK, [door, 1, front - 1], [16, 30, 5]);
    for i in -3..3 {
        g.b(
            if i % 2 == 0 { BOARD } else { OAK },
            [door + i * 2 + 1, 2, front - 4],
            [2, 25, 2],
        );
    }
    for y in [4, 20] {
        g.b(COAL, [door, y, front - 5], [13, 1, 1]);
    }
    g.b(GOLD, [door - 4, 14, front - 6], [2, 2, 2]);
    g.b(STONE[3], [door, 1, front - 6], [18, 2, 6]);
    g.b(BOARD, [door, 29, front - 3], [21, 2, 9]);
    if h >= 24 {
        pane(g, [x - h / 2, 18, front], true);
        if tiers > 1 {
            pane(g, [x + h * 2 / 3, 19, front], false);
            g.b(OAK, [x, 33, front], [h * 2, 3, 3]);
            for side in [-1, 1] {
                g.b(OAK, [x + side * h / 2, 35, front], [3, eaves - 35, 3]);
            }
        }
    }
    g.b(OAK, [door + 10, 29, front - 6], [3, 2, 7]);
    lantern(g, [door + 10, 21, front - 9]);
    flowers(g, [x - h + 7, 1, front - 8], 3, false);
    // Side-wall timber sills and quoin stones wrap around the house.
    for s in [-1, 1] {
        for k in [-16, 0, 16] {
            let u = x + s * h;
            g.b(OAK, [u, 11, z + k], [3, eaves - 11, 4]);
            g.b(STONE[2], [u, 1, z + k], [4, 9, 6]);
        }
    }
}

pub(super) fn house(g: &mut Yard, h: &House, w: &Definition) {
    let [x, z] = h.at.map(|v| (v * 16.).round() as i32);
    let half = (h.width * 8.).round() as i32;
    if h.id == "inn" && half >= 36 {
        // Put the guild porch in the party-wall gap to the bakery. Keep
        // the western foundation and all four plot centres data-driven.
        let mut extra = 26;
        for neighbour in &w.buildings {
            if neighbour.at[0] > h.at[0] && (neighbour.at[1] - h.at[1]).abs() < 4. {
                let limit = ((neighbour.at[0] - neighbour.width / 2.) * 16.).floor() as i32;
                extra = extra.min((limit - x - half - 4).max(0));
            }
        }
        guild(g, [x, z], half, extra);
    } else {
        let tiers = i32::from(h.tiers());
        cottage(g, [x, z], half, tiers);
    }
}
