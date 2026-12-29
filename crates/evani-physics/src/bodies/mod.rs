//! Rigid boxes and solid spheres (`evani-physics` feature `bodies`). A small
//! deterministic solver for props that fall, rest, roll, stack and tip over.
//! See docs/BODY_SHAPES.md and docs/MECHANICS.md.
//!
//! * [`Body`] is an oriented box ([`Body::dynamic`], [`Body::fixed`]) or a
//!   sphere ([`Body::sphere`], [`Body::fixed_sphere`]).
//! * [`Bodies`] is the world. [`Bodies::step`] advances it one fixed step:
//!   gravity (and a pull of the game's own, [`Body::accel`]: water's lift,
//!   wind), contacts with the ground plane and with each other, friction,
//!   and sleep for bodies that lie still. A push or contact with a moving
//!   body wakes a sleeper. Resting on it lets it sleep.
//! * A game's own mover (a character, a car) is not a body. It asks
//!   [`Bodies::push_sphere`] with a sphere of its shape each step: the answer
//!   says how far to move out of the bodies and whether it stands on one.
//!   The bodies it ran into get the push. [`Bodies::stand_sphere`] lifts
//!   feet or wheels straight up on walkable surfaces. [`Bodies::bounce_sphere`]
//!   lets a mover rebound off a free body.
//! * [`Body::is_valid`] checks game inputs. Invalid bodies keep their indices
//!   but take no part in contacts, pushes or integration until repaired.
//!
//! Deterministic: no clock, no randomness, no hashing; bodies and contacts
//! are visited in index order. Only `+ - * /`, `sqrt` and comparisons.

mod sphere;

#[cfg(test)]
mod shape_tests;

/// A vector `[x, y, z]`.
pub type V3 = [f32; 3];
/// A unit quaternion `[x, y, z, w]`.
pub type Quat = [f32; 4];

fn finite(v: V3) -> bool {
    v.into_iter().all(f32::is_finite)
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len2(a: V3) -> f32 {
    dot(a, a)
}
fn norm(a: V3) -> Option<V3> {
    let l = len2(a);
    (l > 1e-12).then(|| mul(a, 1.0 / l.sqrt()))
}

/// The three axes (columns of the rotation matrix) of a unit quaternion.
fn axes_of(q: Quat) -> [V3; 3] {
    let [x, y, z, w] = q;
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
        [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
        [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// One rigid body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// Centre (m).
    pub pos: V3,
    pub rot: Quat,
    /// Linear velocity (m/s).
    pub vel: V3,
    /// Angular velocity (rad/s, world axes).
    pub ang: V3,
    /// Half sizes along the box's own axes (m), or `[radius; 3]` for a sphere.
    /// Rebuild the body when changing size so its inertia matches.
    pub half: V3,
    /// A number the game chooses to identify this body.
    pub tag: u32,
    /// Lying still: skipped until something touches or pushes it.
    pub asleep: bool,
    /// A pull of the game's own on this body for the next step (m/s2), on top
    /// of gravity: the lift of water, wind, a thruster. The step uses it once
    /// and clears it. Give a steady pull this way and not by adding to `vel`:
    /// a body held still by a pull and a contact is at rest, and only a body
    /// that moves wakes the sleeper it touches.
    pub accel: V3,
    sphere: bool,
    inv_mass: f32,
    inv_inertia: V3,
    axes: [V3; 3],
    still: f32,
}

impl Body {
    /// A box that moves: `mass` in kg (at least 0.001).
    pub fn dynamic(pos: V3, half: V3, mass: f32) -> Self {
        // Do not let max turn a NaN into a valid, very light body, or let
        // 1 / infinity silently create a fixed obstacle.
        let m = if mass.is_finite() { mass.max(1e-3) } else { f32::NAN };
        let (x, y, z) = (half[0] * half[0], half[1] * half[1], half[2] * half[2]);
        let inv = |a: f32| 3.0 / (m * a.max(1e-6));
        Self {
            pos,
            rot: [0.0, 0.0, 0.0, 1.0],
            vel: [0.0; 3],
            ang: [0.0; 3],
            half,
            tag: 0,
            asleep: false,
            accel: [0.0; 3],
            sphere: false,
            inv_mass: 1.0 / m,
            inv_inertia: [inv(y + z), inv(x + z), inv(x + y)],
            axes: axes_of([0.0, 0.0, 0.0, 1.0]),
            still: 0.0,
        }
    }

    /// A box that never moves (a wall, a ramp, a step).
    pub fn fixed(pos: V3, half: V3) -> Self {
        Self { inv_mass: 0.0, inv_inertia: [0.0; 3], ..Self::dynamic(pos, half, 1.0) }
    }

    /// The same body turned to `rot` (a unit quaternion).
    pub fn rotated(mut self, rot: Quat) -> Self {
        self.rot = rot;
        self.axes = axes_of(rot);
        self
    }

    /// The same body with the game's own number.
    pub fn tagged(mut self, tag: u32) -> Self {
        self.tag = tag;
        self
    }

    pub fn is_fixed(&self) -> bool {
        self.inv_mass == 0.0
    }

    /// Whether the state is finite and the dimensions usable by the solver.
    /// Check before drawing a pose supplied by an external source. Repair
    /// invalid rotations with [`Body::rotated`] to update the cached axes too.
    pub fn is_valid(&self) -> bool {
        finite(self.pos)
            && finite(self.vel)
            && finite(self.ang)
            && finite(self.accel)
            && self.rot.into_iter().all(f32::is_finite)
            && self.axes.into_iter().all(finite)
            && self.inv_mass.is_finite()
            && finite(self.inv_inertia)
            && self.half.into_iter().all(|h| h.is_finite() && h >= 0.0)
            && (!self.sphere || (self.half[0] > 0.0 && self.half == [self.half[0]; 3]))
    }

    /// The body's own up axis in the world. `up()[1]` is 1 standing upright
    /// and under 0.71 once it has tipped past 45 degrees.
    pub fn up(&self) -> V3 {
        self.axes[1]
    }

    fn to_local(self, p: V3) -> V3 {
        let d = sub(p, self.pos);
        [dot(d, self.axes[0]), dot(d, self.axes[1]), dot(d, self.axes[2])]
    }

    fn to_world(self, l: V3) -> V3 {
        add(self.pos, add(mul(self.axes[0], l[0]), add(mul(self.axes[1], l[1]), mul(self.axes[2], l[2]))))
    }

    fn corner(&self, i: usize) -> V3 {
        let s = |bit: usize, h: f32| if i & bit == 0 { -h } else { h };
        self.to_world([s(1, self.half[0]), s(2, self.half[1]), s(4, self.half[2])])
    }

    /// How far the box reaches from its centre along unit `n`.
    fn reach(&self, n: V3) -> f32 {
        self.half[0] * dot(self.axes[0], n).abs() + self.half[1] * dot(self.axes[1], n).abs() + self.half[2] * dot(self.axes[2], n).abs()
    }

    fn inv_inertia_mul(&self, v: V3) -> V3 {
        if self.sphere {
            // Isotropic in world space, regardless of the rendered rotation.
            return mul(v, self.inv_inertia[0]);
        }
        let l = [dot(v, self.axes[0]) * self.inv_inertia[0], dot(v, self.axes[1]) * self.inv_inertia[1], dot(v, self.axes[2]) * self.inv_inertia[2]];
        add(mul(self.axes[0], l[0]), add(mul(self.axes[1], l[1]), mul(self.axes[2], l[2])))
    }

    fn velocity_at(&self, p: V3) -> V3 {
        add(self.vel, cross(self.ang, sub(p, self.pos)))
    }

    fn impulse(&mut self, p: V3, j: V3) -> bool {
        let vel = add(self.vel, mul(j, self.inv_mass));
        let ang = add(self.ang, self.inv_inertia_mul(cross(sub(p, self.pos), j)));
        if !finite(vel) || !finite(ang) {
            return false;
        }
        self.vel = vel;
        self.ang = ang;
        true
    }

    fn push(&mut self, p: V3, j: V3) -> bool {
        if self.is_fixed() || !self.impulse(p, j) {
            return false;
        }
        self.asleep = false;
        self.still = 0.0;
        true
    }
}

/// The solver's settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    pub gravity: V3,
    /// Solver passes per step.
    pub iterations: u32,
    pub friction: f32,
    /// Bounce, 0 (none) to 1.
    pub restitution: f32,
    /// A body slower than this (m/s and rad/s together) for [`Config::sleep_time`] goes to sleep.
    pub sleep_speed: f32,
    pub sleep_time: f32,
    /// Speed lost per second to the air (0.02 = 2%).
    pub damping: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self { gravity: [0.0, -9.81, 0.0], iterations: 10, friction: 0.6, restitution: 0.05, sleep_speed: 0.08, sleep_time: 0.6, damping: 0.03 }
    }
}

impl Config {
    fn is_valid(&self) -> bool {
        finite(self.gravity)
            && self.friction.is_finite()
            && self.friction >= 0.0
            && self.restitution.is_finite()
            && self.sleep_speed.is_finite()
            && self.sleep_time.is_finite()
            && self.damping.is_finite()
    }
}

const SLOP: f32 = 0.005;
const BIAS: f32 = 0.2;
const NONE: usize = usize::MAX;

#[derive(Debug, Clone, Copy)]
struct Contact {
    a: usize,
    /// `NONE`: the ground.
    b: usize,
    p: V3,
    /// From `a` towards `b` (the ground: straight down).
    n: V3,
    depth: f32,
    /// Spheres retain their incoming rebound speed through the solver passes.
    rebound: Option<f32>,
    jn: f32,
    jt: [f32; 2],
}

impl Contact {
    fn new(a: usize, b: usize, p: V3, n: V3, depth: f32) -> Self {
        Self { a, b, p, n, depth, rebound: None, jn: 0.0, jt: [0.0; 2] }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Motion {
    Invalid,
    Still,
    Moving,
}

/// What [`Bodies::push_sphere`] found.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Push {
    /// Add this to the sphere's centre to leave the bodies.
    pub correction: V3,
    /// It rests on top of a body (the body's index).
    pub on_top: Option<usize>,
    /// Bodies touched.
    pub hits: u32,
    /// The surface under it when [`Push::on_top`] is set (straight up on a flat top).
    pub normal: V3,
    /// The pushes given to the bodies, summed (kg m/s). The mover's own
    /// reaction is the opposite: take `impulse / mass` off its velocity.
    pub impulse: V3,
    /// The part of [`Push::correction`] that came from fixed bodies it ran
    /// into (not the ones it stands on): the way out of a wall. The mover
    /// stops moving against it.
    pub wall: V3,
}

/// The world of bodies.
#[derive(Debug, Clone, Default)]
pub struct Bodies {
    pub bodies: Vec<Body>,
    /// Height of the flat ground (none: no ground).
    pub ground: Option<f32>,
    contacts: Vec<Contact>,
    /// By body: how it moved as this step began (see [`Bodies::step`]).
    motion: Vec<Motion>,
}

impl Bodies {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a body and return its index.
    pub fn add(&mut self, b: Body) -> usize {
        self.bodies.push(b);
        self.bodies.len() - 1
    }

    /// Push body `i` at world point `p` with impulse `j` (kg m/s), waking it.
    /// An invalid body or non-finite argument is ignored.
    pub fn apply_impulse(&mut self, i: usize, p: V3, j: V3) {
        if let Some(b) = self.bodies.get_mut(i).filter(|b| b.is_valid() && finite(p) && finite(j)) {
            b.push(p, j);
        }
    }

    /// A game's mover as a sphere (centre `c`, radius `r`) moving at `vel`
    /// with `mass`: how to leave the bodies it overlaps, whether it rests on
    /// one, and the bodies it ran into are pushed. All mover queries ignore
    /// invalid bodies and return an empty [`Push`] for non-finite arguments.
    pub fn push_sphere(&mut self, c: V3, r: f32, vel: V3, mass: f32) -> Push {
        self.sphere(c, r, vel, mass, false, 0.0)
    }

    /// [`Bodies::push_sphere`] for a mover that stands (a character's feet,
    /// a wheel): where the surface under it is walkable (within 45 degrees
    /// of level) it is lifted straight up instead of along the surface, so
    /// it holds its place on a ramp instead of creeping down it.
    pub fn stand_sphere(&mut self, c: V3, r: f32, vel: V3, mass: f32) -> Push {
        self.sphere(c, r, vel, mass, true, 0.0)
    }

    /// [`Bodies::push_sphere`] for a mover that bounces (a ball): the push
    /// on each free body it closes on is `1 + bounce` times the one that
    /// would leave the two at one speed there, so the mover's reaction
    /// (`impulse / mass` off its velocity) throws it back off the body at
    /// `bounce` times the speed it came in at, and the body takes the matching
    /// push. `bounce` is held to 0 (none: [`Bodies::push_sphere`]) to 1.
    /// Fixed bodies are not pushed: the mover bounces off them itself, along
    /// [`Push::wall`] or the surface under it.
    pub fn bounce_sphere(&mut self, c: V3, r: f32, vel: V3, mass: f32, bounce: f32) -> Push {
        self.sphere(c, r, vel, mass, false, bounce)
    }

    fn sphere(&mut self, c: V3, r: f32, vel: V3, mass: f32, stand: bool, bounce: f32) -> Push {
        let mut out = Push::default();
        if !finite(c) || !r.is_finite() || r <= 0.0 || !finite(vel) || !mass.is_finite() || !bounce.is_finite() {
            return out;
        }
        let bounce = bounce.clamp(0.0, 1.0);
        let mut c = c;
        for i in 0..self.bodies.len() {
            let b = self.bodies[i];
            if !b.is_valid() {
                continue;
            }
            let Some(sphere::Hit { p, n, depth }) = b.sphere_hit(c, r) else {
                continue;
            };
            if depth <= 0.0 || !depth.is_finite() || !finite(n) || !finite(p) {
                continue;
            }
            let support = n[1] > 0.7;
            let fix = if stand && support {
                let lift = if let Some(radius) = b.radius() {
                    // A straight lift along the tangent would leave a gap
                    // on a curved surface. Solve for the height at this x,z.
                    let [x, y, z] = sub(c, b.pos);
                    let span = r + radius;
                    (span * span - x * x - z * z).max(0.0).sqrt() - y
                } else {
                    depth / n[1]
                };
                [0.0, lift, 0.0]
            } else {
                mul(n, depth)
            };
            if !finite(add(out.correction, fix)) || !finite(add(c, fix)) || !finite(add(out.wall, fix)) {
                continue;
            }
            out.hits += 1;
            out.correction = add(out.correction, fix);
            c = add(c, fix);
            if support {
                out.on_top = Some(i);
                out.normal = n;
            } else if b.is_fixed() {
                out.wall = add(out.wall, fix);
            }
            if !b.is_fixed() {
                // How fast the mover closes on the body at the contact, and
                // the push that ends it: the two leave at one speed there
                // (the body's turning counts, so a push off its centre spins
                // it instead of throwing it).
                let closing = -dot(sub(vel, b.velocity_at(p)), n);
                if closing > 0.0 {
                    let arm = sub(p, b.pos);
                    let k = 1.0 / mass.max(1e-3) + b.inv_mass + dot(cross(b.inv_inertia_mul(cross(arm, n)), arm), n);
                    // With a bounce, that much again on top (0: none, the
                    // same bits as without).
                    let j = mul(n, -closing * (1.0 + bounce) / k);
                    let sum = add(out.impulse, j);
                    if finite(sum) && self.bodies[i].push(p, j) {
                        out.impulse = sum;
                    }
                }
            }
        }
        out
    }

    fn collect(&mut self) {
        self.contacts.clear();
        let n = self.bodies.len();
        for i in 0..n {
            if self.motion[i] == Motion::Invalid {
                continue;
            }
            let a = self.bodies[i];
            if let Some(g) = self.ground.filter(|g| g.is_finite() && !a.is_fixed() && !a.asleep) {
                let mut ground = |p: V3| {
                    if p[1] < g + SLOP {
                        self.contacts.push(Contact::new(i, NONE, p, [0.0, -1.0, 0.0], g - p[1]));
                    }
                };
                if let Some(r) = a.radius() {
                    ground(sub(a.pos, [0.0, r, 0.0]));
                } else {
                    for k in 0..8 {
                        ground(a.corner(k));
                    }
                }
            }
            for j in (i + 1)..n {
                let b = self.bodies[j];
                if self.motion[j] == Motion::Invalid || ((a.asleep || a.is_fixed()) && (b.asleep || b.is_fixed())) {
                    continue;
                }
                let before = self.contacts.len();
                if a.sphere || b.sphere {
                    sphere::pair(&a, &b, i, j, &mut self.contacts);
                } else {
                    box_box(&a, &b, i, j, &mut self.contacts);
                }
                if self.contacts.len() > before {
                    // Only a moving body wakes a sleeper it touches.
                    if a.asleep && self.motion[j] == Motion::Moving {
                        self.bodies[i].asleep = false;
                        self.bodies[i].still = 0.0;
                    }
                    if b.asleep && self.motion[i] == Motion::Moving {
                        self.bodies[j].asleep = false;
                        self.bodies[j].still = 0.0;
                    }
                }
            }
        }
    }

    /// One fixed step of `dt` seconds. Ignore an invalid time step or
    /// configuration. A non-finite ground height disables only the plane.
    /// Each invalid body sits out this step, consuming its one-step pull.
    pub fn step(&mut self, dt: f32, cfg: &Config) {
        if !dt.is_finite() || dt <= 0.0 || !cfg.is_valid() {
            return;
        }
        // Validate once per body, before any pair can wake a neighbour.
        // Judge motion before adding gravity. A resting body gains gravity's
        // speed every step until its contacts take it back.
        let fast = cfg.sleep_speed * cfg.sleep_speed;
        self.motion.clear();
        for b in &mut self.bodies {
            let mut motion = Motion::Still;
            if !b.is_valid() {
                motion = Motion::Invalid;
            } else if !b.is_fixed() && !b.asleep {
                if len2(b.vel) + len2(b.ang) > fast {
                    motion = Motion::Moving;
                }
                let vel = add(b.vel, mul(add(cfg.gravity, b.accel), dt));
                if finite(vel) {
                    b.vel = vel;
                } else {
                    motion = Motion::Invalid;
                }
            }
            if !b.is_fixed() || motion == Motion::Invalid {
                b.accel = [0.0; 3];
            }
            self.motion.push(motion);
        }
        self.collect();
        let mut contacts = core::mem::take(&mut self.contacts);
        // Measure a sphere's impact before any constraint has changed the
        // incoming speed. Recomputing it each pass would undo the bounce.
        for c in &mut contacts {
            if self.bodies[c.a].sphere || self.bodies.get(c.b).is_some_and(|b| b.sphere) {
                let vn = dot(self.rel(c.a, c.b, c.p), c.n);
                c.rebound = Some(if vn < -1.0 { -cfg.restitution * vn } else { 0.0 });
            }
        }
        for _ in 0..cfg.iterations.max(1) {
            for c in &mut contacts {
                self.solve(c, dt, cfg);
            }
        }
        self.contacts = contacts;
        let keep = (1.0 - cfg.damping * dt).max(0.0);
        for (b, motion) in self.bodies.iter_mut().zip(&self.motion) {
            if *motion == Motion::Invalid || b.is_fixed() || b.asleep {
                continue;
            }
            b.vel = mul(b.vel, keep);
            b.ang = mul(b.ang, keep);
            b.pos = add(b.pos, mul(b.vel, dt));
            let [x, y, z, w] = b.rot;
            let [ax, ay, az] = mul(b.ang, 0.5 * dt);
            let q = [x + ax * w + ay * z - az * y, y + ay * w + az * x - ax * z, z + az * w + ax * y - ay * x, w - ax * x - ay * y - az * z];
            let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt().max(1e-9);
            b.rot = [q[0] / l, q[1] / l, q[2] / l, q[3] / l];
            b.axes = axes_of(b.rot);
            if len2(b.vel) + len2(b.ang) < cfg.sleep_speed * cfg.sleep_speed {
                b.still += dt;
                if b.still >= cfg.sleep_time {
                    b.asleep = true;
                    b.vel = [0.0; 3];
                    b.ang = [0.0; 3];
                }
            } else {
                b.still = 0.0;
            }
        }
    }

    /// Body `i` as the solver sees it. A sleeper counts as fixed.
    fn seen(&self, i: usize) -> Option<Body> {
        (i != NONE).then(|| {
            let mut b = self.bodies[i];
            if b.asleep {
                b.inv_mass = 0.0;
                b.inv_inertia = [0.0; 3];
                b.vel = [0.0; 3];
                b.ang = [0.0; 3];
            }
            b
        })
    }

    /// The speed of body b against body a at `p` (the ground stands still).
    fn rel(&self, a: usize, b: usize, p: V3) -> V3 {
        let v = |i: usize| self.seen(i).map_or([0.0; 3], |x| x.velocity_at(p));
        sub(v(b), v(a))
    }

    fn solve(&mut self, c: &mut Contact, dt: f32, cfg: &Config) {
        let (ia, ib, p, n) = (c.a, c.b, c.p, c.n);
        let Some(a) = self.seen(ia) else { return };
        let b = self.seen(ib);
        // How hard a unit push along `dir` at the contact changes the closing speed.
        let k_of = |dir: V3| {
            let part = |x: &Body| {
                let r = sub(p, x.pos);
                x.inv_mass + dot(cross(x.inv_inertia_mul(cross(r, dir)), r), dir)
            };
            part(&a) + b.as_ref().map_or(0.0, part)
        };
        // Along the normal: stop the approach, push out of the overlap.
        let k = k_of(n);
        if !k.is_finite() || k <= 0.0 {
            return;
        }
        let vn = dot(self.rel(ia, ib, p), n);
        let correction = BIAS / dt * (c.depth - SLOP).max(0.0);
        let bias = match c.rebound {
            // Penetration correction should not amplify the rebound.
            Some(speed) => correction.max(speed),
            // Preserve the existing box contact response.
            None => correction + if vn < -1.0 { -cfg.restitution * vn } else { 0.0 },
        };
        let old = c.jn;
        let next = old + (-vn + bias) / k;
        if !next.is_finite() {
            return;
        }
        c.jn = next.max(0.0);
        self.apply(ia, ib, p, mul(n, c.jn - old));
        // Friction on two tangents, limited by the normal push.
        let t1 = norm(cross(n, [1.0, 0.0, 0.0])).or_else(|| norm(cross(n, [0.0, 0.0, 1.0]))).unwrap_or([0.0, 0.0, 1.0]);
        let t2 = cross(n, t1);
        for (i, t) in [t1, t2].into_iter().enumerate() {
            let k = k_of(t);
            if !k.is_finite() || k <= 0.0 {
                continue;
            }
            let vt = dot(self.rel(ia, ib, p), t);
            let max = cfg.friction * c.jn;
            let old = c.jt[i];
            let next = old - vt / k;
            if !next.is_finite() {
                continue;
            }
            c.jt[i] = next.clamp(-max, max);
            self.apply(ia, ib, p, mul(t, c.jt[i] - old));
        }
    }

    /// `j` on body b, `-j` on body a, at the contact point. Sleepers take none.
    fn apply(&mut self, a: usize, b: usize, p: V3, j: V3) {
        for (i, j) in [(a, mul(j, -1.0)), (b, j)] {
            if let Some(x) = self.bodies.get_mut(i).filter(|x| !x.asleep && !x.is_fixed()) {
                x.impulse(p, j);
            }
        }
    }
}

/// Contacts between two boxes (separating axes, then the corners of each box
/// inside the other; none inside: one point between the nearest corners).
fn box_box(a: &Body, b: &Body, ia: usize, ib: usize, out: &mut Vec<Contact>) {
    let d = sub(b.pos, a.pos);
    let reach = len2(a.half).sqrt() + len2(b.half).sqrt();
    if len2(d) > reach * reach {
        return;
    }
    let mut best = f32::MAX;
    let mut n = [0.0, 1.0, 0.0];
    let mut test = |axis: V3, edge: bool| -> bool {
        let Some(l) = norm(axis) else { return true };
        let pen = a.reach(l) + b.reach(l) - dot(d, l).abs();
        if pen < 0.0 {
            return false;
        }
        // A face axis is kept unless an edge axis is clearly shallower.
        let p = if edge { pen * 1.05 + 0.002 } else { pen };
        if p < best {
            best = p;
            n = if dot(d, l) < 0.0 { mul(l, -1.0) } else { l };
        }
        true
    };
    for i in 0..3 {
        if !test(a.axes[i], false) || !test(b.axes[i], false) {
            return;
        }
    }
    for axis_a in a.axes {
        for axis_b in b.axes {
            if !test(cross(axis_a, axis_b), true) {
                return;
            }
        }
    }
    let (ra, rb) = (a.reach(n), b.reach(n));
    let inside = |x: &Body, p: V3| {
        let l = x.to_local(p);
        (0..3).all(|k| l[k].abs() <= x.half[k] + 0.01)
    };
    let before = out.len();
    let mut push = |p: V3, depth: f32| {
        if depth > -SLOP {
            out.push(Contact::new(ia, ib, p, n, depth));
        }
    };
    for k in 0..8 {
        let p = b.corner(k);
        if inside(a, p) {
            push(p, ra - dot(sub(p, a.pos), n));
        }
        let p = a.corner(k);
        if inside(b, p) {
            push(p, rb + dot(sub(p, b.pos), n));
        }
    }
    if out.len() == before {
        // Edge on edge, or crossed boxes: the corners that reach furthest towards each other.
        let far = |x: &Body, dir: V3| {
            let mut best = (f32::MIN, x.pos);
            for k in 0..8 {
                let p = x.corner(k);
                let s = dot(p, dir);
                if s > best.0 {
                    best = (s, p);
                }
            }
            best.1
        };
        let p = mul(add(far(a, n), far(b, mul(n, -1.0))), 0.5);
        out.push(Contact::new(ia, ib, p, n, ra + rb - dot(d, n)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn world() -> Bodies {
        let mut w = Bodies::new();
        w.ground = Some(0.0);
        w
    }

    fn run(w: &mut Bodies, seconds: f32) {
        let cfg = Config::default();
        for _ in 0..(seconds * 60.0) as u32 {
            w.step(DT, &cfg);
        }
    }

    #[test]
    fn a_box_falls_and_rests_on_the_ground() {
        let mut w = world();
        let i = w.add(Body::dynamic([0.0, 3.0, 0.0], [0.5, 0.5, 0.5], 10.0));
        run(&mut w, 4.0);
        let b = w.bodies[i];
        assert!((b.pos[1] - 0.5).abs() < 0.03, "rests on the ground: {:?}", b.pos);
        assert!(b.up()[1] > 0.99, "upright: {:?}", b.up());
        assert!(b.asleep, "lies still");
    }

    #[test]
    fn a_stack_of_three_stays_standing() {
        let mut w = world();
        let ids: Vec<usize> = (0..3).map(|k| w.add(Body::dynamic([0.0, 0.5 + k as f32 * 1.0, 0.0], [0.5, 0.5, 0.5], 10.0))).collect();
        run(&mut w, 5.0);
        for (k, i) in ids.iter().enumerate() {
            let b = w.bodies[*i];
            assert!((b.pos[1] - (0.5 + k as f32)).abs() < 0.06, "box {k} at {:?}", b.pos);
            assert!(b.pos[0].abs() < 0.05 && b.pos[2].abs() < 0.05, "box {k} drifted: {:?}", b.pos);
            assert!(b.up()[1] > 0.98, "box {k} tilted: {:?}", b.up());
        }
    }

    #[test]
    fn a_stack_whose_boxes_settle_at_different_times_still_comes_to_rest() {
        let mut w = world();
        let low = w.add(Body::dynamic([0.0, 0.5, 0.0], [0.5; 3], 10.0));
        // Dropped from 5 cm: it lies still later than the box under it.
        let top = w.add(Body::dynamic([0.0, 1.55, 0.0], [0.5; 3], 10.0));
        let cfg = Config::default();
        let mut log = Vec::new();
        let mut last = (false, false);
        for step in 0..600 {
            w.step(DT, &cfg);
            let now = (w.bodies[low].asleep, w.bodies[top].asleep);
            if now != last {
                log.push((step, now));
                last = now;
            }
        }
        assert_eq!(last, (true, true), "both lie still in the end, but they slept and woke (step, (low, top)): {log:?}");
        assert!(log.len() <= 2, "a box at rest never wakes the one it rests on: {log:?}");
        // A box that does move still wakes them: one dropped onto the stack.
        w.add(Body::dynamic([0.2, 4.0, 0.0], [0.3; 3], 5.0));
        let mut woke = false;
        for _ in 0..120 {
            w.step(DT, &cfg);
            woke |= !w.bodies[top].asleep;
        }
        assert!(woke, "what lands on a sleeper wakes it");
    }

    #[test]
    fn a_pull_of_the_games_own_holds_a_box_still_and_is_used_once() {
        // No ground: only the pull holds them. Two boxes touching side by
        // side, as floating boxes do; one is asleep already.
        let mut w = Bodies::new();
        let a = w.add(Body::dynamic([0.0, 5.0, 0.0], [0.5; 3], 10.0));
        let b = w.add(Body::dynamic([0.999, 5.0, 0.0], [0.5; 3], 10.0));
        w.bodies[b].asleep = true;
        let cfg = Config::default();
        for step in 0..60 {
            w.bodies[a].accel = [0.0, 9.81, 0.0];
            w.step(DT, &cfg);
            assert!(w.bodies[b].asleep, "step {step}: a box held still wakes nothing");
        }
        assert!(w.bodies[a].asleep && (w.bodies[a].pos[1] - 5.0).abs() < 1e-4, "held where it was, at rest: {:?}", w.bodies[a]);
        // Pushed awake with no pull given: it falls (the pull was for one step each time).
        w.apply_impulse(a, [0.0, 5.0, 0.0], [0.0, 0.0, 0.0]);
        w.step(DT, &cfg);
        assert!(w.bodies[a].vel[1] < -0.15 && w.bodies[a].accel == [0.0; 3], "{:?}", w.bodies[a]);
    }

    #[test]
    fn a_pushed_tall_box_tips_over() {
        let mut w = world();
        let i = w.add(Body::dynamic([0.0, 1.0, 0.0], [0.3, 1.0, 0.3], 20.0));
        run(&mut w, 1.0);
        assert!(w.bodies[i].up()[1] > 0.99);
        // A shove near the top.
        w.apply_impulse(i, [0.0, 1.9, 0.0], [40.0, 0.0, 0.0]);
        run(&mut w, 4.0);
        let b = w.bodies[i];
        assert!(b.up()[1].abs() < 0.3, "it lies on its side: up {:?}", b.up());
        assert!(b.pos[1] < 0.45 && b.pos[1] > 0.2, "resting on the ground: {:?}", b.pos);
    }

    #[test]
    fn a_fixed_box_holds_what_lands_on_it() {
        let mut w = world();
        w.add(Body::fixed([0.0, 0.5, 0.0], [2.0, 0.5, 2.0]));
        let i = w.add(Body::dynamic([0.3, 3.0, 0.2], [0.4, 0.4, 0.4], 5.0));
        run(&mut w, 4.0);
        let b = w.bodies[i];
        assert!((b.pos[1] - 1.4).abs() < 0.04, "on the block's top: {:?}", b.pos);
    }

    #[test]
    fn a_mover_pushes_a_box_and_stands_on_one() {
        let mut w = world();
        let i = w.add(Body::dynamic([1.0, 0.5, 0.0], [0.5, 0.5, 0.5], 10.0));
        run(&mut w, 1.0);
        // Walking into its side at 3 m/s: pushed back out, the box gets moving.
        let p = w.push_sphere([0.3, 0.5, 0.0], 0.4, [3.0, 0.0, 0.0], 70.0);
        assert_eq!(p.hits, 1);
        assert!(p.correction[0] < -0.1 && p.on_top.is_none(), "{p:?}");
        assert!(w.bodies[i].vel[0] > 0.5, "the box moves away: {:?}", w.bodies[i].vel);
        // Standing on its top.
        let top = w.bodies[i].pos;
        let p = w.push_sphere([top[0], top[1] + 0.5 + 0.35, top[2]], 0.4, [0.0, -1.0, 0.0], 70.0);
        assert_eq!(p.on_top, Some(i));
        assert!(p.correction[1] > 0.0);
        assert!(p.normal[1] > 0.99 && p.impulse[1] < 0.0, "it presses the box down: {p:?}");
    }

    #[test]
    fn a_bouncing_mover_comes_back_off_a_box_at_its_bounce_and_the_box_takes_the_push() {
        // A 1 kg sphere at 5 m/s into the middle of a 10 kg box's side: no
        // turn (the push is through its centre), so the two masses alone
        // share it.
        let hit = |bounce: f32| {
            let mut w = world();
            let i = w.add(Body::dynamic([1.0, 0.5, 0.0], [0.5, 0.5, 0.5], 10.0));
            let p = w.bounce_sphere([0.3, 0.5, 0.0], 0.4, [5.0, 0.0, 0.0], 1.0, bounce);
            (p, w.bodies[i].vel[0])
        };
        let (dead, box_dead) = hit(0.0);
        let (live, box_live) = hit(0.5);
        let mover = |p: &Push| 5.0 - p.impulse[0];
        // No bounce: they leave at one speed (5 kg m/s over 11 kg), as push_sphere has it.
        assert!((mover(&dead) - box_dead).abs() < 1e-4 && (box_dead - 5.0 / 11.0).abs() < 1e-4, "{dead:?} {box_dead}");
        let mut w = world();
        w.add(Body::dynamic([1.0, 0.5, 0.0], [0.5, 0.5, 0.5], 10.0));
        assert_eq!(dead, w.push_sphere([0.3, 0.5, 0.0], 0.4, [5.0, 0.0, 0.0], 1.0), "bounce 0 is push_sphere, bit for bit");
        // Half a bounce: they part at half the speed they met at, the box
        // with 1.5 times the push, and momentum is kept.
        assert!((box_live - mover(&live) - 2.5).abs() < 1e-4, "{live:?} {box_live}");
        assert!((box_live - 1.5 * box_dead).abs() < 1e-4 && (mover(&live) + 10.0 * box_live - 5.0).abs() < 1e-3, "{live:?} {box_live}");
        // Past 1 it is held to 1.
        assert_eq!(hit(3.0), hit(1.0));
    }

    #[test]
    fn a_standing_mover_is_lifted_straight_up_on_a_ramp() {
        let mut w = world();
        // A ramp tilted 20 degrees about z (sin 10 = 0.17365, cos 10 = 0.98481).
        w.add(Body::fixed([0.0, 0.0, 0.0], [4.0, 0.5, 2.0]).rotated([0.0, 0.0, 0.173_648, 0.984_808]));
        let c = [0.0, 0.8, 0.0];
        let slide = w.push_sphere(c, 0.4, [0.0, -1.0, 0.0], 70.0);
        let stand = w.stand_sphere(c, 0.4, [0.0, -1.0, 0.0], 70.0);
        assert!(slide.on_top.is_some() && stand.on_top.is_some());
        assert!(slide.correction[0].abs() > 0.01, "along the surface: sideways too: {slide:?}");
        assert!(stand.correction[0] == 0.0 && stand.correction[2] == 0.0 && stand.correction[1] > slide.correction[1], "{stand:?}");
        assert!(stand.normal[1] > 0.9 && stand.normal[1] < 0.95, "the ramp's own normal: {stand:?}");
    }

    #[test]
    fn the_same_run_gives_the_same_bits() {
        let once = || {
            let mut w = world();
            for k in 0..4 {
                w.add(Body::dynamic([k as f32 * 0.3, 0.5 + k as f32 * 1.1, 0.1 * k as f32], [0.5, 0.5, 0.5], 8.0));
            }
            w.apply_impulse(0, [0.0, 0.9, 0.0], [30.0, 0.0, 12.0]);
            run(&mut w, 3.0);
            w.bodies.iter().flat_map(|b| b.pos.iter().chain(b.rot.iter()).map(|x| x.to_bits()).collect::<Vec<_>>()).collect::<Vec<u32>>()
        };
        assert_eq!(once(), once());
    }
}
