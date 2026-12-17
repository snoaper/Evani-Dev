//! Build an independent roadside object with the look. No showcase dependencies.
use evani_core::App;
use evani_look_cinematic_realism::{
    CinematicRealismLook,
    assembly::install_batch,
    atelier::{Batch, Mat, MeshLibrary, Parts},
    daylight::{self, Daylight},
};
use evani_render::{RenderModule, world::RenderWorld};

fn waymarker(lib: &mut MeshLibrary, parts: &mut Parts) -> Result<(), String> {
    let mut group = Batch::new();
    group.block(
        Mat::Rock,
        0x756451,
        [0., 0.13, 0.],
        [0.50, 0.26, 0.48],
        0.038,
    );
    group.block(
        Mat::Wood,
        0x684128,
        [0., 0.78, 0.],
        [0.16, 1.18, 0.16],
        0.012,
    );
    group.block(
        Mat::Wood,
        0xa97749,
        [0.16, 1.21, 0.],
        [1.12, 0.23, 0.08],
        0.014,
    );
    group.ellipsoid(
        Mat::Metal,
        0x644d2b,
        [0., 1.21, 0.052],
        [0.045, 0.045, 0.03],
        24,
    );
    install_batch(lib, parts, group, [3., 0., -6.])
}

fn main() -> Result<(), String> {
    let mut app = App::new("roadside")
        .with_module(RenderModule::new())
        .with_look(CinematicRealismLook);
    daylight::apply(&app, Daylight::default())?;
    #[cfg(feature = "surface")]
    evani_look_cinematic_realism::surface::install(&mut app)?;

    let mut lib = MeshLibrary::default();
    let mut fixed = Parts::new();
    waymarker(&mut lib, &mut fixed)?;
    app.world.insert_resource(lib);

    // In a game, submit the following from the kit's frame system.
    let mut scene = app.world.res_mut::<RenderWorld>();
    scene.meshes.extend_from_slice(&fixed);
    #[cfg(feature = "surface")]
    {
        use evani_look_cinematic_realism::surface::Frame;
        use evani_render::kit_material::KitMaterial;
        Frame {
            eye: scene.camera.eye,
            ..Default::default()
        }
        .write(&mut app.world.res_mut::<KitMaterial>());
    }
    println!("Built {} distinct material groups", scene.meshes.len());
    Ok(())
}
