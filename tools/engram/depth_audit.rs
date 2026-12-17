//! Optional native depth evidence for two gameplay views outside the circuit.
//! Reports candidates, including intentional overlaps, without hiding any pair.
use crate::AuditPlayer;
use evani_core::{
    ecs::{Stage, SystemDesc, World},
    overlay::ErrorLog,
};
use evani_geocheck::{scene::Config, zfight::dense};
use evani_render::{mesh::MeshLibrary, world::RenderWorld};
use evani_world_engram::{Definition, expanse::Expanse};

#[test]
#[ignore = "dense CPU scan requested separately by the world audit"]
fn streamed_depth() {
    struct Snapshot(Option<RenderWorld>);
    let size = [1280, 720];
    for drive in [false, true] {
        let mut app = crate::build_app_with_seed(Some(42));
        let mut p = app.world.res_mut::<AuditPlayer>();
        let location = if drive {
            p.driving = true;
            p.kart.pos = [46., 0.0625, 0.];
            p.kart.prev_pos = p.kart.pos;
            p.kart.yaw = std::f32::consts::FRAC_PI_2;
            "road"
        } else {
            let [x, z] = Expanse::new(42)
                .village_centre(0, 0)
                .expect("initial village");
            p.pos = [x as f32, 0., z as f32];
            p.yaw = 0.;
            "village"
        };
        drop(p);
        {
            let mut r = app.world.res_mut::<RenderWorld>();
            r.viewport_css = size.map(|n| n as f32);
            r.target_px = size;
        }
        let mut ctx = app.context("depth-audit");
        ctx.resource(Snapshot(None));
        ctx.system(
            SystemDesc::new("depth-audit.capture", Stage::Frame, |world: &mut World| {
                world.res_mut::<Snapshot>().0 = Some(world.res::<RenderWorld>().clone());
            })
            .order(i32::MAX),
        );
        app.run_headless(3, 1000. / 60.);
        assert_eq!(app.world.res::<ErrorLog>().error_count(), 0);
        let frame = app.world.res_mut::<Snapshot>().0.take().expect("frame");
        let lib = app.world.res::<MeshLibrary>();
        let scan = dense::scan(&frame, &lib, &[], size, &Config::default()).expect("depth");
        assert!(scan["covered_pixels"].as_u64().unwrap_or_default() > 0);
        let issues = scan["issues"].as_array().expect("issues");
        let w = app.world.res::<Definition>();
        println!(
            "{} {location} seed={} triangles={} covered={} depth_candidates={}",
            w.style,
            w.seed,
            scan["triangles"],
            scan["covered_pixels"],
            issues.len()
        );
        for pair in issues {
            println!("{} {location} {pair}", w.style);
        }
    }
}
