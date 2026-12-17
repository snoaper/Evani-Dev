//! Native-only adapter. Run via `cargo xtask geocheck cinematic-isles --zfight`.
//! Stage the same frozen shots as the browser and copy only draw references
//! before the native render module clears them. The mesh library stays put.

use evani_core::{
    ecs::{Stage, SystemDesc, World},
    overlay::ErrorLog,
};
use evani_geocheck::{scene::Config, zfight::dense};
use evani_kit_cinematic_isles::{Layout, Player};
use evani_look_cinematic_realism::atelier::Mat;
use evani_render::{mesh::MeshLibrary, world::RenderWorld};
use serde_json::Value;

#[test]
#[ignore = "the geocheck CLI requests the frozen poses and checks the resulting findings"]
fn wk24_depth_capture() {
    let request: Value = serde_json::from_str(&std::env::var("EVANI_WK24_SCAN").unwrap()).unwrap();
    let mut cfg = Config::default();
    cfg.apply_json(&request["thresholds"]).unwrap();
    let size: [u32; 2] = serde_json::from_value(request["size"].clone()).unwrap();
    let mut app = crate::build_app();

    struct Snapshot(Option<RenderWorld>);
    let mut ctx = app.context("geocheck");
    ctx.resource(Snapshot(None));
    ctx.system(
        SystemDesc::new("geocheck.snapshot", Stage::Frame, |world: &mut World| {
            world.res_mut::<Snapshot>().0 = Some(world.res::<RenderWorld>().clone());
        })
        .order(i32::MAX),
    );
    let shots = request["shots"].as_array().unwrap();
    assert!(!shots.is_empty());
    for shot in shots {
        let index = shot["pose"].as_u64().unwrap() as usize;
        let mut p = Player::default();
        p.stage(index, true);
        p.offset = shot["offset"].as_f64().unwrap() as f32;
        let expected = app.world.res::<Layout>().world.camera(index, p.offset);
        *app.world.res_mut::<Player>() = p;
        {
            let mut r = app.world.res_mut::<RenderWorld>();
            r.viewport_css = size.map(|n| n as f32);
            r.target_px = size;
        }
        app.run_headless(2, 1000. / 60.);
        let log = app.world.res::<ErrorLog>();
        assert_eq!(
            log.error_count(),
            0,
            "{:?}",
            log.entries().collect::<Vec<_>>()
        );
        let frame = app.world.res_mut::<Snapshot>().0.take().unwrap();
        assert_eq!(frame.camera, expected, "frozen camera drift");
        let lib = app.world.res::<MeshLibrary>();
        let scan = dense::scan(&frame, &lib, &Mat::NAMES, size, &cfg).unwrap();
        assert!(scan["covered_pixels"].as_u64().unwrap() > 0);
        eprintln!(
            "WK24 {}: {} triangles, {} sampled depth candidates",
            shot["id"],
            scan["triangles"],
            scan["issues"].as_array().unwrap().len()
        );
        // Emit one compact result before allocating the next frame's samples.
        println!("EVANI_WK24_CAPTURE={{\"shot\":{shot},\"scan\":{scan}}}");
    }
}
