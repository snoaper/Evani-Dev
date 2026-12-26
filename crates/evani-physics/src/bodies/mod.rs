//! Rigid boxes (`evani-physics` feature `bodies`, off unless a game turns it
//! on): a small deterministic solver for boxes that fall, rest, stack, get
//! pushed and tip over. It is what the mechanics' grey boxes use
//! (docs/MECHANICS.md); it is not a general physics engine.
//!
//! * [`Body`]: an oriented box with a mass ([`Body::dynamic`]) or without one
//!   ([`Body::fixed`]: a wall, a ramp, a block that never moves).
//! * [`Bodies`]: the world. [`Bodies::step`] moves every box one fixed step:
//!   gravity (and a pull of the game's own, [`Body::accel`]: water's lift,
//!   wind), contacts with the ground plane and with each other, friction,
//!   and sleep for boxes that lie still. A sleeping box is woken by a push
//!   and by a moving box that touches it, never by one that rests on it.
//! * A game's own mover (a character, a car) is not a body. It asks
//!   [`Bodies::push_sphere`] with a sphere of its shape each step: the answer
//!   says how far to move out of the boxes and whether it stands on one, and
//!   the boxes it ran into get the push. [`Bodies::stand_sphere`] is the same
//!   for feet and wheels: on a walkable surface it is lifted straight up;
//!   [`Bodies::bounce_sphere`] for a ball, which comes back off a free box
//!   with a bounce of its own.
//!
//! Deterministic: no clock, no randomness, no hashing; bodies and contacts
//! are visited in index order. Only `+ - * /`, `sqrt` and comparisons.

/// A vector `[x, y, z]`.
pub type V3 = [f32; 3];
/// A unit quaternion `[x, y, z, w]`.
pub type Quat = [f32; 4];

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

/// One box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// Centre (m).
    pub pos: V3,
    pub rot: Quat,
    /// Linear velocity (m/s).
    pub vel: V3,
    /// Angular velocity (rad/s, world axes).
    pub ang: V3,
    /// Half sizes along the box's own axes (m).
    pub half: V3,
    /// A number the game chooses (which box this is).
    pub tag: u32,
    /// Lying still: skipped until something touches or pushes it.
    pub asleep: bool,
    /// A pull of the game's own on this box for the next step (m/s2), on top
    /// of gravity: the lift of water, wind, a thruster. The step uses it once
    /// and clears it. Give a steady pull this way and not by adding to `vel`:
    /// a box held still by a pull and a contact is at rest, and only a box
    /// that moves wakes the sleeper it touches.
    pub accel: V3,
    inv_mass: f32,
    inv_inertia: V3,
    axes: [V3; 3],
    still: f32,
}

impl Body {
    /// A box that moves: `mass` in kg (at least 0.001).
    pub fn dynamic(pos: V3, half: V3, mass: f32) -> Self {
        let m = mass.max(1e-3);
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

    /// The same box turned to `rot` (a unit quaternion).
    pub fn rotated(mut self, rot: Quat) -> Self {
        self.rot = rot;
        self.axes = axes_of(rot);
        self
    }

    /// The same box with the game's own number.
    pub fn tagged(mut self, tag: u32) -> Self {
        self.tag = tag;
        self
    }

    pub fn is_fixed(&self) -> bool {
        self.inv_mass == 0.0
    }

    /// The box's own up axis in the world. `up()[1]` is 1 standing upright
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
        let l = [dot(v, self.axes[0]) * self.inv_inertia[0], dot(v, self.axes[1]) * self.inv_inertia[1], dot(v, self.axes[2]) * self.inv_inertia[2]];
        add(mul(self.axes[0], l[0]), add(mul(self.axes[1], l[1]), mul(self.axes[2], l[2])))
    }

    fn velocity_at(&self, p: V3) -> V3 {
        add(self.vel, cross(self.ang, sub(p, self.pos)))
    }

    fn impulse(&mut self, p: V3, j: V3) {
        self.vel = add(self.vel, mul(j, self.inv_mass));
        self.ang = add(self.ang, self.inv_inertia_mul(cross(sub(p, self.pos), j)));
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
    /// A box slower than this (m/s and rad/s together) for [`Config::sleep_time`] goes to sleep.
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
    jn: f32,
    jt: [f32; 2],
}

/// What [`Bodies::push_sphere`] found.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Push {
    /// Add this to the sphere's centre to leave the boxes.
    pub correction: V3,
    /// It rests on top of a box (the box's index).
    pub on_top: Option<usize>,
    /// Boxes touched.
    pub hits: u32,
    /// The surface under it when [`Push::on_top`] is set (straight up on a flat top).
    pub normal: V3,
    /// The pushes given to the boxes, summed (kg m/s). The mover's own
    /// reaction is the opposite: take `impulse / mass` off its velocity.
    pub impulse: V3,
    /// The part of [`Push::correction`] that came from fixed boxes it ran
    /// into (not the ones it stands on): the way out of a wall. The mover
    /// stops moving against it.
    pub wall: V3,
}

/// The world of boxes.
#[derive(Debug, Clone, Default)]
pub struct Bodies {
    pub bodies: Vec<Body>,
    /// Height of the flat ground (none: no ground).
    pub ground: Option<f32>,
    contacts: Vec<Contact>,
    /// By box: it moved as this step began (see [`Bodies::step`]).
    moving: Vec<bool>,
}

impl Bodies {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a box; its index.
    pub fn add(&mut self, b: Body) -> usize {
        self.bodies.push(b);
        self.bodies.len() - 1
    }

    /// Push box `i` at world point `p` with impulse `j` (kg m/s); wakes it.
    pub fn apply_impulse(&mut self, i: usize, p: V3, j: V3) {
        if let Some(b) = self.bodies.get_mut(i).filter(|b| !b.is_fixed()) {
            b.asleep = false;
            b.still = 0.0;
            b.impulse(p, j);
        }
    }

    /// A game's mover as a sphere (centre `c`, radius `r`) moving at `vel`
    /// with `mass`: how to leave the boxes it overlaps, whether it rests on
    /// one, and the boxes it ran into are pushed.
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
    /// on each free box it closes on is `1 + bounce` times the one that
    /// would leave the two at one speed there, so the mover's reaction
    /// (`impulse / mass` off its velocity) throws it back off the box at
    /// `bounce` times the speed it came in at, and the box takes the matching
    /// push. `bounce` is held to 0 (none: [`Bodies::push_sphere`]) to 1.
    /// Fixed boxes are not pushed: the mover bounces off them itself, along
    /// [`Push::wall`] or the surface under it.
    pub fn bounce_sphere(&mut self, c: V3, r: f32, vel: V3, mass: f32, bounce: f32) -> Push {
        self.sphere(c, r, vel, mass, false, bounce.clamp(0.0, 1.0))
    }

    fn sphere(&mut self, c: V3, r: f32, vel: V3, mass: f32, stand: bool, bounce: f32) -> Push {
        let mut out = Push::default();
        let mut c = c;
        for i in 0..self.bodies.len() {
            let b = self.bodies[i];
            let l = b.to_local(c);
            let q = [l[0].clamp(-b.half[0], b.half[0]), l[1].clamp(-b.half[1], b.half[1]), l[2].clamp(-b.half[2], b.half[2])];
            let d = sub(l, q);
            let (n_local, depth) = if len2(d) > 1e-10 {
                let dist = len2(d).sqrt();
                if dist >= r {
                    continue;
                }
                (mul(d, 1.0 / dist), r - dist)
            } else {
                // The centre is inside the box: leave through the nearest face.
                let mut k = 0;
                let mut best = f32::MAX;
                for (a, (half, at)) in b.half.iter().zip(l).enumerate() {
                    let gap = half - at.abs();
                    if gap < best {
                        best = gap;
                        k = a;
                    }
                }
                let mut n = [0.0; 3];
                n[k] = if l[k] < 0.0 { -1.0 } else { 1.0 };
                (n, best + r)
            };
            let n = add(mul(b.axes[0], n_local[0]), add(mul(b.axes[1], n_local[1]), mul(b.axes[2], n_local[2])));
            let p = b.to_world(q);
            out.hits += 1;
            let support = n[1] > 0.7;
            let fix = if stand && support { [0.0, depth / n[1], 0.0] } else { mul(n, depth) };
            out.correction = add(out.correction, fix);
            c = add(c, fix);
            if support {
                out.on_top = Some(i);
                out.normal = n;
            } else if b.is_fixed() {
                out.wall = add(out.wall, fix);
            }
            if !b.is_fixed() {
                // How fast the mover closes on the box at the contact, and
                // the push that ends it: the two leave at one speed there
                // (the box's turning counts, so a push off its centre spins
                // it instead of throwing it).
                let closing = -dot(sub(vel, b.velocity_at(p)), n);
                if closing > 0.0 {
                    let arm = sub(p, b.pos);
                    let k = 1.0 / mass.max(1e-3) + b.inv_mass + dot(cross(b.inv_inertia_mul(cross(arm, n)), arm), n);
                    // With a bounce, that much again on top (0: none, the
                    // same bits as without).
                    let j = mul(n, -closing * (1.0 + bounce) / k);
                    self.apply_impulse(i, p, j);
                    out.impulse = add(out.impulse, j);
                }
            }
        }
        out
    }

    fn collect(&mut self) {
        self.contacts.clear();
        let n = self.bodies.len();
        for i in 0..n {
            let a = self.bodies[i];
            if let Some(g) = self.ground.filter(|_| !a.is_fixed() && !a.asleep) {
                for k in 0..8 {
                    let p = a.corner(k);
                    if p[1] < g + SLOP {
                        self.contacts.push(Contact { a: i, b: NONE, p, n: [0.0, -1.0, 0.0], depth: g - p[1], jn: 0.0, jt: [0.0; 2] });
                    }
                }
            }
            for j in (i + 1)..n {
                let b = self.bodies[j];
                if (a.is_fixed() && b.is_fixed()) || ((a.asleep || a.is_fixed()) && (b.asleep || b.is_fixed())) {
                    continue;
                }
                let before = self.contacts.len();
                box_box(&a, &b, i, j, &mut self.contacts);
                if self.contacts.len() > before {
                    // A moving box wakes the sleeper it touches; one that
                    // only rests on it, or leans on it, lets it sleep.
                    let moving = |k: usize| self.moving.get(k).copied().unwrap_or(false);
                    if a.asleep && moving(j) {
                        self.bodies[i].asleep = false;
                        self.bodies[i].still = 0.0;
                    }
                    if b.asleep && moving(i) {
                        self.bodies[j].asleep = false;
                        self.bodies[j].still = 0.0;
                    }
                }
            }
        }
    }

    /// One fixed step of `dt` seconds.
    pub fn step(&mut self, dt: f32, cfg: &Config) {
        if dt <= 0.0 {
            return;
        }
        // Which boxes move, judged before this step's pull is added: a box at
        // rest gains gravity's speed every step until the contacts take it
        // back, and that is not motion. A box moves when it is too fast to
        // fall asleep (the sleep rule's own measure), so whatever cannot
        // sleep keeps its neighbours awake, and whatever lies still lets them
        // sleep whichever of them dozes off first.
        let fast = cfg.sleep_speed * cfg.sleep_speed;
        self.moving.clear();
        self.moving.extend(self.bodies.iter().map(|b| !b.is_fixed() && !b.asleep && len2(b.vel) + len2(b.ang) > fast));
        for b in self.bodies.iter_mut().filter(|b| !b.is_fixed()) {
            if !b.asleep {
                b.vel = add(b.vel, mul(add(cfg.gravity, b.accel), dt));
            }
            b.accel = [0.0; 3];
        }
        self.collect();
        let mut contacts = core::mem::take(&mut self.contacts);
        for _ in 0..cfg.iterations.max(1) {
            for c in &mut contacts {
                self.solve(c, dt, cfg);
            }
        }
        self.contacts = contacts;
        let keep = (1.0 - cfg.damping * dt).max(0.0);
        for b in self.bodies.iter_mut().filter(|b| !b.is_fixed() && !b.asleep) {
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

    /// Body `i` as the solver sees it: a sleeping box counts as fixed.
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
        if k <= 0.0 {
            return;
        }
        let vn = dot(self.rel(ia, ib, p), n);
        let bias = BIAS / dt * (c.depth - SLOP).max(0.0) + if vn < -1.0 { -cfg.restitution * vn } else { 0.0 };
        let old = c.jn;
        c.jn = (old + (-vn + bias) / k).max(0.0);
        self.apply(ia, ib, p, mul(n, c.jn - old));
        // Friction on two tangents, limited by the normal push.
        let t1 = norm(cross(n, [1.0, 0.0, 0.0])).or_else(|| norm(cross(n, [0.0, 0.0, 1.0]))).unwrap_or([0.0, 0.0, 1.0]);
        let t2 = cross(n, t1);
        for (i, t) in [t1, t2].into_iter().enumerate() {
            let k = k_of(t);
            if k <= 0.0 {
                continue;
            }
            let vt = dot(self.rel(ia, ib, p), t);
            let max = cfg.friction * c.jn;
            let old = c.jt[i];
            c.jt[i] = (old - vt / k).clamp(-max, max);
            self.apply(ia, ib, p, mul(t, c.jt[i] - old));
        }
    }

    /// `j` on body b, `-j` on body a, at the contact point (a sleeping box takes none).
    fn apply(&mut self, a: usize, b: usize, p: V3, j: V3) {
        for (i, j) in [(a, mul(j, -1.0)), (b, j)] {
            if let Some(x) = self.bodies.get_mut(i).filter(|x| !x.asleep) {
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
            out.push(Contact { a: ia, b: ib, p, n, depth, jn: 0.0, jt: [0.0; 2] });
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
        out.push(Contact { a: ia, b: ib, p, n, depth: ra + rb - dot(d, n), jn: 0.0, jt: [0.0; 2] });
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
