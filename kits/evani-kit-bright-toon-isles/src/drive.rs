//! Free driving uses the finished walking surface, including streamed parcels.
use super::{Player, ScenerySolids, finished_floor, frontier::Region};
use evani_core::ecs::World;
use evani_kit_kart_racer::{
    kart::Controls,
    touring::{Chassis, Contact, Ground, Surface},
};
use evani_render::{
    MeshInstance,
    math::{quat_axis_angle, quat_mul},
};
use evani_world_engram::Definition;

pub(super) struct Land<'a> {
    pub world: &'a World,
    pub recipe: &'a Definition,
    pub region: &'a Region,
    pub obstacles: &'a ScenerySolids,
}
impl Land<'_> {
    fn blocked(&self, q: [f32; 3]) -> bool {
        match self.region.original(q) {
            Some(p) => self.obstacles.blocks(p),
            None => self.region.occupied(q, 0.22),
        }
    }
    // Never mount through a fence or place a dismount over a cliff.
    fn passage(&self, from: [f32; 3], x: f32, z: f32) -> Option<[f32; 3]> {
        let n = (((x - from[0]).hypot(z - from[2]) / 0.12).ceil() as usize).max(1);
        let mut q = from;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let (u, v) = (from[0] + (x - from[0]) * t, from[2] + (z - from[2]) * t);
            let y = finished_floor(self.world, Some(self.recipe), u, v)?;
            if (q[1] - y).abs() > 0.34 || self.blocked([u, y, v]) {
                return None;
            }
            q = [u, y, v];
        }
        Some(q)
    }
    pub fn interact(&self, p: &mut Player) {
        let [x, y, z] = p.kart.pos;
        if p.driving {
            let (s, c) = p.kart.yaw.sin_cos();
            for (u, v) in [(-1.52, 0.), (1.52, 0.), (0., -1.85), (0., 1.85)] {
                if let Some(q) = self.passage(p.kart.pos, x + c * u + s * v, z - s * u + c * v) {
                    p.dynamics.park(&mut p.kart);
                    p.driving = false;
                    p.pos = q;
                    p.safe = q;
                    p.vy = 0.;
                    p.grounded = true;
                    p.yaw = p.kart.yaw;
                    break;
                }
            }
        } else if p.grounded
            && (p.pos[0] - x).hypot(p.pos[2] - z) < 3.7
            && (p.pos[1] - y).abs() < 1.
            && self.passage(p.pos, x, z).is_some()
        {
            p.driving = true;
        }
    }
    fn dimensions(&self) -> [[f32; 2]; 3] {
        match self.recipe.style.as_str() {
            "WK01" => [[0.842, 0.816], [0.926, 0.753], [1.20, 1.37]],
            "WK22" => [[0.589, 0.979], [0.589, 0.543], [0.80, 1.37]],
            _ => [[0.711, 0.67], [0.711, 0.66], [0.94, 1.22]],
        }
    }
    pub fn parked(&self, car: &evani_kit_kart_racer::kart::Kart, q: [f32; 3]) -> bool {
        let [x, y, z] = car.pos;
        let (s, c) = car.yaw.sin_cos();
        let [dx, dz] = [q[0] - x, q[2] - z];
        let [width, length] = self.dimensions()[2];
        q[1] < y + 1.36
            && q[1] + 1.68 > y
            && (c * dx - s * dz).abs() < width + 0.20
            && (s * dx + c * dz).abs() < length + 0.20
    }
    pub fn advance(&self, p: &mut Player, input: Controls, speed: f32, acceleration: f32, dt: f32) {
        let [front, rear, half] = self.dimensions();
        let spec = Chassis {
            tyres: [
                [front[0], -front[1]],
                [-front[0], -front[1]],
                rear,
                [-rear[0], rear[1]],
            ],
            half,
            steering_limit: 0.61,
            acceleration,
            brake: 14.,
            top_speed: speed,
            max_grade: 0.64,
            max_twist: if self.region.stepped() { 0.26 } else { 0.17 },
        };
        let travel = p.dynamics.drive(&mut p.kart, input, &spec, self, dt);
        p.axle_travel += f64::from(travel);
        p.kart.wheel_roll = (p.kart.wheel_roll + travel / 0.4155).rem_euclid(std::f32::consts::TAU);
    }
}
impl Ground for Land<'_> {
    fn step_clearance(&self) -> f32 {
        if self.region.stepped() { 0.31 } else { 0.173 }
    }
    fn contact(&self, x: f32, z: f32) -> Option<Contact> {
        let y = finished_floor(self.world, Some(self.recipe), x, z)?;
        let paved = match self.region.original([x, y, z]) {
            Some([u, _, v]) => self
                .obstacles
                .asphalt_height(u, v)
                .is_some_and(|h| h + 0.07 >= y),
            None => self.region.on_road([x, y, z]),
        };
        Some(Contact {
            y,
            surface: if paved {
                Surface::Asphalt
            } else {
                Surface::Grass
            },
        })
    }
    fn clear(&self, [x, y, z]: [f32; 3], yaw: f32, [w, l]: [f32; 2]) -> bool {
        // Cover the rotated chassis with overlapping player-radius probes.
        let (s, c) = yaw.sin_cos();
        let nx = ((w - 0.12) / 0.14).ceil() as i32;
        let nz = ((l - 0.12) / 0.14).ceil() as i32;
        for i in 0..=nx {
            let u = (w - 0.12) * (2. * i as f32 / nx as f32 - 1.);
            for j in 0..=nz {
                let v = (l - 0.12) * (2. * j as f32 / nz as f32 - 1.);
                if self.blocked([x + c * u + s * v, y, z - s * u + c * v]) {
                    return false;
                }
            }
        }
        true
    }
}

impl Player {
    /// Rotate all body, wheel and rider parts about the same contact plane.
    pub fn seat_kart(&self, parts: &mut [MeshInstance]) {
        let ride = &self.dynamics.suspension;
        let (s, c) = self.kart.yaw.sin_cos();
        let q = quat_mul(
            quat_axis_angle([c, 0., -s], -ride.grade + ride.pitch),
            quat_axis_angle([s, 0., c], -ride.camber + ride.roll),
        );
        if q[3] == 1. {
            return;
        }
        for part in parts {
            rotate_about(part, self.kart.pos, q);
        }
    }
}
pub(crate) fn rotate_about(part: &mut MeshInstance, [x, y, z]: [f32; 3], q: [f32; 4]) {
    let inv = [-q[0], -q[1], -q[2], q[3]];
    let [a, b, d] = part.position;
    let r = quat_mul(quat_mul(q, [a - x, b - y, d - z, 0.]), inv);
    part.position = [x + r[0], y + r[1], z + r[2]];
    part.rotation = quat_mul(q, part.rotation);
}
