//! Evani.commons render app (dev only, never a game): the proof kit's plain
//! field with the library asset its build lists, in the engine's realism
//! studio (the Material library's look), with the render service's camera,
//! sun, mask and stats params (the kit's `commons` feature,
//! docs/EVANI_COMMONS.md). Evani.App's server check builds it from the engine
//! at a version's commit with that version's patch and shoots its own views.
//!
//! With `compose` (an Evani.commons load plan, docs/EVANI_COMMONS.md "Load in
//! Evani.dev") it builds an item with every block under it: composition is
//! on, the field places only the top item, assembled from its typed links,
//! and a native run ends with one `evani-load {json}` line (what was
//! compiled, placed and logged) for `cargo xtask commons load`.

use evani_core::App;
use evani_kit_proc_field::ProcFieldKit;
use evani_render::RenderModule;

pub fn build_app() -> App {
    #[allow(unused_mut)]
    let mut app = App::new("commons-render")
        .with_module(RenderModule::new())
        .with_module(evani_fx::FxModule::compiled())
        .with_module(evani_procedural_lib::module());
    // Dev only: the live control API.
    #[cfg(feature = "live")]
    {
        app = app.with_module(evani_live::LiveModule::new());
    }
    #[cfg(feature = "compose")]
    app.world.insert_resource(evani_procedural_lib::composition());
    // A community scene: handed to the kit before it is built, so it sets
    // up its flying camera and places the scene's blocks.
    #[cfg(feature = "community")]
    match scene_text().map(|t| evani_kit_proc_field::community::parse(&t)) {
        Some(Ok(mut scene)) => {
            // The stats overlay is off over a scene unless the page asks
            // (`?overlay=1`); round pictures and `commons stats` don't build
            // this feature, so they keep the engine's default.
            scene.overlay = overlay_asked();
            app.world.insert_resource(scene)
        }
        Some(Err(why)) => app.world.res_mut::<evani_core::overlay::ErrorLog>().error(format!("community scene: {why}")),
        None => app.world.res_mut::<evani_core::overlay::ErrorLog>().error("community scene: this build has no scene run lines (an `evani-scene` script in the page, or EVANI_SCENE_RUN natively)"),
    }
    // A scene's fly build: its round's look (style, sun, exposure, fog),
    // which `cargo xtask commons fly` writes into the page (kit scenelook.rs).
    #[cfg(feature = "fly")]
    match look_text().map(|t| evani_kit_proc_field::scenelook::parse(&t)) {
        Some(Ok(look)) => app.world.insert_resource(look),
        Some(Err(why)) => app.world.res_mut::<evani_core::overlay::ErrorLog>().error(format!("the scene's look: {why}")),
        None => {}
    }
    let app = app.with_kit(ProcFieldKit);
    // An asset an engine module draws in the sky (the sky dome, the sun and
    // moon discs) needs the look's `sky` material: the photoreal daylight
    // look, as the sky's own Asset Studio scenes (kit src/skydome.rs,
    // src/sunmoon.rs). Every other asset keeps the realism studio's film look.
    // A flown scene is lit as its round scene lights it (kit scenelook.rs):
    // the film look with the daylight preset over it for the sky, as the
    // landscapes' own scenes layer them (proc-field's main.rs), so a round's
    // exposure means what it meant there. Fly builds only: the server's check
    // build keeps its look.
    #[cfg(feature = "fly")]
    if evani_procedural_lib::hosts::needs_sky_look(&evani_procedural_lib::registry()) {
        let mut app = app.with_look(evani_look_stylizedpbr::film::FilmLook);
        app.add_look(&evani_look_photoreal::daylight::DaylightLook);
        return app;
    }
    if evani_procedural_lib::hosts::needs_sky_look(&evani_procedural_lib::registry()) {
        app.with_look(evani_look_photoreal::daylight::DaylightLook)
    } else {
        app.with_look(evani_look_stylizedpbr::film::FilmLook)
    }
}

/// The load report of a run (`compose` builds): every compiled asset (CPU ones
/// and those an engine module draws: the sky dome, the grass), the top items,
/// what the field placed and the errors logged, as one JSON line.
#[cfg(all(feature = "compose", not(target_arch = "wasm32")))]
fn load_report(app: &App) -> String {
    use evani_procedural_lib::base::{ProcScene, Registry};
    let q = |v: &[String]| v.iter().map(|s| format!("\"{}\"", s.replace(['"', '\\'], ""))).collect::<Vec<_>>().join(",");
    let compiled: Vec<String> = app.world.try_res::<Registry>().map(|r| r.assets().map(|a| a.info().feature()).collect()).unwrap_or_default();
    let roots: Vec<String> = evani_procedural_lib::composition().graph.roots(&compiled).into_iter().map(String::from).collect();
    let mut placed: Vec<String> = app.world.try_res::<ProcScene>().map(|s| s.placements.iter().map(|p| p.feature.clone()).collect()).unwrap_or_default();
    placed.sort();
    placed.dedup();
    let errors: Vec<String> = app.world.res::<evani_core::overlay::ErrorLog>().entries().filter(|e| e.severity == evani_core::overlay::Severity::Error).map(|e| e.message.clone()).collect();
    // The camera that owns the view: `free-fly` (a scene: docs/SCENES.md
    // "Free-fly", no character) or `studio` (the field's own and the server's).
    #[cfg(feature = "fly")]
    let camera = if evani_core::fly::engaged(&app.world) { "free-fly" } else { "studio" };
    #[cfg(not(feature = "fly"))]
    let camera = "studio";
    // What the field handed to the engine modules (grass, sea, lakes) and
    // what of it shows, with evani-grass's own patch count.
    let (handed, undrawn) = app.world.try_res::<evani_kit_proc_field::Handed>().map(|h| (h.handed.iter().map(|(b, _)| b.clone()).collect::<Vec<_>>(), h.undrawn.iter().map(|(b, why)| format!("{b}: {why}")).collect::<Vec<_>>())).unwrap_or_default();
    let grass = evani_procedural_lib::hosts::grass_patches(&app.world);
    format!(
        "{{\"compiled\":[{}],\"roots\":[{}],\"placed\":[{}],\"errors\":[{}],\"handed\":[{}],\"undrawn\":[{}],\"grass_patches\":{grass},\"camera\":\"{camera}\",\"character\":false}}",
        q(&compiled),
        q(&roots),
        q(&placed),
        q(&errors),
        q(&handed),
        q(&undrawn)
    )
}

/// The scene's run lines, from the page `cargo xtask commons scene compose`
/// wrote (`<script type="text/plain" id="evani-scene">`).
#[cfg(all(feature = "community", target_arch = "wasm32"))]
fn scene_text() -> Option<String> {
    web_sys::window()?.document()?.get_element_by_id("evani-scene")?.text_content()
}

/// The scene's run lines, natively: the file `EVANI_SCENE_RUN` names (`cargo
/// xtask commons scene compose --verify`).
#[cfg(all(feature = "community", not(target_arch = "wasm32")))]
fn scene_text() -> Option<String> {
    std::fs::read_to_string(std::env::var_os("EVANI_SCENE_RUN")?).ok()
}

/// The scene's look lines, from the page `cargo xtask commons fly` wrote
/// (`<script type="text/plain" id="evani-fly-look">`).
#[cfg(all(feature = "fly", target_arch = "wasm32"))]
fn look_text() -> Option<String> {
    web_sys::window()?.document()?.get_element_by_id("evani-fly-look")?.text_content()
}

/// Natively: the file `EVANI_FLY_LOOK` names.
#[cfg(all(feature = "fly", not(target_arch = "wasm32")))]
fn look_text() -> Option<String> {
    std::fs::read_to_string(std::env::var_os("EVANI_FLY_LOOK")?).ok()
}

/// Whether the page address asks for the stats overlay over the scene
/// (`?overlay=1`).
#[cfg(all(feature = "community", target_arch = "wasm32"))]
fn overlay_asked() -> bool {
    web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|q| evani_kit_proc_field::community::overlay_asked(&q))
}

/// Natively: `EVANI_SCENE_OVERLAY=1`.
#[cfg(all(feature = "community", not(target_arch = "wasm32")))]
fn overlay_asked() -> bool {
    std::env::var("EVANI_SCENE_OVERLAY").is_ok_and(|v| evani_kit_proc_field::community::overlay_asked(&format!("overlay={v}")))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    evani_core::web::run(build_app());
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let mut app = build_app();
    app.run_headless(60, 1000.0 / 60.0);
    println!("{}", app.world.res::<evani_core::overlay::Overlay>().text());
    #[cfg(feature = "compose")]
    println!("evani-load {}", load_report(&app));
    #[cfg(feature = "community")]
    println!("evani-scene {}", evani_kit_proc_field::community::report_line(&app.world));
}
