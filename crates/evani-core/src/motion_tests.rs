use super::*;

const DT: f64 = 1.0 / 60.0;
const PENGUIN: Penguin = Penguin {
    run: 7.2,
    accel: 46.0,
    air: 20.0,
    dash: 1.55,
    gravity: 22.0,
};
const HUSKY: Runner = Runner {
    style: RunStyle::Husky,
    steer: 7.0,
    grip: 8.0,
};
const DRIVE: Run = Run {
    speed: 9.0,
    stick: 1.0,
    boost: 1.0,
    airborne: false,
    stunned: false,
};
const SCURRY: Scurry = Scurry {
    speed: 7.0,
    grip: 9.0,
};
const FLIGHT: Lane = Lane {
    half_width: Some(4.0),
    half_height: Some(2.4),
    agility: 9.0,
    snap: 8.0,
};
const CRAWL: Crawl = Crawl {
    speed: 4.6,
    turn: 4.6,
    coil: 0.0,
    leaping: false,
    always_move: false,
};

fn axis(position: f64, velocity: f64) -> Axis {
    Axis { position, velocity }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} vs {b}");
}

#[test]
fn damping_matches_exponential_from_fast_ticks_to_full_stop() {
    let mut last = 1.0;
    for n in 0..=8000 {
        let x = f64::from(n) / 1000.0;
        let y = retention(x);
        assert!((0.0..=last).contains(&y));
        assert!((y - (-x).exp()).abs() < 3e-15);
        last = y;
    }
    assert_eq!(retention(f64::INFINITY), 0.0);
    assert_eq!(retention(0.0), 1.0);
}

#[test]
fn penguin_changes_speed_relative_to_the_floe() {
    let floor = Footing {
        wish: [0.6, 0.8],
        grounded: true,
        carry: [1.5, -0.5],
        ..Footing::default()
    };
    let mut v = floor.carry;
    PENGUIN.step(&mut v, floor, DT);
    close(v[0] - floor.carry[0], 0.6 * 46.0 * DT);
    close(v[1] - floor.carry[1], 0.8 * 46.0 * DT);
    for _ in 0..60 {
        PENGUIN.step(
            &mut v,
            Footing {
                dash_blend: 1.0,
                ..floor
            },
            DT,
        );
    }
    close(v[0], 1.5 + 0.6 * 7.2 * 1.55);
    close(v[1], -0.5 + 0.8 * 7.2 * 1.55);
    let idle = Footing {
        wish: [0.0; 2],
        ..floor
    };
    for _ in 0..60 {
        PENGUIN.step(&mut v, idle, DT);
    }
    assert_eq!(v, floor.carry);
    assert_eq!(penguin_gait(0.3, 7.2), Gait::Idle);
    assert_eq!(penguin_gait(3.6, 7.2), Gait::Waddle);
    assert_eq!(penguin_gait(3.61, 7.2), Gait::Run);
}

#[test]
fn ice_drift_ends_on_takeoff_and_neutral_air_input_brakes_gently() {
    let ice = Footing {
        grounded: true,
        slip: 0.45,
        normal: [0.25, -0.5],
        ..Footing::default()
    };
    let mut v = [0.0; 2];
    PENGUIN.step(&mut v, ice, DT);
    close(v[0], 0.25 * 22.0 * 0.45 * 0.9 * DT);
    close(v[1], -2.0 * v[0]);
    v = [1.0, 0.0];
    PENGUIN.step(
        &mut v,
        Footing {
            grounded: false,
            ..ice
        },
        DT,
    );
    close(v[0], 1.0 - 0.35 * 20.0 * DT);
    assert_eq!(v[1], 0.0);
}

#[test]
fn husky_steers_less_in_air_and_replays_from_host_checkpoint() {
    let mut along = axis(10.0, 9.0);
    let mut side = axis(-1.0, 0.0);
    HUSKY.step(&mut along, &mut side, DRIVE, DT);
    close(along.position, 10.15);
    close(side.velocity, 7.0 * (1.0 - (-8.0 * DT).exp()));
    close(side.position, -1.0 + side.velocity * DT);
    let mut air = axis(-1.0, 0.0);
    HUSKY.step(
        &mut along,
        &mut air,
        Run {
            airborne: true,
            ..DRIVE
        },
        DT,
    );
    assert!(air.velocity < side.velocity);
    let checkpoint = (along, side);
    let replay = |(mut d, mut x): (Axis, Axis)| {
        for i in 0..600 {
            let input = Run {
                airborne: i % 81 < 6,
                stunned: i % 101 < 15,
                stick: if i % 100 < 40 { 1.0 } else { -1.0 },
                ..DRIVE
            };
            HUSKY.step(&mut d, &mut x, input, DT);
            assert!((4.05..=9.0).contains(&d.velocity));
            assert!(x.velocity.abs() <= 7.0);
        }
        (d, x)
    };
    assert_eq!(replay(checkpoint), replay(checkpoint));
}

#[test]
fn trail_styles_preserve_slowdown_recovery_and_stop_commands() {
    for (style, slow, rate, zero) in [
        (RunStyle::Husky, 0.45, 2.2, 1.0),
        (RunStyle::Trail, 0.4, 2.2, 0.0),
        (RunStyle::Hedgehog, 0.35, 2.4, 0.0),
    ] {
        let runner = Runner { style, ..HUSKY };
        let sample = |stunned, boost| {
            let mut along = Axis::default();
            let mut side = Axis::default();
            runner.step(
                &mut along,
                &mut side,
                Run {
                    stunned,
                    boost,
                    ..DRIVE
                },
                DT,
            );
            along.velocity
        };
        let normal = DRIVE.speed * (1.0 - (-rate * DT).exp());
        close(sample(false, 1.0), normal);
        close(
            sample(true, 1.0),
            DRIVE.speed * slow * (1.0 - (-7.0 * DT).exp()),
        );
        close(sample(false, 0.0), normal * zero);
    }
}

#[test]
fn scurry_preserves_half_stick_and_caps_diagonals() {
    let mut x = Axis::default();
    let mut z = Axis::default();
    SCURRY.step(&mut x, &mut z, [0.0, 0.5], DT);
    close(z.velocity, -3.5 * (1.0 - (-9.0 * DT).exp()));
    close(z.position, z.velocity * DT);
    assert_eq!(x, Axis::default());
    for _ in 0..600 {
        SCURRY.step(&mut x, &mut z, [1.0, 1.0], DT);
    }
    close(x.velocity, -z.velocity);
    close(x.velocity.hypot(z.velocity), 7.0);
}

#[test]
fn lanes_stop_at_the_bank_or_keep_unwrapped_distance() {
    let mut x = axis(3.95, 6.0);
    let mut y = axis(-2.38, -4.0);
    FLIGHT.step(&mut x, &mut y, None, DT);
    assert_eq!((x, y), (axis(4.0, 0.0), axis(-2.4, 0.0)));
    let looped = Lane {
        half_width: None,
        half_height: None,
        ..FLIGHT
    };
    y.velocity = 3.0;
    looped.step(&mut x, &mut y, Some([1.0, -1.0]), DT);
    assert!(x.position > 4.0);
    assert_eq!(y.velocity, 3.0);
    let speed = x.velocity;
    looped.step(&mut x, &mut y, None, DT);
    assert_eq!(x.velocity, speed);
    looped.step(&mut x, &mut y, Some([0.0; 2]), DT);
    assert!(x.velocity < speed);
}

#[test]
fn one_hop_has_one_impact() {
    let mut height = axis(0.0, 3.4);
    let mut hits = 0;
    for _ in 0..120 {
        hits += usize::from(height.hop(14.0, DT) > 0.0);
        assert!(height.position >= 0.0);
    }
    assert_eq!(hits, 1);
    assert_eq!(height, Axis::default());
}

#[test]
fn coiling_tightens_steering_authority_and_increases_travel() {
    let mut heading = 0.0;
    let mut effort = 1.0;
    let normal = CRAWL.step(&mut heading, &mut effort, 2.0, 1.0, DT);
    close(heading, 4.6 * DT);
    let rolled = Crawl { coil: 1.0, ..CRAWL };
    let distance = rolled.step(&mut heading, &mut effort, -2.0, 0.6, DT);
    close(distance, normal * 1.6);
    close(heading, 4.6 * DT * 0.42);
    let stop = CRAWL.step(&mut heading, &mut effort, 0.0, 0.0, DT);
    assert!(stop < normal && stop > 0.0);
}

#[test]
fn invalid_or_paused_tick_is_a_no_op_for_all_profiles() {
    for dt in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut v = [1.0, -1.0];
        let mut a = axis(2.0, 1.0);
        let mut b = axis(-3.0, 2.5);
        PENGUIN.step(&mut v, Footing::default(), dt);
        HUSKY.step(&mut a, &mut b, DRIVE, dt);
        SCURRY.step(&mut a, &mut b, [1.0, 1.0], dt);
        FLIGHT.step(&mut a, &mut b, Some([1.0; 2]), dt);
        assert_eq!(a.hop(14.0, dt), 0.0);
        assert_eq!(
            CRAWL.step(&mut b.position, &mut b.velocity, 1.0, 1.0, dt),
            0.0
        );
        assert_eq!(v, [1.0, -1.0]);
        assert_eq!((a, b), (axis(2.0, 1.0), axis(-3.0, 2.5)));
    }
}
