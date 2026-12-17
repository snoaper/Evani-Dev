//! A two-link inverse solve for each leg during stance. The cycle is a
//! function of travel, so arriving at the same point gives the same pose.
use super::*;
use evani_render::math::{quat_axis_angle as axis, quat_mul as compose};
use std::f32::consts::PI;

type Rotation = [f32; 4];
const X: P = [1., 0., 0.];
const Y: P = [0., 1., 0.];
const Z: P = [0., 0., 1.];
pub(super) const FEMUR: f32 = 0.443;
pub(super) const TIBIA: f32 = 0.431;
pub(super) const ARM: f32 = 0.302;
pub(super) const FOREARM: f32 = 0.252;
const HIP: f32 = 0.088;
const SOLE: f32 = 0.093;
const WALK_STRIDE: f32 = 1.58;
const RUN_STRIDE: f32 = 3.36;

fn blend(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn ease(t: f32) -> f32 {
    let q = t.clamp(0., 1.);
    q * q * (3. - 2. * q)
}

pub(super) fn rotate([x, y, z, w]: Rotation, v: P) -> P {
    let q = [x, y, z];
    let u = mul(cross(q, v), 2.);
    add(v, add(mul(u, w), cross(q, u)))
}

#[derive(Clone, Copy)]
struct Joint(P, Rotation);
impl Joint {
    fn point(self, offset: P) -> P {
        add(self.0, rotate(self.1, offset))
    }
    fn draw(self, parts: &Parts, out: &mut Parts) {
        out.extend(parts.iter().map(|&m| MeshInstance {
            position: self.0,
            rotation: self.1,
            ..m
        }));
    }
}

#[derive(Clone, Copy)]
struct Step {
    x: f32,
    y: f32,
    toe: f32,
    swing: f32,
}
impl Step {
    fn cycle(distance: f32, side: f32, run: f32) -> Self {
        // Blend two grids, never divide cumulative distance by an
        // instantaneous speed. This keeps acceleration from resetting phase.
        let stride = if run > 0. { RUN_STRIDE } else { WALK_STRIDE };
        let u = (distance / stride + if side > 0. { 0.5 } else { 0. }).rem_euclid(1.) - 0.5;
        let support = blend(0.228, 0.101, run);
        let reach = stride * support;
        let swing = (TAU * u).sin();
        if u.abs() < support {
            return Self {
                x: -u * stride,
                y: SOLE,
                toe: 0.,
                swing,
            };
        }
        let span = 1. - 2. * support;
        let t = (u.rem_euclid(1.) - support) / span;
        let arc = (PI * t).sin();
        let lift = arc * arc * (1. - t);
        let toe = arc * arc * (blend(0.45, 1.08, run) * (2. * t - 1.) * 2.7 - 0.18 * run);
        // Heel and toe roll up off the ground in opposite parts of the
        // recovery. Sample the outline of the actual sole about the ankle.
        let (s, c) = toe.sin_cos();
        let clearance = ([
            (-0.077, 0.093),
            (0.140, 0.093),
            (0.198, 0.083),
            (0.222, 0.065),
        ])
        .into_iter()
        .map(|(x, h)| h * c - x * s)
        .fold(0., f32::max);
        let x = reach * (2. * ease(t) - 1.)
            - stride * span * t * (1. - t) * (1. - 2. * t)
            - run * 0.26 * lift;
        let y = clearance + blend(0.12, 0.80, run) * lift;
        Self { x, y, toe, swing }
    }

    fn at(distance: f32, speed: f32, side: f32) -> Self {
        let w = Self::cycle(distance, side, 0.);
        let r = Self::cycle(distance, side, 1.);
        let run = ease((speed - 1.75) / 2.25);
        let moving = ease(speed / 0.95);
        Self {
            x: blend(side * 0.035, blend(w.x, r.x, run), moving),
            y: blend(SOLE, blend(w.y, r.y, run), moving),
            toe: blend(w.toe, r.toe, run) * moving,
            swing: blend(w.swing, r.swing, run) * moving,
        }
    }
    fn max_height(self, ratio: f32) -> f32 {
        self.y
            + (((FEMUR + TIBIA - 0.002) * ratio).powi(2) - self.x * self.x)
                .max(0.)
                .sqrt()
    }
    fn angles(self, height: f32, ratio: f32) -> [f32; 2] {
        let d = height - self.y;
        let len = (d.hypot(self.x) / ratio).clamp((FEMUR - TIBIA).abs() + 0.001, FEMUR + TIBIA);
        let bearing = self.x.atan2(d);
        let inner = |a: f32, b: f32| {
            ((len * len + a * a - b * b) / (2. * a * len))
                .clamp(-1., 1.)
                .acos()
        };
        [bearing + inner(FEMUR, TIBIA), bearing - inner(TIBIA, FEMUR)]
    }
}

impl Walker {
    /// Position is the centre of the stance on the ground, or the same
    /// control point on the game's ballistic arc. All inputs are in metres
    /// and radians. Forward is +X at zero yaw, -Z at a quarter turn.
    pub fn draw(
        &self,
        out: &mut Parts,
        position: P,
        yaw: f32,
        distance: f32,
        speed: f32,
        jump: Option<f32>,
    ) {
        self.draw_motion(out, position, yaw, distance, speed, [jump, jump]);
    }
    /// The two phases independently drive planted limbs and inertial gear.
    pub fn draw_motion(
        &self,
        out: &mut Parts,
        position: P,
        yaw: f32,
        distance: f32,
        speed: f32,
        [jump, gear]: [Option<f32>; 2],
    ) {
        let begin = out.len();
        let speed = speed.abs();
        let run = ease((speed - 1.75) / 2.25);
        let phase = jump.unwrap_or(0.).clamp(0., 1.);
        let flying = ease(phase / 0.37) * ease((1. - phase) / 0.38);
        let extension = phase - 0.5;
        let mut steps = [
            Step::at(distance, speed, 1.),
            Step::at(distance, speed, -1.),
        ];
        let stride = steps[0].swing;
        let moving = ease(speed / 0.95);
        // Counter the pelvis turn and weight transfer so a supporting
        // foot stays planted in both horizontal axes throughout stance.
        let sway = 0.020
            * moving
            * blend(
                (TAU * distance / WALK_STRIDE).cos(),
                (TAU * distance / RUN_STRIDE).cos(),
                run,
            );
        let turn = -0.14 * stride;
        let mut splays = [0.; 2];
        let bob = blend(
            -0.055 * stride * stride,
            -0.081 + 0.098 * stride * stride,
            run,
        );
        let mut stance = 0.961 + moving * bob;
        for (i, step) in steps.iter_mut().enumerate() {
            let side = if i == 0 { 1. } else { -1. };
            step.x -= side * HIP * turn.sin();
            splays[i] = ((HIP * (1. - turn.cos()) - side * sway) / (FEMUR + TIBIA)).asin();
            stance = stance.min(step.max_height(splays[i].cos()));
        }
        let hip = [
            -0.058 * flying,
            blend(stance, 0.793, flying),
            sway * (1. - flying),
        ];
        let lean = blend(
            0.022 + moving * (0.045 + run * (0.12 + 0.03 * stride * stride)),
            0.417 - 0.2 * extension,
            flying,
        );
        let twist = blend(
            stride * (0.135 + 0.15 * run),
            0.64 - 0.30 * extension,
            flying,
        );
        let pelvis = Joint(
            hip,
            compose(axis(Y, blend(turn, -0.30, flying)), axis(X, 0.13 * flying)),
        );
        let torso = Joint(
            add(hip, [0.019 * flying, 0.035 * flying, 0.]),
            compose(axis(Z, -lean), axis(Y, twist)),
        );
        pelvis.draw(&self.pelvis, out);
        torso.draw(&self.torso, out);
        let head = Joint(
            add(
                torso.point([0.025 + 0.068 * flying, 0.571 + 0.052 * flying, 0.]),
                [0.026 * flying, 0., 0.],
            ),
            compose(
                axis(Z, -0.033 - 0.29 * lean - 0.15 * flying),
                axis(Y, twist * 0.45),
            ),
        );
        head.draw(&self.head, out);
        // Weight transfer leads the bag by a fraction of a stride. The
        // acceleration of take-off and the arrest on descent have separate
        // phases. Both offsets die away at contact, without a frame clock.
        let lag = moving
            * blend(
                (TAU * distance / WALK_STRIDE - 0.68).sin(),
                (TAU * distance / RUN_STRIDE - 0.68).sin(),
                run,
            );
        {
            let phase = gear.unwrap_or(0.).clamp(0., 1.);
            let flying = ease(phase / 0.37) * ease((1. - phase) / 0.38);
            let arc = 4. * phase * (1. - phase);
            let swing = blend(
                -0.135 - 0.21 * lag,
                -0.92 + 0.40 * (TAU * phase + 0.46).sin(),
                flying,
            );
            let load = Joint(
                pelvis.point([-0.112, 0.083, 0.153]),
                compose(
                    axis(Z, swing),
                    compose(
                        axis(X, -0.12 - 0.08 * lag - 0.16 * flying),
                        axis(Y, -0.16 - 0.33 * flying),
                    ),
                ),
            );
            let start = out.len();
            load.draw(&self.satchel, out);
            for m in &mut out[start..] {
                m.scale = [0.86, 0.87, 0.90];
            }
            let strap = Joint(
                load.point([-0.088, -0.076, 0.054]),
                compose(
                    axis(
                        Z,
                        blend(
                            1.19 - 0.26 * moving + 0.26 * lag,
                            0.30 + 0.32 * (TAU * phase - 0.28).sin(),
                            flying,
                        ),
                    ),
                    axis(Y, 0.16 + 0.14 * lag),
                ),
            );
            strap.draw(&self.cinch, out);
            let skirts = Joint(
                pelvis.point([-0.124, 0.154, 0.]),
                compose(
                    pelvis.1,
                    axis(Z, -0.05 - 0.12 * lag - 0.20 * arc - 0.18 * flying),
                ),
            );
            skirts.draw(&self.skirts, out);
        }
        for (i, step) in steps.into_iter().enumerate() {
            let side = if i == 0 { 1. } else { -1. };
            let right = i == 0;
            let limb = &self.sides[i];
            let angle = |a: f32, b: f32| blend(a, b, flying);
            let bend = |pitch: f32, splay: f32| compose(axis(Z, pitch), axis(X, -splay * side));
            let [thigh, calf] = step.angles(stance, splays[i].cos());
            let (lift, knee, tip) = if right {
                (
                    -0.726 + 0.55 * extension,
                    -0.890 - 0.15 * extension,
                    -1.641 + 0.35 * extension,
                )
            } else {
                (
                    1.464 - 0.66 * extension,
                    0.316 + 0.9 * extension,
                    0.26 - 0.41 * extension,
                )
            };
            let upper = Joint(
                pelvis.point([0., 0., side * HIP]),
                bend(angle(thigh, lift), angle(splays[i], 0.043)),
            );
            let lower = Joint(
                upper.point([0., -FEMUR, 0.]),
                bend(angle(calf, knee), angle(splays[i], 0.035)),
            );
            let foot = Joint(
                lower.point([0., -TIBIA, 0.]),
                compose(axis(Z, angle(step.toe, tip)), axis(Y, -side * 0.065)),
            );
            upper.draw(&limb.thigh, out);
            lower.draw(&limb.calf, out);
            foot.draw(&limb.foot, out);

            // Opposite arm and leg advance together. During flight both
            // arms open out from the rib cage and the wrists soften.
            let drive = step.swing * (0.42 + 0.42 * run);
            let upper_rest = drive - 0.135 - moving * run * 0.40;
            let fore_rest = drive + 0.14 + moving * (0.21 + 0.53 * run);
            let (arm, fore, hand) = if right {
                (
                    1.025 - 0.30 * extension,
                    1.347 - 0.44 * extension,
                    1.073 - 0.66 * extension,
                )
            } else {
                (
                    -1.355 + 0.43 * extension,
                    -0.536 + 0.38 * extension,
                    -0.602 + 0.44 * extension,
                )
            };
            let shoulder = Joint(
                torso.point([-0.012 - 0.042 * flying, 0.498, 0.181 * side]),
                bend(
                    angle(upper_rest, arm),
                    angle(0.133, if right { 0.764 } else { 0.28 }),
                ),
            );
            let elbow = Joint(
                shoulder.point([0., -ARM, 0.]),
                bend(
                    angle(fore_rest, fore),
                    angle(0.031, if right { 0.32 } else { 0.16 }),
                ),
            );
            let wrist = Joint(
                elbow.point([0., -FOREARM, 0.]),
                compose(
                    bend(
                        angle(fore_rest - 0.11, hand),
                        angle(0.015, if right { 0.354 } else { 0.072 }),
                    ),
                    axis(Y, side * angle(0.21, if right { 1.19 } else { 0.52 })),
                ),
            );
            shoulder.draw(&limb.arm, out);
            elbow.draw(&limb.forearm, out);
            wrist.draw(&limb.hand, out);
        }
        transform(&mut out[begin..], position, yaw, 1.);
    }
}
