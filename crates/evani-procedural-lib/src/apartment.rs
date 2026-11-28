//! Apartment buildings (`buildings-apartment-buildings`, Asset Studio columns
//! 14 and 81): a photoreal mid-rise apartment block. A storey of dark
//! split-face concrete block carries red brick upper floors; the front is a
//! projecting brick centre (two windows a floor, pale stone sills, the
//! glazed entrance under a dark canopy at its foot) between two recessed
//! balcony bays (a pale concrete slab and a glass balustrade between dark
//! posts at every upper floor, sliding doors and a narrow window behind);
//! the left side is clad in pale precast panels with real recessed joints, a
//! strip of brick at its back. A deep dark fascia overhangs every side over
//! a shadowed soffit; on the roof stand a louvred plant unit and three
//! stubby steel flues. Downpipes run from the roof edge to the ground,
//! stone-clad planters of shrubs, conifers and white hydrangeas line the
//! front on a pale apron.
//!
//! Everything is real geometry. At High and Ultra the masonry is laid, not
//! painted (column 81): every brick is its own face proud of the mortar
//! bed, in three fired tones close together, with a soldier course over
//! every window head; every split-face block of the ground floor and every
//! unit of the planters' cladding is a standard block whose face breaks in
//! two rough facets, in three greys. So the walls keep their bond in any
//! renderer, with only the stone, plaster, ground and foliage recipes (the
//! ones Evani.commons' render app draws). The lower tiers, and a block too
//! big for the triangle budget, keep plain walls in the masonry recipe's
//! brick and block. A pale precast belt course runs over the block storey,
//! a darker plinth and a gravel margin at its foot.
//!
//! Every face keeps the one palette (column 81 round 3): the bricks, blocks
//! and panels under the eave, a slab or in a recess are the same units as
//! in the open, and the renderer's own sun, sky and occlusion shade them,
//! so they stay right when the light moves. Only a slab's underside, which
//! no light reaches in any set-up, is cast darker than its face.
//!
//! The glazing below (`panes` 0) is the day glazing rounds 2 to 4 drew by
//! default, kept for a renderer without the see-through pass, light by light: a
//! pane that mirrors the view (an opaque gloss in bands: trees or a dark
//! room along its foot, a paler band at the horizon, the sky above, the
//! tree line stepping across it, more trees and less sky under a balcony),
//! a sheer curtain drawn in real folds right behind the glass, or clear
//! glass onto a lamplit room (its far wall and ceiling warm, a lamp); the
//! entrance is clear onto a lamplit lobby. That glazing needs no see-through
//! pass. The balustrades are clear grey-green glass (column 81 round 3):
//! with the see-through pass what stands on a balcony shows through them,
//! without it they draw as a tinted gloss. `panes` 1 (the default since
//! round 5) puts one see-through sheet over each window opening instead,
//! over its room, for a game that lists the glass recipe and the
//! see-through pass, as the balustrades already need (without that pass a
//! pane draws as an opaque tinted gloss and hides the room).
//!
//! Column 81 round 4 (from the live version, round 3): the plants as the
//! reference's, dwarf spruces as narrow tufted cones and potted palms as
//! fans of arching fronds (no more stacked-ball topiary), the shrubs'
//! outlines broken into leaves; sheers drawn to one side of a light with
//! the view mirrored beside them; a gentle, lower tree line in the glass;
//! the side panels a greige, evenly cast; the brick softer; slabs and sills
//! without pores.
//!
//! Column 81 round 5 (from round 4, folded): see-through glass by default
//! over a room behind every window (its own far wall and partitions, a
//! picture, a bookcase or cabinet, a sofa behind a door, a pendant), a third
//! of them lamplit, so the facade looks into lived-in rooms instead of
//! mirroring one painted view; the lobby clear and lit cream behind its
//! doors under a deep dark canopy with downlights; the block base a tight,
//! neutral charcoal; the brick a touch more orange; the roof edge slimmer
//! and darker; loose leafy shrubs and full hydrangea heads in the planters;
//! cushions on the balcony chairs, more of them.
//!
//! The front faces +z, the left side -x; the front-left corner is the
//! reference's near corner.

use evani_procedural::surface::presets as sp;
use evani_procedural::{Output, ParamSpec as P, Part, Surface, Values, build as b, geo, shapes as sh};

type Mesh = evani_render::mesh::Mesh;

/// The brick's colour (linear): a warm orange-red, a little softer than a
/// raw terracotta (round 4: the reference's brick reads lighter and less
/// saturated, about 177, 114, 82 against round 3's 169, 97, 59). Round 5:
/// a little darker and more orange (round 4's read pinkish, red minus blue
/// 73 against the reference's 87).
/// Round 6: a little less red and lighter (round 5's lit front R-B +97
/// against the reference's +86).
pub const BRICK: [f32; 3] = [0.205, 0.077, 0.042];
/// The side cladding's warm grey-beige (linear; round 4: the reference's
/// panels are a greige about 157, 146, 137, round 3's read cream at 199,
/// 187, 173). Round 5: darker, as the studio's key now lights the side
/// more fully.
/// Round 6: paler again, as the key now reaches the side less.
/// Round 7 (round 6's review: the shaded side's panels mid-grey, L 125 and
/// R-B +13, against the reference's light beige, L 146 and +20): paler and
/// warmer still.
pub const PANEL: [f32; 3] = [0.54, 0.46, 0.395];
/// Column 81 round 6: what the window glass mirrors (its veil's colours,
/// the bottle glass's tint): the bright sky, a cool grey lower down, a
/// balcony slab's dim underside, and on the side the key misses a pale
/// neutral grey (the reference's side windows about 110, neutral).
/// Round 7: and the trees across the street, a soft dark green-grey.
const VEIL: [[f32; 3]; 5] = [[0.56, 0.66, 0.84], [0.46, 0.53, 0.66], [0.24, 0.26, 0.3], [0.7, 0.71, 0.72], [0.045, 0.07, 0.045]];

pub const PARAMS: [P; 7] = [
    P::num("floors", 4.0, 1.0, 12.0).step(1.0).describe("Brick floors over the block ground floor"),
    // Column 81 round 6: 3% narrower and shallower (round 5's block filled
    // 0.729 of the frame's width at the reference's height, against 0.706).
    P::num("width", 18.9, 16.0, 48.0).unit("m").describe("Frontage (m)"),
    P::num("depth", 14.55, 10.0, 30.0).unit("m").describe("Depth (m)"),
    P::color("color", BRICK).describe("Brick colour"),
    P::color("panel", PANEL).describe("Side cladding colour"),
    P::num("balconies", 1.0, 0.0, 1.0).describe("How many of the bays' floors have a balcony (0 none, 1 all)"),
    P::num("panes", 1.0, 0.0, 1.0).step(1.0).describe("Window glass: 1 see-through panes over furnished rooms, a third of them lamplit (the glass recipe and the see-through pass, as the balustrades already need), 0 day glazing (panes that mirror the view, drawn curtains, a few clear lights onto lit rooms: any renderer)"),
];

/// The paved apron's top: the building stands on it.
const BASE: f32 = 0.15;
/// The block ground floor's height and the floor to floor above it (m).
const GF: f32 = 3.4;
const FH: f32 = 3.1;
/// Wall thickness behind the face.
const T: f32 = 0.3;
/// How far the bays sit back behind the brick centre and the corner pier.
const RECESS: f32 = 1.2;
/// The corner pier's frontage.
const PIER: f32 = 0.6;
/// The roof plate: its overhang past every wall (round 5: 0.5 m, so its
/// shadow no longer streaks the top of the side panels) and its depth.
const OVER: f32 = 0.5;
/// Column 81 round 5: a slimmer edge (0.48 read as a heavy grey slab).
const PLATE: f32 = 0.38;
/// The cladding's joints (m), the panels' depth and how far the dark
/// backing in a joint sits behind their faces (round 7: 2 mm, was 20: the
/// panels' edges facing the front caught the key and drew every joint as a
/// bright white seam; now a joint reads as a thin dark line).
const JOINT: f32 = 0.018;
const SKIN: f32 = 0.04;
const JOINT_DEPTH: f32 = 0.002;
/// How far the mortar bed sits behind the brick faces (raked joints).
const BED: f32 = 0.01;
/// The laid brick: a utility brick, its coursing (length, height) with the
/// joint, the joint's width; its face a few millimetres proud of the wall
/// plane, clear of the next wall's end at a corner.
const BRICKS: Bond = Bond { pitch: [0.3, 0.1], joint: 0.014, proud: 0.004, rough: 0.0 };
/// The split-face block: a standard unit, its face broken a little and
/// proud of the joints (column 81 round 5: the facets only just turned, so
/// the face reads as a tight even split-face, not as light and dark
/// triangles). Round 6 (its review: smooth block, fine grain 4.6 against the
/// reference's split face at 9.4): more relief again, each block's face
/// broken further, the stone itself coarser. Round 7: four facets a block
/// (see [`unit`]), broken a little further again.
const BLOCKS: Bond = Bond { pitch: [0.4, 0.2], joint: 0.012, proud: 0.012, rough: 0.013 };
/// The planters' stone cladding: split-face units a little longer.
const CLAD: Bond = Bond { pitch: [0.46, 0.2], joint: 0.012, proud: 0.012, rough: 0.007 };
/// The triangles the laid brick may take (the server's object budget is
/// 100,000 for the whole building); over it the walls stay plain.
const BRICK_BUDGET: f32 = 60_000.0;

/// The meshes, one per material.
#[derive(Default)]
struct Kit {
    /// The masonry is laid as geometry (High and Ultra, within the budget).
    fine: bool,
    /// Window and balustrade glass is modelled (`panes` 1).
    panes: bool,
    brick: Mesh,
    /// The rooms' side of every outside wall (plaster).
    lining: Mesh,
    bricks: [Mesh; 3],
    mortar: Mesh,
    block: Mesh,
    /// Split-face blocks: three tones, and the entrance reveals' (inside
    /// the recess, where no sky reaches).
    blocks: [Mesh; 4],
    panel: Mesh,
    backing: Mesh,
    sill: Mesh,
    slab: Mesh,
    /// What lies in a slab's own lee: its underside, the plinth.
    under: Mesh,
    frame: Mesh,
    rail: Mesh,
    fascia: Mesh,
    /// Cap flashings over the fascia and the canopy.
    cap: Mesh,
    soffit: Mesh,
    roof: Mesh,
    glass: Mesh,
    rail_glass: Mesh,
    /// Column 81 round 6: what the see-through window glass mirrors, a
    /// veil over the room behind (`panes`): the bright sky, a cool grey, a
    /// slab's dim underside, the shaded side's pale grey; round 7 the trees.
    veil: [Mesh; 5],
    /// Day glazing, light by light a reflection: the sky, the paler band
    /// over the horizon, trees and buildings, a dark room behind the glass.
    pane: [Mesh; 4],
    /// A lit room's far wall and ceiling in warm lamplight.
    lit: Mesh,
    /// The rooms behind the glass by day (`panes`): far walls and
    /// partitions in three muted tones, and the pictures and books on them.
    room: [Mesh; 3],
    art: [Mesh; 2],
    curtain: Mesh,
    floor: Mesh,
    ceiling: Mesh,
    wall: Mesh,
    sofa: Mesh,
    wood: Mesh,
    warm: Mesh,
    plants: [Mesh; 3],
    flowers: [Mesh; 2],
    pot: Mesh,
    soil: Mesh,
    planter: Mesh,
    /// The planters' stone cladding, two tones.
    clad: [Mesh; 2],
    paving: Mesh,
    plant_room: Mesh,
    steel: Mesh,
    lobby: Mesh,
    lobby_wall: Mesh,
}

fn add(m: &mut Mesh, part: Mesh) {
    geo::merge(m, &part);
}

/// One wall face: its start corner `o` (at the apron's top), its direction
/// `t` (horizontal) and outward normal `n`, its length.
#[derive(Clone, Copy)]
struct Wall {
    o: [f32; 3],
    t: [f32; 3],
    n: [f32; 3],
    len: f32,
}

impl Wall {
    fn at(&self, u: f32, v: f32, d: f32) -> [f32; 3] {
        [self.o[0] + self.t[0] * u + self.n[0] * d, self.o[1] + v, self.o[2] + self.t[2] * u + self.n[2] * d]
    }

    /// A box over `u` along the wall, `v` up and `d` out from its face.
    fn bx(&self, u: [f32; 2], v: [f32; 2], d: [f32; 2]) -> Mesh {
        let (a, c) = (self.at(u[0], v[0], d[0]), self.at(u[1], v[1], d[1]));
        let lo = [a[0].min(c[0]), a[1].min(c[1]), a[2].min(c[2])];
        let hi = [a[0].max(c[0]), a[1].max(c[1]), a[2].max(c[2])];
        b::cbox([(hi[0] - lo[0]).max(1e-3), (hi[1] - lo[1]).max(1e-3), (hi[2] - lo[2]).max(1e-3)], [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5])
    }

    /// A one-sided pane facing out at depth `d`.
    fn pane(&self, u: [f32; 2], v: [f32; 2], d: f32) -> Mesh {
        let mut m = geo::MeshBuilder::new();
        let a = m.vertex(self.at(u[0], v[0], d), self.n);
        let b2 = m.vertex(self.at(u[1], v[0], d), self.n);
        let c = m.vertex(self.at(u[1], v[1], d), self.n);
        let e = m.vertex(self.at(u[0], v[1], d), self.n);
        m.quad(a, b2, c, e);
        m.finish()
    }
}

/// A solid wall layer over `u` by `v` (depth `d`) with rectangular `holes`
/// (`[u0, u1, v0, v1]`) cut through it: vertical strips between the holes'
/// sides, each split round the holes it crosses.
fn solid(m: &mut Mesh, w: &Wall, u: [f32; 2], v: [f32; 2], d: [f32; 2], holes: &[[f32; 4]]) {
    if u[1] - u[0] < 1e-3 || v[1] - v[0] < 1e-3 {
        return;
    }
    let hs: Vec<[f32; 4]> = holes
        .iter()
        .filter(|h| h[1] > u[0] + 1e-4 && h[0] < u[1] - 1e-4 && h[3] > v[0] + 1e-4 && h[2] < v[1] - 1e-4)
        .map(|h| [h[0].max(u[0]), h[1].min(u[1]), h[2].max(v[0]), h[3].min(v[1])])
        .collect();
    let mut xs = vec![u[0], u[1]];
    for h in &hs {
        xs.push(h[0]);
        xs.push(h[1]);
    }
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, c| (*a - *c).abs() < 1e-4);
    for pair in xs.windows(2) {
        let (a, c) = (pair[0], pair[1]);
        if c - a < 1e-3 {
            continue;
        }
        let mid = (a + c) * 0.5;
        let mut cut: Vec<[f32; 2]> = hs.iter().filter(|h| h[0] <= mid && h[1] >= mid).map(|h| [h[2], h[3]]).collect();
        cut.sort_by(|p, q| p[0].total_cmp(&q[0]));
        let mut y = v[0];
        for k in cut {
            if k[0] > y + 1e-3 {
                add(m, w.bx([a, c], [y, k[0]], d));
            }
            y = y.max(k[1]);
        }
        if v[1] > y + 1e-3 {
            add(m, w.bx([a, c], [y, v[1]], d));
        }
    }
}

/// A coursed bond: the units' coursing (length, height) with the joint, the
/// joint's width, how far a unit's face stands proud of the wall plane and
/// how much further a split face's corners stand out (0: a flat face).
struct Bond {
    pitch: [f32; 2],
    joint: f32,
    proud: f32,
    rough: f32,
}

/// Which of `n` tones a unit takes for its random `pick`: the first for a
/// little over half, the rest shared.
fn tone(pick: f32, n: usize) -> usize {
    if n < 2 || pick < 0.55 { 0 } else { (1 + ((pick - 0.55) / 0.45 * (n - 1) as f32) as usize).min(n - 1) }
}

/// `r` (`[u0, u1, v0, v1]`) less the hole `h`: up to four rectangles.
fn cut(r: [f32; 4], h: &[f32; 4], out: &mut Vec<[f32; 4]>) {
    if h[1] <= r[0] || h[0] >= r[1] || h[3] <= r[2] || h[2] >= r[3] {
        out.push(r);
        return;
    }
    if h[0] > r[0] {
        out.push([r[0], h[0], r[2], r[3]]);
    }
    if h[1] < r[1] {
        out.push([h[1], r[1], r[2], r[3]]);
    }
    let (a, c) = (r[0].max(h[0]), r[1].min(h[1]));
    if h[2] > r[2] {
        out.push([a, c, r[2], h[2]]);
    }
    if h[3] < r[3] {
        out.push([a, c, h[3], r[3]]);
    }
}

/// One flat quad on wall `w`: its corners (`u`, `v`, out) counter-clockwise
/// from outside, its normal `n`.
fn face(m: &mut Mesh, w: &Wall, c: [[f32; 3]; 4], n: [f32; 3]) {
    let i = m.vertices.len() as u32;
    for p in c {
        let q = w.at(p[0], p[1], p[2]);
        m.vertices.push([q[0], q[1], q[2], n[0], n[1], n[2]]);
    }
    m.indices.extend_from_slice(&[i, i + 1, i + 2, i, i + 2, i + 3]);
}

/// One masonry unit over `r` on wall `w`: a flat face `proud` of the wall
/// plane, or with `rough` a split face: every corner stands out its own way
/// (up to `rough` more) and (column 81 round 7: round 6's review, the base
/// still smooth stack-bond block, fine grain 6.2 against the reference's
/// split face at 9.4) the face breaks into four facets round a point of
/// its own, off the middle and raised or sunk, each facet catching the
/// light differently (`id` picks them), so every block shows the relief
/// of a split face rather than one or two flat planes.
fn unit(m: &mut Mesh, w: &Wall, r: [f32; 4], proud: f32, rough: f32, id: u32) {
    let [u0, u1, v0, v1] = r;
    if rough < 1e-4 {
        face(m, w, [[u0, v0, proud], [u1, v0, proud], [u1, v1, proud], [u0, v1, proud]], w.n);
        return;
    }
    let d: [f32; 4] = std::array::from_fn(|c| proud + rough * sh::rnd(id, c as u32, 11));
    let (cu, cv) = (u0 + (u1 - u0) * sh::range(id, 5, 11, 0.3, 0.7), v0 + (v1 - v0) * sh::range(id, 6, 11, 0.35, 0.65));
    let cd = proud + rough * sh::range(id, 7, 11, 0.0, 1.6);
    let p = [w.at(u0, v0, d[0]), w.at(u1, v0, d[1]), w.at(u1, v1, d[2]), w.at(u0, v1, d[3]), w.at(cu, cv, cd)];
    let tris: [[usize; 3]; 4] = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
    for t in tris {
        let (a, c, e) = (p[t[0]], p[t[1]], p[t[2]]);
        let (x, y) = ([c[0] - a[0], c[1] - a[1], c[2] - a[2]], [e[0] - a[0], e[1] - a[1], e[2] - a[2]]);
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
        let i = m.vertices.len() as u32;
        for q in [a, c, e] {
            m.vertices.push([q[0], q[1], q[2], n[0] / l, n[1] / l, n[2] / l]);
        }
        m.indices.extend_from_slice(&[i, i + 1, i + 2]);
    }
}

/// Units laid in running bond over `u` by `v` of a wall, cut round the
/// `holes` and at the region's ends: `put` takes every piece with its
/// unit's random pick (its tone) and id. Courses are counted from the
/// wall's foot, so they meet round every corner.
fn lay(u: [f32; 2], v: [f32; 2], holes: &[[f32; 4]], b: &Bond, seed: u32, mut put: impl FnMut([f32; 4], f32, u32)) {
    if u[1] - u[0] < 0.02 || v[1] - v[0] < 0.02 {
        return;
    }
    let g = b.joint * 0.5;
    let (c0, c1) = ((v[0] / b.pitch[1]).floor() as i32, (v[1] / b.pitch[1]).ceil() as i32);
    let (mut pieces, mut next) = (Vec::new(), Vec::new());
    for c in c0..c1 {
        let (y0, y1) = ((c as f32 * b.pitch[1] + g).max(v[0]), ((c + 1) as f32 * b.pitch[1] - g).min(v[1]));
        if y1 - y0 < 0.012 {
            continue;
        }
        let shift = if c.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
        let (i0, i1) = ((u[0] / b.pitch[0] - shift).floor() as i32, (u[1] / b.pitch[0] - shift).ceil() as i32);
        let row = seed ^ (c as u32).wrapping_mul(0x9E37_79B9);
        for i in i0..i1 {
            let x = (i as f32 + shift) * b.pitch[0];
            let (x0, x1) = ((x + g).max(u[0]), (x + b.pitch[0] - g).min(u[1]));
            if x1 - x0 < 0.012 {
                continue;
            }
            pieces.clear();
            pieces.push([x0, x1, y0, y1]);
            for h in holes {
                next.clear();
                for r in &pieces {
                    cut(*r, h, &mut next);
                }
                std::mem::swap(&mut pieces, &mut next);
            }
            let pick = sh::rnd(row, i as u32, 7);
            let id = row ^ (i as u32).wrapping_mul(0x85EB_CA6B);
            for r in &pieces {
                if r[1] - r[0] >= 0.012 && r[3] - r[2] >= 0.012 {
                    put(*r, pick, id);
                }
            }
        }
    }
}

impl Kit {
    /// Brickwork on wall `w` over `u` by `v` round `holes`: laid bricks on
    /// a mortar bed over the brick body (fine), or the plain wall: stretchers
    /// in running bond, and over each of the `heads` (`[u0, u1, v0, v1]`, a
    /// window's lintel) a soldier course, bricks on end. Every face takes
    /// the same three tones: the light shades them, not the paint.
    #[allow(clippy::too_many_arguments)]
    fn brickwork(&mut self, w: &Wall, u: [f32; 2], v: [f32; 2], holes: &[[f32; 4]], heads: &[[f32; 4]], seed: u32) {
        solid(&mut self.lining, w, u, v, [-T - 0.012, -T], holes);
        if !self.fine {
            solid(&mut self.brick, w, u, v, [-T, 0.0], holes);
            return;
        }
        solid(&mut self.brick, w, u, v, [-T, -2.0 * BED], holes);
        solid(&mut self.mortar, w, u, v, [-2.0 * BED, -BED], holes);
        let bricks = &mut self.bricks;
        let mut put = |r: [f32; 4], pick: f32, id: u32| unit(&mut bricks[tone(pick, 3)], w, r, BRICKS.proud, BRICKS.rough, id);
        let skip: Vec<[f32; 4]> = holes.iter().chain(heads).copied().collect();
        lay(u, v, &skip, &BRICKS, seed, &mut put);
        let g = BRICKS.joint * 0.5;
        for (hi, h) in heads.iter().enumerate() {
            let mid = (h[0] + h[1]) * 0.5;
            if mid < u[0] || mid > u[1] || h[2] < v[0] - 1e-3 || h[3] > v[1] + 1e-3 {
                continue;
            }
            let n = ((h[1] - h[0]) / BRICKS.pitch[1]).round().max(1.0) as u32;
            let step = (h[1] - h[0]) / n as f32;
            for i in 0..n {
                let x = h[0] + i as f32 * step;
                let id = seed ^ 0x501D ^ (((hi as u32) << 12) | i);
                put([x + g, x + step - g, h[2] + g, h[3] - g], sh::rnd(id, 1, 7), id);
            }
        }
    }

    /// Blockwork likewise: the split-face blocks proud of the dark wall
    /// that shows in their joints.
    fn blockwork(&mut self, w: &Wall, u: [f32; 2], v: [f32; 2], holes: &[[f32; 4]], seed: u32) {
        solid(&mut self.lining, w, u, v, [-T - 0.012, -T], holes);
        solid(&mut self.block, w, u, v, [-T, 0.0], holes);
        if self.fine {
            let blocks = &mut self.blocks;
            lay(u, v, holes, &BLOCKS, seed ^ 0xB10C, |r, pick, id| unit(&mut blocks[tone(pick, 3)], w, r, BLOCKS.proud, BLOCKS.rough, id));
        }
    }
}

/// Precast cladding over `u` by `v` round `holes`: panels about `pu` wide
/// on a grid of two rows a floor, real recessed joints between them showing
/// the dark backing behind.
///
/// Column 81 round 7: each panel is its face alone, cut round the openings,
/// with the backing a hair behind it, and the panels' depth kept only where
/// it shows, in the openings' reveals and at the cladding's two ends (round
/// 6's panels were boxes, and the edge of each that faced the front caught
/// the key, three times the side's light, so every vertical joint drew as a
/// bright white seam).
fn cladding(k: &mut Kit, w: &Wall, u: [f32; 2], v: [f32; 2], holes: &[[f32; 4]], pu: f32, rows: &[f32]) {
    solid(&mut k.lining, w, u, v, [-T - 0.012, -T], holes);
    solid(&mut k.backing, w, u, v, [-T, -JOINT_DEPTH], holes);
    let nu = ((u[1] - u[0]) / pu).round().max(1.0) as u32;
    let du = (u[1] - u[0]) / nu as f32;
    let g = JOINT * 0.5;
    let (mut pieces, mut next) = (Vec::new(), Vec::new());
    for i in 0..nu {
        let (u0, u1) = (u[0] + i as f32 * du + if i == 0 { 0.0 } else { g }, u[0] + (i + 1) as f32 * du - if i + 1 == nu { 0.0 } else { g });
        for (j, pair) in rows.windows(2).enumerate() {
            let (v0, v1) = (pair[0] + if j == 0 { 0.0 } else { g }, pair[1] - if j + 2 == rows.len() { 0.0 } else { g });
            pieces.clear();
            pieces.push([u0, u1, v0, v1]);
            for h in holes {
                next.clear();
                for r in &pieces {
                    cut(*r, h, &mut next);
                }
                std::mem::swap(&mut pieces, &mut next);
            }
            for r in &pieces {
                if r[1] - r[0] > 1e-3 && r[3] - r[2] > 1e-3 {
                    face(&mut k.panel, w, [[r[0], r[2], 0.0], [r[1], r[2], 0.0], [r[1], r[3], 0.0], [r[0], r[3], 0.0]], w.n);
                }
            }
        }
    }
    // The reveals: a sliver of panel round each opening, its face half a
    // millimetre into the opening (clear of the backing's own reveal).
    let (e, o) = (0.002, 0.0005);
    for h in holes {
        let (a, c) = (h[0].max(u[0]), h[1].min(u[1]));
        let (lo, hi) = (h[2].max(v[0]), h[3].min(v[1]));
        if c - a < 1e-3 || hi - lo < 1e-3 {
            continue;
        }
        add(&mut k.panel, w.bx([a - e, a + o], [lo, hi], [-SKIN, 0.0]));
        add(&mut k.panel, w.bx([c - o, c + e], [lo, hi], [-SKIN, 0.0]));
        add(&mut k.panel, w.bx([a, c], [lo - e, lo + o], [-SKIN, 0.0]));
        add(&mut k.panel, w.bx([a, c], [hi - o, hi + e], [-SKIN, 0.0]));
    }
    for x in [u[0] - o, u[1] - e] {
        add(&mut k.panel, w.bx([x, x + e + o], v, [-SKIN, 0.0]));
    }
}

/// What fills an opening.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A window: two casements over two low lights, a stone sill.
    Window,
    /// A slim window: one casement over a low light, a stone sill.
    Slim,
    /// A balcony's sliding door and fixed lights, floor to head.
    Door,
    /// A tall narrow light beside a door.
    Narrow,
    /// A ground-floor window of three lights.
    Wide,
}

/// The rooms behind a wall's openings (`panes`): furnished or plain, and
/// how far along the wall they may reach.
#[derive(Clone, Copy)]
struct Rooms {
    rich: bool,
    span: [f32; 2],
}

/// What one light of an opening shows by day.
#[derive(Clone, Copy, PartialEq)]
enum Light {
    /// Glass that mirrors what faces it.
    Pane,
    /// A sheer curtain drawn right behind the glass.
    Curtain,
    /// Clear glass onto a lit room.
    Clear,
}

/// Day glazing over `u` by `v` of wall `w`: what the glass mirrors, in
/// bands of the reflected view across the whole opening `field` (bottom,
/// top): along the foot trees or buildings (or, here and there, the dark
/// room behind the glass), over them a paler band at the horizon, the sky
/// above. The tree line runs at its own slant across each of six columns,
/// so no two lights match and the eye reads a view, not a painted fill.
/// `under`: a door under a balcony, its slab hiding most of the sky.
fn reflect(k: &mut Kit, w: &Wall, u: [f32; 2], v: [f32; 2], field: [f32; 2], seed: u32, under: bool) {
    // Round 4: a column about every 10 cm (two to six a light) and a gentle
    // tree line, a distant row of crowns rather than peaks (the steep steps
    // read as mountains); the higher the window, the lower the trees stand
    // in it (it looks out over them), so the upper floors mirror mostly sky.
    let cols = (((u[1] - u[0]) / 0.1).round() as usize).clamp(2, 6);
    let span = (field[1] - field[0]).max(1e-3);
    let up = ((field[0] - GF) / (4.0 * FH)).clamp(0.0, 1.0);
    let (lo, hi) = if under { (0.52, 0.57) } else { (0.27 - 0.14 * up, 0.32 - 0.14 * up) };
    // The tree line at each column edge, and over it a level horizon (a
    // second zigzag over the first read as a mountain range).
    let tree: [f32; 7] = std::array::from_fn(|e| field[0] + span * sh::range(seed, e as u32, 61, lo, hi));
    let sky = [field[0] + span * (hi + sh::range(seed, 7, 62, 0.03, 0.05)); 7];
    let clamp = |y: f32| y.clamp(v[0], v[1]);
    for c in 0..cols {
        let x = [u[0] + (u[1] - u[0]) * c as f32 / cols as f32, u[0] + (u[1] - u[0]) * (c + 1) as f32 / cols as f32];
        let foot = if sh::rnd(seed, c as u32 / 3, 63) < 0.35 { 3 } else { 2 };
        let top = if under { 1 } else { 0 };
        let bands = [([v[0], v[0]], [tree[c], tree[c + 1]], foot), ([tree[c], tree[c + 1]], [sky[c], sky[c + 1]], 1), ([sky[c], sky[c + 1]], [v[1], v[1]], top)];
        for (b0, b1, tone) in bands {
            let (y0, y1) = ([clamp(b0[0]), clamp(b0[1])], [clamp(b1[0]), clamp(b1[1])]);
            if y1[0] - y0[0] > 1e-3 || y1[1] - y0[1] > 1e-3 {
                face(&mut k.pane[tone], w, [[x[0], y0[0], -0.16], [x[1], y0[1], -0.16], [x[1], y1[1], -0.16], [x[0], y1[0], -0.16]], w.n);
            }
        }
    }
}

/// What the see-through glass over the opening `u` by `v` of wall `w`
/// mirrors (`panes`, column 81 round 6; round 5's review: dim neutral panes,
/// L 98, against the reference's bright cool glass, L 139): a veil just
/// outside the glass, the room still seen through it. The sky behind the
/// camera, as the glass mirrors it from below: over the lower part of the
/// window a cool grey, over its upper part (from a height of its own, about
/// half way up) the brighter sky; about a third of the windows one even
/// grey. Under a balcony the slab's dim underside mirrors over the top; a
/// lamplit room keeps all but its top clear, and a wall the reference
/// doesn't show (`rich` false) is one even grey. (A tree line in the glass,
/// tried first, read as the same mountain range in every window, round 4's
/// fault.)
#[allow(clippy::too_many_arguments)]
fn sheen(k: &mut Kit, w: &Wall, u: [f32; 2], v: [f32; 2], seed: u32, lit: bool, under: bool, rich: bool) {
    let d = -0.132;
    let pane = |m: &mut Mesh, y: [f32; 2]| {
        if y[1] - y[0] > 1e-3 {
            face(m, w, [[u[0], y[0], d], [u[1], y[0], d], [u[1], y[1], d], [u[0], y[1], d]], w.n);
        }
    };
    if !rich {
        pane(&mut k.veil[1], v);
        return;
    }
    // A wall facing away from the key (the left side): its own pale grey.
    let shade = w.n[0] < -0.5;
    let span = v[1] - v[0];
    if lit {
        pane(&mut k.veil[if shade { 3 } else { 0 }], [v[0] + span * sh::range(seed, 0, 61, 0.62, 0.74), v[1]]);
        return;
    }
    if shade {
        pane(&mut k.veil[3], v);
        return;
    }
    let split = v[0] + span * sh::range(seed, 1, 61, 0.42, 0.66);
    // Round 7: in most windows the trees across the street, standing
    // higher in the glass the lower the window (it looks up into them).
    let up = ((v[0] - GF) / (4.0 * FH)).clamp(0.0, 1.0);
    if sh::rnd(seed, 3, 61) < 0.7 - 0.35 * up {
        crowns(&mut k.veil[4], w, u, [v[0], v[0] + span * (0.6 - 0.25 * up)], d + 0.004, seed);
    }
    // Round 7: a ground-floor window stands under the first balcony or the
    // canopy's lee and mirrors the slab's dim underside and the shaded
    // street (the reference's about 60, round 6's about 105).
    if v[0] < GF {
        pane(&mut k.veil[2], v);
        return;
    }
    let upper = if under {
        2
    } else if sh::rnd(seed, 2, 61) < 0.35 {
        1
    } else {
        0
    };
    pane(&mut k.veil[1], [v[0], split]);
    pane(&mut k.veil[upper], [split, v[1]]);
}

/// Column 81 round 7 (round 6's review: the glass shows the rooms only, the
/// reference's also carries soft reflections of trees): the crowns of the
/// trees across the street mirrored low in the glass over `u` by `v` (the
/// window's lower part), at depth `d`: a soft dark veil with a rounded,
/// uneven top, two to four crowns, their own height in every window, so no
/// two windows match and none reads as a painted range of hills.
fn crowns(m: &mut Mesh, w: &Wall, u: [f32; 2], v: [f32; 2], d: f32, seed: u32) {
    let (wd, ht) = (u[1] - u[0], v[1] - v[0]);
    if wd < 0.2 || ht < 0.2 {
        return;
    }
    // Round crowns about 0.3 m across in the glass, each at its own height.
    let n = ((wd / 0.3).round() as u32).clamp(3, 9);
    let cs: Vec<[f32; 3]> = (0..n)
        .map(|c| {
            let r = wd / n as f32 * sh::range(seed, 20 + c, 71, 0.6, 1.05);
            let cu = u[0] + wd * (c as f32 + sh::range(seed, 10 + c, 71, 0.1, 0.9)) / n as f32;
            [cu, v[0] + ht * sh::range(seed, 30 + c, 71, 0.45, 1.0) - r * 0.8, r]
        })
        .collect();
    let height = |x: f32, lobe: f32| {
        let mut y = v[0] + ht * 0.25;
        for c in &cs {
            let (r, dx) = (c[2] * lobe, x - c[0]);
            if dx.abs() < r {
                y = y.max(c[1] + (r * r - dx * dx).sqrt() * 0.9);
            }
        }
        y
    };
    // One faint veil, its outline broken a little into leaves.
    let cols = ((wd / 0.08).round() as u32).clamp(6, 22);
    let at = |j: u32| {
        let x = u[0] + wd * j as f32 / cols as f32;
        (x, (height(x, 1.0) + sh::range(seed, 40 + j, 71, -0.012, 0.012)).clamp(v[0], v[1]))
    };
    for j in 0..cols {
        let ((x0, h0), (x1, h1)) = (at(j), at(j + 1));
        face(m, w, [[x0, v[0], d], [x1, v[0], d], [x1, h1, d], [x0, h0, d]], w.n);
    }
}

/// A drawn sheer curtain on wall `w` over `u` by `v`: folds between `d[0]`
/// (the valleys) and `d[1]` (the ridges, towards the glass), each fold's two
/// faces real, so the light picks them out.
fn drape(m: &mut Mesh, w: &Wall, u: [f32; 2], v: [f32; 2], d: [f32; 2], seed: u32) {
    let n = (((u[1] - u[0]) / 0.15).round() as u32).clamp(2, 10) * 2;
    let at = |j: u32| {
        let off = if j == 0 || j == n { 0.0 } else { sh::range(seed, j, 41, -0.3, 0.3) };
        (u[0] + (u[1] - u[0]) * (j as f32 + off) / n as f32, if j.is_multiple_of(2) { d[0] } else { d[1] + sh::range(seed, j, 42, -0.012, 0.0) })
    };
    for j in 0..n {
        let ((x0, d0), (x1, d1)) = (at(j), at(j + 1));
        let (dx, dd) = (x1 - x0, d1 - d0);
        let l = (dx * dx + dd * dd).sqrt().max(1e-6);
        // The fold's normal: across it, towards the outside.
        let nr = [(w.n[0] * dx - w.t[0] * dd) / l, 0.0, (w.n[2] * dx - w.t[2] * dd) / l];
        face(m, w, [[x0, v[0], d0], [x1, v[0], d1], [x1, v[1], d1], [x0, v[1], d0]], nr);
    }
}

/// A window or door in the opening `u` by `v` of wall `w`: a dark aluminium
/// frame and mullions set back in the reveal, a sill, and light by light the
/// glazing: by day a pane that mirrors the sky, a drawn sheer curtain right
/// behind the glass, or clear glass onto a lamplit room (`panes`: one
/// see-through sheet over them all, and a room behind it: [`Rooms`] says
/// whether it is furnished and how far it may reach).
#[allow(clippy::too_many_arguments)]
fn opening(k: &mut Kit, w: &Wall, u: [f32; 2], v: [f32; 2], kind: Kind, seed: u32, i: u32, rooms: Rooms) {
    // Round 5: chunkier frames and mullions, as the reference's.
    let f = 0.08;
    let fd = [-0.19, -0.1];
    let (wd, ht) = (u[1] - u[0], v[1] - v[0]);
    add(&mut k.frame, w.bx([u[0], u[0] + f], v, fd));
    add(&mut k.frame, w.bx([u[1] - f, u[1]], v, fd));
    add(&mut k.frame, w.bx([u[0] + f, u[1] - f], [v[0], v[0] + f], fd));
    add(&mut k.frame, w.bx([u[0] + f, u[1] - f], [v[1] - f, v[1]], fd));
    let md = [-0.18, -0.11];
    // The lights' columns and the transom: low under a window's casements,
    // high over a door.
    let low = kind == Kind::Window || kind == Kind::Slim;
    let ty = if low { v[0] + ht * 0.3 } else { v[1] - if kind == Kind::Wide { 0.5 } else { 0.42 } };
    let (xs, n): ([f32; 4], usize) = match kind {
        Kind::Window => ([u[0] + f, u[0] + wd * 0.5, u[1] - f, 0.0], 2),
        Kind::Slim | Kind::Narrow => ([u[0] + f, u[1] - f, 0.0, 0.0], 1),
        Kind::Door | Kind::Wide => ([u[0] + f, u[0] + wd / 3.0, u[0] + wd * 2.0 / 3.0, u[1] - f], 3),
    };
    for &x in &xs[1..n] {
        add(&mut k.frame, w.bx([x - 0.04, x + 0.04], [v[0] + f, v[1] - f], md));
    }
    add(&mut k.frame, w.bx([u[0] + f, u[1] - f], [ty - 0.03, ty + 0.03], md));
    if low {
        // The opening casement's own sash.
        add(&mut k.frame, w.bx([xs[0], xs[1]], [ty + 0.03, ty + 0.07], [-0.17, -0.12]));
    }
    if kind == Kind::Door {
        // The sliding leaf's handle.
        add(&mut k.frame, w.bx([xs[1] + 0.08, xs[1] + 0.11], [v[0] + 0.95, v[0] + 1.25], [-0.1, -0.06]));
    }
    if kind != Kind::Door && kind != Kind::Narrow {
        // A pale stone sill, a little wider than the opening, its front
        // standing proud of the wall.
        add(&mut k.sill, w.bx([u[0] - 0.06, u[1] + 0.06], [v[0] - 0.075, v[0]], [-0.12, 0.055]));
    }
    // What each light shows.
    let mut lights = [Light::Pane; 3];
    let r = sh::rnd(seed, i, 1);
    match kind {
        Kind::Window => {
            if r < 0.42 {
                lights[0] = Light::Curtain;
            } else if r < 0.82 {
                lights[1] = Light::Curtain;
            }
        }
        Kind::Slim | Kind::Narrow => {
            if r < 0.36 {
                lights[0] = Light::Curtain;
            }
        }
        Kind::Door => {
            if r < 0.45 {
                lights[0] = Light::Curtain;
            } else if r < 0.88 {
                lights[2] = Light::Curtain;
            }
            if sh::rnd(seed, i, 2) < 0.6 {
                lights[1] = Light::Clear;
            }
        }
        Kind::Wide => {
            lights[0] = Light::Curtain;
            lights[1] = Light::Clear;
            if sh::rnd(seed, i, 2) < 0.6 {
                lights[2] = Light::Curtain;
            }
        }
    }
    let lit = lights[..n].contains(&Light::Clear);
    if k.panes {
        add(&mut k.glass, w.pane([u[0] + f * 0.5, u[1] - f * 0.5], [v[0] + f * 0.5, v[1] - f * 0.5], -0.145));
    }
    // The whole opening mirrors one view (its low lights the trees, its
    // casements the sky); a door under a balcony sees more of the trees
    // and less sky.
    let field = [v[0] + f - 0.012, v[1] - f + 0.012];
    let mirror = |k: &mut Kit, x: [f32; 2], id: u32| {
        if low {
            reflect(k, w, x, [field[0], ty], field, id, false);
            reflect(k, w, x, [ty, field[1]], field, id, false);
        } else {
            reflect(k, w, x, field, field, id, kind == Kind::Door);
        }
    };
    for c in 0..n {
        let x = [xs[c] - 0.012, xs[c + 1] + 0.012];
        let id = seed ^ (i * 31 + c as u32).wrapping_mul(0x2545_F491);
        match lights[c] {
            Light::Pane if !k.panes => mirror(k, x, id),
            Light::Curtain => {
                // Round 4: a sheer drawn to one side of the light, as the
                // reference's, the rest of the light mirroring the view.
                let cid = seed ^ (i * 31 + c as u32);
                let cw = (x[1] - x[0]) * sh::range(cid, c as u32, 43, 0.3, 0.5);
                let (cu, rest) = if sh::rnd(cid, c as u32, 44) < 0.5 { ([x[0], x[0] + cw], [x[0] + cw, x[1]]) } else { ([x[1] - cw, x[1]], [x[0], x[1] - cw]) };
                drape(&mut k.curtain, w, [cu[0] - 0.02, cu[1] + 0.02], [v[0] + 0.03, v[1] - 0.04], [-0.262, -0.215], cid);
                if !k.panes {
                    mirror(k, rest, id);
                }
            }
            _ => {}
        }
    }
    if k.panes {
        // Column 81 round 5: behind the see-through glass a room of its
        // own, a third of them lamplit (no mirrored view painted in).
        // Round 6: the sky and the trees mirrored over it.
        let lamp = room(k, w, u, v, kind, seed, i, rooms);
        sheen(k, w, [u[0] + f * 0.5, u[1] - f * 0.5], [v[0] + f * 0.5, v[1] - f * 0.5], seed ^ (i * 31).wrapping_mul(0x2545_F491), lamp, kind == Kind::Door, rooms.rich);
    } else if lit {
        // The lamplit room behind the clear light: its far wall and its
        // ceiling round the lamp, the lamp itself, by a door a floor lamp.
        let floor = if v[0] < GF { 0.0 } else { GF + ((v[0] - GF) / FH).floor() * FH };
        let ceil = floor + if v[0] < GF { GF } else { FH } - 0.31;
        let um = (xs[1] + xs[2]) * 0.5;
        add(&mut k.lit, w.bx([um - 1.9, um + 1.9], [floor + 0.03, ceil], [-3.62, -3.5]));
        let (a, c) = (w.at(um - 1.6, ceil - 0.012, -0.36), w.at(um + 1.6, ceil - 0.012, -3.5));
        add(&mut k.lit, ceiling_quad([a[0].min(c[0]), a[0].max(c[0])], a[1], [a[2].min(c[2]), a[2].max(c[2])]));
        let p = w.at(um + sh::range(seed, i, 5, -0.3, 0.3), ceil - 0.03, -1.5);
        let s = 0.24;
        add(&mut k.warm, ceiling_quad([p[0] - s, p[0] + s], p[1], [p[2] - s, p[2] + s]));
        if kind == Kind::Door {
            let lu = if sh::rnd(seed, i, 6) < 0.5 { xs[1] + 0.3 } else { xs[2] - 0.3 };
            add(&mut k.frame, w.bx([lu - 0.015, lu + 0.015], [v[0], v[0] + 1.35], [-1.2, -1.17]));
            add(&mut k.warm, w.bx([lu - 0.17, lu + 0.17], [v[0] + 1.3, v[0] + 1.62], [-1.35, -1.02]));
        }
    }
}

/// A down-facing quad at height `y` over `x` by `z` (a ceiling light).
fn ceiling_quad(x: [f32; 2], y: f32, z: [f32; 2]) -> Mesh {
    let mut m = geo::MeshBuilder::new();
    let n = [0.0, -1.0, 0.0];
    let a = m.vertex([x[0], y, z[0]], n);
    let b2 = m.vertex([x[1], y, z[0]], n);
    let c = m.vertex([x[1], y, z[1]], n);
    let e = m.vertex([x[0], y, z[1]], n);
    m.quad(a, b2, c, e);
    m.finish()
}

/// The room behind the opening `u` by `v` of wall `w` (`panes`, column 81
/// round 5): its far wall a few metres in and a partition either side (so
/// the glass shows a room at its own depth, never the far side of the
/// building), in one of three muted tones by day or, in about a third of
/// them, warm under a lamp, all within `rooms.span` along the wall. Where
/// `rooms.rich` (the walls the reference shows) it is furnished: a
/// picture on the far wall, a bookcase or a low
/// cabinet, a sofa where a door shows the floor, and a pendant (glowing
/// when lit, its shade pale and off by day) with the ceiling round it
/// lamplit in a lit room, so each window looks into a different room.
/// Whether it is lamplit.
#[allow(clippy::too_many_arguments)]
fn room(k: &mut Kit, w: &Wall, u: [f32; 2], v: [f32; 2], kind: Kind, seed: u32, i: u32, rooms: Rooms) -> bool {
    let ground = v[0] < GF;
    let floor = if ground { 0.0 } else { GF + ((v[0] - GF) / FH).floor() * FH };
    let ceil = floor + if ground { GF } else { FH } - 0.31;
    let id = seed ^ (i + 1).wrapping_mul(0x9E37_79B9);
    let lit = sh::rnd(id, 0, 11) < 0.34;
    let d = sh::range(id, 1, 11, 2.7, 4.0);
    let ua = (u[0] - sh::range(id, 2, 11, 0.35, 1.0)).max(rooms.span[0].min(u[0] - 0.05));
    let ub = (u[1] + sh::range(id, 3, 11, 0.35, 1.0)).min(rooms.span[1].max(u[1] + 0.05));
    let tone = (sh::rnd(id, 4, 11) * 3.0) as usize % 3;
    let wall = |k: &mut Kit, m: Mesh| add(if lit { &mut k.lit } else { &mut k.room[tone] }, m);
    wall(k, w.bx([ua - 0.1, ub + 0.1], [floor, ceil], [-d - 0.1, -d]));
    wall(k, w.bx([ua - 0.1, ua], [floor, ceil], [-d, -T - 0.02]));
    wall(k, w.bx([ub, ub + 0.1], [floor, ceil], [-d, -T - 0.02]));
    if !rooms.rich {
        return lit;
    }
    let um = (u[0] + u[1]) * 0.5;
    // A picture on the far wall, off to one side: a dark frame round a
    // canvas in one of two muted colours.
    let pu = um + sh::range(id, 5, 11, -0.7, 0.7);
    let (pw, ph) = (sh::range(id, 6, 11, 0.5, 0.95), sh::range(id, 7, 11, 0.4, 0.7));
    let py = floor + sh::range(id, 8, 11, 1.3, 1.6);
    add(&mut k.frame, w.bx([pu - pw * 0.5, pu + pw * 0.5], [py, py + ph], [-d + 0.002, -d + 0.03]));
    add(&mut k.art[(id >> 3) as usize % 2], w.bx([pu - pw * 0.5 + 0.035, pu + pw * 0.5 - 0.035], [py + 0.035, py + ph - 0.035], [-d + 0.004, -d + 0.034]));
    // A bookcase or a low cabinet against the far wall, to the other side.
    let side = if pu < um { 1.0 } else { -1.0 };
    let cu = um + side * sh::range(id, 9, 11, 0.6, 1.1);
    if sh::rnd(id, 10, 11) < 0.55 {
        add(&mut k.wood, w.bx([cu - 0.45, cu + 0.45], [floor, floor + 2.1], [-d + 0.002, -d + 0.36]));
        for s in 0..4u32 {
            let y = floor + 0.12 + 0.5 * s as f32;
            add(&mut k.art[(s as usize + tone) % 2], w.bx([cu - 0.4, cu + sh::range(id, 12 + s, 11, 0.1, 0.4)], [y, y + 0.3], [-d + 0.04, -d + 0.37]));
        }
    } else {
        add(&mut k.wood, w.bx([cu - 0.7, cu + 0.7], [floor, floor + 0.8], [-d + 0.002, -d + 0.45]));
        add(&mut k.lit, w.bx([cu - 0.2, cu + 0.2], [floor + 0.8, floor + 1.25], [-d + 0.1, -d + 0.3]));
    }
    // Where a door shows the floor, a sofa facing out.
    if (kind == Kind::Door || kind == Kind::Wide) && sh::rnd(id, 16, 11) < 0.8 {
        sofa(k, w, [um - 0.95, um + 0.95], floor, -d + 0.05);
    }
    // A pendant over the room, a metre or two in from the glass.
    let lu = um + sh::range(id, 17, 11, -0.5, 0.5);
    let lp = w.at(lu, ceil, -sh::range(id, 18, 11, 1.1, 1.8));
    let drop = sh::range(id, 19, 11, 0.45, 0.75);
    add(&mut k.frame, b::rod(lp, [lp[0], lp[1] - drop, lp[2]], 0.012, 4));
    let mut shade = sh::frustum(0.24, 0.09, 0.22, 10);
    geo::transform(&mut shade, [1.0; 3], [lp[0], lp[1] - drop - 0.2, lp[2]]);
    add(if lit { &mut k.warm } else { &mut k.sofa }, shade);
    if lit {
        // The ceiling round it in the lamp's warm light.
        let (a, c) = (w.at(um - 1.5, ceil - 0.01, -0.4), w.at(um + 1.5, ceil - 0.01, -d + 0.1));
        add(&mut k.lit, ceiling_quad([a[0].min(c[0]), a[0].max(c[0])], a[1], [a[2].min(c[2]), a[2].max(c[2])]));
    }
    lit
}

/// A sofa inside wall `w` facing out over `u`, on the floor at `v`, its
/// back `d` inside the face.
fn sofa(k: &mut Kit, w: &Wall, u: [f32; 2], v: f32, d: f32) {
    add(&mut k.sofa, w.bx(u, [v, v + 0.42], [d, d + 0.85]));
    add(&mut k.sofa, w.bx(u, [v + 0.42, v + 0.85], [d, d + 0.22]));
    add(&mut k.sofa, w.bx([u[0], u[0] + 0.2], [v + 0.42, v + 0.62], [d, d + 0.85]));
    add(&mut k.sofa, w.bx([u[1] - 0.2, u[1]], [v + 0.42, v + 0.62], [d, d + 0.85]));
    // A low wooden table before it.
    let m = (u[0] + u[1]) * 0.5;
    add(&mut k.wood, w.bx([m - 0.5, m + 0.5], [v + 0.38, v + 0.42], [d + 1.2, d + 1.75]));
    add(&mut k.wood, w.bx([m - 0.45, m + 0.45], [v, v + 0.38], [d + 1.25, d + 1.7]));
}

/// A conifer's crown (column 81 round 4: the reference's dwarf spruces are
/// narrow pointed cones, not stacked balls): from `foot` up `h`, `r` at its
/// widest a quarter of the way up, tapering to a spire; every vertex pushed
/// in or out a little, so its outline breaks into tufts of needles.
fn spire(foot: [f32; 3], r: f32, h: f32, seed: u32) -> Mesh {
    let mut m = sh::blob([1.0; 3], [0.0; 3], 0.3, seed, 2);
    for (j, v) in m.vertices.iter_mut().enumerate() {
        let t = ((v[1] + 1.0) * 0.5).clamp(0.0, 1.0);
        // The sphere's own girth times the taper peaks at about 0.68.
        let k = r * (1.0 - t).powf(0.85) / 0.68 * sh::range(seed, j as u32, 33, 0.74, 1.18);
        *v = [foot[0] + v[0] * k, foot[1] + t * h, foot[2] + v[2] * k, 0.0, 1.0, 0.0];
    }
    geo::smooth_normals(&mut m);
    m
}

/// A potted conifer standing at `at` (the pot's foot), `s` its size: a
/// dwarf spruce, a narrow cone of needles rising from the pot.
fn conifer(k: &mut Kit, at: [f32; 3], s: f32, seed: u32, i: u32) {
    let mut pot = sh::frustum(0.15 * s, 0.19 * s, 0.38 * s, 14);
    geo::transform(&mut pot, [1.0; 3], at);
    add(&mut k.pot, pot);
    let r = 0.2 * s * sh::range(seed, i, 31, 0.9, 1.1);
    let h = 0.98 * s * sh::range(seed, i, 32, 0.9, 1.1);
    add(&mut k.plants[(i as usize) % 2 * 2], spire([at[0], at[1] + 0.3 * s, at[2]], r, h, seed.wrapping_add(i * 17)));
}

/// A patio chair at `at` (its seat's foot centre), turned to face `face`
/// (+1 towards +x, -1 towards -x), in the wall's frame `w`.
fn chair(k: &mut Kit, w: &Wall, u: f32, v: f32, d: f32, face: f32) {
    let s = 0.24;
    add(&mut k.rail, w.bx([u - s, u + s], [v + 0.42, v + 0.46], [d - s, d + s]));
    let bu = if face > 0.0 { [u - s, u - s + 0.04] } else { [u + s - 0.04, u + s] };
    add(&mut k.rail, w.bx(bu, [v + 0.46, v + 0.88], [d - s, d + s]));
    // Round 5: a pale seat cushion, so the chair reads through the glass.
    add(&mut k.sofa, w.bx([u - s + 0.03, u + s - 0.03], [v + 0.46, v + 0.53], [d - s + 0.03, d + s - 0.03]));
    for (a, c) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (pu, pd) = (u + a * (s - 0.02), d + c * (s - 0.02));
        add(&mut k.rail, w.bx([pu - 0.015, pu + 0.015], [v, v + 0.42], [pd - 0.015, pd + 0.015]));
    }
}

/// A balcony on wall `w` over `u` at floor level `v`, projecting `depth`:
/// a pale concrete slab, a glass balustrade in a frame of dark posts and
/// rails, and some of chairs, a table and potted conifers on it.
#[allow(clippy::too_many_arguments)]
fn balcony(k: &mut Kit, w: &Wall, u: [f32; 2], v: f32, depth: f32, seed: u32, i: u32, furnish: f32) {
    add(&mut k.slab, w.bx(u, [v - 0.3, v + 0.02], [0.0, depth]));
    // Its underside lies in its own lee.
    add(&mut k.under, w.bx([u[0] + 0.03, u[1] - 0.03], [v - 0.312, v - 0.3], [0.0, depth - 0.03]));
    let top = v + 1.07;
    let e = 0.09;
    let (a, c, fd) = (u[0] + e, u[1] - e, depth - e);
    // Rails: the top rail, a shoe at the foot, along the front and sides.
    for (y0, y1) in [(top - 0.05, top), (v + 0.06, v + 0.12)] {
        add(&mut k.rail, w.bx([a - 0.025, c + 0.025], [y0, y1], [fd - 0.025, fd + 0.025]));
        add(&mut k.rail, w.bx([a - 0.025, a + 0.025], [y0, y1], [0.05, fd]));
        add(&mut k.rail, w.bx([c - 0.025, c + 0.025], [y0, y1], [0.05, fd]));
    }
    // Posts at the corners and about every 1.15 m along the front, one
    // midway along each side.
    let n = ((c - a) / 1.15).round().max(1.0) as u32;
    for p in 0..=n {
        let x = a + (c - a) * p as f32 / n as f32;
        add(&mut k.rail, w.bx([x - 0.025, x + 0.025], [v + 0.02, top], [fd - 0.025, fd + 0.025]));
    }
    let sm = (0.05 + fd) * 0.5;
    for x in [a, c] {
        add(&mut k.rail, w.bx([x - 0.025, x + 0.025], [v + 0.02, top], [sm - 0.025, sm + 0.025]));
    }
    // The glass, a thin clear sheet between each pair of posts, a hand
    // clear of them: see-through where the renderer has the see-through
    // pass (what stands on the balcony shows through it), a tinted gloss
    // where it has none.
    let glass = &mut k.rail_glass;
    let (g, gv) = (0.05, [v + 0.15, top - 0.075]);
    for p in 0..n {
        let (xa, xb) = (a + (c - a) * p as f32 / n as f32 + g, a + (c - a) * (p + 1) as f32 / n as f32 - g);
        add(glass, w.bx([xa, xb], gv, [fd - 0.006, fd + 0.006]));
    }
    for x in [a, c] {
        add(glass, w.bx([x - 0.006, x + 0.006], gv, [0.1, sm - g]));
        add(glass, w.bx([x - 0.006, x + 0.006], gv, [sm + g, fd - g]));
    }
    // What stands on it: every floor of every bay its own set, so no two
    // balconies above each other match (a bistro table and two chairs, a
    // leafy plant in a tall pot, a conifer, a lounge chair by a side
    // table, a dining table and four chairs); plants rise over the rail.
    let id = seed.wrapping_add(i * 97);
    let on = |t: u32, p: f32| sh::rnd(id, t, 3) < p * furnish;
    let (dm, mid) = (depth * 0.5, (a + c) * 0.5 + sh::range(id, 4, 3, -0.4, 0.3));
    match (i + seed % 4) % 4 {
        0 => {
            // A bistro set and a conifer at the far corner, a leafy pot at
            // the near one.
            if on(1, 0.95) {
                bistro(k, w, mid - 0.3, v + 0.02, dm, 0.36);
                chair(k, w, mid - 1.0, v + 0.02, dm, 1.0);
                chair(k, w, mid + 0.4, v + 0.02, dm, -1.0);
            }
            if on(2, 0.9) {
                conifer(k, w.at(a + 0.38, v + 0.02, fd - 0.4), sh::range(id, 2, 3, 1.35, 1.65), seed, i * 3);
            }
            if on(3, 0.8) {
                leafy(k, w.at(c - 0.4, v + 0.02, fd - 0.42), sh::range(id, 6, 3, 0.9, 1.15), id, 1, true);
            }
        }
        1 => {
            // A big leafy plant at the front corner, a lounge chair by a
            // little side table.
            if on(1, 0.95) {
                leafy(k, w.at(a + 0.45, v + 0.02, fd - 0.45), sh::range(id, 2, 3, 1.15, 1.4), id, 2, false);
            }
            if on(2, 1.0) {
                // Round 5: two lounge chairs either side of the little table.
                // Round 7: a square side table between them, a second by the
                // far one.
                lounge(k, w, c - 1.1, v + 0.02, dm - 0.1, id);
                side_table(k, w, c - 0.42, v + 0.02, dm + 0.05);
                lounge(k, w, mid - 0.2, v + 0.02, dm - 0.1, id + 1);
                side_table(k, w, mid - 0.2 - 0.68, v + 0.02, dm + 0.05);
            }
            if on(3, 0.6) {
                leafy(k, w.at(mid - 1.0, v + 0.02, 0.35), 0.75, id, 3, true);
            }
        }
        2 => {
            // A dining table and four chairs, a small conifer at the near
            // corner.
            if on(1, 0.95) {
                dining(k, w, mid, v + 0.02, dm);
            }
            if on(2, 0.85) {
                conifer(k, w.at(c - 0.35, v + 0.02, fd - 0.35), sh::range(id, 6, 3, 1.0, 1.3), seed ^ 0x51, i * 3 + 1);
            }
        }
        _ => {
            // Plants at both corners, one chair at a round table.
            if on(1, 0.95) {
                conifer(k, w.at(a + 0.35, v + 0.02, fd - 0.35), sh::range(id, 2, 3, 1.2, 1.5), seed, i * 3 + 2);
            }
            if on(2, 0.9) {
                leafy(k, w.at(c - 0.45, v + 0.02, fd - 0.45), sh::range(id, 6, 3, 1.0, 1.3), id, 4, false);
            }
            if on(3, 1.0) {
                bistro(k, w, mid + 0.2, v + 0.02, dm, 0.32);
                chair(k, w, mid - 0.45, v + 0.02, dm, 1.0);
                chair(k, w, mid + 0.85, v + 0.02, dm, -1.0);
            }
        }
    }
}

/// A round bistro table of radius `r` on wall `w` at `u`, on the floor at
/// `v`, `d` out from the wall: a dark metal top on a stem and foot.
fn bistro(k: &mut Kit, w: &Wall, u: f32, v: f32, d: f32, r: f32) {
    let p = w.at(u, v + 0.72, d);
    let mut top = sh::frustum(r, r, 0.03, 16);
    geo::transform(&mut top, [1.0; 3], p);
    add(&mut k.rail, top);
    add(&mut k.rail, b::rod(w.at(u, v, d), p, 0.025, 6));
    let mut foot = sh::frustum(r * 0.6, r * 0.5, 0.02, 12);
    geo::transform(&mut foot, [1.0; 3], w.at(u, v, d));
    add(&mut k.rail, foot);
}

/// A dining table (wood on dark legs) centred at `u`, `d` out from the
/// wall, with a chair at each long side's ends.
fn dining(k: &mut Kit, w: &Wall, u: f32, v: f32, d: f32) {
    let (hu, hd) = (0.6, 0.38);
    add(&mut k.wood, w.bx([u - hu, u + hu], [v + 0.7, v + 0.74], [d - hd, d + hd]));
    for (a, c) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (pu, pd) = (u + a * (hu - 0.06), d + c * (hd - 0.06));
        add(&mut k.rail, w.bx([pu - 0.02, pu + 0.02], [v, v + 0.7], [pd - 0.02, pd + 0.02]));
    }
    chair(k, w, u - hu - 0.32, v, d - 0.18, 1.0);
    chair(k, w, u + hu + 0.32, v, d + 0.18, -1.0);
    chair(k, w, u - 0.3, v, d - hd - 0.3, 1.0);
    chair(k, w, u + 0.3, v, d + hd + 0.3, -1.0);
}

/// A lounge chair facing out at `u`, `d` out from the wall (column 81 round
/// 7: round 6's review, plain white boxes against the reference's framed,
/// cushioned furniture): an open dark frame (four legs rising to slim arm
/// rails, a seat rail, a back rail), a thick pale seat cushion between the
/// arms, a back cushion leaning back in two steps and a coloured throw
/// pillow against it.
fn lounge(k: &mut Kit, w: &Wall, u: f32, v: f32, d: f32, seed: u32) {
    let (s, t, arm) = (0.37, 0.035, v + 0.58);
    let (back, front) = (d - s, d + s);
    for x in [u - s, u + s - t] {
        for z in [back, front - t] {
            add(&mut k.rail, w.bx([x, x + t], [v, arm], [z, z + t]));
        }
        add(&mut k.rail, w.bx([x, x + t], [arm, arm + 0.035], [back, front]));
        add(&mut k.rail, w.bx([x, x + t], [v + 0.24, v + 0.28], [back, front]));
    }
    add(&mut k.rail, w.bx([u - s + t, u + s - t], [v + 0.24, v + 0.28], [front - t, front]));
    add(&mut k.rail, w.bx([u - s, u + s], [v + 0.8, v + 0.84], [back, back + t]));
    add(&mut k.rail, w.bx([u - s + t, u + s - t], [v + 0.24, v + 0.8], [back, back + 0.02]));
    let (c0, c1) = (u - s + t + 0.01, u + s - t - 0.01);
    add(&mut k.sofa, w.bx([c0, c1], [v + 0.28, v + 0.43], [back + 0.16, front - 0.01]));
    add(&mut k.sofa, w.bx([c0, c1], [v + 0.43, v + 0.62], [back + 0.03, back + 0.2]));
    add(&mut k.sofa, w.bx([c0, c1], [v + 0.62, v + 0.8], [back + 0.02, back + 0.15]));
    let pu = u + sh::range(seed, 1, 81, -0.08, 0.08);
    add(&mut k.art[(seed as usize) % 2], w.bx([pu - 0.17, pu + 0.17], [v + 0.43, v + 0.72], [back + 0.2, back + 0.3]));
}

/// A small square side table at `u`, `d` out from the wall (round 7): a
/// slatted wooden top on a slim dark frame.
fn side_table(k: &mut Kit, w: &Wall, u: f32, v: f32, d: f32) {
    let (s, t, h) = (0.22, 0.03, v + 0.46);
    for x in [u - s, u + s - t] {
        for z in [d - s, d + s - t] {
            add(&mut k.rail, w.bx([x, x + t], [v, h - 0.03], [z, z + t]));
        }
    }
    add(&mut k.rail, w.bx([u - s, u + s], [h - 0.05, h - 0.03], [d - s, d + s]));
    for i in 0..3u32 {
        let z = d - s + 0.01 + i as f32 * (2.0 * s - 0.02) / 3.0;
        add(&mut k.wood, w.bx([u - s, u + s], [h - 0.03, h], [z + 0.008, z + (2.0 * s - 0.02) / 3.0 - 0.008]));
    }
}

/// A leafy plant in a tall pot standing at `at` (the pot's foot), `s` its
/// size, rising above a balcony's rail; `light` a pale pot, else a dark
/// one. Column 81 round 4: as the reference's potted palms and ferns, a
/// low leafy cushion over the rim and long fronds fanning up and out from
/// it, arching over at their tips, each its own tapered leaf in one of two
/// greens (the old head of round balls read as topiary).
fn leafy(k: &mut Kit, at: [f32; 3], s: f32, seed: u32, i: u32, light: bool) {
    let ph = 0.48 * s;
    let mut pot = sh::frustum(0.15 * s, 0.2 * s, ph, 14);
    geo::transform(&mut pot, [1.0; 3], at);
    add(if light { &mut k.sill } else { &mut k.pot }, pot);
    let top = at[1] + ph;
    let heart = [at[0], top + 0.08 * s, at[2]];
    add(&mut k.plants[2], tufted(sh::blob([0.22 * s, 0.16 * s, 0.22 * s], heart, 0.8, seed.wrapping_add(i * 16), 1), heart, seed ^ i));
    let n = 22u32;
    for l in 0..n {
        let id = i * 32 + l;
        // Round the pot, the inner fronds the tallest and most upright.
        let a = (l as f32 + sh::range(seed, id, 51, -0.35, 0.35)) * 2.399_963;
        let inner = l % 3 == 0;
        let h = s * if inner { sh::range(seed, id, 52, 0.62, 0.82) } else { sh::range(seed, id, 52, 0.38, 0.6) };
        let out = s * if inner { sh::range(seed, id, 53, 0.12, 0.24) } else { sh::range(seed, id, 53, 0.3, 0.46) };
        let w = s * sh::range(seed, id, 54, 0.15, 0.22);
        let mut f = sh::blade(w, h, [0.0, out], 3);
        sh::rotate(&mut f, [0.0, 1.0, 0.0], a);
        let r0 = sh::range(seed, id, 55, 0.0, 0.08) * s;
        geo::transform(&mut f, [1.0; 3], [at[0] + r0 * a.sin(), top, at[2] + r0 * a.cos()]);
        add(&mut k.plants[usize::from(l % 2 == 0)], f);
    }
}

/// A stone-clad planter along wall `w` over `u`, `d` out from its face: a
/// back row of rounded shrubs, hydrangeas in cream flower and small
/// conifers, low mounds before them.
fn planter(k: &mut Kit, w: &Wall, u: [f32; 2], d: [f32; 2], hgt: f32, seed: u32, density: f32) {
    if u[1] - u[0] < 0.6 {
        return;
    }
    let t = 0.16;
    add(&mut k.planter, w.bx(u, [0.0, hgt], [d[1] - t, d[1]]));
    add(&mut k.planter, w.bx(u, [0.0, hgt], [d[0], d[0] + t]));
    add(&mut k.planter, w.bx([u[0], u[0] + t], [0.0, hgt], [d[0] + t, d[1] - t]));
    add(&mut k.planter, w.bx([u[1] - t, u[1]], [0.0, hgt], [d[0] + t, d[1] - t]));
    if k.fine {
        // Split-face stone on the three faces that show.
        let (nt, nn) = ([-w.t[0], 0.0, -w.t[2]], [-w.n[0], 0.0, -w.n[2]]);
        let faces = [
            Wall { o: w.at(u[0], 0.0, d[1]), t: w.t, n: w.n, len: u[1] - u[0] },
            Wall { o: w.at(u[0], 0.0, d[0]), t: w.n, n: nt, len: d[1] - d[0] },
            Wall { o: w.at(u[1], 0.0, d[1]), t: nn, n: w.t, len: d[1] - d[0] },
        ];
        let clad = &mut k.clad;
        for (j, fc) in faces.iter().enumerate() {
            lay([0.0, fc.len], [0.0, hgt - 0.02], &[], &CLAD, seed ^ (0x9E3 + j as u32), |r, pick, id| {
                unit(&mut clad[usize::from(pick > 0.62)], fc, r, CLAD.proud, CLAD.rough, id);
            });
        }
    }
    // The coping, proud all round.
    let (e, c0, c1) = (0.045, hgt - 0.02, hgt + 0.06);
    add(&mut k.sill, w.bx([u[0] - e, u[1] + e], [c0, c1], [d[1] - t - 0.02, d[1] + e]));
    add(&mut k.sill, w.bx([u[0] - e, u[1] + e], [c0, c1], [d[0] - 0.02, d[0] + t + 0.02]));
    add(&mut k.sill, w.bx([u[0] - e, u[0] + t + 0.02], [c0, c1], [d[0] + t + 0.02, d[1] - t - 0.02]));
    add(&mut k.sill, w.bx([u[1] - t - 0.02, u[1] + e], [c0, c1], [d[0] + t + 0.02, d[1] - t - 0.02]));
    add(&mut k.soil, w.bx([u[0] + t, u[1] - t], [0.0, hgt - 0.06], [d[0] + t, d[1] - t]));
    let (len, dm, soil) = (u[1] - u[0] - 2.0 * t, (d[0] + d[1]) * 0.5, hgt - 0.08);
    let dens = density.clamp(0.3, 1.0);
    // The back row.
    let nb = (len / 0.68 * dens).round().max(1.0) as u32;
    for i in 0..nb {
        let uu = u[0] + t + (i as f32 + 0.5) * len / nb as f32 + sh::range(seed, i, 71, -0.14, 0.14);
        let dd = dm - 0.16 + sh::range(seed, i, 72, -0.08, 0.08);
        let r = sh::range(seed, i, 73, 0.3, 0.46);
        let hh = r * sh::range(seed, i, 74, 0.85, 1.2);
        let c = w.at(uu, soil + hh * 0.72, dd);
        let what = sh::rnd(seed, i, 75);
        if what < 0.42 {
            // A hydrangea: a loose light-green bush of leaf clumps under
            // big mophead heads of cream florets (round 5: each head a
            // bumpy dome a third of a metre across, set into the bush, not
            // round 4's small white dots).
            bush(k, 1, c, r, hh, seed.wrapping_add(i * 19), 4);
            let heads = 3 + (sh::rnd(seed, i, 77) * 3.0) as u32;
            for h in 0..heads {
                let a = (h as f32 + sh::rnd(seed, i * 8 + h, 78)) * std::f32::consts::TAU / heads as f32;
                let up = sh::range(seed, i * 8 + h, 79, 0.35, 0.85);
                let rr = (1.0 - up * up).sqrt() * r * 0.8;
                let p = [c[0] + rr * a.cos(), c[1] + up * hh * 0.85, c[2] + rr * a.sin()];
                let fr = sh::range(seed, i * 8 + h, 80, 0.12, 0.17);
                // Round 6 (round 5's review: white puffs): a mophead of
                // florets, a cream dome broken by little four-petalled
                // flowers standing out of it, some of them a greener cream.
                let (dome, florets) = clump(p, [fr, fr * 0.8, fr], 12, 0.075, seed.wrapping_add(i * 8 + h));
                let tint = usize::from(sh::rnd(seed, i * 8 + h, 81) < 0.3);
                add(&mut k.flowers[tint], dome);
                add(&mut k.flowers[1 - tint], florets);
            }
        } else if what < 0.9 {
            // A loose shrub: clumps of leaves in two greens, the lower ones
            // darker, gaps between them (round 5: no more smooth balls).
            bush(k, 0, c, r, hh, seed.wrapping_add(i * 19), 4);
            let side = if sh::rnd(seed, i, 82) < 0.5 { -1.0 } else { 1.0 };
            let c2 = w.at(uu + side * r * 0.7, soil + hh * 0.4, dd + 0.1);
            bush(k, 1, c2, r * 0.7, hh * 0.6, seed.wrapping_add(i * 23), 2);
        } else {
            // A small conifer: a dwarf spruce's narrow cone.
            add(&mut k.plants[2], spire(w.at(uu, soil - 0.04, dd), 0.22, 0.95, seed.wrapping_add(i * 29)));
        }
    }
    // Along the front, low mounds and (round 4, as the reference's hostas
    // and ferns) leafy rosettes of broad arching leaves.
    let nf = (len / 0.44 * dens).round().max(1.0) as u32;
    for i in 0..nf {
        let uu = u[0] + t + (i as f32 + 0.5) * len / nf as f32 + sh::range(seed, i, 91, -0.12, 0.12);
        let r = sh::range(seed, i, 93, 0.18, 0.3);
        let hh = r * sh::range(seed, i, 94, 0.6, 0.85);
        let c = w.at(uu, soil + hh * 0.6, dm + 0.27 + sh::range(seed, i, 92, -0.06, 0.06));
        let tone = (sh::rnd(seed, i, 95) * 3.0) as usize % 3;
        if sh::rnd(seed, i, 96) < 0.55 {
            rosette(k, w.at(uu, soil - 0.02, dm + 0.25), r * 1.5, seed ^ (i * 17), tone);
        } else {
            // Round 6: a low leafy mound, not a ball.
            let (core, leaves) = clump(c, [r, hh, r], 26, 0.11, seed.wrapping_add(i * 31 + 7));
            add(&mut k.plants[2], core);
            add(&mut k.plants[tone % 2], leaves);
        }
    }
}

/// A leafy rosette at `at` (its foot), `s` across: broad leaves arching up
/// and out all round from a low heart (hostas and ferns in a planter).
fn rosette(k: &mut Kit, at: [f32; 3], s: f32, seed: u32, tone: usize) {
    for l in 0..9u32 {
        let a = (l as f32 + sh::range(seed, l, 56, -0.3, 0.3)) * 2.399_963;
        let h = s * sh::range(seed, l, 57, 0.35, 0.6);
        let out = s * sh::range(seed, l, 58, 0.3, 0.5);
        let mut f = sh::blade(s * sh::range(seed, l, 59, 0.22, 0.32), h, [0.0, out], 3);
        sh::rotate(&mut f, [0.0, 1.0, 0.0], a);
        geo::transform(&mut f, [1.0; 3], at);
        add(&mut k.plants[(tone + l as usize % 2) % 3], f);
    }
}

/// A loose shrub into `m` (column 81 round 5): `n` leaf clumps of their own
/// sizes scattered through the mound round `c` (`r` across, `hh` high),
/// each with its outline tufted, so it reads as clusters of leaves with
/// gaps and shadow between them, not as one smooth ball.
///
/// Round 6 (round 5's review: round blob shrubs): each clump a small dark
/// core under loose leaves of its own ([`clump`]), the leaves in `tone`'s
/// green and the next, the cores in the darkest.
fn bush(k: &mut Kit, tone: usize, c: [f32; 3], r: f32, hh: f32, seed: u32, n: u32) {
    for j in 0..n {
        let a = (j as f32 + sh::rnd(seed, j, 83) * 0.8) * std::f32::consts::TAU / n as f32;
        let up = sh::range(seed, j, 84, -0.3, 0.7);
        let out = (1.0 - up * up).max(0.0).sqrt() * sh::range(seed, j, 85, 0.3, 0.58);
        let p = [c[0] + out * r * a.cos(), c[1] + up * hh * 0.5, c[2] + out * r * a.sin()];
        let s = sh::range(seed, j, 86, 0.5, 0.68);
        let (core, leaves) = clump(p, [r * s, hh * s * 0.85, r * s], 30, 0.13, seed.wrapping_add(j * 7));
        add(&mut k.plants[2], core);
        add(&mut k.plants[(tone + j as usize) % 2], leaves);
    }
}

/// One clump of foliage round `c` (`half` its half sizes): a coarse lumpy
/// core, shadowed inside, and `n` leaves about `size` long laid over it,
/// each a pointed oval facing out and up at its own tilt, a little in or
/// out of the core's surface, so the outline breaks into leaves against the
/// light and the clump reads as loose foliage, not a ball. The core, the
/// leaves.
fn clump(c: [f32; 3], half: [f32; 3], n: u32, size: f32, seed: u32) -> (Mesh, Mesh) {
    let core = tufted(sh::blob([half[0] * 0.82, half[1] * 0.82, half[2] * 0.82], c, 0.9, seed, 0), c, seed ^ 0x5A);
    let mut m = geo::MeshBuilder::new();
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    for j in 0..n {
        // Round the clump, more of them on its upper half.
        let az = sh::rnd(seed, j, 21) * std::f32::consts::TAU;
        let y = sh::range(seed, j, 22, -0.35, 1.0);
        let ring = (1.0 - y * y).max(0.0).sqrt();
        let dir = [ring * az.cos(), y, ring * az.sin()];
        let k = sh::range(seed, j, 23, 0.88, 1.1);
        let p = [c[0] + dir[0] * half[0] * k, c[1] + dir[1] * half[1] * k, c[2] + dir[2] * half[2] * k];
        let nrm = norm([dir[0] + sh::range(seed, j, 24, -0.4, 0.4), dir[1] + 0.55, dir[2] + sh::range(seed, j, 25, -0.4, 0.4)]);
        let spin = sh::rnd(seed, j, 26) * std::f32::consts::TAU;
        let side = if nrm[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let a0 = norm(cross(nrm, side));
        let b0 = cross(nrm, a0);
        let a = [a0[0] * spin.cos() + b0[0] * spin.sin(), a0[1] * spin.cos() + b0[1] * spin.sin(), a0[2] * spin.cos() + b0[2] * spin.sin()];
        let b = cross(nrm, a);
        let (l, w) = (size * sh::range(seed, j, 27, 0.75, 1.25) * 0.5, size * sh::range(seed, j, 28, 0.2, 0.28));
        let at = |s: f32, t: f32| [p[0] + a[0] * s + b[0] * t, p[1] + a[1] * s + b[1] * t, p[2] + a[2] * s + b[2] * t];
        let v0 = m.vertex(at(-l, 0.0), nrm);
        let v1 = m.vertex(at(0.0, -w), nrm);
        let v2 = m.vertex(at(l, 0.0), nrm);
        let v3 = m.vertex(at(0.0, w), nrm);
        m.quad(v0, v1, v2, v3);
    }
    (core, m.finish())
}

/// A shrub's mound `m` round its centre `c` with its outline broken into
/// leafy tufts (column 81 round 4): every vertex pushed out or in a little,
/// so the edge reads as leaves against the light, not a smooth ball.
fn tufted(mut m: Mesh, c: [f32; 3], seed: u32) -> Mesh {
    for (j, v) in m.vertices.iter_mut().enumerate() {
        let k = sh::range(seed, j as u32, 34, 0.86, 1.12);
        for a in 0..3 {
            v[a] = c[a] + (v[a] - c[a]) * k;
        }
    }
    geo::smooth_normals(&mut m);
    m
}

/// A downpipe on wall `w` at `u`, `out` from its face, from the apron to
/// `top`, its offset running back into the roof plate's soffit.
fn downpipe(k: &mut Kit, w: &Wall, u: f32, out: f32, top: f32) {
    let r = 0.05;
    add(&mut k.rail, b::rod(w.at(u, 0.0, out), w.at(u, top - 0.35, out), r, 10));
    add(&mut k.rail, b::rod(w.at(u, top - 0.35, out), w.at(u, top - 0.12, out + 0.35), r, 10));
    add(&mut k.rail, b::rod(w.at(u, top - 0.12, out + 0.35), w.at(u, top + 0.05, out + 0.35), r, 10));
    // Brackets every couple of metres.
    let n = (top / 2.2).floor() as u32;
    for i in 1..=n {
        let y = i as f32 * 2.2 - 0.6;
        add(&mut k.rail, w.bx([u - 0.06, u + 0.06], [y, y + 0.05], [0.0, out + r + 0.01]));
    }
    add(&mut k.rail, b::rod(w.at(u, 0.0, out), w.at(u, 0.0, out + 0.18), r * 1.15, 10));
}

/// A rooftop plant unit `size` standing at `at` (bottom centre): a cased
/// box on a curb, louvred all round, a fan grille on top.
fn plant_unit(k: &mut Kit, at: [f32; 3], size: [f32; 3]) {
    add(&mut k.fascia, sh::block([size[0] + 0.2, 0.2, size[2] + 0.2], at));
    let base = [at[0], at[1] + 0.2, at[2]];
    add(&mut k.fascia, sh::block([size[0] - 0.12, size[1], size[2] - 0.12], base));
    // Louvres: deep horizontal slats on the long faces, framed at the ends.
    let n = (size[1] / 0.2) as u32;
    for i in 1..n {
        let y = base[1] + 0.12 + (i as f32 - 0.5) * (size[1] - 0.24) / (n - 1) as f32;
        for s in [-1.0f32, 1.0] {
            add(&mut k.plant_room, b::cbox([size[0] - 0.3, 0.035, 0.09], [at[0], y, at[2] + s * (size[2] * 0.5 - 0.02)]));
            add(&mut k.plant_room, b::cbox([0.09, 0.035, size[2] - 0.3], [at[0] + s * (size[0] * 0.5 - 0.02), y, at[2]]));
        }
    }
    for s in [-1.0f32, 1.0] {
        for e in [-1.0f32, 1.0] {
            add(&mut k.plant_room, b::cbox([0.12, size[1], 0.12], [at[0] + s * (size[0] * 0.5 - 0.06), base[1] + size[1] * 0.5, at[2] + e * (size[2] * 0.5 - 0.06)]));
        }
    }
    add(&mut k.plant_room, sh::block([size[0], 0.08, size[2]], [base[0], base[1] + size[1], base[2]]));
}

/// A steel flue at `at` (its foot on the roof), `r` round, `h` tall, under
/// a rain cap.
fn flue(k: &mut Kit, at: [f32; 3], r: f32, h: f32) {
    add(&mut k.steel, b::rod(at, [at[0], at[1] + h, at[2]], r, 18));
    add(&mut k.steel, b::rod([at[0], at[1] + h * 0.55, at[2]], [at[0], at[1] + h * 0.6, at[2]], r * 1.12, 18));
    let mut cap = sh::frustum(r * 1.5, r * 0.3, r * 0.9, 18);
    geo::transform(&mut cap, [1.0; 3], [at[0], at[1] + h + r * 0.35, at[2]]);
    add(&mut k.steel, cap);
    add(&mut k.steel, b::rod([at[0], at[1] + h, at[2]], [at[0], at[1] + h + r * 0.35, at[2]], r * 0.6, 12));
}

/// The plan, worked out once from the frontage and depth.
struct Plan {
    x: [f32; 2],
    z: [f32; 2],
    /// The bays' wall line (behind the front).
    zr: f32,
    /// The brick centre's sides.
    m: [f32; 2],
}

impl Plan {
    fn new(width: f32, depth: f32) -> Self {
        let (x0, x1) = (-width * 0.5, width * 0.5);
        let bay_a = (width * 0.27).clamp(5.0, 7.5);
        let bay_b = (width * 0.295).clamp(5.5, 8.0);
        let m0 = x0 + PIER + bay_a;
        let m1 = x1 - bay_b;
        Plan { x: [x0, x1], z: [-depth * 0.5, depth * 0.5], zr: depth * 0.5 - RECESS, m: [m0, m1] }
    }
}

/// Floor line `j` (0 the ground floor) above the apron.
fn level(j: u32) -> f32 {
    if j == 0 { 0.0 } else { GF + (j - 1) as f32 * FH }
}

/// One wall's openings floor by floor, and which material each storey of
/// it is: the ground floor block, the floors above brick, the left side's
/// front part panels.
struct Face {
    w: Wall,
    /// Openings `[u0, u1, v0, v1]` and their kinds.
    holes: Vec<([f32; 4], Kind)>,
    /// Its rooms are furnished (the front and the left side; the right side
    /// and the back keep plain rooms, within the triangle budget).
    rich: bool,
    /// How far along the wall its rooms may reach: inside the walls either
    /// end (and on the left side short of the front bays' recess).
    span: [f32; 2],
}

impl Face {
    fn new(w: Wall) -> Self {
        Face { w, holes: Vec::new(), rich: true, span: [T + 0.12, w.len - T - 0.12] }
    }

    fn rects(&self) -> Vec<[f32; 4]> {
        self.holes.iter().map(|h| h.0).collect()
    }

    /// The lintels over the upper floors' windows: two courses deep, a
    /// little wider than the opening.
    fn heads(&self) -> Vec<[f32; 4]> {
        let window = |k: &Kind| *k == Kind::Window || *k == Kind::Slim;
        self.holes.iter().filter(|(r, k)| window(k) && r[2] > GF).map(|(r, _)| [r[0] - 0.1, r[1] + 0.1, r[3], r[3] + 0.2]).collect()
    }

    /// Windows of `wd` at the `us` centres on every floor, from `vh[0]` to
    /// `vh[1]` above it (`ground`: the ground floor's too); under a metre
    /// wide a slim one.
    fn windows(&mut self, us: &[f32], wd: f32, vh: [f32; 2], floors: u32, ground: bool) {
        let kind = if wd < 1.0 { Kind::Slim } else { Kind::Window };
        for &c in us {
            if ground {
                self.holes.push(([c - wd * 0.5, c + wd * 0.5, vh[0] + 0.15, vh[1] + 0.25], kind));
            }
            for j in 1..=floors {
                let y = level(j);
                self.holes.push(([c - wd * 0.5, c + wd * 0.5, y + vh[0], y + vh[1]], kind));
            }
        }
    }

    /// Build the wall: block to the first floor line, then `upper` (brick,
    /// or panels over `panel` of it with brick elsewhere), to `top`.
    fn build(&self, k: &mut Kit, top: f32, panel: Option<[f32; 2]>, floors: u32, seed: u32) {
        let (rects, heads) = (self.rects(), self.heads());
        let w = &self.w;
        k.blockwork(w, [0.0, w.len], [0.0, GF], &rects, seed);
        match panel {
            Some(p) => {
                k.brickwork(w, [0.0, p[0]], [GF, top], &rects, &heads, seed);
                k.brickwork(w, [p[1], w.len], [GF, top], &rects, &heads, seed);
                let mut rows = vec![GF];
                for j in 1..=floors {
                    let y = level(j);
                    rows.push(y + FH * 0.5);
                    rows.push((y + FH).min(top));
                }
                rows.dedup_by(|a, c| (*a - *c).abs() < 0.05);
                if let Some(last) = rows.last_mut() {
                    *last = top;
                }
                cladding(k, w, p, [GF, top], &rects, 2.3, &rows);
            }
            None => k.brickwork(w, [0.0, w.len], [GF, top], &rects, &heads, seed),
        }
        for (i, (r, kind)) in self.holes.iter().enumerate() {
            opening(k, w, [r[0], r[1]], [r[2], r[3]], *kind, seed, i as u32, Rooms { rich: self.rich, span: self.span });
        }
    }
}

/// The asset.
pub fn generate(v: &Values, seed: u32) -> Output {
    let floors = v.f("floors").round().clamp(1.0, 12.0) as u32;
    let width = v.f("width").clamp(16.0, 48.0);
    let depth = v.f("depth").clamp(10.0, 30.0);
    let balconies = v.f("balconies").clamp(0.0, 1.0);
    let density = v.density().clamp(0.2, 1.0);
    // Fewer furnishings on very tall or long buildings (the budget).
    let furnish = (density * (6.0 / (floors + 1) as f32).min(1.0) * (30.0 / width).min(1.0)).clamp(0.15, 1.0);
    // Laid masonry at High and Ultra, while the brick fits its budget.
    let brick_tris = 2.0 * (width + depth) * floors as f32 * FH * 0.75 / (BRICKS.pitch[0] * BRICKS.pitch[1]) * 2.0;
    let mut k = Kit { fine: v.density() >= 0.95 && brick_tris <= BRICK_BUDGET, panes: v.f("panes") >= 0.5, ..Kit::default() };
    let p = Plan::new(width, depth);
    let (x0, x1) = (p.x[0], p.x[1]);
    let (z0, zf) = (p.z[0], p.z[1]);
    let zr = p.zr;
    let (m0, m1) = (p.m[0], p.m[1]);
    // The roof line over the top floor.
    let h = level(floors + 1);
    // The floors whose bays have a balcony.
    let decks: Vec<u32> = (1..=floors).filter(|j| (*j as f32 - 0.5) / floors as f32 <= balconies).collect();

    // The walls.
    let left = Wall { o: [x0, BASE, z0], t: [0.0, 0.0, 1.0], n: [-1.0, 0.0, 0.0], len: depth };
    let pier = Wall { o: [x0, BASE, zf], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: PIER };
    let pier_r = Wall { o: [x0 + PIER, BASE, zf], t: [0.0, 0.0, -1.0], n: [1.0, 0.0, 0.0], len: RECESS };
    let bay_a = Wall { o: [x0 + PIER, BASE, zr], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: m0 - x0 - PIER };
    let mass_l = Wall { o: [m0, BASE, zr], t: [0.0, 0.0, 1.0], n: [-1.0, 0.0, 0.0], len: RECESS };
    let mass = Wall { o: [m0, BASE, zf], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: m1 - m0 };
    let mass_r = Wall { o: [m1, BASE, zf], t: [0.0, 0.0, -1.0], n: [1.0, 0.0, 0.0], len: RECESS };
    let bay_b = Wall { o: [m1, BASE, zr], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: x1 - m1 };
    let right = Wall { o: [x1, BASE, zr], t: [0.0, 0.0, -1.0], n: [1.0, 0.0, 0.0], len: zr - z0 };
    let back = Wall { o: [x1, BASE, z0], t: [-1.0, 0.0, 0.0], n: [0.0, 0.0, -1.0], len: width };

    // The left side: brick at the back with a slim window a floor, the
    // panels in front with two casement windows a floor.
    let panel_from = (depth * 0.3).clamp(3.2, 6.0);
    let mut lf = Face::new(left);
    lf.windows(&[panel_from * 0.62], 0.75, [0.95, 2.5], floors, true);
    let span = depth - panel_from;
    lf.windows(&[panel_from + span * 0.26, panel_from + span * 0.72], 1.8, [0.95, 2.5], floors, true);
    lf.span[1] = depth - RECESS - T - 0.12;
    lf.build(&mut k, h, Some([panel_from, depth]), floors, seed ^ 0x11);

    // The corner pier and its return.
    Face::new(pier).build(&mut k, h, None, floors, seed);
    Face::new(pier_r).build(&mut k, h, None, floors, seed);

    // Bay A: on every upper floor a sliding door and a narrow light; on
    // the ground floor a wide window.
    let mut fa = Face::new(bay_a);
    let la = bay_a.len;
    fa.holes.push(([0.7, (0.7 + la * 0.62).min(la - 1.2), 0.6, 2.85], Kind::Wide));
    for j in 1..=floors {
        let y = level(j);
        let d1 = (0.6 + la * 0.62).min(la - 1.3);
        fa.holes.push(([0.6, d1, y + 0.03, y + 2.62], Kind::Door));
        fa.holes.push(([la - 0.95, la - 0.4, y + 0.03, y + 2.62], Kind::Narrow));
    }
    fa.build(&mut k, h, None, floors, seed ^ 0x22);
    Face::new(mass_l).build(&mut k, h, None, floors, seed);
    Face::new(mass_r).build(&mut k, h, None, floors, seed);

    // The brick centre: two (or more) windows a floor, the entrance below
    // under its canopy.
    let mw = m1 - m0;
    let mut fm = Face::new(mass);
    let cols = ((mw / 4.3).round() as u32).max(2);
    let us: Vec<f32> = (0..cols).map(|c| mw * (0.27 + 0.47 * c as f32 / (cols - 1) as f32)).collect();
    fm.windows(&us, 2.4f32.min(mw * 0.47 / (cols - 1) as f32 - 0.5), [0.5, 2.75], floors, false);
    let door = [mw * 0.5 - 1.9, mw * 0.5 + 1.9];
    fm.build_entrance(&mut k, h, door, seed ^ 0x33);

    // Bay B: a sliding door and a wide window, the ground floor's too.
    let mut fb = Face::new(bay_b);
    let lb = bay_b.len;
    fb.holes.push(([0.6, (0.6 + lb * 0.58).min(lb - 1.0), 0.6, 2.85], Kind::Wide));
    for j in 1..=floors {
        let y = level(j);
        fb.holes.push(([0.55, (0.55 + lb * 0.58).min(lb - 1.0), y + 0.03, y + 2.62], Kind::Door));
    }
    fb.build(&mut k, h, None, floors, seed ^ 0x44);

    // The right side and the back: plain brick with windows.
    let mut fr = Face::new(right);
    fr.rich = false;
    let nr = ((right.len - 2.0) / 3.6).round().max(1.0) as u32;
    let ur: Vec<f32> = (0..nr).map(|c| 1.0 + (right.len - 2.0) * (c as f32 + 0.5) / nr as f32).collect();
    fr.windows(&ur, 1.6, [0.9, 2.5], floors, true);
    fr.build(&mut k, h, None, floors, seed ^ 0x55);
    let mut fk = Face::new(back);
    fk.rich = false;
    let nb = ((width - 3.0) / 3.6).round().max(1.0) as u32;
    let ub: Vec<f32> = (0..nb).map(|c| 1.5 + (width - 3.0) * (c as f32 + 0.5) / nb as f32).collect();
    fk.windows(&ub, 1.8, [0.9, 2.5], floors, true);
    fk.build(&mut k, h, None, floors, seed ^ 0x66);

    // A pale precast belt course over the block storey, and a plinth at
    // its foot (darkened where it meets the ground) with a gravel margin
    // before it, round the walls that stand clear (the bays have their
    // slabs and planters).
    for w in [&left, &pier, &pier_r, &mass_l, &mass_r, &right, &back] {
        add(&mut k.sill, w.bx([-0.04, w.len + 0.04], [GF - 0.12, GF + 0.06], [-0.02, 0.07]));
    }
    for w in [&left, &pier, &right, &back] {
        add(&mut k.under, w.bx([-0.05, w.len + 0.05], [0.0, 0.22], [-0.02, 0.075]));
    }
    for w in [&left, &right, &back] {
        add(&mut k.roof, w.bx([-0.4, w.len + 0.06], [0.0, 0.014], [0.075, 0.45]));
    }

    // The balconies, on every upper floor of both bays.
    for j in 1..=floors {
        let y = level(j);
        if decks.contains(&j) {
            balcony(&mut k, &bay_a, [0.12, la - 0.12], y, RECESS + 0.4, seed ^ 0x77, j, furnish);
            balcony(&mut k, &bay_b, [0.12, lb + 0.35], y, RECESS + 0.4, seed ^ 0x78, j + 50, furnish);
        }
        // A sofa behind each bay's door (with `panes` the doors' own rooms
        // are furnished).
        if !k.panes && sh::rnd(seed, j, 90) < 0.8 * furnish {
            sofa(&mut k, &bay_a, [1.0, 3.0], y, -3.45);
        }
        if !k.panes && sh::rnd(seed, j, 91) < 0.8 * furnish {
            sofa(&mut k, &bay_b, [1.2, 3.2], y, -3.45);
        }
    }

    // Floors and ceilings inside, and the cores that close the rooms off.
    interior(&mut k, [x0 + T, x1 - T], [z0 + T, zr - T], floors);
    interior(&mut k, [m0 + T, m1 - T], [zr - T, zf - T], floors);
    let (cx, cz) = ([x0 + 4.6, x1 - 4.6], [z0 + 4.4, zr - 4.4]);
    if cx[1] - cx[0] > 1.0 && cz[1] - cz[0] > 0.5 {
        add(&mut k.wall, b::cbox([cx[1] - cx[0], h - 0.1, cz[1] - cz[0]], [(cx[0] + cx[1]) * 0.5, BASE + h * 0.5, (cz[0] + cz[1]) * 0.5]));
    }

    // The roof over everything: a deep dark fascia under a cap flashing, a
    // drip at its foot, the shadowed soffit and the membrane.
    let (rx, rz) = ([x0 - OVER, x1 + OVER], [z0 - OVER, zf + OVER]);
    let ry = BASE + h;
    let (rcx, rcz, rwx, rwz) = ((rx[0] + rx[1]) * 0.5, (rz[0] + rz[1]) * 0.5, rx[1] - rx[0], rz[1] - rz[0]);
    add(&mut k.fascia, b::cbox([rwx, PLATE, rwz], [rcx, ry + PLATE * 0.5, rcz]));
    add(&mut k.cap, b::cbox([rwx + 0.1, 0.07, rwz + 0.1], [rcx, ry + PLATE - 0.005, rcz]));
    add(&mut k.fascia, b::cbox([rwx + 0.04, 0.05, rwz + 0.04], [rcx, ry + 0.045, rcz]));
    add(&mut k.soffit, b::cbox([rwx - 0.1, 0.04, rwz - 0.1], [rcx, ry - 0.02, rcz]));
    add(&mut k.roof, b::cbox([rwx - 0.5, 0.04, rwz - 0.5], [rcx, ry + PLATE + 0.02, rcz]));
    let rt = ry + PLATE + 0.04;
    // The plant unit over the brick centre, three stubby flues clustered
    // at its left.
    plant_unit(&mut k, [m0 + 3.85, rt, zf - 4.4], [3.4, 2.2, 2.4]);
    flue(&mut k, [m0 - 0.2, rt, zf - 2.35], 0.2, 1.3);
    flue(&mut k, [m0 + 0.42, rt, zf - 2.2], 0.23, 1.65);
    flue(&mut k, [m0 + 1.02, rt, zf - 2.4], 0.2, 1.45);

    // Downpipes: at the near corner and where the panels meet the brick on
    // the left side, and at bay B's far end.
    downpipe(&mut k, &left, depth - 0.12, 0.09, h);
    downpipe(&mut k, &left, panel_from - 0.12, 0.09, h);
    downpipe(&mut k, &bay_b, lb - 0.14, 0.09, h);

    // The planters along the front and the apron under it all.
    planter(&mut k, &bay_a, [-PIER + 0.05, la + 0.3], [RECESS + 0.35, RECESS + 1.75], 0.62, seed ^ 0x101, density);
    planter(&mut k, &mass, [0.25, door[0] - 0.6], [0.35, 1.25], 0.5, seed ^ 0x102, density);
    planter(&mut k, &mass, [door[1] + 0.6, mw - 0.25], [0.35, 1.25], 0.5, seed ^ 0x103, density);
    planter(&mut k, &bay_b, [-0.2, lb + 0.2], [RECESS + 0.35, RECESS + 1.75], 0.62, seed ^ 0x104, density);
    let (px, pz) = ([x0 - 1.3, x1 + 1.3], [z0 - 1.3, zf + 2.6]);
    add(&mut k.paving, b::cbox([px[1] - px[0], BASE, pz[1] - pz[0]], [(px[0] + px[1]) * 0.5, BASE * 0.5, (pz[0] + pz[1]) * 0.5]));
    // A landing before the doors.
    let dl = mass.at(mw * 0.5, 0.0, 0.0);
    add(&mut k.paving, b::cbox([5.6, 0.05, 2.2], [dl[0], BASE + 0.025, zf + 1.6]));

    parts(k, v, seed)
}

impl Face {
    /// The brick centre's wall with its windows above and the entrance in
    /// the block below: glazed double doors between side lights under a
    /// transom, set back between block reveals under a dark canopy, wall
    /// lights either side, a lamplit lobby behind.
    fn build_entrance(&self, k: &mut Kit, top: f32, door: [f32; 2], seed: u32) {
        let w = &self.w;
        let mut rects = self.rects();
        rects.push([door[0], door[1], 0.0, 3.0]);
        k.blockwork(w, [0.0, w.len], [0.0, GF], &rects, seed);
        k.brickwork(w, [0.0, w.len], [GF, top], &rects, &self.heads(), seed);
        for (i, (r, kind)) in self.holes.iter().enumerate() {
            opening(k, w, [r[0], r[1]], [r[2], r[3]], *kind, seed, i as u32, Rooms { rich: self.rich, span: self.span });
        }
        // The entrance screen, set back, in dark frames: posts between the
        // side lights and the doors, a transom, the side lights' sills.
        let back = -1.1;
        let (u0, u1) = (door[0], door[1]);
        let f = 0.07;
        let fr = |k: &mut Kit, u: [f32; 2], v: [f32; 2]| add(&mut k.frame, w.bx(u, v, [back - 0.06, back + 0.06]));
        fr(k, [u0, u0 + f], [0.0, 3.0]);
        fr(k, [u1 - f, u1], [0.0, 3.0]);
        fr(k, [u0, u1], [3.0 - f, 3.0]);
        let mid = (u0 + u1) * 0.5;
        for x in [mid - 0.95, mid + 0.95] {
            fr(k, [x - 0.045, x + 0.045], [0.0, 3.0 - f]);
        }
        fr(k, [u0 + f, u1 - f], [2.3, 2.38]);
        fr(k, [u0 + f, mid - 0.95], [0.0, 0.1]);
        fr(k, [mid + 0.95, u1 - f], [0.0, 0.1]);
        // Round 7: a rail across each side light at push height.
        fr(k, [u0 + f, mid - 0.95], [0.98, 1.04]);
        fr(k, [mid + 0.95, u1 - f], [0.98, 1.04]);
        // The two leaves: stiles and rails round each pane, pull handles.
        // Round 7 (round 6's review: the doors read as solid tan panels):
        // stouter stiles and rails, standing a little proud of the screen.
        for (a, c) in [(mid - 0.9, mid - 0.008), (mid + 0.008, mid + 0.9)] {
            let leaf = |k: &mut Kit, u: [f32; 2], v: [f32; 2]| add(&mut k.frame, w.bx(u, v, [back - 0.03, back + 0.06]));
            leaf(k, [a, a + 0.09], [0.02, 2.28]);
            leaf(k, [c - 0.09, c], [0.02, 2.28]);
            leaf(k, [a + 0.09, c - 0.09], [0.02, 0.26]);
            leaf(k, [a + 0.09, c - 0.09], [2.17, 2.28]);
        }
        // Round 6: long bar pulls on stand-offs, bright steel (round 5's
        // short ones were lost against the frames).
        for x in [mid - 0.14, mid + 0.14] {
            add(&mut k.steel, w.bx([x - 0.022, x + 0.022], [0.7, 1.75], [back + 0.1, back + 0.14]));
            for y in [0.78, 1.67] {
                add(&mut k.steel, w.bx([x - 0.01, x + 0.01], [y - 0.01, y + 0.01], [back + 0.04, back + 0.1]));
            }
        }
        if k.panes {
            add(&mut k.glass, w.pane([u0 + f * 0.5, u1 - f * 0.5], [0.02, 3.0 - f * 0.5], back));
            // Round 7: the sky's faint sheen over the transom, so the screen
            // reads as glass; the lobby stays clear through the doors.
            add(&mut k.veil[1], w.pane([u0 + f, u1 - f], [2.38, 3.0 - f], back + 0.012));
        }
        // The recess: block reveals (in the canopy's lee), a lamplit
        // soffit, a pale stone threshold.
        add(&mut k.block, w.bx([u0 - 0.05, u0], [0.0, 3.0], [back, 0.0]));
        add(&mut k.block, w.bx([u1, u1 + 0.05], [0.0, 3.0], [back, 0.0]));
        if k.fine {
            let (nt, nn) = ([-w.t[0], 0.0, -w.t[2]], [-w.n[0], 0.0, -w.n[2]]);
            let reveals = [Wall { o: w.at(u0, 0.0, 0.0), t: nn, n: w.t, len: -back }, Wall { o: w.at(u1, 0.0, back), t: w.n, n: nt, len: -back }];
            let blocks = &mut k.blocks;
            for (j, rv) in reveals.iter().enumerate() {
                lay([0.0, rv.len], [0.0, 3.0], &[], &BLOCKS, seed ^ (0xE7 + j as u32), |r, pick, id| {
                    unit(&mut blocks[if pick < 0.6 { 3 } else { 1 }], rv, r, BLOCKS.proud, BLOCKS.rough, id);
                });
            }
        }
        // Round 5: the recess's ceiling dark round two warm downlights.
        add(&mut k.soffit, w.bx([u0, u1], [3.0, 3.06], [back, 0.0]));
        // Round 6: the downlights a glowing lens standing a little proud of
        // the ceiling (a flat one is lost edge-on from eye height).
        for a in [0.3f32, 0.7] {
            downlight(k, w.at(u0 + (u1 - u0) * a, 3.0, back * 0.5));
        }
        add(&mut k.lobby, w.bx([u0, u1], [0.0, 0.02], [back, 0.0]));
        // The lobby: cream walls (on the far one a timber panel, a lift's
        // dark doorway and steel doors, a console under a lamp), a
        // lamplit side wall and ceiling with warm downlights, a pale floor.
        let (la, lb, deep) = (u0 - 1.2, (u1 + 2.6).min(w.len - 0.35), back - 4.2);
        add(&mut k.lobby_wall, w.bx([la, lb], [0.0, 3.1], [deep - 0.15, deep]));
        add(&mut k.lobby_wall, w.bx([la - 0.06, la], [0.0, 3.1], [deep, back - 0.1]));
        add(&mut k.lit, w.bx([lb, lb + 0.06], [0.0, 3.1], [deep, back - 0.1]));
        add(&mut k.lobby, w.bx([la, lb], [0.0, 0.045], [deep, back - 0.1]));
        add(&mut k.lit, w.bx([la, lb], [3.04, 3.09], [deep, back - 0.1]));
        add(&mut k.wood, w.bx([mid + 0.2, mid + 1.0], [0.045, 3.04], [deep, deep + 0.025]));
        // Round 7: what the doors look onto from the street (the view runs
        // a couple of metres to the right of the doors on the far wall): a
        // big framed picture between two glowing sconces over a low console
        // with a lamp, a dark rug before it, and (where the lobby is wide
        // enough) the lift further right, so the glass shows a lit room with
        // depth, not one flat fill (round 6's lift sat right behind the left
        // leaf and read as a grey panel).
        let art = mid + 2.05;
        if lb > art + 1.0 {
            add(&mut k.frame, w.bx([art - 0.62, art + 0.62], [1.15, 2.2], [deep, deep + 0.035]));
            add(&mut k.art[0], w.bx([art - 0.55, art + 0.55], [1.22, 2.13], [deep + 0.002, deep + 0.04]));
            for x in [art - 0.92, art + 0.92] {
                add(&mut k.frame, w.bx([x - 0.07, x + 0.07], [1.55, 1.95], [deep, deep + 0.06]));
                add(&mut k.warm, w.bx([x - 0.05, x + 0.05], [1.58, 1.92], [deep + 0.03, deep + 0.09]));
            }
            add(&mut k.wood, w.bx([art - 0.7, art + 0.7], [0.045, 0.8], [deep, deep + 0.42]));
            add(&mut k.warm, w.bx([art + 0.3, art + 0.52], [0.95, 1.22], [deep + 0.1, deep + 0.32]));
            add(&mut k.frame, w.bx([art + 0.4, art + 0.42], [0.8, 0.95], [deep + 0.2, deep + 0.22]));
            add(&mut k.pot, w.bx([art - 1.1, art + 1.1], [0.045, 0.06], [deep + 0.9, deep + 2.4]));
        }
        if lb - 1.4 > art + 1.0 {
            add(&mut k.frame, w.bx([lb - 1.35, lb - 0.25], [0.045, 2.25], [deep, deep + 0.03]));
            add(&mut k.steel, w.bx([lb - 1.27, lb - 0.33], [0.045, 2.17], [deep + 0.03, deep + 0.045]));
        }
        // A tall leafy plant just inside, left of the doors.
        leafy(k, w.at(u0 + 0.45, 0.045, back - 0.75), 1.35, seed, 9, false);
        for (a, c) in [(0.25f32, 0.9f32), (0.75, 0.9), (0.25, 2.7), (0.75, 2.7)] {
            let p = w.at(u0 + (u1 - u0) * a, 3.03, back - c);
            add(&mut k.warm, ceiling_quad([p[0] - 0.2, p[0] + 0.2], p[1], [p[2] - 0.2, p[2] + 0.2]));
        }
        // Wall lights on the piers either side: a dark case round a tall
        // warm glass.
        for x in [u0 - 0.75, u1 + 0.75] {
            add(&mut k.frame, w.bx([x - 0.1, x + 0.1], [1.75, 2.5], [0.03, 0.13]));
            add(&mut k.warm, w.bx([x - 0.07, x + 0.07], [1.8, 2.45], [0.1, 0.16]));
        }
        // The canopy: a deep dark box on the wall (round 5: a fascia about
        // 0.6 m deep, as the reference's, not round 4's thin grey slab), a
        // slim cap over it, its dark soffit set with four warm downlights.
        let (ca, cb) = (u0 - 1.6, u1 + 1.6);
        let cy = GF + 0.04;
        add(&mut k.fascia, w.bx([ca, cb], [cy - 0.6, cy], [0.0, 1.9]));
        add(&mut k.cap, w.bx([ca - 0.02, cb + 0.02], [cy - 0.03, cy + 0.015], [0.0, 1.92]));
        add(&mut k.soffit, w.bx([ca + 0.08, cb - 0.08], [cy - 0.62, cy - 0.6], [0.08, 1.82]));
        // Round 6 (round 5's review: no downlights under it): four lenses
        // towards the canopy's front edge, proud of its soffit, so they
        // show from eye height as the reference's.
        for a in 0..4u32 {
            downlight(k, w.at(ca + 1.0 + (cb - ca - 2.0) * a as f32 / 3.0, cy - 0.62, 1.45));
        }
    }
}

/// A recessed downlight's lens under a ceiling at `at` (its centre on the
/// ceiling's underside): a shallow glowing dome in a thin dark trim.
fn downlight(k: &mut Kit, at: [f32; 3]) {
    let mut trim = sh::frustum(0.105, 0.105, 0.012, 10);
    geo::transform(&mut trim, [1.0; 3], [at[0], at[1] - 0.012, at[2]]);
    add(&mut k.frame, trim);
    add(&mut k.warm, sh::blob([0.085, 0.045, 0.085], [at[0], at[1] - 0.012, at[2]], 0.0, 1, 0));
}

/// A block's floors inside `x` by `z`: floors, white ceilings.
fn interior(k: &mut Kit, x: [f32; 2], z: [f32; 2], floors: u32) {
    if x[1] - x[0] < 0.3 || z[1] - z[0] < 0.3 {
        return;
    }
    let (cx, cz, wx, wz) = ((x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5, x[1] - x[0], z[1] - z[0]);
    for j in 0..=floors {
        let y = BASE + level(j);
        add(&mut k.floor, b::cbox([wx, 0.03, wz], [cx, y + 0.015, cz]));
        let c = BASE + if j < floors { level(j + 1) } else { level(floors) + FH };
        add(&mut k.ceiling, b::cbox([wx, 0.3, wz], [cx, c - 0.15, cz]));
    }
}

fn push(parts: &mut Vec<Part>, m: Mesh, s: Surface) {
    if !m.indices.is_empty() {
        parts.push(Part::surfaced(m, s));
    }
}

fn mul(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}

/// The materials.
fn parts(k: Kit, v: &Values, seed: u32) -> Output {
    let brick_rgb = v.color("color");
    let panel_rgb = v.color("panel");
    let mut parts = Vec::new();
    // Red brick in light grey mortar (the catalogue's common red brick, its
    // colours from the asset's): units a little varied, the joints recessed.
    let brick = sp::BRICK_RED_COMMON
        .set_colour(0, brick_rgb)
        .set_colour(1, [0.42, 0.4, 0.36])
        .set_colour(2, mul(brick_rgb, [0.72, 0.74, 0.7]))
        .seed(seed ^ 1);
    push(&mut parts, k.brick, brick);
    // Split-face concrete block, dark grey, in running bond.
    // (Under laid blocks it is the dark wall that shows in their joints.)
    let body = if k.fine { [0.05, 0.046, 0.041] } else { [0.06, 0.059, 0.057] };
    let block = sp::CONCRETE_BLOCK.variant(0).set_colour(0, body).set_colour(1, [0.02, 0.02, 0.02]).set_colour(2, mul(body, [0.8, 0.8, 0.8])).seed(seed ^ 2);
    push(&mut parts, k.block, block);
    // Sills, copings, balcony slabs and the side's cladding: clean pale
    // precast concrete.
    let precast = |c: [f32; 3], o: u32| evani_procedural::surface::concrete_preset(sp::CONCRETE_SMOOTH, 0).tint(c).seed(seed ^ o).scale(1.0);
    // The cladding panels (cast clean: no pores or blowholes) and the
    // backing that shows in their joints: a mid grey, so a joint reads as a
    // thin crisp line, not a smudge.
    let clean = |c: [f32; 3], o: u32| precast(c, o).number(5, 0.0).number(7, 0.0);
    // Round 4: the panels evenly cast (a faint mottle, not round 3's dark
    // streaks and blotches).
    // Round 5: fainter still (the reference's panels are clean and even).
    push(&mut parts, k.panel, clean(panel_rgb, 3).number(1, 0.04));
    // Round 7: darker, so a joint reads as a thin dark line.
    push(&mut parts, k.backing, clean(mul(panel_rgb, [0.2, 0.2, 0.21]), 4));
    // The laid masonry (High and Ultra): fired clay as a fine granular
    // stone with a few pits, a common tone, a burnt one and an orange one
    // close to it, on a sandy lime mortar bed; split-face blocks, coarse
    // and pitted, in three warm greys and the entrance reveals' darker one.
    let pale = |rgb: [f32; 3], o: u32| sp::ROCK_LIMESTONE.variant(0).extras(0).set_colour(0, rgb).set_colour(1, mul(rgb, [0.93, 0.93, 0.94])).set_colour(2, mul(rgb, [1.05, 1.05, 1.04])).number(1, 0.0).number(3, 0.5).number(7, 0.0).seed(seed ^ o).scale(1.0);
    let fired = |c: [f32; 3], o: u32| sp::ROCK_LIMESTONE.variant(0).extras(0).set_colour(0, c).set_colour(1, mul(c, [0.9, 0.9, 0.91])).set_colour(2, mul(c, [1.06, 1.05, 1.03])).number(1, 0.0).number(3, 0.7).number(7, 0.2).seed(seed ^ o).scale(1.0);
    for (i, (m, c)) in k.bricks.into_iter().zip([[1.0, 1.0, 1.0], [0.87, 0.86, 0.87], [1.08, 1.1, 1.09]]).enumerate() {
        push(&mut parts, m, fired(mul(brick_rgb, c), 40 + i as u32));
    }
    push(&mut parts, k.mortar, pale([0.22, 0.19, 0.15], 43));
    // The rooms' side of the outside walls: a cool dim plaster, as a room
    // reads by day from outside.
    push(&mut parts, k.lining, sp::WALL_PAINT_MATTE.tint([0.1, 0.105, 0.115]).seed(seed ^ 46));
    // Round 6: the split face's own grain more pitted, its light and dark
    // crystals further apart (round 5's read as smooth block).
    // Round 7: coarser grains, further apart again (fine grain 6.2 against
    // the reference's 9.4).
    let split = |c: [f32; 3], o: u32| sp::ROCK_LIMESTONE.variant(0).extras(0).set_colour(0, c).set_colour(1, mul(c, [0.66, 0.66, 0.66])).set_colour(2, mul(c, [1.4, 1.4, 1.38])).number(1, 0.0).number(3, 0.15).number(7, 0.7).seed(seed ^ o).scale(1.0);
    // Round 5: a neutral charcoal, a little darker, its three tones close
    // (round 4's were warm and spread wide, so the base read blotchy).
    // Round 6: a little further apart again, block by block, and lighter
    // (the key nearer the front leaves the side's base in shade).
    // Round 7 (round 6's review: the base too dark, L 56 against 72): a
    // little lighter, a touch warm (not so far that the sunlit front, the
    // reference's as dark as its side, turns pale).
    for (i, (m, c)) in k.blocks.into_iter().zip([[0.164, 0.161, 0.152], [0.141, 0.138, 0.13], [0.19, 0.186, 0.176], [0.116, 0.113, 0.107]]).enumerate() {
        push(&mut parts, m, split(c, 44 + i as u32));
    }
    for (i, (m, c)) in k.clad.into_iter().zip([[0.12, 0.118, 0.112], [0.1, 0.098, 0.094]]).enumerate() {
        push(&mut parts, m, split(c, 56 + i as u32));
    }
    // Round 4: sills, copings and slabs cast clean too (round 3's pores
    // showed as black specks along every slab edge).
    push(&mut parts, k.sill, clean([0.27, 0.255, 0.23], 5).number(1, 0.15));
    push(&mut parts, k.slab, clean([0.33, 0.312, 0.285], 6).number(1, 0.15));
    push(&mut parts, k.under, precast([0.085, 0.08, 0.074], 58));
    push(&mut parts, k.planter, precast([0.04, 0.04, 0.04], 7));
    push(&mut parts, k.frame, sp::METAL_ALUMINIUM.tint([0.035, 0.036, 0.038]).seed(seed ^ 8));
    push(&mut parts, k.rail, sp::METAL_ALUMINIUM.tint([0.03, 0.031, 0.033]).seed(seed ^ 9));
    // Round 5: the fascia and the canopy a deep charcoal, their cap
    // flashings a dark grey just lighter (round 4's pale caps and mid grey
    // fascia read as a grey slab).
    push(&mut parts, k.fascia, sp::WALL_PAINT_MATTE.tint([0.04, 0.041, 0.044]).seed(seed ^ 10));
    push(&mut parts, k.cap, sp::METAL_ALUMINIUM.tint([0.1, 0.102, 0.106]).seed(seed ^ 25));
    // The plant unit's casing and louvres in a mid grey over its dark body.
    push(&mut parts, k.plant_room, sp::WALL_PAINT_MATTE.tint([0.1, 0.102, 0.108]).seed(seed ^ 11));
    push(&mut parts, k.steel, sp::METAL_STEEL_BRUSHED.tint([0.2, 0.205, 0.21]).seed(seed ^ 12));
    push(&mut parts, k.soffit, sp::PLASTER_WHITE.tint([0.05, 0.047, 0.043]).seed(seed ^ 13));
    push(&mut parts, k.roof, sp::GROUND_GRAVEL_SCREE.tint([0.12, 0.12, 0.12]).seed(seed ^ 14).scale(0.8));
    // Inside: wood-toned floors, walls dim as rooms are by day behind their
    // openings, greige sofas, walnut tables; a lit room's far wall and
    // ceiling in warm lamplight; sheer off-white curtains. Round 5: white
    // ceilings, as the see-through glass shows them from below.
    push(&mut parts, k.floor, sp::WALL_PAINT_MATTE.tint([0.07, 0.05, 0.035]).seed(seed ^ 15));
    push(&mut parts, k.ceiling, sp::PLASTER_WHITE.tint([0.3, 0.3, 0.31]).seed(seed ^ 16));
    push(&mut parts, k.wall, sp::WALL_PAINT_MATTE.tint([0.09, 0.09, 0.095]).seed(seed ^ 17));
    push(&mut parts, k.sofa, sp::WALL_PAINT_MATTE.tint([0.42, 0.4, 0.36]).seed(seed ^ 18));
    push(&mut parts, k.wood, sp::WALL_PAINT_MATTE.tint([0.12, 0.07, 0.04]).seed(seed ^ 19));
    // Round 6 (round 5's review: the interiors not warm-lit as the
    // reference's): a lit room's walls and ceiling, the lobby's side wall
    // and ceiling glow a soft amber of their own (the reference's lamplit
    // rooms about 103, 82, 59 through the glass), whatever the sun does.
    let lamplit = |c: [f32; 3], it: f32, o: u32| sp::GLOW_LAMP_WARM.variant(0).extras(0).set_colour(0, c).number(0, it / 8.0).seed(seed ^ o);
    push(&mut parts, k.lit, lamplit([1.0, 0.5, 0.18], 0.45, 59));
    // Round 5: the rooms by day: a greige, a cool grey and a warm white,
    // pale as daylit rooms (darker, they read as black holes beside the
    // reference's bright glass); the pictures and book spines in a muted
    // blue and an ochre.
    for (i, (m, c)) in k.room.into_iter().zip([[0.2, 0.186, 0.168], [0.165, 0.175, 0.19], [0.24, 0.22, 0.19]]).enumerate() {
        push(&mut parts, m, sp::WALL_PAINT_MATTE.tint(c).seed(seed ^ (61 + i as u32)));
    }
    for (i, (m, c)) in k.art.into_iter().zip([[0.09, 0.12, 0.16], [0.3, 0.2, 0.09]]).enumerate() {
        push(&mut parts, m, sp::WALL_PAINT_MATTE.tint(c).seed(seed ^ (64 + i as u32)));
    }
    // Sheers: a bright off-white (round 5: round 4's grey read as flat
    // strips).
    push(&mut parts, k.curtain, sp::PLASTER_WHITE.tint([0.4, 0.4, 0.385]).seed(seed ^ 20));
    // The lobby (round 5): a pale stone floor under warm cream walls, lit
    // (round 4's amber read as an opaque orange-brown fill).
    push(&mut parts, k.lobby, sp::ROCK_LIMESTONE.variant(0).extras(0).set_colour(0, [0.3, 0.27, 0.22]).number(1, 0.0).number(3, 0.4).number(7, 0.0).seed(seed ^ 21).scale(1.0));
    // Round 6: its far wall lamplit amber too (round 5's cream read grey
    // behind the glass; the reference's lobby about 104, 76, 48).
    // Round 7: a paler warm cream (round 6's amber read as tan panels in
    // the doors; the reference's lobby walls a light warm beige).
    push(&mut parts, k.lobby_wall, lamplit([1.0, 0.7, 0.42], 0.55, 22));
    push(&mut parts, k.warm, sp::GLOW_LAMP_WARM.set_colour(0, [1.0, 0.8, 0.52]).seed(seed ^ 23));
    push(&mut parts, k.pot, sp::WALL_PAINT_MATTE.tint([0.11, 0.11, 0.11]).seed(seed ^ 24));
    // Shrubs: the moss's fine leafy cushion in deep greens; hydrangea
    // heads cream-white.
    let leafy = |c: [f32; 3], o: u32, sc: f32| sp::GROUND_MOSS_CARPET.set_colour(0, c).set_colour(1, mul(c, [1.45, 1.4, 1.2])).set_colour(2, mul(c, [0.55, 0.6, 0.6])).seed(seed ^ o).scale(sc);
    for (i, (m, c)) in k.plants.into_iter().zip([[0.03, 0.065, 0.018], [0.05, 0.095, 0.025], [0.018, 0.038, 0.016]]).enumerate() {
        push(&mut parts, m, leafy(c, 30 + i as u32, 0.12));
    }
    for (i, (m, c)) in k.flowers.into_iter().zip([[0.62, 0.62, 0.52], [0.5, 0.55, 0.38]]).enumerate() {
        push(&mut parts, m, leafy(c, 34 + i as u32, 0.06));
    }
    push(&mut parts, k.soil, sp::GROUND_SOIL_FOREST_FLOOR.tint([0.05, 0.04, 0.03]).seed(seed ^ 36).scale(0.6));
    // The apron: fresh pale concrete.
    push(&mut parts, k.paving, evani_procedural::surface::concrete_preset(sp::CONCRETE_SMOOTH, 0).tint([0.24, 0.235, 0.225]).seed(seed ^ 37).scale(2.0));
    // Day glazing: opaque gloss, band by band the reflected view: a cool
    // pale sky, a paler grey at the horizon, the trees' deep grey-green, a
    // dark room.
    let sky = |c: [f32; 3], rough: f32, o: u32| evani_procedural::surface::concrete_preset(sp::CONCRETE_SMOOTH, 4).tint(c).number(0, rough).number(1, 1.0).number(2, 0.0).number(5, 0.0).number(6, 0.0).number(7, 0.0).seed(seed ^ o).scale(4.0);
    for (i, (m, c)) in k.pane.into_iter().zip([[0.175, 0.2, 0.222], [0.14, 0.152, 0.162], [0.042, 0.05, 0.046], [0.03, 0.032, 0.036]]).enumerate() {
        push(&mut parts, m, sky(c, 0.1, 60 + i as u32));
    }
    // See-through glass last (drawn over what is behind it): the windows'
    // clear panes (`panes` 1) and the balconies' grey-green balustrade
    // glass (always: a tinted gloss where there is no see-through pass).
    // Round 5: the window glass a pale grey-blue body, a faint veil of the
    // sky over the room behind.
    push(&mut parts, k.glass, sp::GLASS_WINDOW_CLEAR.set_colour(0, [0.5, 0.55, 0.58]).extras(0).number(0, 1.0).number(1, 0.098).seed(seed ^ 38).scale(3.0).see_through());
    // Round 6: what the window glass mirrors, a veil over the room (the
    // glass recipe's bottle body: a steady share, about 0.44, of its own
    // colour over what is behind): the bright sky, a cool grey, a slab's
    // dim underside.
    for (i, (m, c)) in k.veil.into_iter().zip(VEIL).enumerate() {
        push(&mut parts, m, sp::GLASS_WINDOW_CLEAR.variant(1).set_colour(0, c).extras(0).number(0, 0.0).number(1, 0.0).number(2, 0.0).seed(seed ^ (66 + i as u32)).scale(3.0).see_through());
    }
    // Round 4: a pale grey-green body, so the sheets read light and clear
    // as the reference's, not as a dark smoked tint over the balcony.
    push(&mut parts, k.rail_glass, sp::GLASS_WINDOW_CLEAR.set_colour(0, [0.6, 0.68, 0.66]).extras(0).number(0, 1.0).number(1, 0.2).seed(seed ^ 39).scale(3.0).see_through());
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(d: f32) -> Output {
        generate(&Values::defaults(PARAMS.as_ref()).with_density(d), 7)
    }

    #[test]
    fn the_apartments_stand_on_the_ground_within_their_budget() {
        let (hi, lo) = (make(1.0), make(evani_procedural::detail::Density::for_tier("low")));
        let (t_hi, t_lo) = (hi.triangles(), lo.triangles());
        println!("buildings-apartment-buildings: {t_hi} triangles at High, {t_lo} at Low");
        // The server's object budget at High; the lower tiers keep plain walls.
        assert!(hi.is_valid() && t_hi < 100_000 && t_lo * 2 < t_hi, "{t_hi} / {t_lo}");
        let (lo_b, hi_b) = hi.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo_b[1] > -1e-3, "base at {}", lo_b[1]);
        // A block ground floor and four brick floors, the plant on the roof.
        let roof = BASE + GF + 4.0 * FH;
        assert!(hi_b[1] > roof + PLATE && hi_b[1] < roof + 4.0, "top at {}", hi_b[1]);
        // By default (`panes` 1) the windows' and the balustrades' glass are
        // see-through, and (round 6) the four tones of what the windows
        // mirror over the rooms (round 7: five, the trees too); with `panes`
        // 0 only the balustrades', every other part opaque.
        let blends = |o: &Output| {
            let Output::Parts(ps) = o else { panic!("parts") };
            ps.iter().filter(|p| p.surface.is_some_and(|s| s.blend)).count()
        };
        assert_eq!(blends(&hi), 7, "two glazing parts and five mirrored tones by default");
        let mut v = Values::defaults(PARAMS.as_ref());
        v.set("panes", evani_procedural::spec::Value::F32(0.0));
        assert_eq!(blends(&generate(&v, 7)), 1, "the balustrades' glass under day glazing");
    }

    #[test]
    fn the_glazing_reads_by_day_without_a_see_through_pass() {
        // Under day glazing (`panes` 0) every opening is closed by panes,
        // curtains or a lit room, none of them see-through; by default the
        // day panes give way to the see-through window glass over rooms.
        let glossy = |o: &Output| {
            let Output::Parts(ps) = o else { panic!("parts") };
            ps.iter().filter(|p| p.surface.is_some_and(|s| !s.blend && s.block[0] == 8 && s.block[1] == 5 && s.number_of(0) < 0.35)).count()
        };
        assert_eq!(glossy(&make(1.0)), 0, "no day glazing under see-through panes");
        let mut v = Values::defaults(PARAMS.as_ref());
        v.set("panes", evani_procedural::spec::Value::F32(0.0));
        assert_eq!(glossy(&generate(&v, 7)), 4, "four bands of the reflected view");
    }

    #[test]
    fn every_window_looks_into_a_room() {
        // Column 81 round 5: by default each opening has a room behind it,
        // about a third of them lamplit (a glowing pendant), the rest by
        // day; with `panes` 0 no room walls are built.
        let w = Wall { o: [0.0, BASE, 0.0], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: 30.0 };
        let mut k = Kit { panes: true, ..Kit::default() };
        let (mut lit, mut dim) = (0, 0);
        for i in 0..60u32 {
            let (before_lit, before_dim) = (k.warm.indices.len(), k.room.iter().map(|m| m.indices.len()).sum::<usize>());
            room(&mut k, &w, [1.0, 2.8], [GF + 0.5, GF + 2.75], Kind::Window, 7, i, Rooms { rich: true, span: [0.4, 29.6] });
            if k.warm.indices.len() > before_lit {
                lit += 1;
            }
            if k.room.iter().map(|m| m.indices.len()).sum::<usize>() > before_dim {
                dim += 1;
            }
        }
        assert_eq!(lit + dim, 60, "every room lit or by day");
        assert!((12..=30).contains(&lit), "{lit} of 60 rooms lamplit");
        assert!(!k.art[0].indices.is_empty() && !k.art[1].indices.is_empty() && !k.wood.indices.is_empty(), "pictures and furniture");
        let mut v = Values::defaults(PARAMS.as_ref());
        v.set("panes", evani_procedural::spec::Value::F32(0.0));
        let walls = |o: &Output| {
            let Output::Parts(ps) = o else { panic!("parts") };
            ps.len()
        };
        assert!(walls(&make(1.0)) > walls(&generate(&v, 7)), "the rooms' own parts only with panes");
    }

    #[test]
    fn the_biggest_block_keeps_its_budget() {
        let mut v = Values::defaults(PARAMS.as_ref());
        for (name, x) in [("floors", 12.0), ("width", 48.0), ("depth", 30.0)] {
            v.set(name, evani_procedural::spec::Value::F32(x));
        }
        let o = generate(&v, 3);
        assert!(o.is_valid() && o.triangles() < 400_000, "{} triangles", o.triangles());
    }

    #[test]
    fn bricks_are_laid_round_an_opening() {
        // A 3 m by 1 m wall with a 1 m by 0.5 m hole in its middle: the
        // bricks cover the wall less the hole and the joints, none in the
        // hole.
        let w = Wall { o: [0.0; 3], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: 3.0 };
        let hole = [1.0, 2.0, 0.25, 0.75];
        let mut m = Mesh::default();
        lay([0.0, 3.0], [0.0, 1.0], &[hole], &BRICKS, 5, |r, _, id| unit(&mut m, &w, r, BRICKS.proud, BRICKS.rough, id));
        let mut area = 0.0;
        for q in m.vertices.chunks(4) {
            let (du, dv) = (q[1][0] - q[0][0], q[2][1] - q[1][1]);
            assert!(du > 0.0 && dv > 0.0, "a brick faces out");
            area += du * dv;
            let (cu, cv) = ((q[0][0] + q[1][0]) * 0.5, (q[0][1] + q[2][1]) * 0.5);
            assert!(!(cu > hole[0] && cu < hole[1] && cv > hole[2] && cv < hole[3]), "a brick in the hole");
        }
        assert!(area > 2.5 * 0.7 && area < 2.5 * 0.9, "brick area {area}");
        // A split-face block (round 7): four facets round a point of its
        // own, all facing out, proud of the wall.
        let mut b = Mesh::default();
        unit(&mut b, &w, [0.0, 0.4, 0.0, 0.2], BLOCKS.proud, BLOCKS.rough, 9);
        assert_eq!(b.indices.len(), 12);
        assert!(b.vertices.iter().all(|v| v[5] > 0.9 && v[2] >= BLOCKS.proud - 1e-6), "a facet faces out");
    }

    #[test]
    fn units_share_their_tones() {
        // A little over half take the common tone, the rest the others.
        assert_eq!(tone(0.2, 3), 0);
        assert_eq!(tone(0.99, 3), 2);
    }

    #[test]
    fn a_curtain_hangs_in_folds() {
        // Eight folds over 1.2 m: sixteen faces, each turned a little to
        // one side, all towards the outside.
        let w = Wall { o: [0.0; 3], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: 3.0 };
        let mut m = Mesh::default();
        drape(&mut m, &w, [0.0, 1.2], [0.0, 2.0], [-0.26, -0.215], 3);
        assert_eq!(m.indices.len(), 16 * 6);
        assert!(m.vertices.iter().all(|v| v[5] > 0.5 && v[3].abs() > 0.05), "folds face out, turned");
    }

    #[test]
    fn openings_cut_through_the_wall() {
        // A 4 m wall with one 1 m hole: the boxes cover the wall's area less
        // the hole's.
        let w = Wall { o: [0.0; 3], t: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], len: 4.0 };
        let mut m = Mesh::default();
        solid(&mut m, &w, [0.0, 4.0], [0.0, 3.0], [-0.3, 0.0], &[[1.0, 2.0, 1.0, 2.0]]);
        assert_eq!(m.indices.len() / 36, 4, "four boxes round one hole");
    }
}
