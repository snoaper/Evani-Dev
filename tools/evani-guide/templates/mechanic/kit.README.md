# evani-kit-__ID__

The gameplay of the game `__ID__` (`apps/__ID__`), started from the `__MECHANIC__` starter mechanic of Evani.commons (__MECHANIC_NAME__) by `cargo xtask new-game __ID__ --mechanic __MECHANIC__`.

__SUMMARY__

- Controls: __CONTROLS__. On a phone the same actions are on-screen controls.
- Tuning: every value is a live parameter under `kit.__SNAKE__.` (`cargo xtask live --game __ID__`, then `schema_get`).
- The automatic run: set `kit.__SNAKE__.autoplay` to 1 and the starter plays its own script on the grey zone, the same every time.
- Make it your game: swap the grey zone and the placeholder for your own scene and art, add your systems beside the starter's, and when the starter itself must change, copy `crates/evani-mechanics/src/__MECHANIC__.rs` into this crate and hand it to `evani_mechanics::build_with`. docs/MECHANICS.md has the whole path; keep the conventions in kits/AGENTS.md and docs/KIT_PROCESS.md.
