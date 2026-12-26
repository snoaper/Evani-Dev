//! Material texture costs and edge cases. Naga evaluates the guards from the
//! actual shaders, including the branches around the packed glTF data maps.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

const MODEL: &str = include_str!("../shaders/model.wgsl");
const LIT: &str = include_str!("../shaders/model_lit.wgsl");
const LAYERS: &str = include_str!("../shaders/model_lit_layers.wgsl");
const RELIEF: &str = include_str!("../shaders/model_relief.wgsl");

fn check_wgsl(source: &str) {
    naga::front::wgsl::parse_str(source)
        .unwrap_or_else(|e| panic!("{source}\n{}", e.emit_to_string(source)));
}

/// The immediate if guarding the only read of this map.
fn guard<'a>(shader: &'a str, read: &str) -> &'a str {
    assert_eq!(shader.matches(read).count(), 1, "{read}");
    let before = shader.split_once(read).unwrap().0;
    let (condition, inner) = before
        .rsplit_once("if (")
        .unwrap()
        .1
        .split_once(") {")
        .unwrap();
    assert!(!inner.contains('}'), "{read} escaped its guard");
    condition
}

#[test]
fn inactive_maps_skip_reads_and_relief_keeps_normal_channel_masks() {
    for shader in [MODEL, LIT, LAYERS] {
        let before_discard = shader.split_once("discard;").unwrap().0;
        assert!(before_discard.contains("let nm = model_nm(uv);"));
        assert!(before_discard.contains("let em = model_em(uv);"));
        assert!(shader.contains("model_normal(ng, in.tangent, nm)"));
    }
    let normal = guard(MODEL, "textureSample(normal_map,").replace("model_mat.flags.z", "enabled");
    let mask = guard(RELIEF, "textureSampleGrad(normal_map,");
    for mapped in [false, true] {
        for channel in 0..=8 {
            let enabled = u8::from(mapped);
            let need = mapped || channel >= 5;
            check_wgsl(&format!(
                "const enabled = {enabled}.0; const sel = {channel}.0; const mapped = {mapped};
                 const_assert (({normal}) == mapped); const_assert (({mask}) == {need});"
            ));
        }
    }
    for (src, read) in [
        (MODEL, "textureSample(emissive_map,"),
        (RELIEF, "textureSampleGrad(emissive_map,"),
    ] {
        for (color, active) in [
            ("0,0,0", false),
            ("1,0,0", true),
            ("0,0.001,0", true),
            ("0,0,4", true),
        ] {
            let condition = guard(src, read)
                .replace("model_mat.emissive_cutoff.rgb", &format!("vec3f({color})"));
            check_wgsl(&format!("const_assert (({condition}) == {active});"));
        }
    }
    let taps = "textureSampleLevel(ly_weave_map,";
    let visible = LAYERS
        .split_once("if (wk > 0.0) {")
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0;
    assert_eq!(visible.matches(taps).count(), 3);
    assert_eq!(LAYERS.matches(taps).count(), 3);
    assert!(LAYERS.contains("if (wk > 0.0 || anisotropic)"));
}

#[test]
fn tangent_collapse_and_filtered_zero_keep_the_geometric_normal() {
    // Both helpers are straight-line arithmetic. Evaluate them as constant
    // expressions, including a mirrored bitangent and a nonuniform scale.
    let body = |name: &str| {
        let f = MODEL
            .split_once(name)
            .unwrap()
            .1
            .split_once('{')
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        f.replace("let ", "const ")
            .replace("return ", "const result = ")
    };
    let tangent = body("fn model_tangent(").replace("result", "t");
    let mapped = body("fn model_mapped(");
    for (a, hand, map, expected) in [
        ("0,0,1", 1, "1,0,0", "0,0,1"),
        ("1,0,0", 1, "0,0,0", "0,0,1"),
        ("2,0,3", 1, "3,4,0", "0.6,0.8,0"),
        ("2,0,3", -1, "3,4,0", "0.6,-0.8,0"),
    ] {
        check_wgsl(&format!(
            "const ng = vec3f(0,0,1); const a = vec3f({a}); {tangent}
             const b = cross(ng, t) * {hand}.0; const m = vec3f({map}); {mapped}
             const_assert all(abs(result - vec3f({expected})) < vec3f(1e-5));"
        ));
    }
}

#[cfg(all(feature = "look-surface", not(feature = "relief")))]
#[test]
fn packed_orm_only_shares_identical_texture_references() {
    use evani_gltf::Gltf;
    use evani_render::model::{prepare, surface};
    let check = |layout: f32, strength: f32, mr: bool, ao: bool| {
        let sample = |read| {
            guard(LIT, read)
                .replace("surface.pbr.w", "mode")
                .replace("surface.pbr.z", "strength")
        };
        let m = sample("textureSample(mr_map,");
        let o = sample("textureSample(occlusion_map,");
        check_wgsl(&format!(
            "const mode = {layout:?}; const strength = {strength:?};
             const_assert (({m}) == {mr}); const_assert (({o}) == {ao});"
        ));
    };
    // Existing zero-filled layouts still work, as does a positive fur flag
    // supplied by the standalone look. A failed upload clears AO strength.
    check(0.0, 1.0, true, true);
    check(1.0, 1.0, true, true);
    check(0.0, 0.0, true, false);
    // The paint fixture has all five references, a tangent frame, a mask
    // and a nonzero emissive factor. The references share one source image.
    let mut g = Gltf::from_glb(include_bytes!(
        "../../../tests/fixtures/models/corpus.src.glb"
    ))
    .unwrap();
    let separate = prepare(&g).unwrap();
    let paint = &separate.materials[0];
    check(paint.surface.words[3], paint.surface.words[2], true, true);
    g.materials[0].occlusion_texture.as_mut().unwrap().texture = 1;
    let packed = prepare(&g).unwrap();
    let paint = &packed.materials[0];
    assert!(packed.parts[0].tangents);
    assert_eq!(paint.words[4..7], [0.2, 0.1, 0.0]);
    assert_eq!(paint.words[8..12], [1.0, 1.0, 1.0, 0.8]);
    assert_eq!(paint.surface.words[..3], [0.1, 0.7, 0.5]);
    assert_eq!(paint.surface.mr, paint.surface.occlusion);
    for (map, texture, srgb) in [
        (paint.maps[0], 0, true),
        (paint.maps[1], 2, false),
        (paint.maps[2], 4, true),
        (paint.surface.mr, 1, false),
    ] {
        let t = &packed.textures[map.unwrap()];
        assert_eq!((t.texture, t.srgb), (texture, srgb));
    }
    let base = &g.materials[0];
    let test = |m: Option<&evani_gltf::Material>, mr, ao, strength| {
        let mut textures = Vec::new();
        let s = surface::material(&g, m, &mut textures);
        assert_eq!(s.words[2], strength);
        assert!(textures.iter().all(|t| !t.srgb));
        check(s.words[3], s.words[2], mr, ao);
    };
    test(None, false, false, 0.0);
    test(Some(base), true, false, 0.5);
    let mut m = base.clone();
    m.occlusion_texture = None;
    test(Some(&m), true, false, 0.0);
    m.metallic_roughness_texture = None;
    test(Some(&m), false, false, 0.0);
    m.occlusion_texture.clone_from(&base.occlusion_texture);
    test(Some(&m), false, true, 0.5);
    let mut m = base.clone();
    m.occlusion_texture.as_mut().unwrap().tex_coord = 1;
    test(Some(&m), true, true, 0.5);
    let mut m = base.clone();
    m.occlusion_texture.as_mut().unwrap().transform = Some(evani_gltf::TexTransform {
        offset: [0.1, 0.0],
        rotation: 0.0,
        scale: [1.0, 1.0],
        tex_coord: None,
    });
    test(Some(&m), true, true, 0.5);
    m.metallic_roughness_texture
        .as_mut()
        .unwrap()
        .transform
        .clone_from(&m.occlusion_texture.as_ref().unwrap().transform);
    test(Some(&m), true, false, 0.5);
    for shader in [LIT, LAYERS] {
        assert!(shader.contains("let mr = lit_orm(uv);"));
        assert!(shader.contains("let occ_tex = mr.r;"));
    }
}
