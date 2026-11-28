//! The five OctoFight castle-courtyard scenes as 3D fine-block dioramas
//! (Evani Cinematic Pixel, WK10): the same objects the game's pixel bakes
//! are drawn from ([`super::objects`], built in code part by part), laid out
//! as the game's scenes lay them out (OctoFight
//! `assets/scenes/castle-courtyard/art/src/scenes/mod.rs`, world metres),
//! on a cobble floor of the same 5 cm cubes. The 2D sprites stay the game's
//! export; these are the Evani.commons items.
//!
//! Frame: metres, y up, the ground at y = 0, the scenes' front facing +z.

use super::mesh::Blocks;
use super::objects::{self, State, harbour, small, walls, yard};
use super::pal::*;
use super::vox::*;
use evani_procedural::{AssetInfo, Output, ParamSpec, ProcAsset, REALISM, Values};

/// The Cinematic Pixel style id.
pub const WK10: &str = "WK10";

/// A cobble floor from (x0, z0) to (x1, z1), one cube thick under y = 0:
/// rows of stones with dark joints, each stone a step lighter or darker;
/// inside `ring` (centre, radius) the stones are laid in rings round it.
fn cobbles(x0: f32, z0: f32, x1: f32, z1: f32, ring: Option<([f32; 2], f32)>, seed: i32) -> Model {
    let mut m = Model::new([x0, -VOX, z0], [x1, 0.0, z1]);
    m.part("A01");
    let paint = move |p: V3, _n: V3| -> (Mat, i8) {
        let (row, f_row, col, f_col, ringed) = match ring {
            Some((c, r)) if ((p[0] - c[0]).powi(2) + (p[2] - c[1]).powi(2)).sqrt() < r => {
                let (dx, dz) = (p[0] - c[0], p[2] - c[1]);
                let rr = (dx * dx + dz * dz).sqrt();
                let row = (rr / 0.3).floor();
                let around = dz.atan2(dx) * rr.max(0.3) / 0.32;
                let col = around.floor();
                (row as i32, rr / 0.3 - row, col as i32, around - col, 1)
            }
            _ => {
                let row = (p[2] / 0.25).floor();
                let off = rnd(row as i32, 0, seed) * 0.3;
                let u = (p[0] + off) / 0.3;
                (row as i32, p[2] / 0.25 - row, u.floor() as i32, u - u.floor(), 0)
            }
        };
        if f_row < 0.18 || f_col < 0.16 {
            return (COBBLE, -2);
        }
        let b = match hash(col, row, seed + ringed) % 7 {
            0 => -1,
            1 | 2 => 1,
            _ => 0,
        };
        (COBBLE, b)
    };
    m.fill(&Cube::span([x0, -VOX, z0], [x1, 0.0, z1]), &paint);
    m
}

/// Whether ground point (x, z) is inside the box.
fn inside(x: f32, z: f32, b: [f32; 4]) -> bool {
    x >= b[0] && x <= b[2] && z >= b[1] && z <= b[3]
}

/// A breakable prop's intact build by its object id.
fn prop(kind: &str) -> Option<Model> {
    objects::by_id(kind).map(|d| (d.build)(State::Intact, None))
}

// ---------- scene 1: walls, tower and gate ----------

fn walls_gate(b: &mut Blocks, v: &Values, seed: i32) {
    let tx = 3.2;
    b.add(&(objects::tower_gate::build)(State::Intact, None), [tx, 0.0, 0.0]);
    let ax = tx + objects::tower_gate::bp::WALL_END;
    b.add(&walls::arcade(State::Intact, None), [ax, 0.0, 0.0]);
    let kx = ax + walls::ARCADE_L;
    b.add(&walls::keep(State::Intact, None), [kx, 0.0, 0.0]);
    let ex = kx + walls::KEEP_L;
    let end = v.f("wall_end").max(0.5);
    b.add(&walls::plain_wall(end), [ex, 0.0, 0.0]);
    let gx = tx + objects::tower_gate::bp::GATE_X;
    let spots = [(gx - 2.4, 1.6), (gx + 2.3, 1.6), (kx + 2.6, 1.7), (kx + walls::KEEP_L - 2.6, 1.7)];
    let n = v.f("braziers").round().clamp(0.0, 4.0) as usize;
    for (k, (x, z)) in spots.iter().take(n).enumerate() {
        b.add(&small::brazier((k as u32 + seed as u32) % 3), [*x, 0.0, *z]);
    }
    let depth = v.f("floor").max(0.5);
    b.add(&cobbles(-0.5, -walls::bp::T, ex + end, depth, None, seed), [0.0; 3]);
}

// ---------- scene 2: griffin plaza ----------

/// The plaza's centre (world m): x 24, z 0.38 of its 29 m depth.
pub const PLAZA_CENTRE: [f32; 2] = [24.0, 11.02];

fn griffin_plaza(b: &mut Blocks, v: &Values, seed: i32) {
    let c = PLAZA_CENTRE;
    let e = v.f("extent").clamp(6.0, 24.0);
    let area = [c[0] - e, c[1] - e * 0.8, c[0] + e, c[1] + e * 0.8];
    b.add(&cobbles(area[0], area[1], area[2], area[3], Some((c, 6.0)), seed), [0.0; 3]);
    b.add(&(objects::griffin::build)(State::Intact, None), [c[0], 0.0, c[1]]);
    let lamps = v.f("lamps").round().clamp(0.0, 4.0) as usize;
    let lp = small::lamp_post();
    for (dx, dz) in [(-4.8, -3.6), (4.8, -3.6), (-4.8, 3.8), (4.8, 3.8)].iter().take(lamps) {
        b.add(&lp, [c[0] + dx, 0.0, c[1] + dz]);
    }
    for (k, (dx, dz)) in [(-7.5, -1.0), (7.5, -1.0), (-6.0, 5.5), (6.5, 5.0)].iter().enumerate() {
        if inside(c[0] + dx, c[1] + dz, area) {
            b.add(&small::shrub((k as i32 + seed) % 2), [c[0] + dx, 0.0, c[1] + dz]);
        }
    }
    for (kind, x, z) in [("planter", c[0] - 9.5, c[1] + 1.5), ("planter", c[0] + 9.5, c[1] + 1.5), ("flower-box", c[0] - 2.0, c[1] - 7.0), ("barrel", 9.0, 4.6), ("crate", 39.5, 5.2), ("sack", 44.6, 6.0)] {
        if inside(x, z, area)
            && let Some(m) = prop(kind)
        {
            b.add(&m, [x, 0.0, z]);
        }
    }
    let beds = v.f("beds").round().clamp(0.0, 5.0) as usize;
    for (x, z, len, s) in [(20.5, 3.6, 2.6, 1), (28.5, 3.6, 2.6, 2), (13.0, 10.2, 2.2, 3), (35.0, 10.2, 2.2, 4), (22.0, 19.0, 2.6, 5)].into_iter().take(beds) {
        if inside(x, z, area) {
            b.add(&yard::raised_bed_sized(len, s + seed, None), [x, 0.0, z]);
        }
    }
    for (x, z, variant) in [(6.0, 4.2, 0u32), (42.5, 4.4, 1), (40.5, 9.0, 0)] {
        if inside(x, z, area) {
            b.add(&yard::pile((variant + seed as u32) % 2, None), [x, 0.0, z]);
        }
    }
}

// ---------- scene 3: market corner ----------

fn market_corner(b: &mut Blocks, v: &Values, seed: i32) {
    b.add(&cobbles(-0.5, 0.0, 16.5, 12.5, None, seed), [0.0; 3]);
    b.add(&(objects::market_stall::build)(State::Intact, None), [4.0, 0.0, 3.2]);
    b.add(&small::lamp_post(), [7.6, 0.0, 3.6]);
    let crates = v.f("crates").round().clamp(0.0, 3.0) as usize;
    let barrels = v.f("barrels").round().clamp(0.0, 2.0) as usize;
    let sacks = v.f("sacks").round().clamp(0.0, 2.0) as usize;
    let mut put = |kind: &str, spots: &[(f32, f32)], n: usize| {
        if let Some(m) = prop(kind) {
            for (x, z) in spots.iter().take(n) {
                b.add(&m, [*x, 0.0, *z]);
            }
        }
    };
    put("cart", &[(12.2, 4.2)], 1);
    put("crate", &[(1.4, 7.6), (2.5, 7.9), (1.9, 9.0)], crates);
    put("barrel", &[(5.6, 8.0), (6.4, 8.6)], barrels);
    put("sack", &[(9.2, 7.6), (9.8, 8.1)], sacks);
    put("planter", &[(12.6, 9.4)], 1);
    put("flower-box", &[(4.4, 11.6)], 1);
    put("weapon-rack", &[(14.2, 7.0)], 1);
    b.add(&yard::pile((1 + seed as u32) % 2, None), [14.6, 0.0, 2.2]);
    b.add(&yard::pile(seed as u32 % 2, None), [2.2, 0.0, 5.4]);
    b.add(&yard::raised_bed_sized(2.2, 6 + seed, None), [10.0, 0.0, 11.0]);
}

// ---------- scene 4: harbour dock ----------

/// Harbour water: a sheet one cube thick whose top is the water line, in
/// wave bands, with the sunset's road of light across it at `sun_x`.
fn water(x0: f32, z0: f32, x1: f32, z1: f32, y: f32, sun_x: f32) -> Model {
    let mut m = Model::new([x0, y - VOX, z0], [x1, y, z1]);
    m.part("A01");
    m.fill(&Cube::span([x0, y - VOX, z0], [x1, y, z1]), &move |p, _| {
        // Ripples: thin bands across the view, bent by two slow swells.
        let ripple = (p[2] * 7.0 + (p[0] * 0.9).sin() * 1.2 + (p[0] * 0.23).sin() * 2.0).sin();
        let road = (p[0] - sun_x).abs() < 0.5 + (p[2] - z0).max(0.0) * 0.1;
        if road && ripple > 0.55 {
            return (SUN, if (p[0] - sun_x).abs() < 0.25 + (p[2] - z0).max(0.0) * 0.04 { 1 } else { 0 });
        }
        (WATER, if ripple > 0.86 { 1 } else if ripple < -0.92 { -1 } else { 0 })
    });
    m
}

fn harbour_dock(b: &mut Blocks, v: &Values, seed: i32) {
    let quay_z = 3.6;
    let px = 2.5;
    let reach = v.f("water").clamp(3.0, 16.0);
    let len = 3.0 * harbour::QUAY_L;
    b.add(&cobbles(-0.1, 0.0, len + 0.1, quay_z - 0.6, None, seed), [0.0; 3]);
    b.add(&water(-0.1, quay_z, len + 0.1, quay_z + reach, harbour::WATER, 15.0), [0.0; 3]);
    let q = harbour::quay(State::Intact, None);
    for k in 0..3 {
        b.add(&q, [k as f32 * harbour::QUAY_L, 0.0, quay_z]);
    }
    b.add(&harbour::pier(State::Intact, None), [px, 0.0, quay_z]);
    if v.f("boat") >= 0.5 {
        let bz = quay_z + harbour::PIER_Z0 + harbour::PIER_W + 1.6;
        b.add(&(objects::boat::build)(State::Intact, None), [px + 9.2, harbour::WATER, bz]);
    }
    for (kind, x, z) in [("barrel", 12.4, 2.0), ("crate", 13.7, 1.7), ("sack", 13.1, 2.8)] {
        if let Some(m) = prop(kind) {
            b.add(&m, [x, 0.0, z]);
        }
    }
    if v.f("crane") >= 0.5 {
        b.add(&yard::crane(State::Intact, None), [16.2, 0.0, 2.0]);
    }
    let fz = quay_z - 0.25;
    b.add(&yard::rope_fence_len(px - 0.3, None), [0.0, 0.0, fz]);
    let f0 = px + harbour::PIER_W + 0.2;
    b.add(&yard::rope_fence_len(21.0 - f0, None), [f0, 0.0, fz]);
    b.add(&yard::pile(seed as u32 % 2, None), [7.4, 0.0, 1.5]);
}

// ---------- scene 5: the sunset sky and cliffs backdrop ----------

/// The distant castle on the island (the backdrop's far castle, OctoFight
/// `scenes/backdrop.rs`), in haze colours, at `scale` of its sheet size.
fn far_castle(scale: f32) -> Model {
    let s = scale;
    let mut m = Model::new([-9.0 * s, 0.0, -4.0 * s], [9.0 * s, 16.0 * s, 4.0 * s]);
    m.scale = s;
    m.part("A01");
    let haze = |p: V3, n: V3| {
        let (_, b) = blocks(DUSK, 1.0, 0.8)(p, n);
        (DUSK, b.clamp(-1, 0) + if n[0] > 0.3 { 1 } else { 0 })
    };
    m.fill(&Cube::span([-6.0, 0.0, -2.0], [6.0, 5.0, 2.0]), &haze);
    m.fill(&Cube::span([-2.5, 0.0, -2.5], [2.5, 9.0, 2.5]), &haze);
    for (x, h) in [(-6.0, 9.0), (6.0, 8.0), (-1.2, 13.0)] {
        m.fill(&Cyl::up([x, 0.0, 0.0], 1.4, h), &haze);
        m.fill(&Lathe::up([x, h, 0.0], &[(0.0, 1.6), (2.8, 0.1)]), &|_, n| (SLATE, if n[0] > 0.2 { 2 } else { 1 }));
        m.fill(&Cube::span([x - 0.3, h * 0.6, 1.2], [x + 0.3, h * 0.6 + 0.8, 1.5]), &plain(LANTERN));
    }
    m
}

/// The island's height above the sea.
const ISLAND_H: f32 = 5.0;

fn sunset_backdrop(b: &mut Blocks, v: &Values, seed: i32) {
    let w = v.f("island").clamp(6.0, 18.0);
    let hw = w / 2.0;
    // The sea round the island.
    b.add(&water(-hw - 6.0, -6.0, hw + 6.0, 8.0, 0.0, 2.5), [0.0; 3]);
    // The cliff island: a broad body and two shoulders, cut flat on the sea,
    // in rock strata with a green cap.
    let mut m = Model::new([-hw - 0.5, 0.0, -5.0], [hw + 0.5, ISLAND_H + 0.6, 2.6]);
    m.part("A01");
    let rock = move |p: V3, n: V3| -> (Mat, i8) {
        if n[1] > 0.55 && p[1] > ISLAND_H - 1.2 {
            return (LEAF, if hash((p[0] / VOX) as i32, (p[2] / VOX) as i32, seed).is_multiple_of(3) { -1 } else { 0 });
        }
        let ledge = ((p[1] + (p[0] * 0.7).sin() * 0.25) / 0.55).fract() < 0.12;
        let crack = ((p[0] * 2.7 + (p[1] * 0.9).sin()) as i32) % 9 == 0;
        let lit = n[0] > 0.2;
        (ROCK, if ledge || crack { -2 } else if lit { 1 } else { 0 })
    };
    let body = Clip { s: Blob::at([0.0, 0.0, -1.2], [hw, ISLAND_H * 1.25, 3.4]), lo: [-hw - 1.0, 0.0, -5.0], hi: [hw + 1.0, ISLAND_H, 3.0] };
    m.fill(&body, &rock);
    for sx in [-1.0f32, 1.0] {
        let sh = Clip { s: Blob::at([sx * hw * 0.55, 0.0, -0.6], [hw * 0.45, ISLAND_H * 0.9, 2.6]), lo: [-hw - 1.0, 0.0, -5.0], hi: [hw + 1.0, ISLAND_H * 0.75, 3.0] };
        m.fill(&sh, &rock);
    }
    // Waterfalls down the front: a stepped sheet hugging the cliff face.
    let falls = v.f("falls").round().clamp(0.0, 3.0) as usize;
    for (fx, fw) in [(-0.45f32, 0.35f32), (0.12, 0.5), (0.62, 0.3)].iter().take(falls) {
        let x = fx * hw;
        let mut y = 0.0;
        while y < ISLAND_H * 0.8 {
            // The face's z at (x, y) on the body.
            let t = 1.0 - (x / hw).powi(2) - (y / (ISLAND_H * 1.25)).powi(2);
            let z = -1.2 + 3.4 * t.max(0.0).sqrt();
            m.fill(&Cube::span([x - fw / 2.0, y, z - 0.1], [x + fw / 2.0, y + 0.25, z + 0.1]), &|p, _| {
                let streak = ((p[1] / VOX) as i32 + (p[0] / VOX) as i32 % 3) % 4;
                if streak == 0 { (WATER, 1) } else { (CREAM, (1 - streak % 2) as i8) }
            });
            y += 0.25;
        }
        m.fill(&Blob::at([x, 0.0, -1.2 + 3.4 + 0.2], [fw * 0.9, 0.25, 0.4]), &plain(CREAM));
    }
    b.add(&m, [0.0; 3]);
    if v.f("castle") >= 0.5 {
        b.add(&far_castle(0.32), [-0.3, ISLAND_H - 0.1, -1.4]);
    }
    // The low sun and banded clouds on a far upright panel behind the island.
    let mut sky = Model::new([-hw - 6.0, 0.0, -9.0], [hw + 6.0, 13.0, -8.0]);
    sky.part("A01");
    sky.fill(&Cyl::along_z([hw * 0.5, 3.2, -8.5], 1.6, 0.4), &|p, _| (SUN, if ((p[0] - hw * 0.5).powi(2) + (p[1] - 3.2).powi(2)).sqrt() < 1.1 { 1 } else { 0 }));
    for (k, (cx, cy, l)) in [(-hw * 0.6, 8.6, 6.0), (hw * 0.3, 10.2, 7.0), (hw * 0.9, 6.6, 4.5), (-hw * 0.1, 5.6, 3.5)].iter().enumerate() {
        let jitter = (rnd(k as i32, 1, seed) - 0.5) * 0.8;
        let paint = |p: V3, _n: V3| -> (Mat, i8) {
            if p[1] < cy - 0.15 { (SUN, 0) } else { (SKY, if p[1] > cy + 0.3 { 1 } else { 0 }) }
        };
        // A flat-bottomed bank of puffs: a long low body and three domes on it.
        sky.fill(&Clip { s: Blob::at([cx + jitter, *cy, -8.6], [l / 2.0, 0.45, 0.35]), lo: [-50.0, cy - 0.3, -9.0], hi: [50.0, 20.0, -8.0] }, &paint);
        for (j, f) in [-0.28f32, 0.05, 0.3].iter().enumerate() {
            let r = l * (0.16 + 0.05 * rnd(k as i32, j as i32 + 2, seed));
            sky.fill(&Clip { s: Blob::at([cx + jitter + f * l, cy + 0.1, -8.6], [r, r * 0.75, 0.38]), lo: [-50.0, cy - 0.3, -9.0], hi: [50.0, 20.0, -8.0] }, &paint);
        }
    }
    b.add(&sky, [0.0; 3]);
}

// ---------- the catalogue assets ----------

/// Which scene an asset builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    WallsGate,
    GriffinPlaza,
    MarketCorner,
    HarbourDock,
    SunsetBackdrop,
}

/// One courtyard scene as a library asset: WK10 natively (its palette
/// steps), Realism the same cubes in smooth tones.
pub struct Scene {
    pub info: AssetInfo,
    pub params: &'static [ParamSpec],
    pub which: Which,
}

impl ProcAsset for Scene {
    fn info(&self) -> &AssetInfo {
        &self.info
    }

    fn params(&self) -> &[ParamSpec] {
        self.params
    }

    fn styles(&self) -> &[&'static str] {
        &[REALISM, WK10]
    }

    fn generate(&self, v: &Values, seed: u64, style: &str) -> Output {
        Output::Parts(build(self.which, v, seed as u32).parts(style))
    }
}

/// The scene's blocks at these values and seed.
pub fn build(which: Which, v: &Values, seed: u32) -> Blocks {
    let mut b = Blocks::default();
    let s = (seed % 1000) as i32;
    match which {
        Which::WallsGate => walls_gate(&mut b, v, s),
        Which::GriffinPlaza => griffin_plaza(&mut b, v, s),
        Which::MarketCorner => market_corner(&mut b, v, s),
        Which::HarbourDock => harbour_dock(&mut b, v, s),
        Which::SunsetBackdrop => sunset_backdrop(&mut b, v, s),
    }
    b
}

const WALLS_PARAMS: &[ParamSpec] = &[
    ParamSpec::num("wall_end", 1.2, 0.5, 12.0).unit("m").describe("The plain wall run past the keep (m)"),
    ParamSpec::num("braziers", 4.0, 0.0, 4.0).step(1.0).describe("Fire braziers along the wall"),
    ParamSpec::num("floor", 3.0, 0.5, 8.0).unit("m").describe("Cobbles in front of the wall (m)"),
];
const PLAZA_PARAMS: &[ParamSpec] = &[
    ParamSpec::num("extent", 12.0, 6.0, 24.0).unit("m").describe("The plaza floor's half-width round the statue (m)"),
    ParamSpec::num("lamps", 4.0, 0.0, 4.0).step(1.0).describe("Lamp posts round the ring"),
    ParamSpec::num("beds", 5.0, 0.0, 5.0).step(1.0).describe("Raised flower beds"),
];
const MARKET_PARAMS: &[ParamSpec] = &[
    ParamSpec::num("crates", 3.0, 0.0, 3.0).step(1.0).describe("Breakable crates"),
    ParamSpec::num("barrels", 2.0, 0.0, 2.0).step(1.0).describe("Breakable barrels"),
    ParamSpec::num("sacks", 2.0, 0.0, 2.0).step(1.0).describe("Grain sacks"),
];
const HARBOUR_PARAMS: &[ParamSpec] = &[
    ParamSpec::num("water", 9.0, 3.0, 16.0).unit("m").describe("Harbour water out from the quay (m)"),
    ParamSpec::num("boat", 1.0, 0.0, 1.0).step(1.0).describe("The moored boat (0 off, 1 on)"),
    ParamSpec::num("crane", 1.0, 0.0, 1.0).step(1.0).describe("The dock crane (0 off, 1 on)"),
];
const BACKDROP_PARAMS: &[ParamSpec] = &[
    ParamSpec::num("island", 12.0, 6.0, 18.0).unit("m").describe("The cliff island's width (m)"),
    ParamSpec::num("falls", 3.0, 0.0, 3.0).step(1.0).describe("Waterfalls down the cliffs"),
    ParamSpec::num("castle", 1.0, 0.0, 1.0).step(1.0).describe("The far castle on the island (0 off, 1 on)"),
];

pub const WALLS_GATE: Scene = Scene { info: AssetInfo::cpu("buildings", "castle-walls-tower-gate", "Castle walls, tower and gate (Pixel HD)").material("stone"), params: WALLS_PARAMS, which: Which::WallsGate };
pub const GRIFFIN_PLAZA: Scene = Scene { info: AssetInfo::cpu("architecture", "griffin-statue-plaza", "Griffin statue plaza (Pixel HD)").material("stone"), params: PLAZA_PARAMS, which: Which::GriffinPlaza };
pub const MARKET_CORNER: Scene = Scene { info: AssetInfo::cpu("props", "market-corner-breakables", "Market corner with breakable props (Pixel HD)").material("stone"), params: MARKET_PARAMS, which: Which::MarketCorner };
pub const HARBOUR_DOCK: Scene = Scene { info: AssetInfo::cpu("water", "harbour-dock-pier", "Harbour dock (Pixel HD)").material("stone"), params: HARBOUR_PARAMS, which: Which::HarbourDock };
pub const SUNSET_BACKDROP: Scene = Scene { info: AssetInfo::cpu("sky", "sunset-sky-cliffs-backdrop", "Sunset sky and cliffs backdrop (Pixel HD)").material("stone"), params: BACKDROP_PARAMS, which: Which::SunsetBackdrop };

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(w: Which, p: &'static [ParamSpec]) -> usize {
        build(w, &Values::defaults(p), 1).triangles()
    }

    /// Every scene builds whole fine blocks within the library's budget, in
    /// both styles, and WK10 keeps to the palette's steps.
    #[test]
    fn every_scene_builds_within_its_budget() {
        for (w, p) in [(Which::WallsGate, WALLS_PARAMS), (Which::GriffinPlaza, PLAZA_PARAMS), (Which::MarketCorner, MARKET_PARAMS), (Which::HarbourDock, HARBOUR_PARAMS), (Which::SunsetBackdrop, BACKDROP_PARAMS)] {
            let t = tris(w, p);
            println!("{w:?}: {t} triangles");
            assert!(t > 2_000 && t < 400_000, "{w:?}: {t} triangles");
            let parts = build(w, &Values::defaults(p), 1).parts(WK10);
            assert!(parts.len() >= 6, "{w:?}: {} colours", parts.len());
            let low = parts.iter().flat_map(|p| p.mesh.vertices.iter()).map(|v| v[1]).fold(f32::MAX, f32::min);
            assert!(low.abs() < 1e-4, "{w:?}: stands on the ground ({low})");
            let realism = build(w, &Values::defaults(p), 1).parts(REALISM);
            assert_ne!(parts, realism, "{w:?}: Realism has its own tones");
        }
    }

    /// WK10 colours are the palette's own (sRGB back from linear).
    #[test]
    fn wk10_colours_are_palette_steps() {
        for mat in 1..COUNT as Mat {
            for bias in -3..=3 {
                let c = super::super::mesh::colour(mat, bias, true);
                let s = c.map(|x| {
                    let v = if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
                    (v * 255.0).round() as u8
                });
                assert!(all_colours().iter().any(|p| p.iter().zip(s.iter()).all(|(a, b)| a.abs_diff(*b) <= 1)), "{mat} {bias}: {s:?}");
            }
        }
    }
}
