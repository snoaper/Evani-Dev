//! The scenes some starters have of their own (catalog/mechanics/mechanics.json
//! `scenes`), each built the way the shared zone is: neutral grey, a grid to
//! read speed and distance by, and grey rigid boxes to knock over.
//!
//! A scene is compiled in only with a starter that plays on it, so a game
//! that starts from another one carries none of its bytes. [`crate::zone::Zone`]
//! builds, steps and draws the scene its mechanic names.

/// The airfield: the grey zone made larger, with a runway strip, box stacks
/// beside it and a row of stacks past its far end to fly low into.
#[cfg(feature = "flight")]
pub mod airfield {
    use evani_physics::bodies::{Bodies, Body};
    use evani_render::RenderWorld;

    use crate::zone::{self, FIXED, FREE, GROUND, LINE, LINE_HEAVY, Paint};

    /// Half the airfield's width (m).
    pub const HALF: f32 = 150.0;
    /// The runway: its middle line (x), half its width, and where it starts
    /// and ends (z). It lies between two grid lines.
    pub const RUNWAY_X: f32 = 5.0;
    pub const RUNWAY_HALF: f32 = 4.0;
    pub const RUNWAY_Z: [f32; 2] = [-140.0, -20.0];
    /// Where the row of stacks stands, past the runway's end (z).
    pub const ROW_Z: f32 = 10.0;

    /// The airfield's boxes; half its width.
    pub fn build(b: &mut Bodies) -> f32 {
        b.ground = Some(0.0);
        let mut tag = 1;
        let mut stack = |b: &mut Bodies, x: f32, z: f32| {
            for k in 0..3 {
                b.add(Body::dynamic([x, 0.5 + k as f32, z], [0.5; 3], 12.0).tagged(tag));
                tag += 1;
            }
        };
        // Beside the runway.
        for z in [-100.0, -60.0] {
            for side in [-1.0, 1.0] {
                stack(b, RUNWAY_X + side * 8.0, z);
            }
        }
        // Past its far end, across the take-off line.
        for i in -2..=2 {
            stack(b, RUNWAY_X + i as f32 * 2.0, ROW_Z);
        }
        HALF
    }

    /// The ground, a grid line every 10 m (a heavier one every 50 m), the
    /// kerb and the runway.
    pub fn draw(rw: &mut RenderWorld, paint: &Paint, h: f32) {
        zone::ground(rw, paint, h, GROUND);
        let (x0, x1) = (RUNWAY_X - RUNWAY_HALF, RUNWAY_X + RUNWAY_HALF);
        let [z0, z1] = RUNWAY_Z;
        let cells = (h / 10.0) as i32;
        for i in -cells..=cells {
            let at = i as f32 * 10.0;
            let (w, grey) = if i % 5 == 0 { (0.3, LINE_HEAVY) } else { (0.15, LINE) };
            zone::mark(rw, paint, [at, 0.0, 0.0], [w, h * 2.0], grey);
            if at >= z0 && at <= z1 {
                // Broken where the runway lies, so the two never share a surface.
                zone::mark(rw, paint, [(x0 - h) * 0.5, 0.0, at], [x0 + h, w], grey);
                zone::mark(rw, paint, [(x1 + h) * 0.5, 0.0, at], [h - x1, w], grey);
            } else {
                zone::mark(rw, paint, [0.0, 0.0, at], [h * 2.0, w], grey);
            }
        }
        zone::kerb(rw, paint, h);
        // The runway: a lighter strip, a dashed middle line and a bar at each end.
        zone::mark(rw, paint, [RUNWAY_X, 0.0, (z0 + z1) * 0.5], [RUNWAY_HALF * 2.0, z1 - z0], FIXED);
        let dashes = ((z1 - z0) / 10.0) as i32;
        for k in 0..dashes {
            zone::mark(rw, paint, [RUNWAY_X, 0.05, z0 + 5.0 + k as f32 * 10.0], [0.3, 5.0], FREE);
        }
        for z in [z0 + 1.5, z1 - 1.5] {
            zone::mark(rw, paint, [RUNWAY_X, 0.05, z], [RUNWAY_HALF * 2.0 - 1.0, 1.0], FREE);
        }
    }
}

/// The water: a grey basin with its floor at the ground and its surface
/// [`water::SURFACE`] metres up. Free boxes float or sink by their weight
/// against water, and the water slows whatever moves in it. The submarine
/// dives in it and the boat sails on it.
#[cfg(any(feature = "submersible", feature = "boat"))]
pub mod water {
    use evani_physics::bodies::{Bodies, Body, Config, V3};
    use evani_render::{MeshId, MeshInstance, RenderWorld};

    use crate::zone::{self, FREE, GROUND, Paint};

    /// The height of the water's surface above the basin's floor (m).
    pub const SURFACE: f32 = 6.0;
    /// A free box's tag here is its weight against water, in percent: 50
    /// floats half under, 300 sinks.
    pub const FLOATS: u32 = 50;
    pub const SINKS: u32 = 300;
    /// The share of a box's speed and spin the water takes each second.
    pub const DRAG: f32 = 1.6;

    /// A free box tagged `weight` floats: it is lighter than water (under
    /// 100%); heavier, it sinks to the floor.
    pub fn floats(weight: u32) -> bool {
        weight < 100
    }

    /// A box's size for floating: the mean of its half sizes (m), so the
    /// lift does not depend on how it is turned.
    fn size(half: V3) -> f32 {
        (half[0] + half[1] + half[2]) / 3.0
    }

    /// The height at which a box of half sizes `half` and weight `weight`
    /// (percent of water's, under 100) floats at rest: the share of it under
    /// water is equal to its weight against water ([`float`]). A starter's
    /// own buoy starts there, tagged with its weight.
    pub fn float_height(half: V3, weight: u32) -> f32 {
        let r = size(half);
        SURFACE + r - 2.0 * r * weight as f32 / 100.0
    }

    /// The basin's boxes: sunken ones on the floor (a tall one that tips, a
    /// stack, a row), floating ones at the surface.
    pub fn build(b: &mut Bodies) {
        b.ground = Some(0.0);
        let sunk = |b: &mut Bodies, pos: V3, half: V3| {
            b.add(Body::dynamic(pos, half, 12.0).tagged(SINKS));
        };
        // Tall and thin, on the way from the start: it tips when rammed.
        sunk(b, [0.0, 0.9, 0.0], [0.25, 0.9, 0.25]);
        // A stack of two, a low wide one and a row.
        sunk(b, [3.0, 0.5, 5.0], [0.5; 3]);
        sunk(b, [3.0, 1.5, 5.0], [0.5; 3]);
        sunk(b, [-4.0, 0.3, -6.0], [1.0, 0.3, 1.0]);
        for x in [-6.0, -7.3, -8.6] {
            sunk(b, [x, 0.5, 6.0], [0.5; 3]);
        }
        sunk(b, [6.0, 0.9, -4.0], [0.25, 0.9, 0.25]);
        sunk(b, [-2.0, 0.5, 12.0], [0.5; 3]);
        // Floating: each starts where its weight holds it (`float_height`).
        let afloat = |b: &mut Bodies, x: f32, z: f32, half: V3, weight: u32| {
            b.add(Body::dynamic([x, float_height(half, weight), z], half, 12.0).tagged(weight));
        };
        afloat(b, 5.0, -10.0, [0.5; 3], FLOATS);
        afloat(b, -3.0, 9.0, [0.5; 3], FLOATS);
        afloat(b, 2.0, 16.0, [0.5; 3], FLOATS);
        afloat(b, -7.0, -2.0, [0.5; 3], FLOATS);
        // A raft, and two tall buoys that ride high.
        afloat(b, 0.0, 12.0, [1.0, 0.25, 1.0], FLOATS);
        afloat(b, 6.0, 6.0, [0.3, 1.0, 0.3], 30);
        afloat(b, -5.0, 3.0, [0.3, 1.0, 0.3], 30);
    }

    /// One step of the water on the free boxes, before the solver's: each is
    /// lifted by the share of it that is under water against its weight, and
    /// loses speed and spin to the water. A box asleep is left alone.
    pub fn float(b: &mut Bodies, cfg: &Config, dt: f32) {
        for x in b.bodies.iter_mut().filter(|x| !x.is_fixed() && !x.asleep) {
            let r = size(x.half);
            let under = ((SURFACE - (x.pos[1] - r)) / (2.0 * r)).clamp(0.0, 1.0);
            if under <= 0.0 {
                continue;
            }
            let weight = x.tag.max(1) as f32 / 100.0;
            // Gravity points down: its opposite lifts. The lift is a pull for
            // this step, not speed: a box the water holds still is at rest,
            // and lets the boxes it touches sleep.
            x.accel[1] -= cfg.gravity[1] * under / weight;
            let keep = (1.0 - DRAG * under * dt).max(0.0);
            for k in 0..3 {
                x.vel[k] *= keep;
                x.ang[k] *= keep;
            }
        }
    }

    /// The basin's floor with its grid and kerb, and the surface: a sheet of
    /// lines to see through, from above and from below.
    pub fn draw(rw: &mut RenderWorld, paint: &Paint, h: f32) {
        zone::floor(rw, paint, h, 2.0, GROUND * 0.8);
        let cells = (h / 2.0) as i32;
        for i in -cells..=cells {
            let at = i as f32 * 2.0;
            let w = if i % 5 == 0 { 0.1 } else { 0.05 };
            for (pos, scale) in [([0.0, SURFACE, at], [h * 2.0, 0.03, w]), ([at, SURFACE, 0.0], [w, 0.03, h * 2.0])] {
                let mut m = MeshInstance::new(MeshId::CUBE, pos);
                m.scale = scale;
                m.material = paint.material;
                m.color = paint.grey(FREE);
                rw.draw_mesh(m);
            }
        }
    }
}

/// The dig field: a square of ground made of 1 m blocks, [`dig::LAYERS`]
/// deep, standing on the grey zone with a ramp up to its top. The lowest
/// layer is bedrock and can't be dug; any other block can be dug away, and
/// what rested on it falls.
#[cfg(feature = "digging")]
pub mod dig {
    use evani_physics::bodies::{Bodies, Body, V3};

    use crate::zone::ramp_turn;

    /// Half the dig scene's width (m).
    pub const HALF: f32 = 14.0;
    /// Blocks along each side of the field, and its layers (layer 0 is bedrock).
    pub const N: usize = 8;
    pub const LAYERS: usize = 4;
    /// The height of the field's top (m).
    pub const TOP: f32 = LAYERS as f32;
    /// Where a dug block is put: far under the ground, out of everything's reach.
    const GONE: f32 = -100.0;
    /// The bedrock's grey.
    const BEDROCK: f32 = 0.2;

    /// The field's blocks.
    #[derive(Debug, Clone, Default)]
    pub struct Field {
        /// Each block above the bedrock, by layer, row and column: its box in
        /// the zone; none once dug away.
        cells: Vec<Option<usize>>,
        /// The first block's box in the zone (the others follow in order),
        /// and the bedrock's.
        first: usize,
        bedrock: usize,
        /// Blocks whose bottom is at or above this height are not drawn: a
        /// cutaway, so the camera sees into a tunnel.
        pub cut: f32,
        /// Blocks dug away.
        pub dug: u32,
    }

    fn index(ix: usize, iz: usize, l: usize) -> usize {
        ((l.max(1) - 1) * N + iz) * N + ix
    }

    /// The column over the point (x, z): none outside the field.
    pub fn column(p: V3) -> Option<(usize, usize)> {
        let half = N as f32 * 0.5;
        let (x, z) = (p[0] + half, p[2] + half);
        (x >= 0.0 && z >= 0.0 && x < N as f32 && z < N as f32).then_some((x as usize, z as usize))
    }

    /// The middle of the block at column (`ix`, `iz`), layer `l`.
    pub fn centre(ix: usize, iz: usize, l: usize) -> V3 {
        let half = N as f32 * 0.5;
        [ix as f32 + 0.5 - half, l as f32 + 0.5, iz as f32 + 0.5 - half]
    }

    impl Field {
        /// Whether the block is there: the bedrock always is; nothing is
        /// outside the field or above its top.
        pub fn solid(&self, ix: usize, iz: usize, l: usize) -> bool {
            ix < N && iz < N && (l == 0 || (l < LAYERS && self.cells.get(index(ix, iz, l)).is_some_and(Option::is_some)))
        }

        /// The top of the highest block at or under `p` in its column (none
        /// outside the field).
        pub fn top_under(&self, p: V3) -> Option<f32> {
            let (ix, iz) = column(p)?;
            (0..LAYERS).rev().find(|l| *l as f32 + 1.0 <= p[1] + 1e-3 && self.solid(ix, iz, *l)).map(|l| l as f32 + 1.0)
        }

        /// Dig the block away: it leaves the world, and the free boxes near
        /// it wake, so one that rested on it falls. False when there is no
        /// block there, or it is bedrock.
        pub fn dig(&mut self, bodies: &mut Bodies, ix: usize, iz: usize, l: usize) -> bool {
            if l == 0 || !self.solid(ix, iz, l) {
                return false;
            }
            let Some(i) = self.cells.get_mut(index(ix, iz, l)).and_then(Option::take) else {
                return false;
            };
            if let Some(b) = bodies.bodies.get_mut(i) {
                b.pos[1] = GONE;
            }
            let c = centre(ix, iz, l);
            for k in 0..bodies.bodies.len() {
                let b = bodies.bodies[k];
                let d = [b.pos[0] - c[0], b.pos[1] - c[1], b.pos[2] - c[2]];
                if !b.is_fixed() && d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 9.0 {
                    bodies.apply_impulse(k, b.pos, [0.0; 3]);
                }
            }
            self.dug += 1;
            true
        }

        /// How box `i` of the zone is drawn when it is one of the field's:
        /// its grey (each layer has its own, in a chequer, so single blocks
        /// read), or none when it is not drawn (dug away, or above the cut).
        /// `None`: not the field's box.
        pub fn look(&self, i: usize, b: &Body) -> Option<Option<f32>> {
            if i == self.bedrock && !self.cells.is_empty() {
                return Some(Some(BEDROCK));
            }
            let k = i.checked_sub(self.first).filter(|k| *k < self.cells.len())?;
            if b.pos[1] < 0.0 || b.pos[1] - b.half[1] >= self.cut - 1e-3 {
                return Some(None);
            }
            let (l, iz, ix) = (k / (N * N) + 1, (k / N) % N, k % N);
            Some(Some(0.3 + 0.035 * l as f32 + if (ix + iz) % 2 == 0 { 0.0 } else { 0.02 }))
        }
    }

    /// The dig scene's boxes: the ramp, the bedrock, the blocks, then the
    /// free boxes on the field and on the ground around it.
    pub fn build(b: &mut Bodies) -> Field {
        b.ground = Some(0.0);
        let half = N as f32 * 0.5;
        // A ramp from the ground, 8 m out, up to the field's top.
        let (turn, len) = ramp_turn(8.0, TOP);
        let (cos, sin) = (8.0 / len, TOP / len);
        b.add(Body::fixed([0.0, TOP * 0.5 - 0.2 * cos, -half - 4.0 + 0.2 * sin], [1.5, 0.2, len * 0.5]).rotated(turn));
        let bedrock = b.add(Body::fixed([0.0, 0.5, 0.0], [half, 0.5, half]));
        let first = b.bodies.len();
        let mut cells = Vec::with_capacity((LAYERS - 1) * N * N);
        for l in 1..LAYERS {
            for iz in 0..N {
                for ix in 0..N {
                    cells.push(Some(b.add(Body::fixed(centre(ix, iz, l), [0.5; 3]))));
                }
            }
        }
        let mut tag = 1;
        let mut free = |b: &mut Bodies, pos: V3, half: V3| {
            b.add(Body::dynamic(pos, half, 12.0).tagged(tag));
            tag += 1;
        };
        // On the field. A tall thin box at the rim, most of it on one block
        // and a sliver on the next: dig the one under it and it falls over.
        free(b, TALL, [0.25, 0.9, 0.25]);
        // Each a little smaller than a block, so it rests on one alone.
        free(b, [-1.5, TOP + 0.45, 1.5], [0.45; 3]);
        free(b, [-2.5, TOP + 0.45, 2.5], [0.45; 3]);
        free(b, [1.5, TOP + 0.45, -2.5], [0.45; 3]);
        free(b, [1.5, TOP + 1.35, -2.5], [0.45; 3]);
        // A low wide one over four blocks.
        free(b, [-2.0, TOP + 0.3, -2.0], [0.9, 0.3, 0.9]);
        // On the ground around the field.
        free(b, [-7.0, 0.9, 3.0], [0.25, 0.9, 0.25]);
        free(b, [7.0, 0.5, -8.0], [0.5; 3]);
        free(b, [8.3, 0.5, -8.0], [0.5; 3]);
        free(b, [-8.0, 0.5, -7.0], [0.5; 3]);
        free(b, [-8.0, 1.5, -7.0], [0.5; 3]);
        Field { cells, first, bedrock, cut: f32::MAX, dug: 0 }
    }

    /// Where the tall box at the rim stands: over the block at column (7, 3)
    /// with a sliver on (6, 3).
    pub const TALL: V3 = [3.15, TOP + 0.9, -0.5];
}

/// Open space: no ground and no pull. Grey boxes hang still until something
/// hits them, then drift and spin; a grid of lines on the level plane below
/// shows speed and turning.
#[cfg(feature = "spaceship")]
pub mod space {
    use evani_physics::bodies::{Bodies, Body, V3};
    use evani_render::RenderWorld;

    use crate::zone::{self, LINE, LINE_HEAVY, Paint};

    /// Half the volume's width (m), and its lowest and highest level above
    /// the grid: a mover keeps itself between them (the zone holds it inside
    /// the width).
    pub const HALF: f32 = 60.0;
    pub const LOW: f32 = 3.0;
    pub const HIGH: f32 = 45.0;
    /// The middle of the gate the start faces: two cubes a ship's width
    /// apart, a tall thin box just past them and a wall of nine further on.
    pub const GATE: V3 = [0.0, 20.0, -14.0];
    /// The ring's boxes, around its middle.
    const RING: [(f32, f32); 8] = [(3.0, 0.0), (2.1, 2.1), (0.0, 3.0), (-2.1, 2.1), (-3.0, 0.0), (-2.1, -2.1), (0.0, -3.0), (2.1, -2.1)];

    /// The boxes; half the volume's width.
    pub fn build(b: &mut Bodies) -> f32 {
        b.ground = None;
        let mut tag = 1;
        let mut hang = |b: &mut Bodies, pos: V3, half: V3| {
            b.add(Body::dynamic(pos, half, 12.0).tagged(tag));
            tag += 1;
        };
        let [gx, gy, gz] = GATE;
        // One a little above the line through the gate and one a little
        // below, so a ship flying through sets both tumbling.
        for side in [-1.0, 1.0] {
            hang(b, [gx + side * 1.2, gy + side * 0.45, gz], [0.5; 3]);
        }
        hang(b, [gx, gy + 1.3, gz + 5.0], [0.25, 0.9, 0.25]);
        for row in -1..=1 {
            for col in -1..=1 {
                hang(b, [gx + col as f32 * 1.15, gy + row as f32 * 1.15, gz + 14.0], [0.5; 3]);
            }
        }
        // A ring of eight to fly through.
        for (x, y) in RING {
            hang(b, [14.0 + x, 24.0 + y, 14.0], [0.4; 3]);
        }
        // A stair of five slabs.
        for k in 0..5 {
            hang(b, [-12.0, 12.0 + 2.0 * k as f32, 4.0 + 3.0 * k as f32], [0.8, 0.3, 0.8]);
        }
        // A loose cloud: its places come from whole numbers, so they are the
        // same on every computer.
        for i in 0..14u32 {
            let at = [((i * 37 + 11) % 61) as f32 - 30.0, 8.0 + ((i * 53 + 7) % 30) as f32, ((i * 71 + 3) % 55) as f32 - 12.0];
            let half = match i % 3 {
                0 => [0.5; 3],
                1 => [0.8, 0.3, 0.8],
                _ => [0.3, 1.0, 0.3],
            };
            hang(b, at, half);
        }
        HALF
    }

    /// A grid of lines on the level plane (height 0), one every 5 m and a
    /// heavier one every 25 m. There is no ground under it.
    pub fn draw(rw: &mut RenderWorld, paint: &Paint, h: f32) {
        let cells = (h / 5.0) as i32;
        for i in -cells..=cells {
            let at = i as f32 * 5.0;
            let (w, grey) = if i % 5 == 0 { (0.3, LINE_HEAVY) } else { (0.12, LINE) };
            zone::mark(rw, paint, [0.0, 0.0, at], [h * 2.0, w], grey);
            zone::mark(rw, paint, [at, 0.0, 0.0], [w, h * 2.0], grey);
        }
    }
}

/// The track: a long straight grey strip of three lanes along +z, with low
/// boxes to jump, stacks and tall boxes to run into and bars to slide under.
#[cfg(feature = "runner")]
pub mod track {
    use evani_physics::bodies::{Bodies, Body};
    use evani_render::RenderWorld;

    use crate::zone::{self, FIXED, FREE, GROUND, LINE, LINE_HEAVY, Paint};

    /// Half the scene's width (m).
    pub const HALF: f32 = 80.0;
    /// The lanes' middle lines (x), from the runner's left to its right (it
    /// runs along +z, so its left is +x).
    pub const LANES: [f32; 3] = [2.0, 0.0, -2.0];
    /// Where a run starts and where the track ends (z).
    pub const START_Z: f32 = -72.0;
    pub const END_Z: f32 = 72.0;
    /// The height of a bar's underside (m): a standing biped runs into it, a
    /// sliding one passes under.
    pub const BAR: f32 = 1.1;
    /// The height of a bar's top (m): over a standing biped's head, so its
    /// chest meets the bar's face and is stopped. (A thin bar that ended
    /// under the chest's middle lifted the chest over itself: the biped was
    /// slowed, not stopped, and in the air when the slide was pressed.)
    pub const BAR_TOP: f32 = 1.9;

    /// The track's boxes; half the scene's width.
    pub fn build(b: &mut Bodies) -> f32 {
        // A free box in a lane; each gets the next tag.
        fn free(b: &mut Bodies, lane: usize, y: f32, z: f32, half: [f32; 3], mass: f32) {
            let tag = b.bodies.len() as u32 + 1;
            b.add(Body::dynamic([LANES[lane], y, z], half, mass).tagged(tag));
        }
        // A low box to jump, a stack of `n` cubes and a tall thin box.
        fn low(b: &mut Bodies, lane: usize, z: f32) {
            free(b, lane, 0.25, z, [0.8, 0.25, 0.4], 30.0);
        }
        fn stack(b: &mut Bodies, lane: usize, z: f32, n: usize) {
            for k in 0..n {
                free(b, lane, 0.5 + k as f32, z, [0.5; 3], 12.0);
            }
        }
        fn tall(b: &mut Bodies, lane: usize, z: f32) {
            free(b, lane, 0.9, z, [0.25, 0.9, 0.25], 12.0);
        }
        // A bar over two lanes next to each other (`from` and the one to its
        // right), on a post at each end.
        fn bar(b: &mut Bodies, from: usize, z: f32) {
            let (x0, x1) = (LANES[from] + 1.0, LANES[from + 1] - 1.0);
            b.add(Body::fixed([(x0 + x1) * 0.5, (BAR + BAR_TOP) * 0.5, z], [(x0 - x1) * 0.5, (BAR_TOP - BAR) * 0.5, 0.12]));
            for x in [x0, x1] {
                b.add(Body::fixed([x, BAR * 0.5, z], [0.08, BAR * 0.5, 0.08]));
            }
        }
        b.ground = Some(0.0);
        // The first half is what the automatic run plays; the second is more
        // of the same for free roam.
        low(b, 1, -58.0);
        stack(b, 1, -44.0, 3);
        bar(b, 0, -30.0);
        tall(b, 2, -16.0);
        low(b, 0, -16.0);
        stack(b, 0, -2.0, 3);
        stack(b, 2, -2.0, 2);
        for lane in 0..3 {
            low(b, lane, 14.0);
        }
        bar(b, 1, 28.0);
        stack(b, 1, 42.0, 3);
        tall(b, 0, 42.0);
        low(b, 1, 56.0);
        stack(b, 0, 56.0, 2);
        stack(b, 2, 56.0, 2);
        HALF
    }

    /// The ground, the strip with its lane lines, a cross line every 10 m to
    /// read speed by, and a bar at the start and at the end.
    pub fn draw(rw: &mut RenderWorld, paint: &Paint, h: f32) {
        zone::ground(rw, paint, h, GROUND);
        zone::kerb(rw, paint, h);
        let (z0, z1) = (START_Z - 4.0, END_Z + 4.0);
        let (mid, len) = ((z0 + z1) * 0.5, z1 - z0);
        // The strip, a little lighter than the ground.
        zone::mark(rw, paint, [0.0, 0.0, mid], [6.4, len], FIXED * 0.9);
        // Its edges and the lines between the lanes.
        for x in [3.1, -3.1] {
            zone::mark(rw, paint, [x, 0.02, mid], [0.12, len], LINE_HEAVY);
        }
        for x in [1.0, -1.0] {
            zone::mark(rw, paint, [x, 0.02, mid], [0.06, len], LINE);
        }
        let marks = (len / 10.0) as i32;
        for k in 0..=marks {
            zone::mark(rw, paint, [0.0, 0.02, z0 + k as f32 * 10.0], [6.2, 0.08], LINE);
        }
        for z in [START_Z, END_Z] {
            zone::mark(rw, paint, [0.0, 0.03, z], [6.2, 0.5], FREE);
        }
    }
}
