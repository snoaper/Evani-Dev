//! One contact on a sphere, shared by dynamic bodies and mover queries.

use super::{Body, Contact, V3, add, len2, mul, sub};

impl Body {
    /// A uniform solid sphere. Supply its centre and positive radius in
    /// metres and mass in kg (at least 0.001). The orientation is available
    /// for drawing the spin and has no effect on the contact geometry.
    ///
    /// ```
    /// use evani_physics::bodies::{Bodies, Body, Config};
    ///
    /// let mut world = Bodies::new();
    /// world.ground = Some(0.0);
    /// let id = world.add(Body::sphere([0.0, 0.4, 0.0], 0.4, 2.0));
    /// world.apply_impulse(id, [0.0, 0.4, 0.0], [2.0, 0.0, 0.0]);
    /// world.step(1.0 / 60.0, &Config::default());
    /// assert!(world.bodies[id].ang[2] < 0.0); // friction starts the roll
    /// ```
    pub fn sphere(pos: V3, radius: f32, mass: f32) -> Self {
        let mut body = Self::dynamic(pos, [radius; 3], mass);
        body.sphere = true;
        // I = 2 m r² / 5 about every axis.
        body.inv_inertia = [2.5 * body.inv_mass / (radius * radius); 3];
        body
    }

    /// A sphere that never moves, with a positive radius in metres.
    pub fn fixed_sphere(pos: V3, radius: f32) -> Self {
        Self {
            sphere: true,
            ..Self::fixed(pos, [radius; 3])
        }
    }

    /// Radius in metres for either kind of sphere, or `None` for a box.
    pub fn radius(&self) -> Option<f32> {
        self.sphere.then_some(self.half[0])
    }

    /// Surface point on this body, outward normal and penetration. Keep
    /// exact touches for the solver. A mover only counts actual overlaps.
    pub(super) fn sphere_hit(&self, centre: V3, radius: f32) -> Option<Hit> {
        if let Some(r) = self.radius() {
            let d = sub(centre, self.pos);
            let dist = len2(d).sqrt();
            let depth = (r + radius) - dist;
            if depth < 0.0 {
                return None;
            }
            // Coincident centres have no preferred axis. Use a stable
            // world axis independent of either body's visual rotation.
            let n = if dist > 0.0 {
                mul(d, 1.0 / dist)
            } else {
                [1.0, 0.0, 0.0]
            };
            return Some(Hit {
                p: add(self.pos, mul(n, r)),
                n,
                depth,
            });
        }

        let l = self.to_local(centre);
        let q = [
            l[0].clamp(-self.half[0], self.half[0]),
            l[1].clamp(-self.half[1], self.half[1]),
            l[2].clamp(-self.half[2], self.half[2]),
        ];
        let d = sub(l, q);
        let (local, depth) = if len2(d) > 1e-10 {
            let dist = len2(d).sqrt();
            if dist > radius {
                return None;
            }
            (mul(d, 1.0 / dist), radius - dist)
        } else {
            // The centre is inside the box. Leave through the nearest face.
            let mut k = 0;
            let mut best = f32::MAX;
            for (a, (half, at)) in self.half.iter().zip(l).enumerate() {
                let gap = half - at.abs();
                if gap < best {
                    best = gap;
                    k = a;
                }
            }
            let mut n = [0.0; 3];
            n[k] = if l[k] < 0.0 { -1.0 } else { 1.0 };
            (n, best + radius)
        };
        let n = add(
            mul(self.axes[0], local[0]),
            add(mul(self.axes[1], local[1]), mul(self.axes[2], local[2])),
        );
        Some(Hit {
            p: self.to_world(q),
            n,
            depth,
        })
    }
}

pub(super) struct Hit {
    pub p: V3,
    pub n: V3,
    pub depth: f32,
}

/// At least one sphere. Visit pairs in index order and keep the solver's
/// normal pointing from A to B even when the sphere was added first.
pub(super) fn pair(a: &Body, b: &Body, ia: usize, ib: usize, out: &mut Vec<Contact>) {
    let (target, ball) = if b.sphere { (a, b) } else { (b, a) };
    let radius = ball.half[0];
    if let Some(hit) = target.sphere_hit(ball.pos, radius) {
        // Preserve the full rolling radius on a ramp, even under the small
        // allowed penetration. Two balls share the overlap symmetrically.
        let arm = if target.sphere {
            radius - 0.5 * hit.depth
        } else {
            radius
        };
        let p = sub(ball.pos, mul(hit.n, arm));
        let n = if b.sphere { hit.n } else { mul(hit.n, -1.0) };
        out.push(Contact::new(ia, ib, p, n, hit.depth));
    }
}
