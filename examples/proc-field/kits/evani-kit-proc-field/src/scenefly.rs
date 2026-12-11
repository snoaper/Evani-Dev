//! Free-fly for every scene this kit shows (feature `fly`; docs/SCENES.md
//! "Free-fly"): the engine's one free-fly camera (evani-core `fly`) owns the
//! view from the first frame, with no character, gravity or collision, and
//! no per-scene data. It starts at the scene's own camera when it names one
//! (a community scene's `camera` line), else at a view framing the whole
//! scene from its measured bounds (`commons.rs` `measure`).
//!
//! A studio camera the page asks for (`cam_free` 1 to 3, a `view_preset`, a
//! `test_scene`, `subject_off`: the server's and the round pictures' own
//! views) takes the view back and the pointer lock is let go; the server's
//! check builds without this feature anyway (`--no-default-features` and no
//! `fly`), so its pictures never change.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::fly::{self, FlyBounds, FlySetup};
use evani_core::plugin::{PluginContext, PluginError};

/// The free-fly camera's params' prefix (`kit.proc_field.fly_speed`, ...):
/// the names community scenes always had.
pub const FLY_PREFIX: &str = "kit.proc_field.fly_";

/// Install the fly camera for a scene this build shows (once: a community
/// scene installs its own with its camera first, `community.rs`).
pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    if kit.world.try_res::<fly::Fly>().is_some() {
        return Ok(());
    }
    fly::install(kit, FlySetup { prefix: FLY_PREFIX, start: None, bounds: FlyBounds::OPEN, engaged: true })?;
    // The engine's stats overlay covers the scene: hidden on the first flying
    // frame, as over a community scene, unless the page asks (`?overlay=1`).
    #[cfg(not(feature = "community"))]
    kit.resource(OverlayHidden(false));
    #[cfg(not(feature = "community"))]
    kit.system(evani_core::ecs::SystemDesc::new("proc_field.scenefly.overlay", evani_core::ecs::Stage::Frame, hide_overlay));
    Ok(())
}

/// (A community build sets the overlay itself: community.rs `OVERLAY_PARAM`.)
#[cfg(not(feature = "community"))]
#[derive(Debug, Clone, Copy)]
struct OverlayHidden(bool);

#[cfg(not(feature = "community"))]
fn hide_overlay(world: &mut World) {
    if world.try_res::<OverlayHidden>().is_none_or(|h| h.0) || !fly::engaged(world) {
        return;
    }
    world.res_mut::<OverlayHidden>().0 = true;
    world.res_mut::<evani_core::overlay::Overlay>().enabled = false;
}

/// Whether the fly camera is installed in this build.
pub fn installed(world: &World) -> bool {
    world.try_res::<fly::Fly>().is_some()
}

/// Give the view to the fly camera unless a studio camera is asked for.
pub fn engage(world: &mut World, studio: bool) -> bool {
    fly::engage(world, !studio);
    fly::engaged(world)
}

/// Frame the scene from its bounds (the start view while nobody has flown,
/// and the far plane's reach), once per new set of bounds.
pub fn frame(world: &mut World, bounds: Option<([f32; 3], [f32; 3])>, aspect: f32) {
    let Some((lo, hi)) = bounds else { return };
    let tris = world.try_res::<SquareGround>().map_or(0, |g| g.0.len());
    let done = world.try_res::<Framed>().and_then(|f| f.0);
    if done == Some(((lo, hi), tris)) {
        return;
    }
    let before = *world.res::<fly::Flyer>();
    fly::frame_scene(world, lo, hi, aspect);
    // A round's land running on to a horizon starts low over its square
    // (scenelook.rs `square_start`), when the engine framed it afresh (never
    // over a scene's own camera, or once someone has flown).
    let after = *world.res::<fly::Flyer>();
    if let Some(s) = land_square(world).filter(|_| !after.moved && after.pos != before.pos) {
        let c = [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5];
        let (eye, look) = {
            let g = world.try_res::<SquareGround>();
            let tris: &[[[f32; 3]; 3]] = g.as_ref().map_or(&[], |g| &g.0[..]);
            crate::scenelook::square_start(c, s, fly::FRAME_YAW, |x, z| crate::scenelook::height_at(tris, x, z), (lo[1] + hi[1]) * 0.5)
        };
        let mut f = fly::Flyer::looking(eye, look);
        f.paused = after.paused;
        *world.res_mut::<fly::Flyer>() = f;
    }
    world.insert_resource(Framed(Some(((lo, hi), tris))));
}

/// The bounds the start view was last framed on, and how much of the
/// square's ground it knew.
#[derive(Debug, Clone, Copy, Default)]
struct Framed(Option<(Bounds, usize)>);

/// A box (low and high corners).
type Bounds = ([f32; 3], [f32; 3]);

/// The ground of a round's square (the triangles its grass is laid on,
/// `commons.rs` hand-over): what the start view stands over.
#[derive(Debug, Clone, Default)]
pub struct SquareGround(pub Vec<[[f32; 3]; 3]>);

/// Keep the square's ground for the start view (only for a round's land
/// running on past its square; the first ground handed over wins).
pub fn keep_square_ground(world: &mut World, tris: &[[[f32; 3]; 3]]) {
    if land_square(world).is_none() || tris.is_empty() || world.try_res::<SquareGround>().is_some_and(|g| !g.0.is_empty()) {
        return;
    }
    world.insert_resource(SquareGround(tris.to_vec()));
}

/// The fly camera's pose this frame, `None` when it doesn't own the view.
pub fn camera(world: &mut World) -> Option<CameraPose> {
    fly::camera(world)
}

// ---- The round's look (scenelook.rs): style, sun, exposure, fog ----

/// The look a flown scene is lit with, once resolved on its start view: the
/// sun's field bearing, and the bounds and look it was resolved for.
#[derive(Debug, Clone, Default)]
pub struct LookState {
    pub resolved: Option<crate::scenelook::Resolved>,
    /// The sun (field yaw, elevation; degrees).
    pub sun: Option<(f32, f32)>,
    lit_for: Option<([f32; 3], [f32; 3])>,
}

/// The round's art style the page gives (a page's own `kit.proc_field.style`
/// wins: `None` when the page set one, `param` above 0).
pub fn look_style(world: &World, param: f32) -> Option<String> {
    if param >= 0.5 {
        return None;
    }
    world.try_res::<crate::scenelook::FlyLook>().map(|l| l.style.clone()).filter(|s| !s.is_empty())
}

/// The round's sun for this frame, once the start view is framed (`None`
/// before, or without a look: the studio's).
pub fn look_sun(world: &World) -> Option<(f32, f32)> {
    world.try_res::<LookState>().and_then(|s| s.sun)
}

/// Light the flown scene as its round (once per framing): the style's
/// outdoor light, the round's exposure and fog, and its sun set from the
/// start view (`eye` looking at the scene's middle), as its round scene
/// stands the sun from the player's heading. `lo`..`hi`: the scene's
/// geometry, without its air.
pub fn light(world: &mut World, lo: [f32; 3], hi: [f32; 3]) {
    let Some(look) = world.try_res::<crate::scenelook::FlyLook>().map(|l| l.clone()) else { return };
    if world.try_res::<LookState>().is_some_and(|s| s.lit_for == Some((lo, hi))) {
        return;
    }
    let span = (hi[0] - lo[0]).max(hi[2] - lo[2]);
    let r = crate::scenelook::resolve(&look, span);
    let eye = world.try_res::<fly::Flyer>().map_or([0.0; 3], |f| f.pos);
    let mid = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
    let yaw = crate::scenelook::sun_yaw(eye, mid, r.sun.1);
    {
        let mut reg = world.res_mut::<evani_core::params::ParamRegistry>();
        let mut set = |name: &str, v: evani_core::params::ParamValue| {
            if let Some(id) = reg.id(name) {
                let _ = reg.set(id, v);
            }
        };
        for (name, v) in crate::scenelook::outdoor(&r.style) {
            set(name, *v);
        }
        for (name, v) in r.light {
            set(name, *v);
        }
        for (name, v) in crate::scenelook::grade(&r.style) {
            set(name, *v);
        }
        set("render.exposure", evani_core::params::ParamValue::F32(r.exposure));
        // The far plane reaches the whole scene: the fly camera's own.
        for (name, v) in &r.fog {
            set(name, evani_core::params::ParamValue::F32(*v));
        }
    }
    #[cfg(target_arch = "wasm32")]
    evani_core::web::console_log(false, &format!("evani-fly-look {{\"style\":\"{}\",\"sun\":[{yaw:.1},{:.1}],\"exposure\":{},\"from\":\"{}\"}}", r.style, r.sun.0, r.exposure, r.from.replace(['"', '\\'], "'")));
    world.insert_resource(LookState { sun: Some((yaw, r.sun.0)), resolved: Some(r), lit_for: Some((lo, hi)) });
}

/// The top items a flown scene places: its own item alone when the page
/// names it (scenelook.rs `FlyLook::key`) and it is one of them; every
/// other build keeps `roots`.
pub fn the_item(world: &World, roots: Vec<String>) -> Vec<String> {
    match world.try_res::<crate::scenelook::FlyLook>().map(|l| l.key.clone()) {
        Some(key) if roots.contains(&key) => vec![key],
        _ => roots,
    }
}

// A flown round's grass keeps its round's own reach: the distance its
// style's recipe sets for a walker's eye (the Gothic lawn's 0.85 of the
// tier's distance), never stretched for the start view. evani-grass spreads
// a tier's fixed blade budget over its distance bands, so the reach doubled
// for the start view (2.0, until 2026-12-08) spread it over five times the
// ground: past the near band 3 blades in 100 were kept, and at walking
// height on a phone's tier the near lawn thinned to bare slate.

// ---- The round's land (scenelook.rs `RoundLook::land`) ----

/// The round's land, once set: the square the round stands the player in
/// when its land runs on past it to a horizon (`None`: the whole ground).
#[derive(Debug, Clone, Copy, Default)]
pub struct LandSet {
    pub square: Option<f32>,
    far_set: bool,
}

/// Shape the landscape as its round scene does (its size, height,
/// horizon...), once, before the scene is placed: a flown landscape
/// otherwise takes its asset's defaults (the rolling hills' 24 m plot,
/// 3 m tall). True when it changed the land (place the scene again).
/// Waits (false) until the asset's params are registered.
pub fn apply_land(world: &mut World) -> bool {
    if world.try_res::<LandSet>().is_some() {
        return false;
    }
    let Some(look) = world.try_res::<crate::scenelook::FlyLook>().map(|l| l.clone()) else { return false };
    let style = if look.style.is_empty() { evani_procedural::REALISM.to_string() } else { look.style.clone() };
    let Some(r) = crate::scenelook::round_look(&look.key, &style) else {
        world.insert_resource(LandSet::default());
        return false;
    };
    let square = {
        let mut reg = world.res_mut::<evani_core::params::ParamRegistry>();
        let ids: Vec<_> = r.land.iter().map(|(n, v)| (reg.id(&format!("{}.{n}", r.prefix)), *v)).collect();
        if ids.iter().any(|(id, _)| id.is_none()) {
            return false;
        }
        for (id, v) in ids.into_iter().filter_map(|(id, v)| id.map(|id| (id, v))) {
            let _ = reg.set(id, evani_core::params::ParamValue::F32(v));
        }
        let size = reg.id(&format!("{}.size", r.prefix)).and_then(|id| reg.value(id)).and_then(|v| match v {
            evani_core::params::ParamValue::F32(x) => Some(x),
            _ => None,
        });
        let horizon = r.land.iter().find(|(n, _)| *n == "horizon").map_or(0.0, |(_, v)| *v);
        crate::scenelook::square_of(size, horizon)
    };
    world.insert_resource(LandSet { square, far_set: false });
    !r.land.is_empty()
}

/// The round's square, where its land runs on to a horizon.
pub fn land_square(world: &World) -> Option<f32> {
    world.try_res::<LandSet>().and_then(|l| l.square)
}

/// The box the start view frames: the scene's ground, cut to the round's
/// square where its land runs on to a horizon (a 9 km horizon would frame
/// the start view kilometres out, the hills a sliver in the haze).
pub fn framed_box(world: &World, ground: Option<([f32; 3], [f32; 3])>) -> Option<([f32; 3], [f32; 3])> {
    crate::scenelook::cut_to_square(ground, land_square(world))
}

/// The far plane reaches the land's horizon (within the fly camera's
/// range): set once, when the land runs on past its square.
pub fn reach_horizon(world: &mut World, ground: Option<([f32; 3], [f32; 3])>) {
    let Some((lo, hi)) = ground else { return };
    if world.try_res::<LandSet>().is_none_or(|l| l.far_set || l.square.is_none()) {
        return;
    }
    let r = 0.5 * ((hi[0] - lo[0]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt();
    let mut reg = world.res_mut::<evani_core::params::ParamRegistry>();
    if let Some(id) = reg.id(&format!("{FLY_PREFIX}far")) {
        let now = match reg.value(id) {
            Some(evani_core::params::ParamValue::F32(x)) => x,
            _ => 6000.0,
        };
        let _ = reg.set(id, evani_core::params::ParamValue::F32(r.max(now).min(20_000.0)));
    }
    drop(reg);
    world.res_mut::<LandSet>().far_set = true;
}

/// Keep the sky dome just inside the fly camera's far reach: the dome is
/// drawn round the eye and depth-tested, and at the sky module's own 500 m
/// it hid every hill farther out behind a grey shell (2026-12-08).
pub fn fit_sky(world: &mut World) {
    let far = {
        let reg = world.res::<evani_core::params::ParamRegistry>();
        match reg.id(&format!("{FLY_PREFIX}far")).and_then(|id| reg.value(id)) {
            Some(evani_core::params::ParamValue::F32(x)) => x,
            _ => return,
        }
    };
    let _ = evani_procedural_lib::hosts::set_sky_radius(world, sky_radius_for(far));
}

/// The sky dome's radius for a fly camera that sees `far` metres: nine
/// tenths of it, so the dome is always inside the far plane.
pub fn sky_radius_for(far: f32) -> f32 {
    far.max(1.0) * 0.9
}

/// The sky dome's params for the flown scene's time of day: its style's
/// daytime recipe (the round's sun is well up), the moon put away; `None`
/// without a look (the installed recipe lights it).
pub fn sky_params(world: &World) -> Option<Vec<(&'static str, evani_core::params::ParamValue)>> {
    let r = world.try_res::<LookState>()?.resolved.clone()?;
    let mut out = evani_procedural_lib::hosts::styled_day_sky_params(&r.style);
    out.push(("sky.moon", evani_core::params::ParamValue::Bool(false)));
    Some(out)
}

#[cfg(test)]
mod tests {
    use evani_core::fly::{Fly, Flyer};
    use evani_core::input::{Input, KeyCode, RawEvent};
    use evani_core::params::{ParamRegistry, ParamValue};
    use evani_render::RenderWorld;

    const DT: f64 = 1000.0 / 60.0;

    /// The render field with every library asset this test build compiles
    /// in, showing the `k`-th alone (`kit.proc_field.only`), as a scene's
    /// load plan opens it: no camera params.
    fn field(k: usize) -> evani_core::App {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module());
        a.world.insert_resource(evani_procedural_lib::composition());
        let mut a = a.with_kit(crate::ProcFieldKit);
        a.start();
        {
            let mut reg = a.world.res_mut::<ParamRegistry>();
            let id = reg.id("kit.proc_field.only");
            if let Some(id) = id {
                let _ = reg.set(id, ParamValue::F32(k as f32));
            }
        }
        a.run_headless(3, DT);
        a
    }

    /// Every scene this build compiles in (run with three of different
    /// sizes: `--features fly,evani-procedural-lib/roads-tram-tracks,
    /// evani-procedural-lib/terrain-rolling-hills,
    /// evani-procedural-lib/terrain-mountain-ranges`) opens in free-fly
    /// with no camera params: the view is the fly camera's, its start frames
    /// the scene from outside its box and inside the fly bounds, W flies and
    /// the mouse turns; a studio camera (`cam_free` 1) takes the view back.
    #[test]
    fn every_scene_opens_in_free_fly_framed_on_its_bounds() {
        let n = crate::commons::items(&field(0).world).len();
        let mut sizes = Vec::new();
        for k in 1..=n {
            let mut a = field(k);
            assert!(evani_core::fly::engaged(&a.world), "item {k}: the field is in free-fly");
            let f = *a.world.res::<Flyer>();
            let cam = a.world.res::<RenderWorld>().camera;
            assert_eq!(cam.eye, f.pos, "item {k}: the view is the fly camera's");
            let fly = *a.world.res::<Fly>();
            assert!(fly.bounds.holds(f.pos), "item {k}: the start {:?} is inside the fly bounds {:?}", f.pos, fly.bounds);
            let items = crate::commons::items(&a.world);
            if let Some((lo, hi)) = crate::commons::field_bounds(&a.world) {
                assert!((0..3).any(|i| f.pos[i] < lo[i] || f.pos[i] > hi[i]), "item {k} ({items:?}): the start {:?} is inside its box {lo:?}..{hi:?}", f.pos);
                sizes.push((items.get(k - 1).cloned().unwrap_or_default(), ((hi[0] - lo[0]).max(hi[2] - lo[2]) * 10.0).round() / 10.0));
            }
            let start = f.pos;
            let Some(w) = KeyCode::new("KeyW") else { return };
            a.world.res_mut::<Input>().handle(&RawEvent::Key { code: w, down: true });
            a.run_headless(20, DT);
            a.world.res_mut::<Input>().handle(&RawEvent::Key { code: w, down: false });
            a.world.res_mut::<Input>().handle(&RawEvent::MouseButton { button: 0, down: true });
            a.world.res_mut::<Input>().handle(&RawEvent::MouseMove { x: 10.0, y: 10.0, dx: 40.0, dy: 0.0 });
            a.run_headless(1, DT);
            a.world.res_mut::<Input>().handle(&RawEvent::MouseButton { button: 0, down: false });
            let moved = *a.world.res::<Flyer>();
            assert!(moved.pos != start && (moved.yaw - f.yaw).abs() > 1.0, "item {k}: W and the mouse moved it: {f:?} -> {moved:?}");
            {
                let mut reg = a.world.res_mut::<ParamRegistry>();
                if let Some(id) = reg.id("kit.proc_field.cam_free") {
                    let _ = reg.set(id, ParamValue::F32(1.0));
                }
            }
            a.run_headless(2, DT);
            assert!(!evani_core::fly::engaged(&a.world), "item {k}: the studio's orbit camera takes the view back");
        }
        eprintln!("free-fly scenes framed (item, widest span m): {sizes:?}");
    }

    /// 2026-12-08, the fly build of the rolling hills showed no grass: the
    /// field scattered the turf's short grass as copies no module drew and
    /// logged that the render app "can't draw" it. Now the field hands the
    /// cover to evani-grass, laid by the library's call for the hills' own
    /// ground, in the field's style (Realism: the lawn on the hills' grid;
    /// Gothic Hand-Drawn, set after the first frame as a page sets it: the
    /// round's own lawn, the whole square in tiles), with no error and
    /// nothing undrawn. Run with `--features fly,
    /// evani-procedural-lib/terrain-rolling-hills,
    /// evani-procedural-lib/vegetation-short-grass` (skipped otherwise).
    /// The field as `commons fly` builds a round's scene: its look lines in
    /// (scenelook.rs), the item alone, no camera params.
    fn flown(key: &str, style: &str) -> evani_core::App {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module());
        a.world.insert_resource(evani_procedural_lib::composition());
        a.world.insert_resource(crate::scenelook::FlyLook { key: key.into(), style: style.into(), sun: None, source: String::new() });
        let mut a = a.with_kit(crate::ProcFieldKit);
        a.start();
        let k = crate::commons::items(&a.world).iter().position(|f| f == key).map_or(0, |i| i + 1);
        {
            let mut reg = a.world.res_mut::<ParamRegistry>();
            if let Some(id) = reg.id("kit.proc_field.only") {
                let _ = reg.set(id, ParamValue::F32(k as f32));
            }
        }
        a.run_headless(4, DT);
        a
    }

    fn f32_of(a: &evani_core::App, name: &str) -> Option<f32> {
        let reg = a.world.res::<ParamRegistry>();
        match reg.id(name).and_then(|id| reg.value(id)) {
            Some(ParamValue::F32(x)) => Some(x),
            _ => None,
        }
    }

    /// A flown round opens on its own land (the Gothic hills: a 400 m square,
    /// 44 m tall, running on to a 9 km horizon), framed on its square from
    /// a start whose far plane reaches past the square's far side, its lawn
    /// laid on the square. Run with `--features fly,evani-procedural-lib/compose,
    /// evani-procedural-lib/terrain-rolling-hills,evani-procedural-lib/vegetation-short-grass`.
    #[test]
    fn a_flown_round_opens_on_its_land_framed_on_its_square() {
        if evani_procedural_lib::registry().get("terrain-rolling-hills").is_none() {
            return;
        }
        let mut a = flown("terrain-rolling-hills", "WK16");
        assert_eq!(f32_of(&a, "procedural.terrain.rolling_hills.size"), Some(400.0));
        assert_eq!(f32_of(&a, "procedural.terrain.rolling_hills.horizon"), Some(9000.0));
        assert_eq!(super::land_square(&a.world), Some(400.0));
        let f = *a.world.res::<Flyer>();
        // Framed on the square, not the 18 km of land: the start is within a
        // kilometre of the middle, looking at it.
        let d = (f.pos[0].powi(2) + f.pos[2].powi(2)).sqrt();
        assert!(d < 1000.0 && f.pos[1] < 600.0, "the start {:?} frames the square", f.pos);
        // ... low over it, as a walker's aerial: SQUARE_BACK of the side
        // out, SQUARE_UP of it over the ground there (the land's own height,
        // the square's ground kept), looking down at its middle (2026-12-08:
        // the box framing stood 350 m up, 540 m out, the lawn and trees a
        // smudge); the grass at its round's own reach, the Gothic lawn's.
        let g = a.world.res::<super::SquareGround>().0.clone();
        assert!(!g.is_empty(), "the square's ground is kept for the start view");
        let under = crate::scenelook::height_at(&g, f.pos[0], f.pos[2]).unwrap_or(f32::NAN);
        let up = f.pos[1] - under;
        assert!((d - 400.0 * crate::scenelook::SQUARE_BACK).abs() < 1.0, "the start stands {d} m from the middle");
        assert!((400.0 * crate::scenelook::SQUARE_UP - 0.5..60.0).contains(&up), "the start stands {up} m over the ground under it ({:?})", f.pos);
        assert!(f.pitch < -3.0 && f.pitch > -35.0, "looking down over the square: {}", f.pitch);
        assert_eq!(f32_of(&a, "material.grass.distance"), Some(0.85));
        // The fly camera sees to the horizon, and the sky dome (drawn round
        // the eye, depth-tested) stands inside that reach, past the square's
        // far side: at its own 500 m it hid every hill beyond.
        let far = f32_of(&a, "kit.proc_field.fly_far").unwrap_or(0.0);
        assert!(far >= 9000.0, "the fly camera reaches the horizon: {far}");
        let dome = super::sky_radius_for(far);
        assert!(dome < far && dome > d + 400.0, "the dome {dome} m: inside the reach {far} m, past the square from {d} m out");
        assert!(evani_procedural_lib::hosts::grass_patches(&a.world) >= 1, "the lawn is laid on the square");
        // Its copies (rocks, trees, hedges) on the square, not a few spread
        // over 18 km of land.
        let copies: Vec<[f32; 3]> = a.world.res::<evani_procedural::ProcScene>().placements.iter().filter(|p| p.position != [0.0; 3]).map(|p| p.position).collect();
        // (Hedgerows and oaks at 0.002 a square metre: about 320 each on
        // 400 m square; none at all before 2026-12-08, compose.rs `near`.)
        assert!(copies.len() >= 100, "the square's hedges, trees and rocks: {} copies", copies.len());
        assert!(copies.iter().all(|p| p[0].hypot(p[2]) <= 202.0), "every copy on the square: {:?}", copies.iter().find(|p| p[0].hypot(p[2]) > 202.0));
        // Its one item: the material blocks its round paints with (compiled
        // in by `commons fly`) are never laid out beside it as swatches.
        let tops: Vec<String> = a.world.res::<evani_procedural::ProcScene>().placements.iter().filter(|p| p.feature.starts_with("material-")).map(|p| p.feature.to_string()).collect();
        assert!(tops.is_empty(), "material swatches placed beside the hills: {tops:?}");
        // ... standing on the land as shaped, not buried in it or floating.
        let off: Vec<(String, [f32; 3], Option<f32>)> = a.world.res::<evani_procedural::ProcScene>().placements.iter().filter(|p| p.position != [0.0; 3]).map(|p| (p.feature.to_string(), p.position, crate::scenelook::height_at(&g, p.position[0], p.position[2]))).filter(|(_, p, h)| h.is_some_and(|h| (p[1] - h).abs() > 3.0)).collect();
        assert!(off.is_empty(), "copies off the ground: {:?}", off.iter().take(5).collect::<Vec<_>>());
        // Come down to walk (1.7 m over the lawn, looking along it) on a
        // phone's tier (Low, as the page's warm-up picks on a busy GPU): the
        // lawn round the feet keeps most of its blades. 2026-12-08: the reach
        // stretched to twice the tier's spread its budget so thin that 3
        // blades in 100 were kept past the near band and the close-up showed
        // bare slate.
        let foot = [40.0f32, 60.0];
        let ground = crate::scenelook::height_at(&g, foot[0], foot[1]).unwrap_or(f32::NAN);
        {
            let mut f = a.world.res_mut::<Flyer>();
            f.pos = [foot[0], ground + 1.7, foot[1]];
            f.pitch = -10.0;
        }
        {
            let mut reg = a.world.res_mut::<ParamRegistry>();
            if let Some(id) = reg.id("material.grass.quality") {
                let _ = reg.set(id, ParamValue::F32(1.0));
            }
        }
        a.run_headless(2, DT);
        let grass = a.world.res::<evani_procedural_lib::evani_grass::Grass>().clone();
        let st = grass.stats();
        assert_eq!(grass.level(), 1, "the Low tier's grass");
        assert!(st.candidates > 5_000 && st.scales[0] >= 0.5, "the lawn round a walker's feet keeps its blades: {st:?}");
    }

    /// 2026-12-08: the flown rivers stopped with "capacity overflow" and the
    /// flown mountains never became ready (on main too). The field measured
    /// each of their thousands of copies by generating its block again (the
    /// rivers' first frame took three minutes) and copied every upward face
    /// of every copy into its ground: 67 million triangles, 2.4 GB, past a
    /// web page's memory. Now each block is generated once and its copies
    /// share its ground. Run with the rivers' or the mountains' `commons fly`
    /// features (each skipped without its asset).
    #[test]
    fn a_flown_river_and_mountains_open_without_copying_their_copies() {
        for key in ["water-rivers", "terrain-mountains"] {
            if evani_procedural_lib::registry().get(key).is_none() {
                continue;
            }
            let a = flown(key, "WK24");
            assert!(evani_core::fly::engaged(&a.world), "{key}: in free-fly");
            let copies = a.world.res::<evani_procedural::ProcScene>().placements.len();
            let (held, stood) = crate::commons::ground_size(&a.world);
            assert!(copies > 1000, "{key}: its scattered copies ({copies})");
            assert!(stood > held, "{key}: its copies share their blocks' ground ({held} held for {stood})");
            assert!(held < 2_000_000, "{key}: {held} upward triangles kept (2.4 GB of them stopped the page)");
            assert!(a.world.try_res::<crate::Handed>().is_some_and(|h| h.done), "{key}: its blocks handed over");
        }
    }

    /// 2026-12-08: a scene's part carrying grass of its own (the plateau's
    /// flat top's turf, a stream's riverbank, the rain's roadside meadow) was
    /// placed as a plain mesh and its grass never laid. The field now lays a
    /// part's own grass on the part. Run with the plateaus' `commons fly`
    /// features (skipped without them).
    #[test]
    fn a_flown_scenes_part_lays_its_own_grass() {
        if evani_procedural_lib::registry().get("terrain-plateaus").is_none() || evani_procedural_lib::registry().get("vegetation-short-grass").is_none() {
            return;
        }
        let a = flown("terrain-plateaus", "WK24");
        let h = a.world.try_res::<crate::Handed>().map(|h| h.clone()).unwrap_or_default();
        assert!(h.done && h.undrawn.is_empty(), "{h:?}");
        assert!(h.handed.iter().any(|(b, how)| b == "vegetation-short-grass" && how.contains("terrain-flat-terrain")), "{h:?}");
        assert!(evani_procedural_lib::hosts::grass_patches(&a.world) >= 1);
    }

    #[test]
    fn a_flown_landscape_draws_its_grass() {
        let report = |a: &evani_core::App| a.world.try_res::<crate::Handed>().map(|h| h.clone()).unwrap_or_default();
        let errors = |a: &evani_core::App| -> Vec<String> { a.world.res::<evani_core::overlay::ErrorLog>().entries().filter(|e| e.severity == evani_core::overlay::Severity::Error).map(|e| e.message.clone()).collect() };
        let items = crate::commons::items(&field(0).world);
        let at = |key: &str| items.iter().position(|f| f == key).map(|i| i + 1);
        let r = evani_procedural_lib::registry();
        if r.get("vegetation-short-grass").is_none() {
            return;
        }
        if let Some(k) = at("terrain-rolling-hills") {
            let mut a = field(k);
            let h = report(&a);
            assert!(h.done && h.undrawn.is_empty(), "{h:?}");
            assert!(h.handed.iter().any(|(b, _)| b == "vegetation-short-grass"), "{h:?}");
            assert!(evani_procedural_lib::hosts::grass_patches(&a.world) >= 1, "evani-grass lays the hills' lawn");
            assert!(evani_procedural_lib::hosts::drawing(&a.world, "vegetation-short-grass"));
            let e = errors(&a);
            assert!(!e.iter().any(|e| e.contains("can't draw") || e.contains("nothing of it shows")), "{e:?}");
            // The page sets Gothic Hand-Drawn (WK16) after the first frames.
            {
                let mut reg = a.world.res_mut::<ParamRegistry>();
                if let Some(id) = reg.id("kit.proc_field.style") {
                    let _ = reg.set(id, ParamValue::F32(16.0));
                }
            }
            a.run_headless(3, DT);
            let h = report(&a);
            assert!(h.style == "WK16" && h.undrawn.is_empty(), "{h:?}");
            assert_eq!(evani_procedural_lib::hosts::grass_patches(&a.world), 16, "the Gothic hills' lawn in 4 by 4 tiles (evani-grass's most), laid afresh, not on top of the Realism one");
            // The picture without the asset takes the grass away too.
            {
                let mut reg = a.world.res_mut::<ParamRegistry>();
                if let Some(id) = reg.id("kit.proc_field.subject_off") {
                    let _ = reg.set(id, ParamValue::F32(1.0));
                }
            }
            a.run_headless(2, DT);
            assert_eq!(evani_procedural_lib::hosts::grass_patches(&a.world), 0);
        }
        // The flat terrain's plain (with `flat-grass`, which `commons fly`
        // turns on for it): its fine patches and the carpet out to its edge.
        if let Some(k) = at("terrain-flat-terrain") {
            let a = field(k);
            let h = report(&a);
            assert!(h.undrawn.is_empty() && h.handed.iter().any(|(b, _)| b == "vegetation-short-grass"), "{h:?}");
            assert!(evani_procedural_lib::hosts::grass_patches(&a.world) >= 9, "the plain's 3 by 3 fine patches at least");
        }
        // A block nothing of which shows is one console line on the page.
        let line = crate::commons::undrawn_line("vegetation-long-grass", "no \"grass\" call");
        assert_eq!(line, "evani-field-undrawn {\"block\":\"vegetation-long-grass\",\"reason\":\"no 'grass' call\"}");
    }
}
