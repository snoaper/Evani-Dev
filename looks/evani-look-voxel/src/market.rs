//! Ember Reach's market district. Units throughout are Fine cubes. Stone,
//! timber, cloth and foliage use the established WK08 material roles.
mod frontage;
mod grid;
mod shops;
mod traders;
use super::{Parts, R};
use evani_render::mesh::MeshLibrary;
use evani_world_engram::Definition;
use grid::Yard;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Dye(R, u32);
const AIR: Dye = Dye(R::Ink, 0);
const COAL: Dye = Dye(R::Ink, 0x463b47);
const IRON: Dye = Dye(R::Ink, 0x6d6879);
const BARK: Dye = Dye(R::Wood, 0x633622);
const OAK: Dye = Dye(R::Wood, 0x996134);
const CEDAR: Dye = Dye(R::Cloth, 0xbd8a53);
const BOARD: Dye = Dye(R::Cloth, 0xa36c41);
const END: Dye = Dye(R::Cloth, 0xcca66e);
const ROOF: [Dye; 4] = [
    Dye(R::Roof, 0x784a36),
    Dye(R::Roof, 0x996140),
    Dye(R::Roof, 0xa36c41),
    Dye(R::Roof, 0x8a5434),
];
const STONE: [Dye; 4] = [
    Dye(R::Rock, 0x877486),
    Dye(R::Rock, 0x9c8794),
    Dye(R::Rock, 0xa89192),
    Dye(R::Rock, 0xb59fa7),
];
const CURB: Dye = Dye(R::Wall, 0xc2aaa5);
const PLASTER: Dye = Dye(R::Wall, 0xdeccad);
const IVORY: Dye = Dye(R::Accent, 0xe0d5a6);
const GOLD: Dye = Dye(R::Trim, 0xffcf40);
const BRASS: Dye = Dye(R::Trim, 0xccb972);
const FIRE: Dye = Dye(R::Glow, 0xffda61);
const PURPLE: Dye = Dye(R::Cloth, 0x8d50c3);
const PLUM: Dye = Dye(R::Cloth, 0x654b81);
const RED: Dye = Dye(R::Cloth, 0xce5248);
const RED_FOLD: Dye = Dye(R::Cloth, 0x97372f);
const MOSS: Dye = Dye(R::Leaf, 0x6b8033);
const HERB: Dye = Dye(R::Leaf, 0x989e42);
const LIME: Dye = Dye(R::Leaf, 0xcbd171);
const LEAF: Dye = Dye(R::Leaf, 0x4c662b);
const PEACH: Dye = Dye(R::Skin, 0xe0a279);

pub(super) fn roadside(
    parts: &mut Parts,
    lib: &mut MeshLibrary,
    w: &Definition,
    h: &evani_world_engram::building::House,
) -> Option<[f32; 2]> {
    let mut lot = h.clone();
    lot.width = match lot.form {
        evani_world_engram::building::Form::Tower => 3.125,
        evani_world_engram::building::Form::Shop => 5.625,
        evani_world_engram::building::Form::Cottage => 5.0,
    };
    let mut grid = Yard::roadside(w.stream("roadside") ^ u32::from(lot.tiers()));
    shops::house(&mut grid, &lot, w);
    let half = (lot.width * 8.).round() as i32;
    frontage::joinery(&mut grid, half, lot.tiers());
    // Open the rear shutters onto the gardens, with an oak divider and
    // pierced sill. Extra piers on the sidewalls support the projecting eaves.
    for sign in [-1, 1] {
        let x = sign * half / 2;
        grid.b(OAK, [x, 15, 27], [11, 15, 3]);
        grid.b(IVORY, [x, 17, 28], [9, 11, 2]);
        grid.b(BARK, [x, 17, 29], [1, 11, 2]);
        grid.b(BARK, [x, 22, 29], [9, 1, 2]);
        grid.b(STONE[2], [x, 14, 28], [13, 2, 6]);
        for wing in [-1, 1] {
            grid.b(MOSS, [x + wing * 7, 16, 28], [3, 14, 3]);
        }
    }
    if grid.finish(parts, lib) {
        Some([lot.width, 54. / 16.])
    } else {
        None
    }
}

fn fleck(v: u32, x: i32, z: i32) -> usize {
    let a = v ^ (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x85ebca6b);
    ((a ^ (a >> 16)).wrapping_mul(0x7feb352d) >> 30) as usize
}

fn lantern(g: &mut Yard, [x, y, z]: [i32; 3]) {
    g.b(BARK, [x, y, z], [6, 1, 6]);
    g.b(FIRE, [x, y + 1, z], [4, 4, 4]);
    for a in [-3, 2] {
        for b in [-3, 2] {
            g.b(OAK, [x + a, y + 1, z + b], [1, 4, 1]);
        }
    }
    for t in [-3, 2] {
        g.b(BRASS, [x + t, y + 3, z], [1, 1, 4]);
        g.b(BRASS, [x, y + 3, z + t], [4, 1, 1]);
    }
    g.b(OAK, [x, y + 5, z], [6, 1, 6]);
    g.b(BARK, [x, y + 6, z], [4, 1, 4]);
    g.b(BRASS, [x, y + 7, z], [2, 1, 2]);
}

fn flowers(g: &mut Yard, [x, y, z]: [i32; 3], n: i32, stone: bool) {
    let w = n * 4 + 2;
    g.b(if stone { STONE[1] } else { BOARD }, [x, y, z], [w, 4, 8]);
    g.b(
        if stone { CURB } else { CEDAR },
        [x, y + 4, z],
        [w + 2, 1, 10],
    );
    g.b(BARK, [x, y + 5, z], [w - 2, 1, 6]);
    for j in 0..n {
        let u = x + 4 * j - 2 * n + 2;
        g.b(
            if stone {
                STONE[fleck(g.seed, u, z)]
            } else {
                OAK
            },
            [u, y, z - 5],
            [3, 4, 1],
        );
        for s in [-1, 1] {
            let t = fleck(g.seed, u + s, z);
            let h = 2 + t as i32;
            g.b(
                [MOSS, HERB, LEAF, MOSS][t],
                [u, y + 6, z + s * 2],
                [4, h, 4],
            );
            g.b(
                if s < 0 { HERB } else { LIME },
                [u + s, y + h + 6, z + s * 2],
                [2, 2, 2],
            );
            if (j + s).rem_euclid(3) != 0 {
                g.b(
                    [RED, RED, GOLD, IVORY][t],
                    [u, y + h + 7, z + s * 2],
                    [3, 2, 3],
                );
                g.b(
                    if t == 2 { IVORY } else { RED },
                    [u, y + h + 9, z + s * 2],
                    [2, 1, 2],
                );
            }
        }
    }
}

/// Match the integer cell runs laid below, including the staggered end cells.
pub(super) fn paver_height(x: f32, z: f32) -> Option<f32> {
    let row = ((z * 16. - 379.) / 5.).floor();
    let west = 64. + (row % 2.) * 4.;
    ((0.0..52.0).contains(&row) && (west..west + 288.).contains(&(x * 16.))).then_some(1. / 16.)
}
fn paving(g: &mut Yard) {
    // Mottled pink cobble setts in a running bond. The walk surface
    // stays level throughout, with a second skin nowhere under it.
    let setts = [
        Dye(R::Road, 0xb59fa7),
        Dye(R::Road, 0xc2aaa5),
        Dye(R::Road, 0xcfa3a8),
        Dye(R::Road, 0xb0868f),
    ];
    for j in 0..52 {
        for i in 0..32 {
            let x = 68 + i * 9 + (j % 2) * 4;
            let z = 381 + j * 5;
            g.b(setts[fleck(g.seed, x, z)], [x, -1, z], [9, 2, 5]);
        }
    }
}

pub(super) fn build(o: &mut Parts, lib: &mut MeshLibrary, w: &Definition) -> bool {
    let mut g = Yard::new(w.stream("market"));
    paving(&mut g);
    for h in &w.buildings {
        shops::house(&mut g, h, w);
    }
    traders::well(&mut g, [144, 484]);
    if w.detail.town >= 2 {
        traders::stall(&mut g, [262, 458]);
    }
    if w.detail.town >= 3 {
        traders::square(&mut g);
    }
    g.finish(o, lib)
}
