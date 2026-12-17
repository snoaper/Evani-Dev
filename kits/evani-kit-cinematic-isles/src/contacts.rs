//! Physical contacts for the walker, suspension and camera. Placed objects
//! live in a world-space broad phase. The road is only one possible surface.
use super::{BEND, HILL, Layout, MILL, OBSTACLES, P, Player, ROAD, YARD, blocked, floor};
use evani_kit_kart_racer::touring::{Contact, Ground, Surface};
use std::collections::BTreeMap;

pub type HeightQuery = Box<dyn Fn(f32, f32) -> Option<Contact> + Send + Sync>;

#[derive(Clone, Copy, Debug)]
enum Shape {
    Segment {
        a: [f32; 2],
        b: [f32; 2],
        r: f32,
    },
    Rect {
        x: f32,
        z: f32,
        yaw: f32,
        half: [f32; 2],
    },
}
#[derive(Default)]
pub struct Contacts {
    cells: BTreeMap<(i32, i32), Vec<Shape>>,
}
fn pick(t: f32) -> i32 {
    (t / 6.).floor() as i32
}
impl Contacts {
    // Enlarge each registration by a car's corner radius. Queries only
    // need the bin the centre is in and never drop out at the old perimeter.
    fn insert(&mut self, shape: Shape, x: f32, z: f32, sx: f32, sz: f32) {
        let pad = 2.65;
        for i in pick(x - sx - pad)..=pick(x + sx + pad) {
            for j in pick(z - sz - pad)..=pick(z + sz + pad) {
                self.cells.entry((i, j)).or_default().push(shape);
            }
        }
    }
    pub fn segment(&mut self, [x, z, u, v]: [f32; 4], radius: f32) {
        self.insert(
            Shape::Segment {
                a: [x, z],
                b: [u, v],
                r: radius,
            },
            (x + u) * 0.5,
            (z + v) * 0.5,
            (x - u).abs() * 0.5 + radius,
            (z - v).abs() * 0.5 + radius,
        )
    }
    pub fn post(&mut self, x: f32, z: f32, r: f32) {
        self.segment([x, z, x, z], r)
    }
    pub fn building(&mut self, x: f32, z: f32, yaw: f32, half: [f32; 2]) {
        let reach = half[0].hypot(half[1]);
        self.insert(Shape::Rect { x, z, yaw, half }, x, z, reach, reach)
    }
    pub fn clear(&self, x: f32, z: f32, yaw: f32, [w, l]: [f32; 2]) -> bool {
        let Some(solids) = self.cells.get(&(pick(x), pick(z))) else {
            return true;
        };
        let (s, c) = yaw.sin_cos();
        let local = |[u, v]: [f32; 2]| [c * (u - x) - s * (v - z), s * (u - x) + c * (v - z)];
        for obj in solids {
            match *obj {
                Shape::Segment { a, b, r } => {
                    let [ax, az] = local(a);
                    let [bx, bz] = local(b);
                    let (u, v) = (w + r, l + r);
                    if ax.min(bx) > u || ax.max(bx) < -u || az.min(bz) > v || az.max(bz) < -v {
                        continue;
                    }
                    // Include the normal to the segment itself (SAT). A
                    // small separation bias includes the thickness of a rail.
                    let (dx, dz) = (bx - ax, bz - az);
                    if (ax * dz - az * dx).abs() <= u * dz.abs() + v * dx.abs() + 1e-5 {
                        return false;
                    }
                }
                Shape::Rect {
                    x: ox,
                    z: oz,
                    yaw: a,
                    half: [hw, hl],
                } => {
                    let [u, v] = local([ox, oz]);
                    let (sin, cos) = (a - yaw).sin_cos();
                    if u.abs() < w + hw * cos.abs() + hl * sin.abs()
                        && v.abs() < l + hw * sin.abs() + hl * cos.abs()
                        && (u * cos - v * sin).abs() < hw + w * cos.abs() + l * sin.abs()
                        && (u * sin + v * cos).abs() < hl + w * sin.abs() + l * cos.abs()
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
}
impl Layout {
    /// Resolve registrations once after a procedural district is assembled.
    pub fn survey(&mut self) {
        let mut contacts = Contacts::default();
        for &[x, z, u, v] in &self.barriers {
            contacts.segment([BEND[0] + x, BEND[2] + z, BEND[0] + u, BEND[2] + v], 0.067);
        }
        if let Some(country) = &self.country {
            for &[x, d, r] in &country.groves {
                contacts.post(x, -d, (r - 0.16).max(0.055));
            }
            for h in &country.houses {
                contacts.building(
                    h.centre[0],
                    h.centre[2],
                    h.yaw,
                    [h.size[0] * 0.5, h.size[2] * 0.5],
                )
            }
            use evani_world_engram::uplands::{BELL, BRIDGE};
            contacts.building(BELL[0], -BELL[1], 0., [1.08, 1.08]);
            for sign in [-1., 1.] {
                let z = -BRIDGE + sign * 0.79;
                contacts.segment([1.85, z, 14.15, z], 0.075);
            }
        }
        for [x, z, u, v] in OBSTACLES {
            contacts.building(
                YARD[0] + (x + u) * 0.5,
                YARD[2] + (z + v) * 0.5,
                0.,
                [(u - x) * 0.5, (v - z) * 0.5],
            );
        }
        contacts.post(-5.25, -7.65, 0.87);
        for [x, z, r] in [
            [1.81, -2.94, 0.83],
            [2.31, -2.92, 0.53],
            [1.52, -2.56, 0.48],
        ] {
            contacts.post(x, z, r);
        }
        for pair in [
            [-3.15, -2.5],
            [-2.24, -3.74],
            [-1.58, -5.16],
            [-1.08, -6.62],
        ]
        .windows(2)
        {
            contacts.segment([pair[0][0], pair[0][1], pair[1][0], pair[1][1]], 0.31)
        }
        self.solids = contacts;
    }
    pub fn north(x: f32, z: f32) -> bool {
        z <= -12. && x <= 35.96 || z <= -150. && x <= 112.
    }
    pub fn is_open(&self) -> bool {
        #[cfg(feature = "expanse")]
        {
            self.range.is_some()
        }
        #[cfg(not(feature = "expanse"))]
        {
            false
        }
    }
    fn in_core(&self) -> bool {
        #[cfg(feature = "expanse")]
        if let Some(state) = &self.range {
            return state.offset == [0; 2];
        }
        true
    }
    pub fn obstacle_free(&self, x: f32, z: f32, yaw: f32, half: [f32; 2]) -> bool {
        #[cfg(feature = "expanse")]
        if let Some(world) = &self.range {
            if !world.obstacles.clear(x, z, yaw, half) {
                return false;
            }
            let [x, z] = world.absolute(x, z);
            if super::range::district_distance(x, z) < -0.5 {
                return true;
            }
        }
        self.solids.clear(x, z, yaw, half)
    }
    pub fn ground(&self, x: f32, z: f32) -> Option<Contact> {
        #[cfg(feature = "expanse")]
        if let Some(state) = &self.range {
            let [wx, wz] = state.absolute(x, z);
            let edge = super::range::district_distance(wx, wz);
            if edge <= 0. {
                return Some(state.surface(wx, wz));
            }
            if x >= 160. && z.abs() <= 3.5 {
                return Some(Contact {
                    y: 5.,
                    surface: Surface::Asphalt,
                });
            }
            if edge < 32. {
                let base = self.home_ground(x, z);
                let mut g = state.surface(wx, wz);
                if let Some(b) = base {
                    let t = super::ease(1. - edge / 32.);
                    g.y = b.y + (g.y - b.y) * t;
                }
                if x >= 155. {
                    let shoulder = super::ease((x - 155.) / 4.) * super::ease((11. - z.abs()) / 5.);
                    g.y += (g.y.min(4.965) - g.y) * shoulder;
                }
                if g.surface == Surface::Asphalt && x < 160. && edge > 2. {
                    g.surface = Surface::Gravel;
                }
                return Some(g);
            }
        }
        self.home_ground(x, z)
    }
    fn home_ground(&self, x: f32, z: f32) -> Option<Contact> {
        let patch = self.district.as_ref().and_then(|sample| sample(x, z));
        let hill = if (x <= 36. && z <= 16. && (x >= -48. || z <= -38.)) || z <= -90. {
            self.country.as_ref().and_then(|c| {
                c.road_y(x, -z).map(|height| {
                    let spur =
                        (0. ..=36.).contains(&x) && (z + 4. + 0.16 * (x * 0.5).sin()).abs() < 0.985;
                    Contact {
                        y: HILL[1] + height,
                        surface: if spur || c.road_distance(x, -z) < 1.07 {
                            Surface::Gravel
                        } else {
                            Surface::Grass
                        },
                    }
                })
            })
        } else {
            None
        };
        let bank = self.road_surface.as_ref().and_then(|sample| sample(x, z));
        // A lower mesh can continue behind a whole village or under a
        // shoreline. Neither player nor suspension can travel inside it.
        if let Some(top) = [patch, hill, bank]
            .into_iter()
            .flatten()
            .max_by(|a, b| a.y.total_cmp(&b.y))
        {
            if self.submerged.is_some_and(|water| water(x, top.y, z)) {
                return None;
            }
            return Some(top);
        }
        if z <= -12. && x <= 36. || z <= -90. {
            return None;
        }
        let y = floor(x, z)?;
        let surface = if (YARD[0] - x).abs() < 22. && (41. ..83.).contains(&z) {
            Surface::Stone
        } else if (52. ..140.).contains(&x) && (-59. ..33.).contains(&z) && {
            let local = self.track.locate([x, y, z], 0);
            let centre = self.track.samples[local.idx].pos;
            (centre[0] - x).hypot(centre[2] - z) <= ROAD + 0.01
        } {
            Surface::Asphalt
        } else {
            Surface::Grass
        };
        Some(Contact { y, surface })
    }
    pub fn floor(&self, x: f32, z: f32) -> Option<f32> {
        self.ground(x, z).map(|s| s.y)
    }
    /// A handoff is possible only across continuous, supported ground. Check
    /// from the real vehicle centre, even when the pedestrian's pose is stale.
    pub fn clear_entry(&self, car: P, to: P) -> bool {
        if (to[1] - car[1]).abs() > 1.28 || (car[0] - to[0]).hypot(car[2] - to[2]) > 3.65 {
            return false;
        }
        let mut last = car[1];
        for i in 1..=28 {
            let t = i as f32 / 28.;
            let (x, z) = (car[0] + (to[0] - car[0]) * t, car[2] + (to[2] - car[2]) * t);
            let Some(y) = self.floor(x, z) else {
                return false;
            };
            if (y - last).abs() > 0.235
                || !self.obstacle_free(x, z, 0., [0.167; 2])
                || (self.in_core() && blocked(x, z))
            {
                return false;
            }
            last = y;
        }
        (last - to[1]).abs() < 0.20
    }

    pub fn permits(&self, p: &Player, x: f32, z: f32) -> bool {
        if self.in_core()
            && x.abs() < 9.52
            && (z - MILL[2]).abs() > 1.19
            && (42. ..81.).contains(&z)
        {
            let d = z - MILL[2];
            if d < 1.55 || (d < 2.8 && x.abs() < 8.18) || (d < 13.55 && x.abs() < 7.35) {
                return false;
            }
        }
        if self.in_core() && blocked(x, z) || !self.obstacle_free(x, z, 0., [0.167; 2]) {
            return false;
        }
        if let Some(h) = self.floor(x, z) {
            if p.grounded
                && (p.pos[1] - h).abs() > 0.51
                && (p.pos[0] - x).hypot(p.pos[2] - z) < 0.28
            {
                return false;
            }
        } else if (z - MILL[2]).abs() > 1.19 || x.abs() > 1.4 {
            return false;
        }
        let (s, c) = p.car.yaw.sin_cos();
        let (dx, dz) = (x - p.car.pos[0], z - p.car.pos[2]);
        !((dx * c - dz * s).abs() < 1.13 && (dx * s + dz * c).abs() < 2.19)
    }
}
impl Ground for Layout {
    fn contact(&self, x: f32, z: f32) -> Option<Contact> {
        self.ground(x, z)
    }
    fn clear(&self, centre: P, yaw: f32, half: [f32; 2]) -> bool {
        let [x, _, z] = centre;
        self.obstacle_free(x, z, yaw, half) && (!self.in_core() || !blocked(x, z))
    }
}

/// A camera can pass below a tree but must retract before it enters the
/// crown. Index the occupied columns of distributed leaf and limb geometry
/// apart from the solid trunk contacts that stop a walker or a car.
#[derive(Default)]
pub struct Canopy {
    columns: BTreeMap<(i32, i32), [f32; 2]>,
}
impl Canopy {
    fn key(x: f32, z: f32) -> (i32, i32) {
        ((x * 2.).floor() as i32, (z * 2.).floor() as i32)
    }
    pub fn leaf(&mut self, [x, y, z]: P) {
        let e = self.columns.entry(Self::key(x, z)).or_insert([y, y]);
        e[0] = e[0].min(y);
        e[1] = e[1].max(y);
    }
    pub fn clear(&self, x: f32, y: f32, z: f32) -> bool {
        let (u, v) = Self::key(x, z);
        for i in u - 1..=u + 1 {
            for j in v - 1..=v + 1 {
                if let Some([bottom, top]) = self.columns.get(&(i, j))
                    && y > *bottom - 0.31
                    && y < *top + 0.28
                {
                    return false;
                }
            }
        }
        true
    }
}
