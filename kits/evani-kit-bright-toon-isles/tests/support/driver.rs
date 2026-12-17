use super::Player;
use evani_core::{
    App,
    input::{Input, KeyCode, RawEvent},
};
use std::f32::consts::{PI, TAU};
pub(crate) fn key(app: &App, button: &str, down: bool) {
    app.world.res_mut::<Input>().handle(&RawEvent::Key {
        code: KeyCode::new(button).unwrap_or_else(|| panic!("unknown test key {button}")),
        down,
    });
}
pub(crate) fn frames(app: &mut App, n: u32) {
    app.run_headless(n, 1000.0 / 60.0);
}
pub(crate) fn hold(app: &mut App, button: &str, n: u32) {
    key(app, button, true);
    frames(app, n);
    key(app, button, false);
    frames(app, 1);
}
pub(crate) fn position(app: &App) -> [f32; 3] {
    app.world.res::<Player>().pos
}
pub(crate) fn face(app: &mut App, yaw: f32) {
    let delta = (yaw - app.world.res::<Player>().yaw + PI).rem_euclid(TAU) - PI;
    let count = (delta.abs() * 30.).round() as u32;
    if count > 0 {
        hold(
            app,
            if delta > 0. {
                "ArrowLeft"
            } else {
                "ArrowRight"
            },
            count,
        );
    }
}
pub(crate) fn walk(app: &mut App, [x, z]: [f32; 2]) {
    for _ in 0..5 {
        let [u, _, v] = position(app);
        let d = (u - x).hypot(v - z);
        if d < 0.124 {
            return;
        }
        face(app, (x - u).atan2(z - v));
        hold(app, "KeyW", (d * 60. / 5.5).round().max(1.) as u32);
    }
    panic!("failed to reach {x},{z} from {:?}", position(app));
}
