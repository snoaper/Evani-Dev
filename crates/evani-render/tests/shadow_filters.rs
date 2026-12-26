//! Directional shadow sampling, without a graphics device.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

const PCF: &str = include_str!("../shaders/forward_shadows.wgsl");

/// Evaluate the shader's own pair offsets and weights with Naga. Work in
/// texels, leaving shadow_uv's clamp and atlas shift for the sampler below.
fn pairs(radius: i32, phase: f32) -> [(f32, f32); 3] {
    let mut src =
        format!("const r: f32 = {radius}.0; const p = vec2<f32>({phase:?}); const texel = 1.0f;\n");
    let (_, filter) = PCF.split_once("fn shadow_filter(").unwrap();
    for name in ["base", "f", "wa", "wb", "a", "b", "c"] {
        let (_, after) = filter.split_once(&format!("let {name} = ")).unwrap();
        let expr = after.split_once(';').unwrap().0;
        let expr = expr
            .strip_prefix("shadow_uv(")
            .map_or(expr, |uv| uv.strip_suffix(", x0, xs)").unwrap());
        src.push_str(&format!("const {name} = {expr};\n"));
    }
    for name in ["a", "b", "c", "wa", "wb"] {
        src.push_str(&format!("const {name}_x: f32 = {name}.x;\n"));
    }
    let m =
        naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    let value = |name| {
        let (_, c) = m
            .constants
            .iter()
            .find(|(_, c)| c.name.as_deref() == Some(name))
            .unwrap();
        match m.global_expressions[c.init] {
            naga::Expression::Literal(naga::Literal::F32(v)) => v,
            ref e => panic!("{name} did not fold to a scalar: {e:?}"),
        }
    };
    [
        (value("a_x") - 0.5, value("wa_x")),
        (value("b_x") - 0.5, value("wb_x")),
        (value("c_x") - 0.5, if radius == 2 { 2.0 } else { 0.0 }),
    ]
}

/// The box kernel is separable. Equality of each 1D texel coefficient
/// proves equality for any 2D pattern of depth comparison results.
#[test]
fn pcf_preserves_the_box_at_subtexel_phases_and_clamped_edges() {
    for radius in [1, 2] {
        for phase in [0.0, 0.001, 0.125, 0.3, 0.5, 0.75, 0.99, 0.99999] {
            let taps = pairs(radius, phase);
            for base in -1..8 {
                let mut reference = [0.0; 8];
                let mut paired = [0.0; 8];
                let accumulate = |weights: &mut [f32; 8], offset: f32, weight: f32| {
                    let t = (base as f32 + offset).clamp(0.0, 7.0);
                    weights[t.floor() as usize] += (1.0 - t.fract()) * weight;
                    weights[t.ceil() as usize] += t.fract() * weight;
                };
                for i in -radius..=radius {
                    accumulate(&mut reference, i as f32 + phase, 1.0);
                }
                for (offset, weight) in taps {
                    accumulate(&mut paired, offset, weight);
                }
                for (got, want) in paired.into_iter().zip(reference) {
                    assert!(
                        (got - want).abs() < 2e-6,
                        "r={radius}, phase={phase}, base={base}: {got} vs {want}"
                    );
                }
            }
        }
    }
}

#[test]
#[cfg(feature = "shadows")]
fn forward_binds_one_shadow_sampler_with_the_selected_comparison_mode() {
    use evani_render::shaders::{FORWARD, forward_slots, lit_test_stubs};
    use evani_render::splice::{Bodies, splice};

    let spliced = splice(FORWARD.source, &forward_slots(), Bodies::EngineDefaults).unwrap();
    let src = spliced.source + &lit_test_stubs();
    let m =
        naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&m)
    .unwrap();
    let mut samplers = m.global_variables.iter().filter_map(|(_, var)| {
        let binding = var.binding.as_ref()?;
        if binding.group == 0
            && let naga::TypeInner::Sampler { comparison } = m.types[var.ty].inner
        {
            Some((binding.binding, comparison))
        } else {
            None
        }
    });
    assert_eq!(samplers.next(), Some((2, !cfg!(feature = "pcss-stable"))));
    assert_eq!(samplers.next(), None);
    if cfg!(feature = "pcss-stable") {
        use naga::Expression::{ImageSample, Swizzle};
        use naga::SwizzleComponent::{W, X, Y, Z};
        let (_, quad) = m
            .functions
            .iter()
            .find(|(_, f)| f.name.as_deref() == Some("pcss_quad"))
            .unwrap();
        let mut gathers = quad.expressions.iter().filter(|(_, e)| {
            matches!(
                e,
                ImageSample {
                    gather: Some(_),
                    depth_ref: None,
                    ..
                }
            )
        });
        let (gather, _) = gathers.next().unwrap();
        assert!(gathers.next().is_none());
        // WGSL gather order is bottom-left, bottom-right, top-right,
        // top-left. The receiver depths and weights are row-major.
        assert!(quad.expressions.iter().any(
            |(_, e)| matches!(e, Swizzle { vector, pattern: [W, Z, X, Y], .. } if *vector == gather)
        ));
    }
}
