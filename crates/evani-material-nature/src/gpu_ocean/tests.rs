use super::*;
use evani_core::{App, params::ParamValue};
use evani_render::RenderModule;

fn ocean() -> Uniform {
    let mut reg = ParamRegistry::new();
    Params::register(&mut reg).unwrap().sample(&reg, 12.)
}

#[test]
fn shared_webgpu_shader_matches_the_host_contract() {
    let module = naga::front::wgsl::parse_str(FFT_WGSL)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(FFT_WGSL)));
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    // Auto layouts expose exactly the bindings used by each entry.
    for (name, group, expected) in [
        ("rows", [128, 1, 1], &[0, 1][..]),
        ("columns", [128, 1, 1], &[1, 2]),
        ("surface", [8, 8, 1], &[0, 3, 4, 5]),
        ("mip", [8, 8, 1], &[6, 7]),
    ] {
        let (index, entry) = module
            .entry_points
            .iter()
            .enumerate()
            .find(|(_, e)| e.name == name)
            .unwrap();
        assert_eq!(entry.stage, naga::ShaderStage::Compute);
        assert_eq!(entry.workgroup_size, group);
        let uses = info.get_entry_point(index);
        let mut actual = vec![];
        for (h, global) in module.global_variables.iter() {
            if let Some(binding) = &global.binding
                && !uses[h].is_empty()
            {
                assert_eq!(binding.group, 0);
                actual.push(binding.binding);
            }
        }
        actual.sort_unstable();
        assert_eq!(actual, expected, "{name}");
    }
    let ty = module
        .types
        .iter()
        .find(|(_, ty)| ty.name.as_deref() == Some("Ocean"))
        .unwrap()
        .1;
    let naga::TypeInner::Struct { members, span } = &ty.inner else {
        panic!("missing Ocean uniform")
    };
    assert_eq!(*span as usize, size_of::<Uniform>());
    assert_eq!(*span, 64);
    assert_eq!(
        members.iter().map(|m| m.offset).collect::<Vec<_>>(),
        [0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 52, 56, 60]
    );
    assert_eq!(std::mem::offset_of!(Uniform, heading), 32);
    assert_eq!(std::mem::offset_of!(Uniform, swell_dir), 40);
    assert_eq!(std::mem::offset_of!(Uniform, seed), 48);
    assert_eq!(SURFACE_LEVELS, 9);
    assert_eq!(TILE_METRES, [512., 96., 16.]);
}

#[test]
fn enabled_only_with_both_switches_and_uses_live_settings() {
    let mut app = App::new("gpu-ocean")
        .with_module(RenderModule::new())
        .with_module(crate::NatureModule::new());
    let field = app.world.res::<GpuOcean>().clone();
    assert!(!field.enabled());
    let mut reg = app.world.res_mut::<ParamRegistry>();
    assert!(!reg.bool_or("material.nature.gpu_ocean.enabled"));
    reg.set_by_name("material.nature.gpu_ocean.enabled", ParamValue::Bool(true))
        .unwrap();
    reg.set_by_name("material.nature.gpu_ocean.seed", ParamValue::I32(-4))
        .unwrap();
    reg.set_by_name(
        "material.nature.gpu_ocean.wind_direction",
        ParamValue::F32(90.),
    )
    .unwrap();
    reg.set_by_name(
        "material.nature.gpu_ocean.swell_period",
        ParamValue::F32(88.),
    )
    .unwrap();
    drop(reg);
    app.run_headless(2, 16.);
    let u = field.current.get().unwrap();
    assert_eq!(u.seed, (-4_i32) as u32);
    assert!(u.heading[0].abs() < 1e-5 && u.heading[1] > 0.999);
    assert_eq!(u.period, 14.);
    assert_eq!(u.time, app.world.res::<Time>().render_seconds() as f32);
    app.world
        .res_mut::<ParamRegistry>()
        .set_by_name("material.nature.enabled", ParamValue::Bool(false))
        .unwrap();
    app.run_headless(2, 16.);
    assert!(!field.enabled());
}

#[test]
fn first_dispatch_and_discontinuities_clear_the_history() {
    let u = ocean();
    assert_eq!(u.advance(None).unwrap().reset, 1.);
    assert!(u.advance(Some(u)).is_none());
    let next = Uniform {
        time: u.time + 0.125,
        ..u
    };
    let step = next.advance(Some(u)).unwrap();
    assert_eq!(step.reset, 0.);
    assert_eq!(step.dt, 0.125);
    let changed = Uniform { wind: 4., ..u };
    assert_eq!(changed.advance(Some(u)).unwrap().dt, 0.);
    for change in [
        Uniform {
            time: u.time - 0.1,
            ..u
        },
        Uniform {
            time: u.time + 1.5,
            ..u
        },
        Uniform {
            seed: u.seed ^ 1,
            ..u
        },
    ] {
        let step = change.advance(Some(u)).unwrap();
        assert_eq!(step.reset, 1.);
        assert_eq!(step.dt, 0.);
    }
}
