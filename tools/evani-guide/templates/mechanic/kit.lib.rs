//! `evani-kit-__ID__`: the gameplay of the game `__ID__`.
//!
//! It starts from the `__MECHANIC__` starter mechanic of Evani.commons
//! (__MECHANIC_NAME__; docs/MECHANICS.md):
//! __SUMMARY__
//!
//! * [`evani_mechanics::build`] puts the starter in under this kit's own
//!   parameter prefix: its actions, its touch controls (every key-driven
//!   action has one), its tuning parameters `kit.__SNAKE__.__MECHANIC__.*`,
//!   the grey zone with its rigid boxes, the placeholder and the automatic
//!   run (`kit.__SNAKE__.autoplay`).
//! * Make it your game from here: tune the parameters live
//!   (`cargo xtask live --game __ID__`), swap the grey zone and the
//!   placeholder for your own scene and art (art lives in a look crate; a
//!   kit never depends on one), and add your own systems beside the
//!   starter's. To change how the starter itself plays, copy
//!   `crates/evani-mechanics/src/__MECHANIC__.rs` into this crate, change it
//!   and hand it to [`evani_mechanics::build_with`].
//! * It supports free roam (docs/PLAYGROUNDS.md): a starter has no goals,
//!   timer, lives or fail state. When the game gets them, drop them under
//!   `PlayMode::FreeRoam` and keep the free-roam test below passing.

use evani_core::plugin::{KitPlugin, PluginContext, PluginError};
use evani_mechanics::MainScene;

/// The starter mechanic this game began from (its `evani-mechanics` feature).
pub const STARTER: &str = "__MECHANIC__";
/// The prefix of every parameter this kit registers (`kit.<id with _>`).
pub const PREFIX: &str = "kit.__SNAKE__";
/// Scene pushed at start.
pub const MAIN_SCENE: &str = "__SNAKE__.main";

/// The game's kit.
#[derive(Debug, Default, Clone, Copy)]
pub struct __CAMEL__KitPlugin;

impl KitPlugin for __CAMEL__KitPlugin {
    fn name(&self) -> &'static str {
        "__ID__"
    }

    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }

    fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
        evani_mechanics::build(kit, PREFIX, STARTER)?;
        kit.scene(MAIN_SCENE, || Box::new(MainScene(MAIN_SCENE)));
        Ok(())
    }

    fn start_scene(&self) -> Option<&'static str> {
        Some(MAIN_SCENE)
    }

    /// Free roam: nothing to drop yet (no goals, timer, lives or fail state).
    fn free_roam(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::params::{ParamRegistry, ParamValue};
    use evani_core::play::{PlayMode, ScriptKey, free_roam_test};
    use evani_mechanics::telemetry::Telemetry;

    const DT: f64 = 1000.0 / 60.0;

    fn app() -> App {
        let mut a = App::new("t").with_play_mode(PlayMode::FreeRoam).with_kit(__CAMEL__KitPlugin);
        a.start();
        a
    }

    #[test]
    fn the_starter_registers_under_this_kits_own_prefix() {
        let a = app();
        assert_eq!(a.world.res::<evani_core::overlay::ErrorLog>().error_count(), 0);
        let reg = a.world.res::<ParamRegistry>();
        let mine: Vec<&str> = reg.defs().iter().filter(|d| d.name.starts_with("kit.__SNAKE__.")).map(|d| d.name.as_str()).collect();
        assert!(mine.len() >= 8 && mine.contains(&"kit.__SNAKE__.autoplay"), "{mine:?}");
        assert!(reg.defs().iter().filter(|d| d.name.starts_with("kit.")).all(|d| d.owner == "kit.__ID__"), "every kit parameter is this kit's own");
    }

    #[test]
    fn free_roam_plays_by_the_keys_with_nothing_to_win_or_lose() {
        let mut a = app();
        let script = [ScriptKey::down(0.5, "KeyW"), ScriptKey::down(2.0, "Space"), ScriptKey::up(2.2, "Space"), ScriptKey::down(3.0, "KeyD"), ScriptKey::up(4.0, "KeyD"), ScriptKey::up(6.0, "KeyW")];
        let r = free_roam_test(&mut a, 8.0, &script).unwrap();
        assert_eq!(r.keys, script.len());
        let t = a.world.res::<Telemetry>();
        assert!(!t.autoplay && !t.done && t.ticks > 400 && t.pos.iter().all(|v| v.is_finite()), "{}", t.json());
    }

    #[test]
    fn the_starters_own_run_plays_the_same_every_time() {
        let run = || {
            let mut a = app();
            a.world.res_mut::<ParamRegistry>().set_by_name("kit.__SNAKE__.autoplay", ParamValue::F32(1.0)).unwrap();
            for _ in 0..6000 {
                a.run_headless(1, DT);
                if a.world.res::<Telemetry>().done {
                    break;
                }
            }
            a.world.res::<Telemetry>().json()
        };
        let first = run();
        assert!(first.contains("\"done\":true") && first.contains("\"mechanic\":\"__MECHANIC__\""), "{first}");
        assert_eq!(first, run());
    }
}
