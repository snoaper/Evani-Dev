//! Validate the direct browser binding without requesting a graphics device.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[test]
fn visibility_shader_and_indirect_layout() {
    let shader = include_str!("../web/visibility.mjs")
        .split_once("/* wgsl */ `")
        .unwrap()
        .1
        .split_once('`')
        .unwrap()
        .0;
    let module = naga::front::wgsl::parse_str(shader).unwrap();
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    for name in ["classify", "pageOffsets", "scatter", "unordered"] {
        let entry = module.entry_points.iter().find(|p| p.name == name).unwrap();
        assert_eq!(entry.stage, naga::ShaderStage::Compute);
        assert_eq!(entry.workgroup_size, [128, 1, 1]);
    }
    for (name, bytes) in [("Camera", 112), ("Draw", 20)] {
        let (_, ty) = module
            .types
            .iter()
            .find(|(_, ty)| ty.name.as_deref() == Some(name))
            .unwrap();
        assert!(matches!(&ty.inner, naga::TypeInner::Struct { span, .. } if *span == bytes));
    }
}
