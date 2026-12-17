use super::*;
use std::f32::consts::PI;
struct Pad(Surface, f32);
impl Ground for Pad {
    fn contact(&self, _x: f32, z: f32) -> Option<Contact> {
        Some(Contact {
            y: -z * self.1,
            surface: self.0,
        })
    }
    fn clear(&self, _: Point, _: f32, _: [f32; 2]) -> bool {
        true
    }
}
fn tick(dyns: &mut Dynamics, car: &mut Kart, input: Controls, p: &Pad, n: usize) {
    for _ in 0..n {
        dyns.drive(car, input, &Chassis::default(), p, 1. / 60.);
    }
}
fn start() -> (Dynamics, Kart) {
    (Dynamics::default(), Kart::new(0, Some(0), [0.; 3], PI))
}
const IDLE: Controls = Controls {
    steer: 0.,
    throttle: 0.,
    brake: 0.,
    drift: false,
    item: false,
};
#[test]
fn rack_alone_never_rotates_a_parked_body() {
    for steer in [-1., 1.] {
        let (mut d, mut k) = start();
        tick(
            &mut d,
            &mut k,
            Controls { steer, ..IDLE },
            &Pad(Surface::Asphalt, 0.),
            360,
        );
        assert_eq!(k.pos, [0.; 3]);
        assert_eq!(k.yaw, PI);
        assert_eq!(k.steer_vis, steer);
        assert!(d.marks.is_empty());
    }
}
#[test]
fn clockwise_and_reverse_arcs_and_grade() {
    let flat = Pad(Surface::Asphalt, 0.);
    let (mut d, mut k) = start();
    tick(
        &mut d,
        &mut k,
        Controls {
            steer: 1.,
            throttle: 1.,
            ..IDLE
        },
        &flat,
        61,
    );
    assert!(k.pos[0] > 0.75 && k.pos[2] < -1.5 && k.yaw < PI && d.suspension.roll > 0.015);
    let (mut d, mut k) = start();
    tick(
        &mut d,
        &mut k,
        Controls {
            steer: 1.,
            brake: 1.,
            ..IDLE
        },
        &flat,
        61,
    );
    assert!(k.pos[2] > 0.85 && k.yaw > PI);
    let (mut d, mut k) = start();
    tick(
        &mut d,
        &mut k,
        Controls {
            throttle: 1.,
            ..IDLE
        },
        &Pad(Surface::Asphalt, 0.12),
        120,
    );
    assert!(k.pos[1] > 0.7 && (k.pos[1] + k.pos[2] * 0.12).abs() < 0.0001);
    assert!(d.suspension.tyres[0] > 0.11 && d.suspension.tyres[2] < -0.11);
}
#[test]
fn brake_stops_faster_than_coast_and_rough_ground_drags() {
    let stop = |surface: Surface, brake: f32| {
        let (mut d, mut k) = start();
        k.speed = 16.;
        for _ in 0..1200 {
            tick(
                &mut d,
                &mut k,
                Controls { brake, ..IDLE },
                &Pad(surface, 0.),
                1,
            );
            if k.speed == 0. {
                return -k.pos[2];
            }
        }
        panic!("failed to stop {:?}", k.pos)
    };
    let distances = [
        stop(Surface::Asphalt, 0.),
        stop(Surface::Grass, 0.),
        stop(Surface::Asphalt, 1.),
        stop(Surface::Grass, 1.),
    ];
    println!(
        "stopping from 57.6 km/h metres [coast road,coast grass,brake road,brake grass]={distances:?}"
    );
    let [a, b, c, d] = distances;
    assert!(a > b + 20. && b > d + 15. && d > c + 2. && (10. ..13.).contains(&c));
}
#[test]
fn handbrake_breaks_rear_grip_lays_pairs_and_recovers() {
    let (mut d, mut k) = start();
    k.speed = 17.;
    let flat = Pad(Surface::Asphalt, 0.);
    tick(
        &mut d,
        &mut k,
        Controls {
            steer: -0.8,
            drift: true,
            ..IDLE
        },
        &flat,
        45,
    );
    assert!(d.slip > 0.60 && d.lateral > 1.0 && d.marks.len() > 40);
    let n = d.marks.len();
    assert_eq!(n % 2, 0);
    tick(&mut d, &mut k, IDLE, &flat, 160);
    assert!(d.lateral.abs() < 0.015 && d.slip < 0.015 && d.marks.len() >= n);
    for pair in d
        .marks
        .iter()
        .step_by(2)
        .zip(d.marks.iter().skip(1).step_by(2))
    {
        let (a, b) = (pair.0.to, pair.1.to);
        assert!(((a[0] - b[0]).hypot(a[2] - b[2]) - 1.684).abs() < 0.0004);
    }
}
