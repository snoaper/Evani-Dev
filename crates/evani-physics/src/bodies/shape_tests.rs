use super::{Bodies, Body, Config, Push, add, dot, mul};

const DT: f32 = 1.0 / 60.0;
const ZERO: [f32; 3] = [0.0; 3];

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-4, "{actual} vs {expected}");
}

fn impact() -> Config {
    Config {
        gravity: ZERO,
        friction: 0.0,
        restitution: 0.5,
        damping: 0.0,
        ..Config::default()
    }
}

#[test]
fn sphere_rests_at_its_radius_then_an_off_centre_impulse_spins_it() {
    let mut world = Bodies::new();
    world.ground = Some(0.0);
    let id = world.add(
        Body::sphere([0.0, 3.0, 0.0], 0.5, 2.0)
            .rotated([0.0, 0.0, 0.6, 0.8])
            .tagged(41),
    );
    for _ in 0..240 {
        world.step(DT, &Config::default());
    }
    let b = world.bodies[id];
    assert_eq!(b.tag, 41);
    assert_eq!(b.radius(), Some(0.5));
    assert_eq!(b.half, [0.5; 3]);
    assert!((b.pos[1] - 0.5).abs() < 0.006 && b.asleep, "{b:?}");
    world.apply_impulse(id, add(b.pos, [0.0, 0.5, 0.0]), [2.0, 0.0, 0.0]);
    let b = world.bodies[id];
    assert!(!b.asleep);
    close(b.vel[0], 1.0);
    close(b.ang[2], -5.0); // -1 kg m²/s divided by I = 0.2 kg m²
}

#[test]
fn ground_friction_converts_slip_to_rolling_without_wobble() {
    let mut world = Bodies::new();
    world.ground = Some(0.0);
    let centre = [0.0, 0.5, 0.0];
    let id = world.add(Body::sphere(centre, 0.5, 2.0));
    let cfg = Config {
        damping: 0.0,
        ..Config::default()
    };
    world.apply_impulse(id, centre, [7.0, 0.0, 0.0]);
    for _ in 0..120 {
        world.step(DT, &cfg);
        close(world.bodies[id].pos[1], 0.5);
    }
    let b = world.bodies[id];
    // A solid sphere launched without spin retains 5/7 of its speed.
    close(b.vel[0], 2.5);
    close(b.ang[2], -5.0);
    assert!(b.pos[0] > 5.0 && b.up()[1] < 0.0, "{b:?}");
}

#[test]
fn sphere_rolls_down_a_rotated_box_in_either_insertion_order() {
    let ramp = Body::fixed(ZERO, [5.0, 0.25, 2.0]).rotated([0.0, 0.0, -0.173_648, 0.984_808]);
    let up = ramp.up();
    let down = [up[1], -up[0], 0.0];
    let ball = Body::sphere(mul(up, 0.75), 0.5, 1.0);
    let cfg = Config {
        damping: 0.0,
        ..Config::default()
    };
    for order in [[ramp, ball], [ball, ramp]] {
        let mut world = Bodies::new();
        let i = usize::from(order[0].is_fixed());
        for body in order {
            world.add(body);
        }
        for _ in 0..60 {
            world.step(DT, &cfg);
        }
        let b = world.bodies[i];
        let speed = dot(b.vel, down);
        assert!((dot(b.pos, up) - 0.75).abs() < 0.01, "{b:?}");
        assert!((speed - 9.81 * up[0] * 5.0 / 7.0).abs() < 0.05, "{b:?}");
        assert!((speed + 0.5 * b.ang[2]).abs() < 0.03, "{b:?}");
    }
}

#[test]
fn sphere_bounces_off_fixed_and_dynamic_obstacles_and_wakes_sleepers() {
    let p = [1.0, 0.0, 0.0];
    let mut ball = Body::sphere(ZERO, 0.25, 1.0);
    ball.vel[0] = 4.0;
    for mut obstacle in [
        Body::dynamic(p, [0.75; 3], 3.0),
        Body::fixed(p, [0.75; 3]),
        Body::sphere(p, 0.75, 3.0),
        Body::fixed_sphere(p, 0.75),
    ] {
        obstacle.asleep = !obstacle.is_fixed();
        for pair in [[ball, obstacle], [obstacle, ball]] {
            for iterations in [1, 10] {
                let mut world = Bodies::new();
                let i = usize::from(pair[0] == obstacle);
                world.add(pair[0]);
                world.add(pair[1]);
                world.step(
                    DT,
                    &Config {
                        iterations,
                        ..impact()
                    },
                );
                let (a, b) = (world.bodies[i], world.bodies[1 - i]);
                // Rebound at half the incoming relative speed after all passes.
                close(b.vel[0] - a.vel[0], 2.0);
                if obstacle.is_fixed() {
                    assert_eq!(b, obstacle);
                } else {
                    assert!(!b.asleep);
                    close(a.vel[0] + 3.0 * b.vel[0], 4.0);
                }
                assert_eq!(a.ang, ZERO);
                assert_eq!(b.ang, ZERO);
            }
        }
    }
}

#[test]
fn a_grazing_hit_turns_the_box_but_a_missed_corner_does_nothing() {
    let mut world = Bodies::new();
    let block = world.add(Body::dynamic(ZERO, [0.5; 3], 3.0));
    let ball = world.add(Body::sphere([-0.9, 0.9, 0.0], 0.5, 1.0));
    let cfg = impact();
    world.step(DT, &cfg);
    assert!(world.contacts.is_empty());
    world.bodies[ball].pos = [-1.0, 0.3, 0.0];
    world.bodies[ball].vel[0] = 4.0;
    world.step(DT, &cfg);
    assert!(world.bodies[block].ang[2] < 0.0);
    close(world.bodies[ball].ang[2], 0.0);
    close(
        world.bodies[ball].vel[0] + 3.0 * world.bodies[block].vel[0],
        4.0,
    );
}

#[test]
fn movers_use_the_round_surface_including_support_and_coincident_centres() {
    let mut world = Bodies::new();
    let id = world.add(Body::fixed_sphere(ZERO, 0.5));
    assert_eq!(
        world.push_sphere([0.8, 0.8, 0.0], 0.5, ZERO, 1.0),
        Push::default()
    );
    let top = world.stand_sphere([0.3, 0.9, 0.0], 0.5, ZERO, 1.0);
    assert_eq!(top.on_top, Some(id));
    assert!(top.normal[0] > 0.3 && top.correction[0] == 0.0 && top.correction[1] > 0.0);
    let height = top.correction[1] + 0.9;
    close(height * height + 0.3 * 0.3, 1.0);
    let centre = world.push_sphere(ZERO, 0.5, ZERO, 1.0);
    assert_eq!(centre.correction, [1.0, 0.0, 0.0]);
    assert_eq!(centre.wall, centre.correction);

    world.bodies[id] = Body::sphere(ZERO, 0.5, 3.0);
    let hit = world.bounce_sphere([-0.9, 0.0, 0.0], 0.5, [4.0, 0.0, 0.0], 1.0, 0.5);
    close(hit.impulse[0], 4.5);
    close(world.bodies[id].vel[0], 1.5);
    let other = world.add(Body::sphere(ZERO, 0.5, 1.0));
    world.step(DT, &impact());
    assert!(world.bodies.iter().all(Body::is_valid));
    assert!(world.bodies[other].pos[0] > world.bodies[id].pos[0]);
}

#[test]
fn a_river_prop_uses_one_step_buoyancy_and_a_mover_shove_deterministically() {
    // The game reads the half sizes for buoyancy, applies drag and lift
    // once per fixed step and takes the reaction to the flower's push.
    let run = || {
        let mut world = Bodies::new();
        let id = world.add(Body::sphere([1.2, 0.0, -2.0], 0.5, 4.0));
        // The flower used to touch a corner of the box here. The centres
        // are sqrt(2.53) m apart, still beyond the 1.5 m sum of radii.
        let v = [0.0, 0.0, -12.0];
        assert_eq!(world.push_sphere([0.0, 0.3, -1.0], 1.0, v, 40.0).hits, 0);
        // One 60 Hz step later the centres are sqrt(2.17) m apart.
        let shove = world.push_sphere([0.0, 0.3, -1.2], 1.0, v, 40.0);
        assert!(shove.hits == 1 && shove.impulse[0] > 0.0 && shove.impulse[2] < 0.0);
        let cfg = Config::default();
        for _ in 0..240 {
            let b = &mut world.bodies[id];
            let r = b.half[1].max(b.half[0]);
            let under = ((r - b.pos[1]) / (2.0 * r)).clamp(0.0, 1.0);
            b.accel = mul(
                [
                    -1.9 * b.vel[0],
                    1.55 * 9.81 - 3.4 * b.vel[1],
                    1.9 * (-5.0 - b.vel[2]),
                ],
                under,
            );
            world.step(DT, &cfg);
        }
        let b = world.bodies[id];
        assert!(
            b.pos[0] > 1.5 && b.pos[1].abs() < 0.35 && b.pos[2] < -16.0,
            "{b:?}"
        );
        assert_eq!(b.accel, ZERO);
        for _ in 0..60 {
            world.step(DT, &cfg);
        }
        let b = world.bodies[id];
        assert!(b.is_valid() && b.pos[1] < -3.5);
        [b.pos, b.vel, b.ang].map(|v| v.map(f32::to_bits))
    };
    assert_eq!(run(), run());
}

#[test]
fn invalid_inputs_neither_move_nor_wake_a_neighbour() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut world = Bodies::new();
        let i = world.add(Body::sphere(ZERO, 0.5, 1.0));
        world.bodies[i].asleep = true;
        let before = world.bodies[i];
        let c = [-0.75, 0.0, 0.0];
        let v = [3.0, 0.0, 0.0];
        let x = [bad, 0.0, 0.0];
        world.apply_impulse(i, x, v);
        world.apply_impulse(i, c, x);
        assert_eq!(world.push_sphere(x, 0.5, v, 1.0), Push::default());
        assert_eq!(world.push_sphere(c, bad, v, 1.0), Push::default());
        assert_eq!(world.stand_sphere(c, 0.5, x, 1.0), Push::default());
        assert_eq!(world.push_sphere(c, 0.5, v, bad), Push::default());
        assert_eq!(world.bounce_sphere(c, 0.5, v, 1.0, bad), Push::default());
        assert_eq!(world.bodies[i], before);

        world.bodies[i].asleep = false;
        world.bodies[i].accel = v;
        let before = world.bodies[i];
        let cfg = Config::default();
        world.step(bad, &cfg);
        for invalid in [
            Config { gravity: x, ..cfg },
            Config {
                friction: bad,
                ..cfg
            },
            Config {
                friction: -1.0,
                ..cfg
            },
            Config {
                restitution: bad,
                ..cfg
            },
            Config {
                damping: bad,
                ..cfg
            },
            Config {
                sleep_time: bad,
                ..cfg
            },
            Config {
                sleep_speed: bad,
                ..cfg
            },
        ] {
            world.step(DT, &invalid);
        }
        assert_eq!(world.bodies[i], before);
        world.ground = Some(bad);
        world.step(DT, &cfg);
        assert!(world.bodies[i].is_valid() && world.bodies[i].vel[1] < 0.0);
    }
}

#[test]
fn a_bad_pose_or_pull_is_invisible_to_healthy_bodies_and_probes() {
    let mut control = Bodies::new();
    let healthy = Body::sphere([0.0, 0.5, 0.0], 0.5, 2.0);
    let floor = Body::dynamic([0.0, -0.5, 0.0], [1.0, 0.5, 1.0], 5.0);
    control.add(healthy);
    control.add(floor);
    let mut mixed = Bodies::new();
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for mut b in [healthy, floor, Body::fixed(ZERO, [1.0; 3])] {
            b.pos[0] = bad;
            mixed.add(b);
            b.pos[0] = 0.0;
            b.vel[1] = bad;
            mixed.add(b);
            b.vel[1] = 0.0;
            b.ang[2] = bad;
            mixed.add(b);
            b.ang[2] = 0.0;
            mixed.add(b.rotated([bad, 0.0, 0.0, 1.0]));
            b.half[0] = bad;
            mixed.add(b);
        }
        mixed.add(Body::sphere(ZERO, bad, 1.0));
        mixed.add(Body::dynamic(ZERO, [1.0; 3], bad));
    }
    mixed.add(Body::fixed(ZERO, [-0.1; 3]));
    mixed.add(Body::sphere(ZERO, 0.0, 1.0));
    assert!(mixed.bodies.iter().all(|b| !b.is_valid()));
    let i = mixed.add(healthy);
    let mut one_bad_pull = healthy;
    one_bad_pull.accel[0] = f32::NAN;
    let j = mixed.add(one_bad_pull);
    let k = mixed.add(floor);
    let probe = |w: &mut Bodies| w.push_sphere([-0.9, 0.5, 0.0], 0.5, [4.0, 0.0, 0.0], 3.0);
    assert_eq!(probe(&mut mixed), probe(&mut control));
    for w in [&mut control, &mut mixed] {
        w.step(DT, &Config::default());
    }
    assert_eq!(mixed.bodies[i], control.bodies[0]);
    assert_eq!(mixed.bodies[k], control.bodies[1]);
    assert_eq!(mixed.bodies[j], healthy);
    // Both a consumed malformed pull and an explicitly repaired pose can
    // take part again, without renumbering surviving bodies.
    mixed.bodies[0].pos = [10.0, 1.0, 0.0];
    mixed.bodies[j].pos = [12.0, 1.0, 0.0];
    mixed.step(DT, &Config::default());
    for id in [0, i, j, k] {
        assert!(mixed.bodies[id].is_valid() && mixed.bodies[id].vel[1] < 0.0);
    }
}
