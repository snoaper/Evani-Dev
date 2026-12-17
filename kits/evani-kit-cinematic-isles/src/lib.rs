//! Valdora uses Evani input and terrain-aware touring dynamics. Nothing here
//! depends on a specific look, renderer material or art asset.
mod contacts;
mod course;
#[cfg(feature = "expanse")]
pub mod range;
pub use contacts::*;
pub mod vehicle {
    pub use evani_kit_kart_racer::{
        kart::Controls,
        touring::{Chassis, Contact, Dynamics, Ground, Surface},
    };
}
pub use course::*;
use evani_core::{
    App,
    camera::CameraPose,
    ecs::{Stage, SystemDesc, World},
    input::{ActionDef, ActionId, Input},
    params::{F32Param, ParamDef, ParamRegistry},
    plugin::{KitPlugin, PluginContext, PluginError},
    time::Time,
    touch::{Anchor, Button, Stick, TouchLayout, Zone},
};
pub use evani_kit_kart_racer::touring::{Contact, Ground, Surface};
use evani_kit_kart_racer::{
    kart::{Controls, Kart},
    touring::{Chassis, Dynamics},
    track::Track,
};
use std::f32::consts::{FRAC_PI_2, PI};
pub struct Layout {
    #[cfg(feature = "expanse")]
    pub range: Option<range::Range>,
    pub world: WorldSpec,
    pub country: Option<evani_world_engram::uplands::Country>,
    pub track: Track,
    pub solids: Contacts,
    pub crown: Canopy,
    pub district: Option<HeightQuery>,
    pub road_surface: Option<HeightQuery>,
    pub submerged: Option<fn(f32, f32, f32) -> bool>,
    pub barriers: Vec<[f32; 4]>,
}

pub struct Player {
    pub origin: [i64; 2],
    pub pos: P,
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub vy: f32,
    pub launch_speed: f32,
    pub trailing: Option<f32>,
    pub distance: f32,
    pub travel: f64,
    pub car: Kart,
    pub drive: Dynamics,
    pub orbit: f32,
    pub orbit_pitch: f32,
    pub orbit_hold: f32,
    pub follow: f32,
    pub boom: f32,
    pub driving: bool,
    pub grounded: bool,
    pub paused: bool,
    pub checkpoint: P,
    pub pose: Option<usize>,
    pub offset: f32,
    pub jumped: bool,
    pub drove: bool,
    /// Reversing requires a new input gesture from rest.
    pub braking: bool,
    pub visited: u8,
    pub falls: u32,
    pub travel_clock: f32,
    pub third_person: bool,
    pub crossing_jump: bool,
    pub lateral_exit: bool,
}
impl Default for Player {
    fn default() -> Self {
        Self {
            origin: [0; 2],
            pos: HILL,
            yaw: PI,
            pitch: -0.144,
            speed: 0.,
            vy: 0.,
            launch_speed: 3.56,
            trailing: None,
            distance: 0.,
            travel: 0.,
            drive: Dynamics::default(),
            orbit: 0.,
            orbit_pitch: 0.,
            orbit_hold: 0.,
            follow: 0.,
            boom: 1.,
            car: Kart::new(0, Some(0), BEND, PI),
            driving: false,
            grounded: true,
            paused: false,
            checkpoint: HILL,
            pose: None,
            offset: 0.,
            jumped: false,
            drove: false,
            braking: false,
            visited: 1,
            falls: 0,
            travel_clock: 0.,
            third_person: false,
            crossing_jump: false,
            lateral_exit: false,
        }
    }
}
impl Player {
    /// Feet take contact immediately. The bag and coat continue through
    /// the last part of the arc if the far bank is higher than takeoff.
    pub fn action_phase(&self) -> [Option<f32>; 2] {
        let now = (!self.grounded).then(|| {
            ((self.launch_speed - self.vy) / (2. * self.launch_speed.max(0.1))).clamp(0., 1.)
        });
        [now, now.or(self.trailing)]
    }
    pub fn absolute(&self) -> [f64; 2] {
        let [x, _, z] = self.location();
        [
            self.origin[0] as f64 + f64::from(x),
            self.origin[1] as f64 + f64::from(z),
        ]
    }
    pub fn location(&self) -> P {
        if self.driving { self.car.pos } else { self.pos }
    }
    pub fn heading(&self) -> f32 {
        if self.driving { self.car.yaw } else { self.yaw }
    }
    pub fn near_car(&self) -> bool {
        (self.pos[0] - self.car.pos[0]).hypot(self.pos[2] - self.car.pos[2]) < 3.65
    }
    /// World coordinates decide the district even on the way back from
    /// a long drive. A floating-origin shift never changes the lens.
    pub fn zone(&self) -> usize {
        let [x, z] = self.absolute();
        if self.driving || (48. ..=159.).contains(&x) && (-94. ..40.).contains(&z) {
            1
        } else if (40. ..=84.).contains(&z) && (-23. ..25.).contains(&x) {
            2
        } else if (40. ..=84.).contains(&z) && (25. ..=83.).contains(&x) {
            3
        } else {
            0
        }
    }
    pub fn side_on(&self) -> bool {
        if self.origin != [0; 2] {
            return false;
        }
        !self.driving && (self.pos[2] - MILL[2]).abs() < 1.68 && self.pos[0].abs() < 6.64
    }
    pub fn show_actor(&self) -> bool {
        !self.driving
            && (self.pose == Some(2)
                || self.pose.is_none() && (self.third_person || self.side_on()))
    }
    pub fn stage(&mut self, which: usize, frozen: bool) {
        self.pose = frozen.then_some(which);
        self.paused = false;
        self.pos = PANEL[which];
        self.grounded = true;
        self.driving = which == 1;
        self.vy = 0.;
        self.launch_speed = 3.56;
        self.trailing = None;
        self.yaw = PI;
        self.speed = 0.;
        self.braking = false;
        self.orbit = 0.;
        self.orbit_pitch = 0.;
        self.orbit_hold = 0.;
        self.follow = 0.;
        self.boom = 1.;
        self.pitch = -0.144;
        self.third_person = which == 2 && !frozen;
        self.lateral_exit = false;
        self.crossing_jump = false;
        self.offset = 0.;
        match which {
            1 => {
                self.drive = Dynamics::default();
                self.car = Kart::new(0, Some(0), BEND, PI);
                if frozen {
                    self.car.speed = 13.0;
                }
            }
            2 => {
                self.pos[0] = -2.02;
                self.yaw = FRAC_PI_2;
                if frozen {
                    // Derive the review pose from sixteen actual fixed ticks
                    // at the default approach speed, with the live gravity.
                    self.vy = 3.56;
                    self.speed = 7.65;
                    for _ in 0..16 {
                        self.pos[0] += self.speed / 60.;
                        self.vy -= 13. / 60.;
                        self.pos[1] += self.vy / 60.;
                    }
                    self.grounded = false;
                    self.crossing_jump = true;
                }
            }
            3 => {
                self.pitch = -0.091;
            }
            _ => {}
        }
        self.checkpoint = if which == 2 {
            [-2.02, 0., MILL[2]]
        } else {
            self.pos
        };
        self.visited |= 1 << which;
    }
    fn chase_angle(&self) -> f32 {
        let body = self.drive.suspension;
        let offset = self.orbit + self.follow;
        (self.orbit_pitch - body.grade * offset.cos() + body.camber * offset.sin())
            .clamp(-0.15, 1.05)
    }
    fn clear_boom(&self, layout: &Layout) -> f32 {
        let [x, y, z] = self.car.pos;
        let (s, c) = (self.car.yaw + self.orbit + self.follow).sin_cos();
        let rise = self.chase_angle();
        let mut fraction = 0.;
        for step in 1..=58 {
            let t = step as f32 / 58.;
            let d = 7.86 * rise.cos() * t;
            let (u, v) = (x - s * d + 0.125 * c, z - c * d - 0.125 * s);
            let height = y + 1.50 + (0.33 + 7.86 * rise.sin()) * t;
            if !layout.obstacle_free(u, v, 0., [0.19; 2])
                || (self.origin == [0; 2] && !layout.crown.clear(u, height, v))
                || layout
                    .floor(u, v)
                    .is_some_and(|ground| ground + 0.23 > height)
            {
                break;
            }
            fraction = t;
        }
        fraction
    }
    pub fn camera(&self, layout: &Layout) -> CameraPose {
        if let Some(i) = self.pose {
            return layout.world.camera(i, self.offset);
        }
        if self.origin == [0; 2]
            && !self.driving
            && (self.pos[2] - MILL[2]).abs() < 1.68
            && self.pos[0].abs() < 10.25
        {
            let mut view = layout.world.camera(2, 0.);
            let [x, y, z] = self.pos;
            let follow = (x - 0.02) * 0.43;
            view.eye[0] += follow;
            view.target[0] += follow;
            // Keep the crossing in profile until landing, then arc behind the
            // traveller before giving the normal walking camera control.
            let t = ease((x.abs() - 2.35) / 7.90);
            let (s, c) = self.heading().sin_cos();
            let chase = self.third_person;
            let eye = if chase {
                [
                    x - 3.86 * s,
                    y + 1.595 - self.pitch.tan() * 3.86,
                    z - 3.86 * c,
                ]
            } else {
                [x, y + 1.64, z]
            };
            let aim = if chase {
                [
                    eye[0] + 5.75 * s,
                    eye[1] + self.pitch.tan() * 5.75 - 0.19,
                    eye[2] + 5.75 * c,
                ]
            } else {
                [
                    eye[0] + 12. * s,
                    eye[1] + self.pitch.tan() * 12.,
                    eye[2] + 12. * c,
                ]
            };
            view.eye = std::array::from_fn(|i| view.eye[i] + t * (eye[i] - view.eye[i]));
            view.target = std::array::from_fn(|i| view.target[i] + t * (aim[i] - view.target[i]));
            view.fov_y_deg += t * ((if chase { 48. } else { 44. }) - view.fov_y_deg);
            // The profile can look across water, but must stop before
            // an actual floor or solid. Include off-axis mouse input.
            let pivot = [x, y + 1.49, z];
            for i in 1..=64 {
                let t = i as f32 / 64.;
                let at = |q: f32| -> P {
                    std::array::from_fn(|j| pivot[j] + (view.eye[j] - pivot[j]) * q)
                };
                let [u, h, v] = at(t);
                if !layout.obstacle_free(u, v, 0., [0.12; 2])
                    || layout.floor(u, v).is_some_and(|g| g + 0.12 > h)
                {
                    view.eye = at(t - 1. / 64.);
                    view.target = if chase { pivot } else { aim };
                    break;
                }
            }
            return view;
        }
        let [x, y, z] = self.location();
        let (s, c) = self.heading().sin_cos();
        if self.driving {
            let (s, c) = (self.car.yaw + self.orbit + self.follow).sin_cos();
            let rise = self.chase_angle();
            if self.third_person {
                // A low bonnet view. Mouse panning turns the driver's
                // sightline without adding steering input.
                let (fs, fc) = self.car.yaw.sin_cos();
                let eye = [
                    x + fs * 0.92,
                    y + 1.24 + self.drive.suspension.grade.sin() * 0.92,
                    z + fc * 0.92,
                ];
                return CameraPose {
                    eye,
                    target: [
                        eye[0] + s * 12.,
                        eye[1] - 12. * (rise + 0.07).tan(),
                        eye[2] + c * 12.,
                    ],
                    fov_y_deg: 62.,
                    ..Default::default()
                };
            }
            let reach = self.boom.min(self.clear_boom(layout));
            let radius = 7.86 * rise.cos() * reach;
            let squeeze = 1. - reach;
            let mut lift = 3.45 * ease((squeeze - 0.18) / 0.82) * (1. - ease((rise - 0.08) / 0.42));
            if self.origin == [0; 2] {
                let ground = y + 1.50 + (0.33 + 7.86 * rise.sin()) * reach;
                let (u, v) = (x - s * radius + 0.125 * c, z - c * radius - 0.125 * s);
                while lift > 0. && !layout.crown.clear(u, ground + lift, v) {
                    lift = (lift - 0.12).max(0.);
                }
            }
            let lead = (5.4 - 5.0 * squeeze) * rise.cos();
            return CameraPose {
                eye: [
                    x - s * radius + 0.125 * c,
                    y + 1.5 + (0.33 + rise.sin() * 7.86) * reach + lift,
                    z - c * radius - 0.125 * s,
                ],
                target: [
                    x + lead * s + 0.125 * c,
                    y + 0.4 - 5.4 * rise.sin() * (1. - squeeze),
                    z + lead * c - 0.125 * s,
                ],
                fov_y_deg: 32. + self.car.speed.abs().min(27.) * 0.15 + squeeze * 25.,
                ..Default::default()
            };
        }
        let eye = if self.third_person {
            // Sweep the camera arm in world space. Keep the final point on
            // the actor's side of any wall, trunk, guardrail or rising bank.
            let mut eye = [x, y + 1.595, z];
            for i in 1..=64 {
                let t = i as f32 / 64.;
                let (u, v) = (x - s * 3.86 * t, z - c * 3.86 * t);
                let height = y + 1.595 - self.pitch.tan() * 3.86 * t;
                if !layout.permits(self, u, v)
                    || self.origin == [0; 2] && !layout.crown.clear(u, height, v)
                    || layout
                        .floor(u, v)
                        .is_some_and(|ground| ground + 0.21 > height)
                {
                    break;
                }
                eye = [u, height, v];
            }
            eye
        } else {
            [x, y + if self.zone() == 3 { 2.08 } else { 1.64 }, z]
        };
        let depth = if self.third_person { 5.75 } else { 12. };
        let aim = if self.third_person {
            eye[1] + self.pitch.tan() * depth - 0.19
        } else {
            eye[1] + self.pitch.tan() * depth
        };
        CameraPose {
            eye,
            target: [eye[0] + s * depth, aim, eye[2] + c * depth],
            fov_y_deg: if self.third_person {
                48.
            } else if self.zone() == 3 {
                45.
            } else {
                44.
            },
            ..Default::default()
        }
    }
}
#[derive(Clone, Copy)]
struct Actions {
    look_x: ActionId,
    look_y: ActionId,
    grab: ActionId,
    sens: F32Param,
    accel: F32Param,
    brake_force: F32Param,
    lock: F32Param,
    side: ActionId,
    forward: ActionId,
    turn: ActionId,
    steering: ActionId,
    tilt: ActionId,
    jump: ActionId,
    enter: ActionId,
    pause: ActionId,
    view: ActionId,
    run: ActionId,
    moments: [ActionId; 4],
    walk: F32Param,
    leap: F32Param,
}

pub struct CinematicIslesKitPlugin;
impl KitPlugin for CinematicIslesKitPlugin {
    fn name(&self) -> &'static str {
        "cinematic-isles"
    }
    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }
    fn build(&self, k: &mut PluginContext) -> Result<(), PluginError> {
        k.pointer_lock();
        let a = Actions {
            look_x: k.action(ActionDef::axis("look_x", &["mouse:dx"])?),
            look_y: k.action(ActionDef::axis("look_y", &["mouse:dy"])?),
            grab: k.action(ActionDef::button("grab", &["mouse:0"])?),
            sens: k.param_f32(
                ParamDef::f32("kit.cinematic_isles.mouse_sensitivity", 0.0025).range(0.0004, 0.012),
            )?,
            accel: k.param_f32(
                ParamDef::f32("kit.cinematic_isles.acceleration", 6.25).range(3., 11.),
            )?,
            brake_force: k
                .param_f32(ParamDef::f32("kit.cinematic_isles.braking", 10.4).range(5., 15.))?,
            lock: k.param_f32(
                ParamDef::f32("kit.cinematic_isles.steering_angle", 0.555).range(0.32, 0.68),
            )?,
            side: k.action(ActionDef::axis(
                "strafe",
                &["keys:KeyA/KeyD", "pad:axis:0"],
            )?),
            forward: k.action(ActionDef::axis(
                "forward",
                &["keys:KeyW/KeyS", "keys:ArrowUp/ArrowDown", "pad:axis:1"],
            )?),
            steering: k.action(ActionDef::axis("steering", &["keys:ArrowLeft/ArrowRight"])?),
            turn: k.action(ActionDef::axis("turn", &["pad:axis:2"])?),
            tilt: k.action(ActionDef::axis(
                "tilt",
                &["keys:PageUp/PageDown", "pad:axis:3"],
            )?),
            jump: k.action(ActionDef::button("jump", &["key:Space", "pad:button:0"])?),
            enter: k.action(ActionDef::button("enter", &["key:KeyE", "pad:button:2"])?),
            view: k.action(ActionDef::button("view", &["key:KeyV", "pad:button:3"])?),
            pause: k.action(ActionDef::button(
                "pause",
                &["key:KeyP", "key:Escape", "pad:button:9"],
            )?),
            run: k.action(ActionDef::button(
                "run",
                &["key:ShiftLeft", "pad:button:5"],
            )?),
            moments: [
                k.action(ActionDef::button("overlook", &["key:Digit1"])?),
                k.action(ActionDef::button("bend", &["key:Digit2"])?),
                k.action(ActionDef::button("mill", &["key:Digit3"])?),
                k.action(ActionDef::button("market", &["key:Digit4"])?),
            ],
            walk: k
                .param_f32(ParamDef::f32("kit.cinematic_isles.walk_speed", 5.2).range(3., 9.))?,
            leap: k
                .param_f32(ParamDef::f32("kit.cinematic_isles.jump_speed", 3.56).range(3., 8.))?,
        };
        k.resource(a);
        k.resource(Player::default());
        k.system(SystemDesc::new("valdora.walk", Stage::Update, tick));
        k.touch_controls(
            TouchLayout::new()
                .stick(
                    Stick::two_axis("walk", "strafe", "forward")
                        .dynamic(Zone::LEFT_HALF)
                        .label("Walk"),
                )
                .stick(
                    Stick::two_axis("look", "turn", "tilt")
                        .fixed()
                        .at(Anchor::BottomRight, 31., 17.)
                        .label("Look"),
                )
                .button(Button::tap("jump", "jump", "Jump").primary().at(
                    Anchor::BottomRight,
                    4.,
                    8.,
                ))
                .button(Button::tap("enter", "enter", "Drive").at(Anchor::BottomRight, 5., 29.))
                .pause("pause"),
        )?;
        Ok(())
    }
}
pub fn configure(app: &mut App, src: &'static str) -> Result<(), String> {
    configure_region(app, src, true)
}
pub fn configure_region(
    app: &mut App,
    src: &'static str,
    include_uplands: bool,
) -> Result<(), String> {
    let spec = evani_world_engram::attribute("data-evani-world");
    let mut world = WorldSpec::parse(spec.as_deref().unwrap_or(src))?;
    if let Some(raw) = evani_world_engram::attribute("data-evani-seed") {
        world.seed = raw
            .parse::<u32>()
            .map_err(|_| "seed must be an unsigned 32-bit integer")?;
    }
    let country =
        include_uplands.then(|| evani_world_engram::uplands::Country::new(world.seed, &upland));
    let track = world.track()?;
    let mut hero = Player::default();
    let shot = evani_world_engram::attribute("data-evani-shot");
    if let Some(k) = ["A", "B", "C", "D"]
        .iter()
        .position(|v| Some(*v) == shot.as_deref())
    {
        hero.stage(k, true);
        hero.offset = evani_world_engram::attribute("data-evani-offset")
            .and_then(|s| s.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(0.)
            .clamp(-1.5, 1.5);
    }
    let mut layout = Layout {
        #[cfg(feature = "expanse")]
        range: None,
        solids: Contacts::default(),
        crown: Canopy::default(),
        district: None,
        road_surface: None,
        submerged: None,
        barriers: vec![],
        world,
        country,
        track,
    };
    layout.survey();
    app.world.insert_resource(layout);
    evani_core::pointer_lock::request(&app.world);
    app.world.insert_resource(hero);
    app.context("cinematic-isles")
        .data_file("valdora.world", src);
    Ok(())
}
fn tick(world: &mut World) {
    #[cfg(feature = "expanse")]
    if let Some(mut map) = world.try_res_mut::<Layout>()
        && map.range.is_some()
    {
        let a = *world.res::<Actions>();
        let home = a
            .moments
            .iter()
            .any(|id| world.res::<Input>().just_pressed(*id));
        map.travel_window(&mut world.res_mut::<Player>(), home);
    }
    advance(world);
}
fn advance(world: &mut World) {
    let Some(layout) = world.try_res::<Layout>() else {
        return;
    };
    let a = *world.res::<Actions>();
    let input = world.res::<Input>();
    let (side, go, turn, tilt) = (
        input.value(a.side),
        -input.value(a.forward),
        input.value(a.turn),
        -input.value(a.tilt),
    );
    let (jump, enter, view, run, pause) = (
        input.just_pressed(a.jump),
        input.just_pressed(a.enter),
        input.just_pressed(a.view),
        input.down(a.run),
        input.just_pressed(a.pause),
    );
    let key = a.moments.iter().position(|id| input.just_pressed(*id));
    let cfg = world.res::<ParamRegistry>();
    let dt = world.res::<Time>().fixed_dt;
    let mut p = world.res_mut::<Player>();
    if let Some(i) = key {
        p.stage(i, false);
        return;
    }
    use evani_core::pointer_lock::{LockLoss, PointerLock};
    let loss = world.res_mut::<PointerLock>().take_loss();
    if matches!(
        loss,
        Some(LockLoss::Escape | LockLoss::Blur | LockLoss::Hidden)
    ) {
        p.paused = true;
    } else if pause || (p.paused && input.just_pressed(a.grab)) {
        p.paused = !p.paused;
    }
    if p.paused {
        evani_core::pointer_lock::release(world);
        return;
    }
    // A denied lock still has a useful drag fallback. Re-arm only on
    // an intentional press, avoiding unsolicited browser prompts.
    if !world.res::<PointerLock>().refused() || input.just_pressed(a.grab) {
        evani_core::pointer_lock::request(world);
    }
    let steer = input.value(a.steering);
    let look_stick = turn;
    let turn = if p.driving {
        steer
    } else {
        (turn + steer).clamp(-1., 1.)
    };
    let look = if evani_core::pointer_lock::locked(world) || input.down(a.grab) {
        cfg.f32(a.sens)
    } else {
        0.
    };
    let (look_x, look_y) = (input.value(a.look_x) * look, input.value(a.look_y) * look);
    if p.pose.is_some()
        && (side.abs() + go.abs() + turn.abs() + tilt.abs() + look_x.abs() + look_y.abs() < 0.03)
        && !(jump || enter || view)
    {
        return;
    }
    p.pose = None;
    p.travel_clock += dt;
    if view {
        p.third_person = !p.third_person;
    }
    if enter {
        if p.driving {
            p.driving = false;
            let [x, _, z] = p.car.pos;
            let (s, c) = p.car.yaw.sin_cos();
            let side =
                |(scale, rear): (f32, f32)| (x + scale * c - s * rear, z - scale * s - c * rear);
            let Some((x, z)) = [
                (1.94, 0.52),
                (-1.94, 0.52),
                (1.43, 0.),
                (-1.43, 0.),
                (1.22, 0.),
                (-1.22, 0.),
                (0., 2.55),
                (0., -2.55),
            ]
            .into_iter()
            .map(side)
            .find(|&(x, z)| {
                layout.permits(&p, x, z)
                    && layout
                        .floor(x, z)
                        .is_some_and(|h| layout.clear_entry(p.car.pos, [x, h, z]))
            }) else {
                p.driving = true;
                return;
            };
            p.pos = [x, layout.floor(x, z).unwrap_or(5.), z];
            p.checkpoint = p.pos;
            p.yaw = p.car.yaw;
            p.grounded = true;
            p.vy = 0.;
            let p = &mut *p;
            p.drive.park(&mut p.car);
            p.third_person = false;
            p.orbit = 0.;
            p.orbit_pitch = 0.;
            p.follow = 0.;
        } else if p.near_car() && p.grounded && layout.clear_entry(p.car.pos, p.pos) {
            p.driving = true;
        }
    }
    if p.driving {
        let steer = (side + turn).clamp(-1., 1.);
        let ctrl = Controls {
            steer,
            throttle: go.max(0.),
            brake: (-go).max(0.),
            drift: input.down(a.jump),
            item: false,
        };
        let spec = Chassis {
            steering_limit: cfg.f32(a.lock),
            acceleration: cfg.f32(a.accel),
            brake: cfg.f32(a.brake_force),
            ..Default::default()
        };
        let p = &mut *p;
        let delta = p.drive.drive(&mut p.car, ctrl, &spec, &*layout, dt);
        p.travel += f64::from(delta);
        p.drove |= p.travel.abs() > 2.;
        p.braking = p.drive.braking;
        p.visited |= 2;
        if look_x.abs() + look_y.abs() > 0.00001 || tilt.abs() > 0.05 || look_stick.abs() > 0.05 {
            let yaw = p.orbit - look_x - look_stick * dt * 2.85;
            p.orbit = yaw.sin().atan2(yaw.cos());
            p.orbit_pitch = (p.orbit_pitch + look_y - tilt * dt).clamp(-0.15, 1.05);
            p.orbit_hold = 1.35;
        } else if p.orbit_hold > 0. {
            p.orbit_hold -= dt;
        } else if p.car.speed.abs() > 1.4 {
            p.orbit *= (-2.6 * dt).exp();
            p.orbit_pitch *= (-2.6 * dt).exp();
        }
        let lag = (p.drive.turn_rate * 0.165 - p.drive.lateral * 0.018).clamp(-0.36, 0.36);
        p.follow += (lag - p.follow) * (1. - (-6.3 * dt).exp());
        let clear = p.clear_boom(&layout);
        p.boom = clear.min(p.boom + dt * 0.86);
        return;
    }
    p.yaw -= turn * 2. * dt + look_x;
    p.pitch = (p.pitch + tilt * dt - look_y).clamp(-1.26, 1.19);
    let (s, c) = p.yaw.sin_cos();
    let pace = cfg.f32(a.walk);
    let vel = if p.side_on() {
        pace * (7.65 / 5.2)
    } else if run {
        pace * 1.74
    } else {
        pace
    };
    let k = vel * dt / side.hypot(go).max(1.);
    let prev = p.pos;
    let mut dx = (s * go - c * side) * k;
    let mut dz = (c * go + s * side) * k;
    if side.abs() <= 0.05 || go.abs() >= 0.03 || turn.abs() > 0.05 || look_x.abs() > 0.002 {
        p.lateral_exit = false;
    }
    if (p.side_on() || p.lateral_exit) && side.abs() > 0.05 && go.abs() < 0.03 {
        p.lateral_exit = true;
        dx = side * k;
        dz = 0.;
        p.yaw = side.signum() * FRAC_PI_2;
    }
    let (x, z) = if layout.is_open() {
        (p.pos[0] + dx, p.pos[2] + dz)
    } else {
        (
            (p.pos[0] + dx).clamp(-113., 135.),
            (p.pos[2] + dz).clamp(-232., 82.),
        )
    };
    if layout.permits(&p, x, p.pos[2]) {
        p.pos[0] = x;
    }
    if layout.permits(&p, p.pos[0], z) {
        p.pos[2] = z;
    }
    let step = (p.pos[0] - prev[0]).hypot(p.pos[2] - prev[2]);
    p.distance += step;
    p.speed = step / dt.max(0.001);
    p.trailing = p.trailing.map(|t| t + dt * 1.72).filter(|t| *t < 1.);
    if p.grounded && jump {
        p.vy = cfg.f32(a.leap);
        p.launch_speed = p.vy;
        p.trailing = None;
        p.grounded = false;
        p.crossing_jump =
            p.origin == [0; 2] && p.pos[0] < -EDGE && (p.pos[2] - MILL[2]).abs() < 1.6;
    }
    p.vy -= 13. * dt;
    p.pos[1] += p.vy * dt;
    if let Some(h) = layout.floor(p.pos[0], p.pos[2]) {
        if p.grounded || (p.vy <= 0. && p.pos[1] <= h && p.pos[1] >= h - 0.65) {
            if !p.grounded {
                p.trailing = p.action_phase()[0].filter(|t| *t < 1.);
            }
            p.pos[1] = h;
            p.vy = 0.;
            p.grounded = true;
            if p.crossing_jump && p.pos[0] >= EDGE && p.side_on() {
                p.jumped = true;
                p.third_person = true;
            }
            p.crossing_jump = false;
            if p.origin != [0; 2] || (p.pos[2] - MILL[2]).abs() > 2. || p.pos[0].abs() > 1.79 {
                p.checkpoint = p.pos;
            }
        }
    } else {
        p.grounded = false;
    }
    if p.pos[1] < p.checkpoint[1] - 3.4 {
        p.pos = p.checkpoint;
        p.vy = 0.;
        p.grounded = true;
        p.crossing_jump = false;
        p.falls += 1;
    }
    let area = p.zone();
    p.visited |= 1 << area;
}
