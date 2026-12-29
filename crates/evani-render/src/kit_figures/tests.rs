use super::check::{forward, validate};
use super::*;
use crate::cull::planes;

const SHARED: &str = "
fn figure_point(paint: u32, figure: u32, p: ptr<function, FigPoint>) -> bool {
    (*p).pos += (*p).normal * fig[figure].x * 0.01;
    return (*p).cut.x < fig[figure].y;
}
fn figure_gone(paint: u32, figure: u32, p: FigPoint) -> bool {
    return p.cut.x > fig[figure].y;
}
";
const PAINTS: &str = "
fn figure_skin(f: FigFragment) -> FigSurface {
    if (f.cut.x > fig[f.figure].y) {
        discard;
    }
    var s = fig_surface(f);
    s.color = textureSample(fig_tex0, fig_wrap, f.uv, 2).rgb * f.color.rgb;
    s.reach = 0.4;
    s.more = vec4<f32>(0.3, 0.1, 0.05, 0.0);
    return s;
}
fn figure_hair(f: FigFragment) -> FigSurface {
    var s = fig_surface(f);
    s.alpha = textureSample(fig_tex1, fig_clamp, f.uv, 0).a;
    s.more2 = vec4<f32>(f.along, 0.0);
    return s;
}
fn figure_light(s: FigSurface, to: vec3<f32>, view: vec3<f32>, light: vec3<f32>, gloss: f32) -> vec3<f32> {
    let wrap = max((dot(s.normal, to) + s.reach) / (1.0 + s.reach), 0.0);
    return fig_plain_light(s, to, view, light, gloss) + light * wrap * s.more.rgb;
}
";

fn paints() -> Vec<FigurePaint> {
    vec![FigurePaint::new("skin", &[0]), FigurePaint::new("hair", &[0, 1]).soft().both_sides()]
}

/// Guard: the picture's and the depth module compile, with everything a kit
/// may bring and with nothing but its paints.
#[test]
fn the_shaders_compile_with_and_without_the_kits_own_parts() {
    let plain = "fn figure_skin(f: FigFragment) -> FigSurface { return fig_surface(f); }\nfn figure_hair(f: FigFragment) -> FigSurface { return fig_surface(f); }\n";
    for (shared, code) in [(SHARED, PAINTS), ("", plain)] {
        let src = lit_source(&forward().unwrap(), shared, code, &paints());
        validate("lit", &src).unwrap();
        for four in [false, true] {
            for p in &paints() {
                assert_eq!(src.matches(&format!("fn {}(", entry(p, four))).count(), 1);
            }
        }
        assert_eq!(src.matches("\nfn figure_light(").count(), 1);
        validate("depth", &depth_source(shared)).unwrap();
    }
    assert!(has_holes(SHARED) && !has_holes(PAINTS));
}

fn body(scale: f32) -> FigureMesh {
    let v = |x: f32, y: f32| FigureVertex::default().at([x, y, 0.0], scale).facing([0.0, 0.0, 1.0]).bones([0; 4], [1.0, 0.0, 0.0, 0.0]);
    FigureMesh {
        scale,
        vertices: vec![v(0.0, 0.0), v(1.0, 0.0), v(0.0, 2.0)],
        indices: vec![0, 1, 2, 0, 2, 1, 0, 1, 2],
        parts: vec![FigurePart { paint: 0, lods: vec![(0, 6), (6, 3)], casts: true }, FigurePart { paint: 1, lods: vec![(3, 3)], casts: false }],
    }
}

fn kit() -> KitFigures {
    let mut k = KitFigures::default();
    for name in ["skins", "hair"] {
        k.add_texture(FigureTexture { name: name.into(), color: true, layers: vec!["tex/a".into()], sizes: vec![("high".into(), 1024), ("low".into(), 512)] });
    }
    k.add_paint(FigurePaint::new("skin", &[0])).unwrap();
    k.add_paint(FigurePaint::new("hair", &[1, 0]).soft()).unwrap();
    k
}

const HERE: [[f32; 4]; 3] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

fn figure(mesh: FigureId, z: f32) -> FigureDraw {
    let mut place = HERE;
    place[2][3] = z;
    FigureDraw { mesh, place, joints: 0, records: 0, parts: !0, lod: 0, far_lod: 1, open: false, ball: [0.0, 1.0, z, 2.0], hand: false, casts: true, still: 0 }
}

fn camera() -> CameraPose {
    CameraPose { eye: [0.0, 1.0, 0.0], target: [0.0, 1.0, -1.0], up: [0.0, 1.0, 0.0], fov_y_deg: 60.0 }
}

/// Guard: a vertex survives the trip to snorm and back, and its weights add
/// up to the whole.
#[test]
fn vertices_pack_and_come_back() {
    assert_eq!(core::mem::size_of::<FigureVertex>(), 40);
    let v = FigureVertex::default().at([0.5, -1.0, 0.25], 2.0).uv([0.25, 1.5]).uv2([-3.0, 4.0]).cut([0.0, 1.0, -4.0, 9.0]);
    let back = |s: i16| f32::from(s) / 32767.0;
    for (k, want) in [0.5, -1.0, 0.25].into_iter().enumerate() {
        assert!((back(v.pos[k]) * 2.0 - want).abs() < 1e-4);
    }
    assert_eq!(v.uv, [16384, 65535]);
    assert_eq!((back(v.uv2[1]) * 4.0, back(v.cut[2]) * 4.0, back(v.cut[3]) * 4.0), (4.0, -4.0, 4.0));
    for n in [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [0.6, -0.48, -0.64], [-0.36, 0.48, 0.8]] {
        // `fig_octa` of the shader.
        let e = octa(n).map(back);
        let z = 1.0 - e[0].abs() - e[1].abs();
        let t = (-z).max(0.0);
        let q = [e[0] + if e[0] >= 0.0 { -t } else { t }, e[1] + if e[1] >= 0.0 { -t } else { t }, z];
        let l = q.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!(q.iter().zip(n).all(|(a, b)| (a / l - b).abs() < 1e-3), "{n:?} came back as {q:?}");
    }
    for w in [[1.0, 0.0, 0.0, 0.0], [0.33, 0.33, 0.33, 0.01], [0.2, 0.2, 0.2, 0.2], [0.0; 4], [3.0, 1.0, 0.0, 0.0]] {
        assert_eq!(weights(w).iter().map(|&v| u32::from(v)).sum::<u32>(), 255, "{w:?}");
    }
}

#[test]
fn a_bad_mesh_says_why() {
    let mut k = kit();
    let mut bad = body(2.0);
    bad.indices[1] = 9;
    assert!(k.add_mesh(bad).unwrap_err().contains("index 9 of 3 vertices"));
    let mut bad = body(2.0);
    bad.parts[1].lods[0] = (6, 6);
    assert!(k.add_mesh(bad).unwrap_err().contains("part 1 reaches past the 9 indices"));
    let mut bad = body(2.0);
    bad.parts[0].paint = 2;
    assert!(k.add_mesh(bad).unwrap_err().contains("paint 2 of 2"));
    assert!(k.add_paint(FigurePaint::new("x", &[7])).unwrap_err().contains("textures [7]"));
    assert_eq!(k.sizes(), (0, 0), "nothing was taken for them");
}

/// Guard: meshes lie next to each other, a removed one's place is used again,
/// and its id is dead for good.
#[test]
fn meshes_come_and_go() {
    let mut k = kit();
    let a = k.add_mesh(body(2.0)).unwrap();
    let b = k.add_mesh(body(2.0)).unwrap();
    let ups = k.take_uploads();
    assert_eq!(ups.iter().map(|u| (u.vertices.0, u.indices.0, u.indices.1.len())).collect::<Vec<_>>(), [(0, 0, 10), (3, 10, 10)]);
    k.remove_mesh(a);
    k.remove_mesh(a);
    let c = k.add_mesh(body(2.0)).unwrap();
    assert_eq!((k.triangles(a), k.triangles(b), k.triangles(c)), (0, 3, 3));
    k.remove_mesh(c);
    assert!(k.take_uploads().is_empty(), "it was gone before it went up");
    assert_ne!(a, c);
}

/// Guard: headers come first and point at the records, parts sort by paint,
/// the level of detail and the part mask hold, and what the camera can't see
/// still casts.
#[test]
fn draws_pack_into_runs() {
    let mut k = kit();
    let id = k.add_mesh(body(2.0)).unwrap();
    let view = [planes(&crate::shaders::view_proj(&camera(), 1.0))];
    let eye = camera().eye;
    let (mut data, mut runs) = (Vec::new(), Vec::new());
    let joints = k.push(&HERE);
    let own = k.push(&[[7.0; 4]]);
    k.draw(FigureDraw { joints, records: own, ..figure(id, -20.0) });
    k.draw(FigureDraw { joints, records: own, ..figure(id, -5.0) });
    k.draw(FigureDraw { joints, records: own, parts: 1, ..figure(id, 30.0) });
    k.pack(eye, &view, &camera_rows(&camera()), &mut data, &mut runs);
    assert_eq!(runs.iter().map(|r| (r.paint, r.ball[2], r.lit, r.far, r.seen)).collect::<Vec<_>>(), [
        (0, -5.0, (0, 6), (6, 3), true),
        (0, -20.0, (0, 6), (6, 3), true),
        (0, 30.0, (0, 0), (6, 3), false),
        (1, -5.0, (3, 3), (0, 0), true),
        (1, -20.0, (3, 3), (0, 0), true),
    ]);
    assert_eq!(data.len(), 5 * HEAD + 4);
    for r in &runs {
        let h = &data[r.head as usize * HEAD..][..HEAD];
        assert_eq!((h[2][3], h[3][2], h[3][3]), (r.ball[2], 2.0, r.paint as f32));
        assert_eq!(data[h[3][0] as usize..][..3], HERE);
        assert_eq!(data[h[3][1] as usize], [7.0; 4]);
    }
    let was: Vec<u64> = runs.iter().map(|r| r.hash).collect();
    k.pack(eye, &view, &HERE, &mut data, &mut runs);
    assert!(runs.is_empty() && data.is_empty(), "a frame's draws are that frame's");
    // A still figure keeps its number, a moving one never does.
    let mut hash = |still| {
        k.draw(FigureDraw { still, ..figure(id, -5.0) });
        k.pack(eye, &view, &HERE, &mut data, &mut runs);
        runs[0].hash
    };
    assert_eq!(hash(5), hash(5));
    assert_ne!(hash(5), hash(6));
    assert_ne!(hash(0), hash(0));
    assert!(!was.contains(&hash(0)));
}

/// Guard: a figure in the hand goes first, casts nothing and stands where the
/// camera is.
#[test]
fn hand_figures_go_with_the_camera() {
    let mut k = kit();
    let id = k.add_mesh(body(2.0)).unwrap();
    let cam = CameraPose { eye: [3.0, 1.0, 2.0], target: [4.0, 1.0, 2.0], ..camera() };
    let (mut data, mut runs) = (Vec::new(), Vec::new());
    k.draw(figure(id, 0.0));
    let mut held = figure(id, 0.0);
    held.place = [[1.0, 0.0, 0.0, 0.1], [0.0, 1.0, 0.0, -0.2], [0.0, 0.0, 1.0, -0.5]];
    k.draw(FigureDraw { hand: true, parts: 1, ..held });
    k.pack(cam.eye, &[], &camera_rows(&cam), &mut data, &mut runs);
    assert!(runs[0].hand && runs[0].seen && runs[0].far.1 == 0 && !runs[0].solid);
    let h = &data[runs[0].head as usize * HEAD..][..HEAD];
    // Looking along +x: right is +z, back is -x.
    let at: [f32; 3] = core::array::from_fn(|r| h[r][3]);
    assert!(at.iter().zip([3.5, 0.8, 2.1]).all(|(a, b)| (a - b).abs() < 1e-5), "{at:?}");
    assert_eq!(h[3][3], 64.0);
    let vp = Hand::default().view_proj(&cam, 1.0);
    let p = crate::math::transform_point(&vp, at);
    assert!(p[0] > 0.0 && p[1] < 0.0 && p[2] > 0.0 && p[2] < 1.0, "right, below and in range: {p:?}");
}

#[test]
fn texture_files_by_tier_and_format() {
    let k = kit();
    let t = &k.textures()[0];
    assert_eq!((t.size_for("high"), t.size_for("low"), t.size_for("ultra")), (1024, 512, 512));
    assert_eq!(t.url(0, 1024, TexFormat::Bc7).as_deref(), Some("tex/a.1024.bc7.ktx2"));
    assert_eq!(t.url(1, 1024, TexFormat::Bc7), None);
}
