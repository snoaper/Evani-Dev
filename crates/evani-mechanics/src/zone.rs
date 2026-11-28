//! The grey zone: a flat grey ground with a grid, a ramp up to a platform, a
//! few steps and grey rigid boxes to jump on, push and knock over. Every
//! starter mechanic plays on it (or on its own scene built the same way), so
//! a mechanic can be judged with no art at all.
//!
//! * Fixed boxes (the ramp, the platform, the steps) never move; free boxes
//!   fall, stack, slide and tip (`evani-physics` feature `bodies`).
//! * A mechanic's mover is not a box: it asks [`Zone::stand`] (feet, wheels)
//!   or [`Zone::bump`] (a body, a hull) with a sphere each step, and gets
//!   back where it may be and what it touched ([`Touch`]).
//! * [`Zone::draw`] draws it all in neutral greys through any look.

use evani_core::plugin::LookData;
use evani_physics::bodies::{Bodies, Body, Config, Quat, V3};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// Half the shared zone's width (m): movers are kept inside.
pub const HALF: f32 = 30.0;

/// Which scene a mechanic plays on (catalog/mechanics/mechanics.json `scene`).
/// A scene other than the shared one is compiled in only with a starter that
/// plays on it ([`crate::scenes`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scene {
    /// The shared grey zone.
    #[default]
    Shared,
    /// The grey zone made larger, with a runway strip and box stacks.
    #[cfg(feature = "flight")]
    Airfield,
    /// A grey basin of water, with floating and sunken boxes.
    #[cfg(any(feature = "submersible", feature = "boat"))]
    Water,
    /// A grey ground made of blocks that can be dug away.
    #[cfg(feature = "digging")]
    Dig,
    /// No ground: grey boxes hanging in open space.
    #[cfg(feature = "spaceship")]
    Space,
    /// A straight grey track of three lanes with boxes on it.
    #[cfg(feature = "runner")]
    Track,
}

/// What a mover's sphere touched this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Touch {
    /// It rests on the ground, a fixed box or a free one.
    pub grounded: bool,
    /// The free box it rests on.
    pub on_box: Option<usize>,
    /// The change to the mover's velocity from the boxes it pushed (m/s).
    pub recoil: V3,
    /// The way out of the fixed box or zone edge it ran into (a unit vector;
    /// zero: none). The mover stops moving against it.
    pub wall: V3,
    /// Boxes touched.
    pub hits: u32,
}

/// The zone: its boxes and how they started.
#[derive(Debug, Clone)]
pub struct Zone {
    pub scene: Scene,
    pub bodies: Bodies,
    /// The box solver's settings (gravity, friction, bounce).
    pub config: Config,
    /// Half the width movers are kept inside (m).
    pub half: f32,
    /// The dig scene's ground of blocks.
    #[cfg(feature = "digging")]
    pub dig: crate::scenes::dig::Field,
    start: Vec<V3>,
    tipped: Vec<bool>,
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-6 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0; 3] }
}

/// The turn that lifts a slab's far (+z) end by `rise` over `run` metres, and
/// the slab's length. Only `sqrt`, so every target gives the same bits.
pub(crate) fn ramp_turn(run: f32, rise: f32) -> (Quat, f32) {
    let len = (run * run + rise * rise).sqrt();
    let cos = run / len;
    ([-((1.0 - cos) * 0.5).sqrt(), 0.0, 0.0, ((1.0 + cos) * 0.5).sqrt()], len)
}

impl Zone {
    /// The zone of `scene`, every box where it starts.
    pub fn new(scene: Scene) -> Self {
        let mut z = Self {
            scene,
            bodies: Bodies::new(),
            config: Config::default(),
            half: HALF,
            #[cfg(feature = "digging")]
            dig: crate::scenes::dig::Field::default(),
            start: Vec::new(),
            tipped: Vec::new(),
        };
        z.reset();
        z
    }

    /// Put every box back where it started (the solver's settings stay).
    pub fn reset(&mut self) {
        self.bodies = Bodies::new();
        self.half = HALF;
        match self.scene {
            Scene::Shared => shared(&mut self.bodies),
            #[cfg(feature = "flight")]
            Scene::Airfield => self.half = crate::scenes::airfield::build(&mut self.bodies),
            #[cfg(any(feature = "submersible", feature = "boat"))]
            Scene::Water => crate::scenes::water::build(&mut self.bodies),
            #[cfg(feature = "digging")]
            Scene::Dig => {
                self.half = crate::scenes::dig::HALF;
                self.dig = crate::scenes::dig::build(&mut self.bodies);
            }
            #[cfg(feature = "spaceship")]
            Scene::Space => self.half = crate::scenes::space::build(&mut self.bodies),
            #[cfg(feature = "runner")]
            Scene::Track => self.half = crate::scenes::track::build(&mut self.bodies),
        }
        self.mark_start();
    }

    /// Add a box after the scene's own (a mechanic's block or prop); its index.
    pub fn add(&mut self, b: Body) -> usize {
        let i = self.bodies.add(b);
        self.mark_start();
        i
    }

    /// Add a box while the zone plays (a cube thrown out of a well): the boxes
    /// pushed and knocked over so far stay counted, and the new one counts
    /// from where it comes in. Its index.
    pub fn spawn(&mut self, b: Body) -> usize {
        let i = self.bodies.add(b);
        self.start.push(b.pos);
        self.tipped.push(false);
        i
    }

    /// Take where every box is now as where it started (nothing counts as
    /// pushed or knocked over yet). A mechanic that moves one of its scene's
    /// boxes at its reset calls it; [`Zone::add`] does it by itself.
    pub fn mark_start(&mut self) {
        self.start = self.bodies.bodies.iter().map(|b| b.pos).collect();
        self.tipped = vec![false; self.bodies.bodies.len()];
    }

    /// One fixed step of the boxes.
    pub fn step(&mut self, dt: f32) {
        // In water the free boxes float or sink, and the water slows them.
        #[cfg(any(feature = "submersible", feature = "boat"))]
        if self.scene == Scene::Water {
            crate::scenes::water::float(&mut self.bodies, &self.config, dt);
        }
        // In open space nothing pulls on the boxes: they hang where they are
        // until something hits them.
        #[cfg(feature = "spaceship")]
        let config = if self.scene == Scene::Space { Config { gravity: [0.0; 3], ..self.config } } else { self.config };
        #[cfg(not(feature = "spaceship"))]
        let config = self.config;
        self.bodies.step(dt, &config);
        for (i, b) in self.bodies.bodies.iter().enumerate() {
            // Tipped past 45 degrees: it stays counted when it comes to rest on another face.
            if !b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2 {
                self.tipped[i] = true;
            }
        }
    }

    /// Free boxes in the zone.
    pub fn free_boxes(&self) -> u32 {
        self.bodies.bodies.iter().filter(|b| !b.is_fixed()).count() as u32
    }

    /// Free boxes knocked over since the start: tipped past 45 degrees.
    pub fn knocked(&self) -> u32 {
        self.tipped.iter().filter(|t| **t).count() as u32
    }

    /// Free boxes pushed more than half a metre from where they started.
    pub fn moved(&self) -> u32 {
        let far = |b: &Body, s: &V3| {
            let d = sub(b.pos, *s);
            d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 0.25
        };
        self.bodies.bodies.iter().zip(&self.start).filter(|(b, s)| !b.is_fixed() && far(b, s)).count() as u32
    }

    /// Hold a standing sphere (feet, a wheel) of radius `r` at `c`, moving
    /// at `vel` with `mass`: it is kept on the ground, on top of boxes and
    /// out of their sides, and inside the zone; the free boxes it ran into
    /// are pushed.
    pub fn stand(&mut self, c: &mut V3, r: f32, vel: V3, mass: f32) -> Touch {
        self.sphere(c, r, vel, mass, true, 0.0)
    }

    /// The same for a sphere that does not stand (a chest, a hull): it is
    /// pushed out of boxes along their surface.
    pub fn bump(&mut self, c: &mut V3, r: f32, vel: V3, mass: f32) -> Touch {
        self.sphere(c, r, vel, mass, false, 0.0)
    }

    /// [`Zone::bump`] for a ball that bounces, `bounce` 0 to 1: a free box it
    /// closes on takes that much more push, and [`Touch::recoil`] throws the
    /// ball back off it at `bounce` times the speed it came in at. Off the
    /// ground, a fixed box and the edge it bounces by itself: `c` is moved
    /// out of them, along the way it should leave.
    pub fn roll(&mut self, c: &mut V3, r: f32, vel: V3, mass: f32, bounce: f32) -> Touch {
        self.sphere(c, r, vel, mass, false, bounce)
    }

    fn sphere(&mut self, c: &mut V3, r: f32, vel: V3, mass: f32, stand: bool, bounce: f32) -> Touch {
        let mut t = Touch::default();
        if let Some(g) = self.bodies.ground
            && c[1] - r < g
        {
            c[1] = g + r;
            t.grounded = true;
        }
        // Ground made of blocks laid edge to edge: feet are first set on the
        // top under their middle, so they cross the seams between blocks as
        // on one flat floor (a block's edge alone would trip them).
        #[cfg(feature = "digging")]
        if stand
            && self.scene == Scene::Dig
            && let Some(top) = self.dig.top_under(*c)
            && c[1] - r < top
        {
            c[1] = top + r;
            t.grounded = true;
        }
        let p = if stand { self.bodies.stand_sphere(*c, r, vel, mass) } else { self.bodies.bounce_sphere(*c, r, vel, mass, bounce) };
        c.iter_mut().zip(p.correction).for_each(|(c, d)| *c += d);
        t.hits = p.hits;
        if let Some(i) = p.on_top {
            t.grounded = true;
            if self.bodies.bodies.get(i).is_some_and(|b| !b.is_fixed()) {
                t.on_box = Some(i);
            }
        }
        let m = mass.max(1e-3);
        t.recoil = [-p.impulse[0] / m, -p.impulse[1] / m, -p.impulse[2] / m];
        let mut wall = p.wall;
        // The zone's edge.
        let edge = self.half - r;
        for k in [0, 2] {
            if c[k] > edge {
                c[k] = edge;
                wall[k] -= 1.0;
            } else if c[k] < -edge {
                c[k] = -edge;
                wall[k] += 1.0;
            }
        }
        t.wall = unit(wall);
        t
    }

    /// The height of the floor under `p`: the ground, or in the dig scene the
    /// top of the blocks there (shadows are drawn on it).
    pub fn floor_under(&self, p: V3) -> f32 {
        #[cfg(feature = "digging")]
        if self.scene == Scene::Dig {
            return self.dig.top_under(p).unwrap_or(0.0);
        }
        let _ = p;
        0.0
    }

    /// Draw the ground, its grid and every box in neutral greys.
    pub fn draw(&self, rw: &mut RenderWorld, paint: &Paint) {
        match self.scene {
            Scene::Shared => floor(rw, paint, self.half, 2.0, GROUND),
            #[cfg(feature = "flight")]
            Scene::Airfield => crate::scenes::airfield::draw(rw, paint, self.half),
            #[cfg(any(feature = "submersible", feature = "boat"))]
            Scene::Water => crate::scenes::water::draw(rw, paint, self.half),
            #[cfg(feature = "digging")]
            Scene::Dig => floor(rw, paint, self.half, 2.0, GROUND),
            #[cfg(feature = "spaceship")]
            Scene::Space => crate::scenes::space::draw(rw, paint, self.half),
            #[cfg(feature = "runner")]
            Scene::Track => crate::scenes::track::draw(rw, paint, self.half),
        }
        // Open space has no floor for a shadow to fall on.
        #[cfg(feature = "spaceship")]
        let shadows = self.scene != Scene::Space;
        #[cfg(not(feature = "spaceship"))]
        let shadows = true;
        for (i, b) in self.bodies.bodies.iter().enumerate() {
            // The dig scene's own blocks: dug ones are gone, the ones above
            // the cut are left out, each layer has its own grey.
            #[cfg(feature = "digging")]
            let block = if self.scene == Scene::Dig { self.dig.look(i, b) } else { None };
            #[cfg(not(feature = "digging"))]
            let block: Option<Option<f32>> = None;
            let grey = match block {
                Some(None) => continue,
                Some(Some(g)) => g,
                None if b.is_fixed() && b.tag >= PIECE_TAG => PIECE,
                None if b.is_fixed() => FIXED,
                None => FREE,
            };
            let _ = i;
            let mut m = MeshInstance::new(if b.is_fixed() { MeshId::CUBE } else { MeshId::BEVEL_CUBE }, b.pos);
            m.scale = [b.half[0] * 2.0, b.half[1] * 2.0, b.half[2] * 2.0];
            m.rotation = b.rot;
            m.material = paint.material;
            m.color = paint.grey(grey);
            rw.draw_mesh(m);
            if shadows && !b.is_fixed() {
                let under = self.floor_under(b.pos);
                if b.pos[1] - under < 6.0 {
                    rw.draw_blob([b.pos[0], under, b.pos[2]], b.half[0].max(b.half[2]) * 1.2);
                }
            }
        }
    }
}

/// One flat mark on the floor: a grid line, a lane line, a strip.
pub fn mark(rw: &mut RenderWorld, paint: &Paint, at: V3, size: [f32; 2], grey: f32) {
    let mut line = MeshInstance::new(MeshId::PLANE, at);
    line.scale = [size[0], 1.0, size[1]];
    line.material = paint.material;
    line.color = paint.grey(grey);
    rw.draw_decal(line);
}

/// The ground plane, well past the zone's edge, in grey `grey`.
pub fn ground(rw: &mut RenderWorld, paint: &Paint, h: f32, grey: f32) {
    let mut ground = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    ground.scale = [h * 8.0, 1.0, h * 8.0];
    ground.material = paint.material;
    ground.color = paint.grey(grey);
    rw.draw_mesh(ground);
}

/// The edge: a low kerb on each side.
pub fn kerb(rw: &mut RenderWorld, paint: &Paint, h: f32) {
    for (x, z, sx, sz) in [(0.0, h, h * 2.0, 0.3), (0.0, -h, h * 2.0, 0.3), (h, 0.0, 0.3, h * 2.0), (-h, 0.0, 0.3, h * 2.0)] {
        let mut kerb = MeshInstance::new(MeshId::CUBE, [x, 0.15, z]);
        kerb.scale = [sx, 0.3, sz];
        kerb.material = paint.material;
        kerb.color = paint.grey(FIXED);
        rw.draw_mesh(kerb);
    }
}

/// A flat grey floor of half width `h`: the ground, a grid with a line every
/// `pitch` metres (a heavier one every fifth) and the kerb.
pub fn floor(rw: &mut RenderWorld, paint: &Paint, h: f32, pitch: f32, grey: f32) {
    ground(rw, paint, h, grey);
    let cells = (h / pitch) as i32;
    for i in -cells..=cells {
        let at = i as f32 * pitch;
        let heavy = i % 5 == 0;
        let w = if heavy { 0.04 } else { 0.02 } * pitch;
        let line = if heavy { LINE_HEAVY } else { LINE };
        mark(rw, paint, [0.0, 0.0, at], [h * 2.0, w], line);
        mark(rw, paint, [at, 0.0, 0.0], [w, h * 2.0], line);
    }
    kerb(rw, paint, h);
}

/// The greys (linear, 0 black to 1 white): ground, grid lines, fixed boxes
/// (ramp, steps, kerb), free boxes, and the placeholder's body and marks.
pub const GROUND: f32 = 0.30;
pub const LINE: f32 = 0.22;
pub const LINE_HEAVY: f32 = 0.16;
pub const FIXED: f32 = 0.38;
pub const FREE: f32 = 0.62;
pub const BODY: f32 = 0.78;
pub const MARK: f32 = 0.10;
/// A piece the player built (Building): between the fixed and the free greys.
pub const PIECE: f32 = 0.50;
/// A fixed box tagged this or more is a piece the player built, drawn in
/// [`PIECE`] grey.
pub const PIECE_TAG: u32 = 1 << 16;

/// Neutral greys through any look: a look's materials have a base colour of
/// their own (often warm or cool), so each grey is the tint that cancels it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    /// The look's material the greys are drawn with.
    pub material: u32,
    base: [f32; 3],
}

impl Paint {
    /// Greys for `look`: its `stone` material when it has one, else its first.
    pub fn new(look: &LookData) -> Self {
        let material = RenderWorld::material(look, "stone");
        let base = look.materials.get(material as usize).map_or([1.0; 3], |m| [m.base_color[0], m.base_color[1], m.base_color[2]]);
        Self { material, base }
    }

    /// The tint that shows as grey `v`.
    pub fn grey(&self, v: f32) -> [f32; 4] {
        let t = |b: f32| (v / b.max(0.05)).min(4.0);
        [t(self.base[0]), t(self.base[1]), t(self.base[2]), 1.0]
    }
}

/// The shared zone's boxes. Fixed first: the ramp up to the platform and
/// three steps. Then the free ones, by where a mechanic's start faces them:
/// a low wide box to jump on, a tall thin one that tips, a row of cubes, a
/// stack of three and a small pyramid.
fn shared(b: &mut Bodies) {
    b.ground = Some(0.0);
    // A ramp from the ground at z = 6 up to 2 m at z = 14, then a platform.
    let (turn, len) = ramp_turn(8.0, 2.0);
    let (cos, sin) = (8.0 / len, 2.0 / len);
    b.add(Body::fixed([-10.0, 1.0 - 0.2 * cos, 10.0 + 0.2 * sin], [2.0, 0.2, len * 0.5]).rotated(turn));
    b.add(Body::fixed([-10.0, 1.0, 16.0], [2.0, 1.0, 2.0]));
    // Steps, 0.4 m each.
    for (k, z) in [-1.0f32, 2.0, 5.0].into_iter().enumerate() {
        let top = 0.4 * (k as f32 + 1.0);
        b.add(Body::fixed([9.0, top * 0.5, z], [1.5, top * 0.5, 1.5]));
    }
    let mut tag = 1;
    let mut free = |b: &mut Bodies, pos: V3, half: V3, mass: f32| {
        b.add(Body::dynamic(pos, half, mass).tagged(tag));
        tag += 1;
    };
    // To jump on.
    free(b, [0.0, 0.3, 0.0], [1.0, 0.3, 1.0], 40.0);
    // Tall and thin: it tips.
    free(b, [0.0, 0.9, 5.0], [0.25, 0.9, 0.25], 12.0);
    // A row of cubes.
    for x in [-4.0, -5.3, -6.6] {
        free(b, [x, 0.5, 3.0], [0.5; 3], 12.0);
    }
    // A stack of three.
    for k in 0..3 {
        free(b, [4.0, 0.5 + k as f32, 6.0], [0.5; 3], 12.0);
    }
    // A pyramid: three, two, one.
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 * 0.5) * 1.05;
            free(b, [x, 0.5 + row as f32, 14.0], [0.5; 3], 12.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn the_shared_zone_rests_as_built() {
        let mut z = Zone::new(Scene::Shared);
        assert_eq!(z.free_boxes(), 14);
        for _ in 0..480 {
            z.step(DT);
        }
        assert_eq!((z.knocked(), z.moved()), (0, 0), "nothing falls or creeps on its own");
        assert!(z.bodies.bodies.iter().filter(|b| !b.is_fixed()).all(|b| b.asleep), "every free box comes to rest");
    }

    #[test]
    fn a_mover_stands_on_the_ground_the_ramp_and_a_box_and_stays_inside() {
        let mut z = Zone::new(Scene::Shared);
        // The ground.
        let mut c = [3.0, 0.1, -3.0];
        let t = z.stand(&mut c, 0.4, [0.0, -1.0, 0.0], 70.0);
        assert!(t.grounded && t.on_box.is_none() && (c[1] - 0.4).abs() < 1e-6, "{t:?} {c:?}");
        // Half way up the ramp: 1 m high there, and lifted straight up.
        let mut c = [-10.0, 1.2, 10.0];
        let t = z.stand(&mut c, 0.4, [0.0, -1.0, 0.0], 70.0);
        assert!(t.grounded && c[0] == -10.0 && c[2] == 10.0 && c[1] > 1.35 && c[1] < 1.45, "{t:?} {c:?}");
        // The low wide box (a free one).
        let mut c = [0.0, 0.9, 0.0];
        let t = z.stand(&mut c, 0.4, [0.0, -1.0, 0.0], 70.0);
        assert!(t.grounded && t.on_box.is_some() && (c[1] - 1.0).abs() < 1e-4, "{t:?} {c:?}");
        // A step's side is a wall.
        let mut c = [7.3, 0.3, 5.0];
        let t = z.bump(&mut c, 0.4, [2.0, 0.0, 0.0], 70.0);
        assert!(t.wall[0] < -0.9 && c[0] < 7.3, "{t:?} {c:?}");
        // The zone's edge.
        let mut c = [40.0, 0.4, 0.0];
        let t = z.stand(&mut c, 0.4, [5.0, 0.0, 0.0], 70.0);
        assert!((c[0] - (HALF - 0.4)).abs() < 1e-6 && t.wall[0] < -0.9, "{t:?} {c:?}");
    }

    #[test]
    fn a_pushed_tall_box_counts_as_knocked_and_reset_puts_it_back() {
        let mut z = Zone::new(Scene::Shared);
        let tall = z.bodies.bodies.iter().position(|b| !b.is_fixed() && b.half[1] > 0.8).unwrap();
        z.bodies.apply_impulse(tall, [0.0, 1.7, 5.0], [0.0, 0.0, 30.0]);
        for _ in 0..240 {
            z.step(DT);
        }
        assert_eq!(z.knocked(), 1);
        assert!(z.moved() >= 1);
        z.reset();
        assert_eq!((z.knocked(), z.moved()), (0, 0));
        assert_eq!(z.bodies.bodies[tall].pos, [0.0, 0.9, 5.0]);
    }

    #[test]
    fn greys_cancel_the_looks_own_colour() {
        let mut look = LookData::default();
        look.materials.push(evani_core::plugin::MaterialDesc::new("stone", [0.8, 0.5, 0.25, 1.0]));
        let p = Paint::new(&look);
        let t = p.grey(0.4);
        for (tint, base) in t.iter().zip(look.materials[0].base_color).take(3) {
            assert!((tint * base - 0.4).abs() < 1e-6);
        }
    }
}
