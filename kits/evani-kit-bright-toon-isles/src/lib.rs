//! Fixed-step walking and driving for the Bright Toon Islets demo.
use evani_core::camera::CameraPose;
use evani_core::ecs::{Stage, SystemDesc, World};
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{KitPlugin, PluginContext, PluginError};
use evani_core::time::Time;
use evani_core::touch::{Anchor, Button, Stick, TouchLayout, Zone};
use evani_kit_kart_racer::Tune;
use evani_kit_kart_racer::kart::{self, Controls, Kart};
use evani_world_engram::Definition;

mod banks;
#[cfg(feature = "expanse")]
mod drive;
#[cfg(feature = "expanse")]
pub mod frontier;
#[cfg(feature = "gallery")]
pub mod gallery;
pub use banks::bank_walls;
mod layout;
mod paths;
mod solids;
pub use paths::plan;
pub use solids::ScenerySolids;

pub use layout::{
    COINS, CROSSING_POOL_END, CROSSING_Z, HILL_CENTER, HILL_RADII, KART_START, LEDGES, Layout,
    POOL_X, POOL_Z, SPAWN, floor, overlook_height,
};

pub struct Player {
    pub pos: [f32; 3],
    pub yaw: f32,
    pub vy: f32,
    prior_framing: bool,
    authored_start: bool,
    grounded: bool,
    safe: [f32; 3],
    #[cfg(feature = "expanse")]
    pub dynamics: evani_kit_kart_racer::touring::Dynamics,
    orbit: f32,
    pitch: f32,
    pub kart: Kart,
    /// Signed axle travel in metres, independent of decorative tyre diameter.
    pub axle_travel: f64,
    pub driving: bool,
    pub coins: [bool; COINS.len()],
    pub viewpoint: Option<usize>,
    pub paused: bool,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            pos: SPAWN,
            yaw: -0.79,
            vy: 0.0,
            prior_framing: false,
            authored_start: true,
            grounded: true,
            safe: SPAWN,
            axle_travel: 0.,
            #[cfg(feature = "expanse")]
            dynamics: Default::default(),
            orbit: 0.,
            pitch: 0.,
            kart: Kart::new(0, Some(0), KART_START, 0.0),
            driving: false,
            coins: [false; COINS.len()],
            viewpoint: None,
            paused: false,
        }
    }
}

impl Player {
    fn circuit_interact(&mut self, ground: impl Fn(f32, f32) -> Option<f32>) {
        let [x, _, z] = self.kart.pos;
        if self.driving {
            if let Some(y) = ground(x + 1.3, z) {
                self.driving = false;
                self.pos = [x + 1.3, y, z];
                self.yaw = self.kart.yaw;
            }
        } else if (self.pos[0] - x).hypot(self.pos[2] - z) < 3.7 {
            self.driving = true;
        }
    }

    /// Stage a repeatable camera moment without changing the course. Movement
    /// or interaction returns control to the same physics controller.
    pub fn from_world(w: &Definition, shot: Option<&str>) -> Self {
        let mut p = Self::default();
        p.pos[1] = world_floor(w, SPAWN[0], SPAWN[2]).unwrap_or(SPAWN[1]);
        p.authored_start = w.generator.is_none() && p.pos == SPAWN;
        p.safe = p.pos;
        match shot {
            Some("A") => p.viewpoint = Some(0),
            Some("B") => {
                p.viewpoint = Some(1);
                p.driving = true;
            }
            Some("C") => {
                p.pos = [-5.62, 1.63, CROSSING_Z];
                p.yaw = std::f32::consts::FRAC_PI_2;
                p.grounded = false;
                p.vy = 0.25;
                p.viewpoint = Some(2);
            }
            Some("D") => {
                p.pos = [13.42, 0.0, 27.56];
                p.yaw = -0.42;
                p.viewpoint = Some(3);
                p.safe = p.pos;
            }
            _ => {}
        }
        p
    }

    fn at_start(&self) -> bool {
        self.authored_start
            && !self.driving
            && self.pos[0] == SPAWN[0]
            && self.pos[2] == SPAWN[2]
            && self.pitch == 0.
            && self.yaw == -0.79
    }

    /// Keep the chase camera on the player's side of the hill or house
    /// when turning around near a wall. Framed reference views stay fixed.
    pub fn walking_camera(&self, w: &Definition, solids: &ScenerySolids) -> CameraPose {
        let mut pose = self.camera();
        if self.driving || self.viewpoint.is_some() || self.at_start() {
            return pose;
        }
        let [x, y, z] = self.pos;
        // A wall immediately behind the actor can collapse the boom to
        // zero. The origin must stay above the head in that case.
        let origin = [x, y + 2.17, z];
        let at = |t: f32| std::array::from_fn(|i| origin[i] + (pose.eye[i] - origin[i]) * t);
        for n in 1..=24 {
            let probe = at(n as f32 / 24.);
            if solids.blocks(probe)
                || world_floor(w, probe[0], probe[2]).is_some_and(|h| h + 0.14 > probe[1])
            {
                pose.eye = at((n - 1) as f32 / 24.);
                break;
            }
        }
        pose
    }

    /// Probe the same finished surface and oriented parcel walls as movement.
    #[cfg(feature = "expanse")]
    pub fn chase(&self, world: &World, w: &Definition, solids: &ScenerySolids) -> CameraPose {
        let Some(region) = world.try_res::<frontier::Region>() else {
            return self.walking_camera(w, solids);
        };
        let mut pose = self.camera();
        if self.viewpoint.is_some() || self.at_start() {
            pose.eye = frontier::anchor(world, pose.eye);
            pose.target = frontier::anchor(world, pose.target);
            return pose;
        }
        let [x, y, z] = if self.driving {
            self.kart.pos
        } else {
            self.pos
        };
        let origin = [x, y + 2.17, z];
        let at = |t: f32| std::array::from_fn(|i| origin[i] + (pose.eye[i] - origin[i]) * t);
        for j in 1..=28 {
            let q = at(j as f32 / 28.);
            let obstacle = if let Some(p) = region.original(q) {
                solids.blocks(p)
            } else {
                region.occupied(q, 0.186)
            };
            if obstacle
                || finished_floor(world, Some(w), q[0], q[2]).is_some_and(|h| h + 0.146 > q[1])
            {
                pose.eye = at((j - 1) as f32 / 28.);
                break;
            }
        }
        pose
    }

    pub fn camera(&self) -> CameraPose {
        let at_start = self.at_start();
        if let Some(view) = self
            .viewpoint
            .or(at_start.then_some(0))
            .and_then(|view| layout::reference_view(view, self.prior_framing))
        {
            return view;
        }
        let (eye, target, fov_y_deg) = {
            let [x, y, z] = if self.driving {
                self.kart.pos
            } else {
                self.pos
            };
            let (s, c) = if self.driving {
                self.kart.yaw + self.orbit
            } else {
                self.yaw
            }
            .sin_cos();
            let (back, height, lookahead) = if self.driving {
                (4.25, 1.64, 3.45)
            } else {
                (5.0, 2.9, 1.8)
            };
            (
                [x - s * back, y + height + self.pitch * back, z - c * back],
                [
                    x + s * lookahead,
                    y + 0.82 - self.pitch * lookahead,
                    z + c * lookahead,
                ],
                52.0,
            )
        };
        CameraPose {
            eye,
            target,
            fov_y_deg,
            ..CameraPose::default()
        }
    }
}

#[derive(Clone, Copy)]
struct Actions {
    look: [ActionId; 3],
    #[cfg(feature = "expanse")]
    engine: [F32Param; 2],
    #[cfg(feature = "expanse")]
    wayside: evani_core::params::BoolParam,
    sideways: ActionId,
    forward: ActionId,
    turn: ActionId,
    jump: ActionId,
    interact: ActionId,
    pause: ActionId,
    viewpoints: [ActionId; 4],
    speed: F32Param,
    jump_speed: F32Param,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct BrightToonIslesKitPlugin;

impl KitPlugin for BrightToonIslesKitPlugin {
    fn name(&self) -> &'static str {
        "bright-toon-isles"
    }

    fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
        let actions = Actions {
            look: [
                kit.action(ActionDef::axis("look_x", &["mouse:dx"])?),
                kit.action(ActionDef::axis("look_y", &["mouse:dy"])?),
                kit.action(ActionDef::button("grab", &["mouse:0"])?),
            ],
            #[cfg(feature = "expanse")]
            wayside: kit.param_bool(ParamDef::bool("kit.bright_toon_isles.wayside", true))?,
            #[cfg(feature = "expanse")]
            engine: [
                kit.param_f32(
                    ParamDef::f32("kit.bright_toon_isles.top_speed", 24.).range(5., 40.),
                )?,
                kit.param_f32(
                    ParamDef::f32("kit.bright_toon_isles.acceleration", 16.).range(3., 25.),
                )?,
            ],
            sideways: kit.action(ActionDef::axis(
                "strafe",
                &["keys:KeyA/KeyD", "pad:axis:0"],
            )?),
            forward: kit.action(ActionDef::axis(
                "forward",
                &["keys:KeyW/KeyS", "keys:ArrowUp/ArrowDown", "pad:axis:1"],
            )?),
            turn: kit.action(ActionDef::axis(
                "turn",
                &["keys:ArrowLeft/ArrowRight", "pad:axis:2"],
            )?),
            jump: kit.action(ActionDef::button("jump", &["key:Space", "pad:button:0"])?),
            interact: kit.action(ActionDef::button(
                "interact",
                &["key:KeyE", "pad:button:2"],
            )?),
            pause: kit.action(ActionDef::button("pause", &["key:Escape", "pad:button:9"])?),
            viewpoints: [
                kit.action(ActionDef::button("overlook", &["key:Digit1"])?),
                kit.action(ActionDef::button("road", &["key:Digit2"])?),
                kit.action(ActionDef::button("crossing", &["key:Digit3"])?),
                kit.action(ActionDef::button("square", &["key:Digit4"])?),
            ],
            speed: kit.param_f32(
                ParamDef::f32("kit.bright_toon_isles.walk_speed", 5.5).range(1.0, 9.0),
            )?,
            jump_speed: kit.param_f32(
                ParamDef::f32("kit.bright_toon_isles.jump_speed", 5.5).range(2.0, 9.0),
            )?,
        };
        kit.resource(actions);
        kit.resource(Layout::new().map_err(PluginError)?);
        kit.resource(Player::default());
        kit.system(SystemDesc::new(
            "bright_toon_isles.move",
            Stage::Update,
            movement,
        ));
        kit.touch_controls(
            TouchLayout::new()
                .stick(
                    Stick::two_axis("walk", "strafe", "forward")
                        .dynamic(Zone::LEFT_HALF)
                        .label("Move"),
                )
                .stick(
                    Stick::horizontal("view", "turn")
                        .fixed()
                        .at(Anchor::BottomRight, 31.0, 17.0)
                        .label("View"),
                )
                .button(Button::tap("jump", "jump", "Jump").primary().at(
                    Anchor::BottomRight,
                    4.0,
                    8.0,
                ))
                .button(Button::tap("interact", "interact", "Kart").at(
                    Anchor::BottomRight,
                    5.0,
                    29.0,
                ))
                .pause("pause"),
        )?;
        Ok(())
    }
}

fn movement(world: &mut World) {
    let a = *world.res::<Actions>();
    let input = world.res::<Input>();
    let (side, forward, turn) = (
        input.value(a.sideways),
        -input.value(a.forward),
        input.value(a.turn),
    );
    let (jump, interact, pause) = (
        input.state(a.jump).just_pressed,
        input.state(a.interact).just_pressed,
        input.state(a.pause).just_pressed,
    );
    let view = a
        .viewpoints
        .iter()
        .position(|&id| input.state(id).just_pressed);
    let drag = input.down(a.look[2]);
    let (mx, my) = if drag {
        (
            input.value(a.look[0]) * 0.0025,
            input.value(a.look[1]) * 0.0025,
        )
    } else {
        (0., 0.)
    };
    let handbrake = input.down(a.jump);
    drop(input);
    let dt = world.res::<Time>().fixed_dt;
    let params = world.res::<ParamRegistry>();
    let (speed, jump_speed) = (params.f32(a.speed), params.f32(a.jump_speed));
    #[cfg(feature = "expanse")]
    let [limit, power] = a.engine.map(|v| params.f32(v));
    drop(params);
    let layout = world.res::<Layout>();
    let mut p = world.res_mut::<Player>();
    let recipe = world.try_res::<Definition>();
    let ground = |x: f32, z: f32| finished_floor(world, recipe.as_deref(), x, z);
    if let Some(mut preview) = world.try_res_mut::<Preview>() {
        if pause
            || jump
            || interact
            || drag
            || view.is_some()
            || (side.abs() + forward.abs() + turn.abs()) > 0.05
        {
            preview.frozen = false;
        }
        if preview.frozen {
            return;
        }
    }
    if pause {
        p.paused = !p.paused;
    }
    if p.paused {
        return;
    }
    if let Some(view) = view {
        p.viewpoint = (p.viewpoint != Some(view)).then_some(view);
    }
    if drag || interact || jump || (side.abs() + forward.abs() + turn.abs()) > 0.05 {
        p.viewpoint = None;
    }
    p.pitch = (p.pitch + my).clamp(-0.15, 0.84);
    if p.driving {
        p.orbit = if drag {
            p.orbit - mx
        } else {
            p.orbit * (-6. * dt).exp()
        };
    } else {
        p.yaw -= mx;
        p.orbit = 0.;
    }
    #[cfg(feature = "expanse")]
    let zone = world.try_res::<frontier::Region>();
    #[cfg(feature = "expanse")]
    let obs = world.try_res::<ScenerySolids>();
    #[cfg(feature = "expanse")]
    let land = match (zone.as_deref(), recipe.as_deref(), obs.as_deref()) {
        (Some(region), Some(recipe), Some(obstacles)) => Some(drive::Land {
            world,
            region,
            recipe,
            obstacles,
        }),
        _ => None,
    };
    if interact {
        #[cfg(feature = "expanse")]
        if let Some(land) = land.as_ref() {
            land.interact(&mut p);
        } else {
            p.circuit_interact(ground);
        }
        #[cfg(not(feature = "expanse"))]
        p.circuit_interact(ground);
    }
    if p.driving {
        let controls = Controls {
            steer: side + turn,
            throttle: forward.max(0.0),
            brake: (-forward).max(0.0),
            drift: handbrake,
            item: false,
        };
        #[cfg(feature = "expanse")]
        if let Some(land) = land {
            land.advance(&mut p, controls, limit, power, dt);
            return;
        }
        kart::step(
            &mut p.kart,
            controls,
            &Tune::default(),
            &|s| 1.0 - s * 0.45,
            &layout.track,
            14.0,
            dt,
        );
        p.axle_travel += f64::from(p.kart.speed) * f64::from(dt);
        return;
    }
    p.yaw -= turn * 2.0 * dt;
    let (s, c) = p.yaw.sin_cos();
    let pace = speed * dt / side.hypot(forward).max(1.0);
    let last = p.pos;
    #[cfg(feature = "expanse")]
    let open = zone.is_some();
    #[cfg(not(feature = "expanse"))]
    let open = false;
    p.pos[0] += (s * forward - c * side) * pace;
    p.pos[2] += (c * forward + s * side) * pace;
    if !open {
        p.pos[0] = p.pos[0].clamp(-31., 42.);
        p.pos[2] = p.pos[2].clamp(-28., 39.);
    }
    if let Some(obs) = world.try_res::<ScenerySolids>() {
        #[cfg(feature = "expanse")]
        let car = p.kart.clone();
        let blocked = |q: [f32; 3]| {
            #[cfg(feature = "expanse")]
            if land
                .as_ref()
                .is_some_and(|land| land.parked(&car, q) && !land.parked(&car, last))
            {
                return true;
            }
            #[cfg(feature = "expanse")]
            if let Some(region) = zone.as_ref() {
                return match region.original(q) {
                    Some(original) => obs.blocks(original),
                    None => region.occupied(q, 0.221),
                };
            }
            obs.blocks(q)
        };
        if blocked([p.pos[0], last[1], last[2]]) {
            p.pos[0] = last[0];
        }
        if blocked(p.pos) {
            p.pos[2] = last[2];
        }
    }
    if p.grounded && jump {
        p.vy = jump_speed;
        p.grounded = false;
    }
    p.vy -= 14.0 * dt;
    p.pos[1] += p.vy * dt;
    let support = ground(p.pos[0], p.pos[2]);
    if let Some(y) = support {
        if (p.vy <= 0.0 && p.pos[1] <= y && p.pos[1] >= y - 0.75) || p.grounded {
            p.pos[1] = y;
            p.vy = 0.0;
            p.grounded = true;
            // Save a run-up on each landing instead of the last centimetre
            // of rock. A held key after a missed jump must have room to stop.
            if (p.pos[2] - CROSSING_Z).abs() > 1.54
                || !(LEDGES[0].east - 1.3..=LEDGES[1].west + 1.3).contains(&p.pos[0])
            {
                p.safe = p.pos;
            }
        }
    } else {
        p.grounded = false;
    }
    // An airborne player can pass under the far bank before reaching
    // the water reset depth. Compare to the actual local floor too.
    if !p.grounded && p.vy < 0. && support.map_or(p.pos[1] < -2.8, |y| p.pos[1] < y - 0.75) {
        p.pos = p.safe;
        p.vy = 0.0;
        p.grounded = true;
    }
    #[cfg(feature = "expanse")]
    if zone.as_ref().is_some_and(|r| r.original(p.pos).is_none()) {
        if p.grounded {
            p.safe = p.pos;
        }
        return;
    }
    for (i, coin) in COINS.iter().enumerate() {
        if (p.pos[0] - coin[0]).hypot(p.pos[2] - coin[2]) < 0.78
            && (p.pos[1] + 0.6 - coin[1]).abs() < 0.86
        {
            p.coins[i] = true;
        }
    }
}

pub struct Preview {
    pub frozen: bool,
}

/// The cliff-side district reserves a deeper inlet around the islands.
fn pool_start(w: &Definition) -> f32 {
    w.crossing_inlet.unwrap_or(16.95)
}
/// Local, unscaled elevation for tessellation, planting and movement.
pub fn local_height(w: &Definition, x: f32, z: f32) -> f32 {
    w.landform(x, z, overlook_height(x, z))
}

pub fn terrain_height(w: &Definition, x: f32, z: f32) -> f32 {
    local_height(w, w.river.unwarp(x, z), z) * w.relief
}

pub fn world_floor(w: &Definition, x: f32, z: f32) -> Option<f32> {
    let local = w.river.unwarp(x, z);
    if (-12.0..=-2.0).contains(&local) && z > pool_start(w) && z <= 16.95 {
        return None;
    }
    if z.abs() <= 1.6 {
        let bridge = w.crossing();
        let [[_, west], [_, east]] = bridge.landings(w.river);
        if (west..=east).contains(&x) && z.abs() <= bridge.spec.width * 0.5 {
            return Some(bridge.height(x));
        }
        if (-12.0..=-2.0).contains(&local) {
            return None;
        }
    }
    let y = floor(local, z)?;
    if (z - CROSSING_Z).abs() <= 1.54 && LEDGES.iter().any(|b| (b.west..=b.east).contains(&local)) {
        Some(y)
    } else {
        Some(w.landform(local, z, y) * w.relief)
    }
}

/// The movement and shadow systems share any finished paving and physical
/// voxel surfaces registered while assembling this particular instance.
pub fn finished_floor(world: &World, recipe: Option<&Definition>, x: f32, z: f32) -> Option<f32> {
    #[cfg(feature = "expanse")]
    let (x, z) = if let Some(r) = world.try_res::<frontier::Region>() {
        let local = [x, 0., z];
        match r.original(local) {
            Some([u, _, v]) => (u, v),
            None => return r.supports(local),
        }
    } else {
        (x, z)
    };
    let ground = recipe.map_or_else(|| floor(x, z), |w| world_floor(w, x, z));
    #[cfg(feature = "gallery")]
    let ground = if let Some(deck) = world.try_res::<gallery::DeckLevel>() {
        deck.ground(x, z, ground)
    } else {
        ground
    };
    let y = ground?;
    Some(
        world
            .try_res::<ScenerySolids>()
            .map_or(y, |s| s.paving_height(x, z, y)),
    )
}

pub fn configure(
    app: &mut evani_core::App,
    source: &'static str,
    style: &str,
) -> Result<(), String> {
    configure_seeded(app, source, style, None)
}

/// Parse before changing the ECS. Explicit definitions and generator requests
/// are distinct launch options so an edit cannot be silently overwritten.
pub fn launch_seed(value: Option<&str>, has_world: bool) -> Result<Option<u32>, String> {
    let Some(s) = value else { return Ok(None) };
    if has_world {
        return Err("Supply either ?seed= or ?world=, not both".into());
    }
    let invalid = "seed must be a decimal integer from 0 to 4294967295";
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(invalid.into());
    }
    s.parse().map(Some).map_err(|_| invalid.into())
}

pub fn configure_seeded(
    app: &mut evani_core::App,
    source: &'static str,
    style: &str,
    seed: Option<u32>,
) -> Result<(), String> {
    let w = resolve_world(source, style, seed)
        .inspect_err(|message| evani_world_engram::launch_error("trail-status", message))?;
    install_world(app, source, w);
    Ok(())
}

fn resolve_world(source: &str, style: &str, seed: Option<u32>) -> Result<Definition, String> {
    let query = evani_world_engram::attribute("data-evani-seed");
    let requested = launch_seed(
        query.as_deref(),
        evani_world_engram::attribute("data-evani-world").is_some(),
    )?;
    let recipe = Definition::load(source, style)?;
    match seed.or(requested) {
        Some(seed) => recipe.generated(seed),
        None => Ok(recipe),
    }
}

fn install_world(app: &mut evani_core::App, source: &'static str, w: Definition) {
    let layout = plan(&w);
    let solids = ScenerySolids::from_plan(&w, &layout);
    let shot = evani_world_engram::attribute("data-evani-shot");
    let staged = shot
        .as_deref()
        .filter(|s| matches!(*s, "A" | "B" | "C" | "D"));
    let mut player = Player::from_world(&w, staged);
    player.prior_framing =
        evani_world_engram::attribute("data-evani-framing").as_deref() == Some("prior");
    app.world.insert_resource(player);
    app.world.insert_resource(Preview {
        frozen: staged.is_some(),
    });
    app.world.insert_resource(layout);
    app.world.insert_resource(solids);
    app.world.insert_resource(w);
    app.context("bright-toon-isles")
        .data_file("isles.world", source);
}
