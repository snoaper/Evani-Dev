//! Driving (arcade car): throttle, steering, brake and handbrake, with a
//! chase camera. The start of a racing or driving game.
//!
//! * W (or the pad's right trigger) is the throttle; S (or the left trigger)
//!   brakes, then reverses; A D or the left stick steer; Space is the
//!   handbrake.
//! * The car itself, how it drives and its parameters are [`crate::car`]
//!   (Get in and out drives the same car); all this file adds is the keys,
//!   the touch controls and the script of the automatic run.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::ParamRegistry;
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchLayout};
use evani_physics::bodies::V3;

pub use crate::car::{CAM_FOLLOW, CAM_LAG, CORNER_R, CORNER_X, CORNER_Z, Car, Controls, Drive};
use crate::car::{BRAKE, COAST, GAS, Tune, View};
use crate::camera::{Chase, action};
use crate::telemetry::Player;
use crate::zone::Zone;
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the car starts: a long run-up to the boxes ahead.
pub const START: V3 = [0.0, 0.0, -22.0];

/// The driving actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub steer: ActionId,
    pub throttle: ActionId,
    pub brake: ActionId,
    pub handbrake: ActionId,
}

/// The starter's state.
pub struct Driving {
    actions: Actions,
    tune: Tune,
    pub car: Car,
    pub cam: Chase,
    view: View,
    /// The run's fastest speed ahead, in reverse and sideways (m/s).
    top_speed: f32,
    reverse_top: f32,
    slide_top: f32,
}

/// The touch layout: a steering stick on the left; Gas, Brake and Handbrake
/// on the right; the pause button.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::horizontal("steer", "steer").at(Anchor::BottomLeft, 8.0, 16.0).label("Steer"))
        .button(Button::hold("gas", "throttle", "Gas").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("brake", "brake", "Brake").at(Anchor::BottomRight, 20.0, 6.0))
        .button(Button::hold("handbrake", "handbrake", "Hand").at(Anchor::BottomRight, 4.0, 28.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.driving.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Driving, PluginError> {
    let actions = Actions {
        steer: action(kit, ActionDef::axis("steer", &["keys:KeyA/KeyD", "keys:ArrowLeft/ArrowRight", "pad:axis:0"]), "Steer left and right.")?,
        throttle: action(kit, ActionDef::button("throttle", &["key:KeyW", "key:ArrowUp", "pad:button:7"]), "Throttle (brakes a car that is backing).")?,
        brake: action(kit, ActionDef::button("brake", &["key:KeyS", "key:ArrowDown", "pad:button:6"]), "Brake, then reverse.")?,
        handbrake: action(kit, ActionDef::button("handbrake", &["key:Space", "pad:button:0"]), "Handbrake: the rear wheels lock and the rear slides.")?,
    };
    kit.touch_controls(touch_layout())?;
    let tune = crate::car::tune(kit, &format!("{prefix}.driving"))?;
    Ok(Driving { actions, tune, car: Car::at(START, 0.0), cam: Chase::behind(START, 0.0), view: View::default(), top_speed: 0.0, reverse_top: 0.0, slide_top: 0.0 })
}

/// The automatic run, in its six parts ([`SCRIPT`]): it stands; full
/// throttle down the lane into the low box, the tall box and the pyramid,
/// which it shoves and knocks over and which slow it; the brake holds it to a
/// stop and backs it up; the throttle brakes the backing car and drives it
/// off to the right; the handbrake swings its rear out into a slide; it
/// coasts to a stop.
pub const PARTS: [u32; 6] = [20, 165, 110, 70, 30, 150];

/// [`PARTS`]: the controls of each.
const SCRIPT: &[(u32, Controls)] = &[
    (PARTS[0], COAST),
    (PARTS[1], GAS),
    (PARTS[2], BRAKE),
    (PARTS[3], Controls { steer: 1.0, ..GAS }),
    (PARTS[4], Controls { steer: 1.0, handbrake: true, ..COAST }),
    (PARTS[5], COAST),
];

impl Mechanic for Driving {
    fn id(&self) -> &'static str {
        "driving"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.car = Car::at(START, 0.0);
        self.cam = Chase::behind(START, 0.0);
        (self.top_speed, self.reverse_top, self.slide_top) = (0.0, 0.0, 0.0);
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, lag) = {
            let r = s.world.res::<ParamRegistry>();
            self.view = self.tune.view(&r);
            (self.tune.values(&r), self.tune.lags(&r))
        };
        let controls = match s.auto {
            Some(step) => script_at(SCRIPT, step).unwrap_or_default(),
            None => {
                let i = s.world.res::<Input>();
                let a = self.actions;
                Controls { steer: i.value(a.steer), throttle: i.value(a.throttle), brake: i.value(a.brake), handbrake: i.down(a.handbrake) }
            }
        };
        self.car.step(s.zone, &controls, &t, s.dt);
        let speed = self.car.forward_speed();
        self.top_speed = self.top_speed.max(speed);
        self.reverse_top = self.reverse_top.max(-speed);
        self.slide_top = self.slide_top.max(self.car.slide_speed().abs());
        self.cam.follow_split(self.car.pos, self.car.yaw, lag[0], lag[1], s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.car.pos, on_box: self.car.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.view.pose(&self.cam);
        self.view.draw(d.rw, &d.paint, &self.car);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        vec![("top_speed", self.top_speed), ("reverse_top", self.reverse_top), ("slide_top", self.slide_top), ("speed", self.car.forward_speed()), ("slide", self.car.slide_speed()), ("heading", self.car.yaw)]
    }
}
