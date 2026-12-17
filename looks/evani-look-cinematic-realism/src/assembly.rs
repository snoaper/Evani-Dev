//! Public assembly API. A game places independent mesh batches using local
//! coordinates. The render path is shared with the rest of Evani.
use crate::atelier::*;

/// Mechanical input for a coachbuilt vehicle. Angles in radians, contact
/// heights relative to car.position in FR FL RR RL order.
#[derive(Clone, Copy, Default)]
pub struct Ride {
    pub steering: f32,
    pub grade: f32,
    pub camber: f32,
    pub pitch: f32,
    pub roll: f32,
    pub tyres: [f32; 4],
}

fn bank(items: &mut [MeshInstance], pitch: f32, roll: f32, pivot: P) {
    use evani_render::math::{quat_axis_angle, quat_mul};
    let q = quat_mul(
        quat_axis_angle([1., 0., 0.], pitch),
        quat_axis_angle([0., 0., 1.], roll),
    );
    let axis = [q[0], q[1], q[2]];
    for part in items {
        let v = sub(part.position, pivot);
        let twice = mul(cross(axis, v), 2.);
        part.position = add(part.position, add(mul(twice, q[3]), cross(axis, twice)));
        part.rotation = quat_mul(q, part.rotation);
    }
}

/// A short, oriented pair of rubbed rubber bands with a worn central groove.
/// Position the mark on the actual tyre path on the ground, independent of
/// subsequent car or camera motion.
pub fn rubber(out: &mut Parts, from: P, to: P, strength: f32) {
    use evani_render::math::{quat_axis_angle, quat_mul};
    let [x, y, z] = sub(to, from);
    let len = x.hypot(z);
    if len < 0.01 {
        return;
    }
    let yaw = x.atan2(z);
    let colour = 0.018 + 0.045 * (1. - strength);
    let rot = quat_mul(
        quat_axis_angle([0., 1., 0.], yaw),
        quat_axis_angle([1., 0., 0.], -y.atan2(len)),
    );
    let centre = mul(add(from, to), 0.5);
    for (offset, width, shade) in [(-0.057, 0.073, 0.95), (0.039, 0.100, 1.08)] {
        let mut part = MeshInstance::new(
            MeshId::PLANE,
            add(centre, [z * offset / len, 0.009, -x * offset / len]),
        );
        part.material = Mat::Dark.slot();
        let k = colour * shade;
        part.color = [k, k * 0.99, k * 1.04, 1.];
        part.rotation = rot;
        part.scale = [width, 1., len.hypot(y) + 0.012];
        out.push(part);
    }
}

pub struct Coach {
    shell: Parts,
    front: Parts,
    rear: Parts,
    hubs: [P; 4],
}
impl Coach {
    pub fn build(lib: &mut MeshLibrary, seed: u32) -> Result<Self, String> {
        let mut shell = Batch::new();
        let mut front = Batch::new();
        let mut rear = Batch::new();
        #[cfg(feature = "sculpt")]
        let hubs = {
            crate::coupe::body(&mut shell, seed);
            crate::coupe::wheel(&mut front, true);
            crate::coupe::wheel(&mut rear, false);
            crate::coupe::hubs()
        };
        #[cfg(not(feature = "sculpt"))]
        let hubs = {
            let _ = seed;
            shell.ellipsoid(Mat::Paint, 0x972d26, [0., 0.58, 0.], [1.87, 0.87, 4.0], 56);
            shell.ellipsoid(
                Mat::Glass,
                0x4a5050,
                [0., 1.02, 0.28],
                [1.57, 0.64, 1.97],
                48,
            );
            for b in [&mut front, &mut rear] {
                b.ellipsoid(Mat::Dark, 0x1e1b19, [0.; 3], [0.42, 0.66, 0.66], 32);
            }
            [
                [0.81, 0.33, -1.19],
                [-0.81, 0.33, -1.19],
                [0.81, 0.33, 1.18],
                [-0.81, 0.33, 1.18],
            ]
        };
        let mut shell = shell.install(lib)?;
        for p in &mut shell {
            if p.material == Mat::Glass.slot() {
                p.color[3] = 0.25;
            }
        }
        Ok(Self {
            shell,
            front: front.install(lib)?,
            rear: rear.install(lib)?,
            hubs,
        })
    }
    /// Position is the centre of the wheelbase on the ground. Heading zero
    /// faces -Z. Axle travel is accumulated in metres by the controller.
    pub fn draw(&self, out: &mut Parts, position: P, yaw: f32, steer: f32, travel: f64) {
        self.draw_sprung(
            out,
            position,
            yaw,
            travel,
            Ride {
                steering: steer * 0.34,
                ..Ride::default()
            },
        );
    }
    pub fn draw_sprung(&self, out: &mut Parts, position: P, yaw: f32, travel: f64, ride: Ride) {
        use evani_render::math::{quat_axis_angle, quat_mul};
        let first = out.len();
        out.extend_from_slice(&self.shell);
        bank(&mut out[first..], ride.pitch, ride.roll, [0., 0.46, 0.]);
        bank(&mut out[first..], ride.grade, ride.camber, [0.; 3]);
        for (i, &hub) in self.hubs.iter().enumerate() {
            let mut centre = hub;
            centre[1] += ride.tyres[i];
            let tire = if i < 2 { &self.front } else { &self.rear };
            let sign = centre[0].signum();
            let angle = (-travel / f64::from(hub[1])) % std::f64::consts::TAU;
            let turn = if i < 2 {
                let wheelbase = self.hubs[2][2] - self.hubs[0][2];
                let tangent = ride.steering.tan();
                -(tangent * wheelbase).atan2(wheelbase - centre[0] * tangent)
            } else {
                0.
            };
            let rot = quat_axis_angle([1., 0., 0.], angle as f32 * sign);
            let start = out.len();
            for p in tire {
                let mut m = *p;
                m.rotation = quat_mul(rot, m.rotation);
                let (s, c) = (angle as f32 * sign).sin_cos();
                let [x, y, z] = m.position;
                m.position = [x, y * c - z * s, z * c + y * s];
                out.push(m);
            }
            transform(
                &mut out[start..],
                centre,
                turn + if sign < 0. { std::f32::consts::PI } else { 0. },
                1.,
            );
            bank(&mut out[start..], ride.grade, ride.camber, centre);
        }
        transform(&mut out[first..], position, yaw, 1.);
    }
}

/// A complete district. Set up once, then append parts to RenderWorld.
pub fn install_batch(
    lib: &mut MeshLibrary,
    out: &mut Parts,
    batch: Batch,
    anchor: P,
) -> Result<(), String> {
    let mut group = batch.install(lib)?;
    for item in &mut group {
        item.position = add(item.position, anchor);
    }
    out.extend(group);
    Ok(())
}

pub fn sky(lib: &mut MeshLibrary) -> Result<MeshInstance, String> {
    let mut dome = evani_render::mesh::sphere(64, 32);
    for tri in dome.indices.as_chunks_mut::<3>().0 {
        tri.swap(1, 2);
    }
    let id = lib.try_add(dome).map_err(|e| e.to_string())?;
    let mut part = MeshInstance::new(id, [0.; 3]);
    part.material = Mat::Sky.slot();
    part.scale = [1520.; 3];
    #[cfg(not(feature = "surface"))]
    {
        part.color = rgb(0x9ab3cd);
    }
    Ok(part)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_ride_height_preserves_wheel_phase() {
        let mut lib = MeshLibrary::default();
        let car = Coach::build(&mut lib, 2).expect("car");
        let mut flat = vec![];
        car.draw(&mut flat, [0.; 3], 0., 0., 46.2);
        let mut slope = vec![];
        let ride = Ride {
            tyres: [-car.hubs[0][1], 0.19, -0.41, 0.07],
            ..Default::default()
        };
        car.draw_sprung(&mut slope, [0.; 3], 0., 46.2, ride);
        for (a, b) in flat.iter().zip(slope) {
            assert_eq!(a.rotation, b.rotation);
            assert!(b.rotation.iter().all(|v| v.is_finite()));
        }
    }
}
