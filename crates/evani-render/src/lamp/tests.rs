//! Native tests of the lamps: what a lamp lights, who gets a shadow map, what
//! a map sees and when it is drawn again, and every shader variant this build
//! has through naga.

use super::*;
use crate::world::RenderWorld;

/// A repeatable stream of numbers in -1..1.
struct Dice(u32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 8_388_608.0 - 1.0
    }

    fn point(&mut self, size: f32) -> [f32; 3] {
        [self.roll() * size, self.roll() * size, self.roll() * size]
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn at(position: [f32; 3], range: f32) -> Light {
    Light::new(position, [1.0; 3], range, 1.0)
}

/// Guard: the ball the binning pass and the culling use holds every point the
/// lamp can reach, at every cone width, and is no bigger than its range.
#[test]
fn the_ball_holds_everything_a_lamp_lights() {
    let mut d = Dice(7);
    for deg in [5.0, 20.0, 45.0, 60.0, 80.0, 89.0, 100.0, 170.0] {
        for _ in 0..40 {
            let l = Lamp::spot(at(d.point(5.0), 9.0), d.point(1.0), deg);
            let (b, axis) = (l.ball(), l.axis());
            assert!(b[3] <= 9.0 + 1e-3, "{deg}: radius {}", b[3]);
            for _ in 0..200 {
                let v = d.point(9.0);
                let len = dot(v, v).sqrt();
                if len > 9.0 || dot(v, axis) < len * deg.to_radians().cos() {
                    continue;
                }
                let e = sub([0, 1, 2].map(|k| l.light.position[k] + v[k]), [b[0], b[1], b[2]]);
                assert!(dot(e, e).sqrt() <= b[3] + 1e-3, "{deg}: {v:?} is lit but outside the ball");
            }
        }
    }
    let l = Lamp::round(at([1.0, 2.0, 3.0], 4.0));
    assert_eq!((l.ball(), l.faces()), ([1.0, 2.0, 3.0, 4.0], 6));
    assert_eq!(Lamp::spot(at([0.0; 3], 4.0), [0.0, -1.0, 0.0], 40.0).faces(), 1);
    assert_eq!(Lamp::spot(at([0.0; 3], 4.0), [0.0, -1.0, 0.0], 85.0).faces(), 6, "too wide for one map");
}

/// The lamp list runs beside the light list: plain lights between lamps, and
/// lamps with nothing to give, keep the pairing.
#[test]
fn lamps_pair_with_their_lights() {
    let mut rw = RenderWorld::default();
    rw.draw_light(at([0.0; 3], 1.0));
    rw.draw_lamp(Lamp::round(at([1.0; 3], 2.0)));
    rw.draw_lamp(Lamp::round(at([9.0; 3], 0.0)));
    rw.draw_light(at([2.0; 3], 3.0));
    rw.draw_lamp(Lamp::torch(at([3.0; 3], 4.0), [0.0, 0.0, 1.0], 30.0));
    assert_eq!(rw.lights.len(), 4, "the lamp with no range is dropped");
    let pairs: Vec<Option<usize>> = (0..rw.lights.len()).map(|i| lamp_of(&rw.lamps, i)).collect();
    assert_eq!(pairs, [None, Some(0), None, Some(1)]);
    assert_eq!(rw.lamps[1].1.light, rw.lights[3]);
    rw.clear();
    assert!(rw.lamps.is_empty());
}

/// The record the shader reads: a round lamp has no cone, a spot's cone fades
/// from its inner to its outer angle, a torch has the reflector's spread.
#[test]
fn a_lamp_is_written_as_the_shader_reads_it() {
    let beam = |w: &[f32; LAMP_WORDS], deg: f32| if w[3] < -1.5 { 1.0 } else { ((deg.to_radians().cos() - w[3]) * w[4]).clamp(0.0, 1.0) };
    let mut w = [9.0; LAMP_WORDS];
    write_lamp(&mut w, &Lamp::round(at([0.0; 3], 5.0)).falloff(1.5).size(0.25).shine(2.0));
    assert_eq!((beam(&w, 0.0), beam(&w, 179.0)), (1.0, 1.0));
    assert_eq!(&w[5..8], &[0.75, 0.0625, 2.0]);
    assert_eq!((w[12], w[15]), (0.0, 0.0), "no shadow until one is planned");
    assert_eq!(&w[24..], &[0.0, 0.0, 0.0, 5.0]);
    let l = Lamp { cone: Some(Cone { direction: [0.0, -3.0, 0.0], inner_deg: 20.0, outer_deg: 40.0, beam: Beam::Even }), ..Lamp::round(at([0.0; 3], 5.0)) };
    write_lamp(&mut w, &l);
    assert_eq!(&w[..3], &[0.0, -1.0, 0.0]);
    assert!(beam(&w, 19.0) == 1.0 && beam(&w, 41.0) == 0.0);
    assert!((0.05..0.95).contains(&beam(&w, 30.0)));
    write_lamp(&mut w, &Lamp::torch(at([0.0; 3], 5.0), [1.0, 0.0, 0.0], 45.0));
    assert!((w[15] - 1.0).abs() < 1e-4, "1 / tan 45");
    let doc = crate::shaders::LAMPS;
    let fields = &doc[doc.find("struct LampShape").unwrap()..doc.find("struct Lamps").unwrap()];
    assert_eq!(fields.matches("vec4<f32>").count() + 1, LAMP_WORDS / 4, "seven vec4s, two of them the layers");
}

fn module() -> String {
    use crate::splice::{Bodies, splice};
    let slots = crate::shaders::forward_slots();
    splice(crate::shaders::FORWARD.source, &slots, Bodies::Current).unwrap().source
}

/// `gpu/lights.rs`'s hook, which this module's splice is handed.
const HOOK: &str = "frame.ambient.rgb + frame.light_color.rgb * diffuse";
const HOOKED: &str = "frame.ambient.rgb + point_lights(in.world, n, in.pos) + frame.light_color.rgb * diffuse";

fn validate(name: &str, src: &str) {
    let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(src)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(src)));
}

/// Guard: the forward module of this build, with the lamps in, compiles, every
/// lit stage calls them, and no line above the appended code moved.
#[test]
fn the_forward_module_takes_the_lamps() {
    let lights = include_str!("../gpu/lights.rs");
    assert!(lights.contains(&format!("const HOOK: &str = \"{HOOK}\";")) && lights.contains(&format!("const HOOKED: &str = \"{HOOKED}\";")));
    let plain = module();
    let mut src = plain.clone();
    wgsl::splice(&mut src, HOOK, HOOKED);
    assert!(!src.contains(HOOK) && src.contains(HOOKED));
    let changed: Vec<(&str, &str)> = plain.lines().zip(src.lines()).filter(|(a, b)| a != b).collect();
    let lit = cfg!(all(feature = "look-surface", not(feature = "relief")));
    assert!(changed.iter().all(|(a, _)| a.contains(HOOK) || (lit && a.contains("lit_points(in.world, n, in.pos)"))), "{changed:#?}");
    if lit {
        assert_eq!(src.matches("lamplight.shine * direct_occ").count(), plain.matches("var c = diff_col * (ambient + lit_points(").count());
        assert!(src.contains("lamplight.shine * direct_occ"));
    }
    // What the ambient patch adds after this one.
    if cfg!(feature = "ambient") {
        src.push_str("\nfn amb_occlusion(frag: vec4<f32>) -> f32 {\n    return 1.0;\n}\n");
    }
    if cfg!(feature = "ibl") {
        src.push_str("\nstruct StubAmb {\n    sun_color: vec4<f32>,\n};\n@group(0) @binding(15) var<uniform> amb: StubAmb;\nfn amb_sh(n: vec3<f32>) -> vec3<f32> {\n    return n;\n}\nfn amb_env(r: vec3<f32>, rough: f32) -> vec3<f32> {\n    return r * rough;\n}\n");
    }
    validate("forward", &src);
    // A shader that is not the forward module stays as it is.
    let mut other = "@vertex fn vs() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }".to_string();
    let was = other.clone();
    wgsl::splice(&mut other, HOOK, HOOKED);
    assert_eq!(other, was);
}

/// Guard: a mesh that a kit paints itself gets the lamps' highlights, from the
/// same walk over the lights as its diffuse term, on the mesh stage only; and
/// a kit that only colours its meshes changes nothing.
#[cfg(feature = "kit-surface")]
#[test]
fn a_kit_surface_shines_under_lamps() {
    const PLAIN: &str = "fn kit_material(p: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> { return vec4<f32>(1.0); }";
    const KIT: &str = "fn kit_surface(p: vec3<f32>, n: vec3<f32>, material: u32, nr: ptr<function, vec4<f32>>) -> vec4<f32> { (*nr).w = 0.2; return vec4<f32>(1.0); }\nfn kit_material(p: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> { return vec4<f32>(1.0); }";
    let lamps = || {
        let mut src = crate::shaders::forward_for_validation().unwrap();
        wgsl::splice(&mut src, HOOK, HOOKED);
        assert_eq!(src.contains("return slot_specular("), cfg!(all(feature = "look-surface", not(feature = "relief"))));
        src
    };
    let mut src = crate::kit_material::patch_forward(&lamps(), KIT).unwrap();
    assert!(crate::kit_surface::patch(&mut src, KIT));
    let before = src.lines().count();
    wgsl::kit_lights(&mut src);
    assert_eq!((src.matches("lamplight.shine * (1.0 - ").count(), src.lines().count()), (1, before));
    let stage = &src[src.find("fn fs_main(").unwrap()..];
    let stage = &stage[..stage.find("\n}").unwrap()];
    assert!(stage.contains("lamplight.diffuse") && !stage.contains("point_lights("));
    for h in ["frame.ambient.rgb + ", "frame.light_color.rgb * diffuse)"] {
        assert!(stage.contains(h), "the ambient patch still finds {h}");
    }
    validate("kit surface", &src);
    let mut plain = crate::kit_material::patch_forward(&lamps(), PLAIN).unwrap();
    let was = plain.clone();
    wgsl::kit_lights(&mut plain);
    assert_eq!(plain, was);
}

#[cfg(feature = "clustered")]
#[test]
fn the_binning_pass_takes_the_lamps() {
    let plain = include_str!("../../shaders/cluster_bin.wgsl");
    validate("plain bin", plain);
    let src = wgsl::bin_wgsl(plain);
    assert_eq!(src.matches("ball").count(), 4, "declared, its centre, its radius squared");
    assert!(!src.contains("l.pos_range.w * l.pos_range.w"));
    validate("bin", &src);
}

/// Both fragment readers consume packed bytes 1..=count. Cover all packing
/// boundaries over dirty storage, including zero, a full bin, index 255,
/// and more hits than the bin can hold.
#[cfg(feature = "clustered")]
#[test]
fn clusters_ignore_stale_words_and_keep_the_first_31_hits() {
    let src = include_str!("../../shaders/cluster_bin.wgsl");
    assert!(src.contains("if (count == MAX_IN)") && src.contains("k <= count / 4u"));
    let mut storage = [u32::MAX; 8];
    for hits in (0..=256u32).rev() {
        let mut words = [0u32; 8];
        let mut count = 0usize;
        // Simulate lanes arriving in reverse order, including the high bit
        // of each 32-light mask.
        let mut present = [0u32; 8];
        for i in (256 - hits..256).rev() {
            present[i as usize / 32] |= 1 << (i % 32);
        }
        'blocks: for (block, mut mask) in present.into_iter().enumerate() {
            while mask != 0 {
                let i = block as u32 * 32 + mask.trailing_zeros();
                mask &= mask - 1;
                count += 1;
                words[count / 4] |= i << ((count % 4) * 8);
                if count == 31 {
                    break 'blocks;
                }
            }
        }
        words[0] |= count as u32;
        storage[..=count / 4].copy_from_slice(&words[..=count / 4]);
        let read = (1..=(storage[0] & 255) as usize).map(|k| (storage[k / 4] >> ((k % 4) * 8)) & 255);
        assert!(read.eq((256 - hits..256).take(31)), "{hits} hits");
    }
}

/// The group range is conservative even where a 64-lane group crosses a
/// slice boundary (144 clusters per slice), including split-screen views.
#[cfg(feature = "clustered")]
#[test]
fn each_cluster_fits_the_depth_mask_of_its_group() {
    let src = include_str!("../../shaders/cluster_bin.wgsl");
    for text in ["const LANES: u32 = 64u;", "const PER_VIEW: u32 = 2304u;", "first + LANES - 1u", "firstTrailingBit(mask)"] {
        assert!(src.contains(text), "{text}");
    }
    let edge = |k| match k {
        0 => 0.0_f32,
        16 => 1e5,
        _ => 0.5 * (600.0_f32).powf(k as f32 / 16.0),
    };
    for c in 0..4 * 2304 {
        let group = c / 64;
        let first = group * 64 % 2304;
        let slice = c % 2304 / 144;
        assert_eq!(group / (2304 / 64), c / 2304);
        assert!(edge(first / 144) <= edge(slice));
        assert!(edge((first + 63) / 144 + 1) >= edge(slice + 1));
    }
}

#[cfg(feature = "lamp-shadows")]
mod shadows {
    use super::super::shadow::*;
    use super::*;

    fn setup(faces: u32) -> Setup {
        Setup { faces, res: 1024, distance: DISTANCE, fade: FADE, strength: 1.0, softness: SOFTNESS, bias: BIAS, normal_offset: NORMAL_OFFSET }
    }

    fn lamp_at(x: f32) -> (u32, Lamp) {
        (0, Lamp::spot(at([x, 3.0, 0.0], 8.0), [0.0, -1.0, 0.0], 50.0).shadow())
    }

    fn planned(lamps: &[(u32, Lamp)], eye: f32, s: &Setup) -> Vec<Planned> {
        let mut out = Vec::new();
        plan(lamps, &[[eye, 3.0, 0.0]], s, &mut out);
        out
    }

    /// Guard: nearest first, never more faces than the tier has, the player's
    /// torch before all, and a lamp the tier cannot serve does not block the
    /// others.
    #[test]
    fn the_nearest_lamps_get_the_maps() {
        let mut lamps: Vec<(u32, Lamp)> = [9.0, 1.0, 20.0, 5.0, 60.0].map(lamp_at).to_vec();
        let ids = |v: &[Planned]| v.iter().map(|p| p.lamp).collect::<Vec<_>>();
        assert_eq!(ids(&planned(&lamps, 0.0, &setup(24))), [1, 3, 0, 2], "the one 60 m off is past the limit");
        assert_eq!(ids(&planned(&lamps, 0.0, &setup(2))), [1, 3]);
        lamps.push((0, Lamp::torch(at([0.0, 3.0, 0.0], 30.0), [1.0, 0.0, 0.0], 35.0)));
        assert_eq!(ids(&planned(&lamps, 50.0, &setup(1))), [5], "the torch, though a lamp hangs nearer");
        lamps.push((0, Lamp::round(at([0.5, 3.0, 0.0], 8.0)).shadow()));
        let v = planned(&lamps, 0.0, &setup(4));
        assert_eq!(ids(&v), [5, 1, 3, 0], "six faces never fit in four");
        assert_eq!(ids(&planned(&lamps, 0.0, &setup(8))), [5, 6, 1], "1 + 6 + 1 faces");
        // Two eyes: whichever is nearer counts.
        let mut out = Vec::new();
        plan(&lamps[..5], &[[0.0, 3.0, 0.0], [60.0, 3.0, 0.0]], &setup(2), &mut out);
        assert_eq!(ids(&out), [4, 1]);
        // No shadow asked for, none given.
        assert!(planned(&[(0, Lamp::round(at([0.0; 3], 5.0)))], 0.0, &setup(24)).is_empty());
    }

    #[test]
    fn shadow_budget_keeps_the_first_excluded_lamp_for_the_fade() {
        let mut lamps: Vec<_> = (1..=256).rev().map(|x| lamp_at(x as f32)).collect();
        let s = setup(4);
        let picked = planned(&lamps, 0.0, &s);
        assert_eq!(picked.len(), 4);
        for (i, p) in picked.iter().enumerate() {
            assert_eq!(p.lamp, 255 - i);
            assert_eq!(p.strength, (4 - i) as f32 / s.fade);
        }
        // The extra lamp ties the last place. At exactly this distance
        // neither tied lamp may cast a visible shadow.
        lamps.push(lamp_at(4.0));
        let picked = planned(&lamps, 0.0, &s);
        assert_eq!(picked.len(), 3);
        assert_eq!(picked[2].strength, 1.0 / s.fade);
    }

    /// Guard: walking past more lamps than there are maps never switches a
    /// shadow on or off at once; its strength moves a little each step.
    #[test]
    fn shadows_fade_before_they_change_hands() {
        let lamps: Vec<(u32, Lamp)> = (0..30).map(|i| lamp_at(i as f32 * 3.7)).collect();
        let s = Setup { distance: 25.0, ..setup(5) };
        let strengths = |eye: f32| {
            let mut v = vec![0.0; lamps.len()];
            for p in planned(&lamps, eye, &s) {
                v[p.lamp] = p.strength;
            }
            v
        };
        let step = 0.05;
        let mut was = strengths(0.0);
        let mut full = 0;
        for i in 1..2000 {
            let now = strengths(i as f32 * step);
            for (k, (a, b)) in was.iter().zip(&now).enumerate() {
                assert!((a - b).abs() <= 2.0 * step / s.fade + 1e-3, "lamp {k} jumps from {a} to {b} at {}", i as f32 * step);
            }
            full += usize::from(now.iter().any(|v| *v > 0.99));
            was = now;
        }
        assert!(full > 500, "the nearest shadows are at full strength most of the way ({full})");
    }

    fn project(m: &crate::math::Mat4, p: [f32; 3]) -> [f32; 4] {
        [0, 1, 2, 3].map(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
    }

    /// Guard: the matrix a face is drawn with puts a point exactly where
    /// shaders/lamp_shadows.wgsl looks for it (its maths, written out here),
    /// for torches in every direction and for all six sides of a round lamp,
    /// and leaves the filter room at the edges.
    #[test]
    fn a_map_is_drawn_as_the_shader_reads_it() {
        let src = crate::shaders::LAMP_SHADOWS;
        for line in ["dot(v, cross(fwd, up)), dot(v, up)) * (zoom / z)", "vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y)", "far / (far - near) * (1.0 - near / to)"] {
            assert!(src.contains(line), "the lookup changed: {line}");
        }
        let s = setup(24);
        let mut d = Dice(3);
        let mut faces_hit = [0; 6];
        for n in 0..400 {
            let light = at(d.point(4.0), 12.0);
            let l = if n % 2 == 0 { Lamp::torch(light, d.point(1.0), 10.0 + 34.0 * (d.roll() + 1.0)) } else { Lamp::round(light).shadow() };
            let mut w = [0.0; LAMP_WORDS];
            write_lamp(&mut w, &l);
            write_shadow(&mut w, &l, &Planned { lamp: 0, strength: 1.0, faces: l.faces() }, &[0; 6][..l.faces() as usize], &s);
            let v = d.point(6.0);
            let len = dot(v, v).sqrt();
            // The shader's choice of side and axes.
            let (face, fwd, up) = if w[14] > 1.5 {
                let a = v.map(f32::abs);
                let side = |k: usize| if v[k] > 0.0 { 0 } else { 1 };
                let k = if a[0] >= a[1] && a[0] >= a[2] { 0 } else if a[1] >= a[2] { 1 } else { 2 };
                let mut f = [0.0; 3];
                f[k] = if side(k) == 0 { 1.0 } else { -1.0 };
                (k * 2 + side(k), f, if k == 1 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] })
            } else {
                (0, [w[0], w[1], w[2]], [w[8], w[9], w[10]])
            };
            let cos_edge = if w[3] < -1.5 { -1.0 } else { w[3] };
            if len < 0.5 || dot(v, [w[0], w[1], w[2]]) < len * cos_edge && w[3] > -1.5 {
                continue;
            }
            faces_hit[face] += 1;
            let (z, zoom, near, far) = (dot(v, fwd), w[11], w[13], l.light.range);
            let right = [fwd[1] * up[2] - fwd[2] * up[1], fwd[2] * up[0] - fwd[0] * up[2], fwd[0] * up[1] - fwd[1] * up[0]];
            let ndc = [dot(v, right) * zoom / z, dot(v, up) * zoom / z];
            let depth = far / (far - near) * (1.0 - near / z);
            let c = project(&face_view_proj(&l, face as u32, &s), [0, 1, 2].map(|k| l.light.position[k] + v[k]));
            for (got, want) in [c[0] / c[3], c[1] / c[3], c[2] / c[3]].iter().zip([ndc[0], ndc[1], depth]) {
                assert!((got - want).abs() < 2e-3, "lamp {n}, face {face}: {got} for {want}");
            }
            // Room for the filter: its reach stays on the map.
            let room = 1.0 - 2.0 * 3.0 / s.res as f32;
            assert!(ndc[0].abs() <= room && ndc[1].abs() <= room, "{ndc:?} leaves no room");
        }
        assert!(faces_hit.iter().all(|n| *n > 5), "{faces_hit:?}");
    }

    /// Guard: a still lamp over a still scene is drawn once; the figure that
    /// walks through redraws only the maps that see it, and so does taking it
    /// away again.
    #[test]
    fn a_map_is_drawn_again_only_when_something_in_it_changed() {
        let s = setup(24);
        let lamps = [lamp_at(0.0).1, lamp_at(40.0).1];
        let mut layers = Layers::default();
        layers.reset(4);
        let mut at_layers = Vec::new();
        let mut frame = |lamps: &[Lamp], casters: &[Caster]| -> Vec<bool> {
            let keys: Vec<u64> = lamps.iter().map(|l| face_key(l, 0)).collect();
            layers.assign(&keys, &mut at_layers);
            lamps
                .iter()
                .zip(&at_layers)
                .map(|(l, &layer)| {
                    let vp = face_view_proj(l, 0, &s);
                    let c = Face::new(layer, &vp, l.ball()).content(&vp, casters);
                    layers.stale(layer, c)
                })
                .collect()
        };
        let crate_at = |x: f32, id: u64| Caster { ball: [x, 0.5, 0.0, 0.8], hash: mix_words(id, &[x]) };
        let room = [crate_at(1.0, 1), crate_at(39.0, 2), crate_at(20.0, 3)];
        assert_eq!(frame(&lamps, &room), [true, true]);
        assert_eq!(frame(&lamps, &room), [false, false]);
        let swapped = [room[2], room[0], room[1]];
        assert_eq!(frame(&lamps, &swapped), [false, false], "the order they come in does not matter");
        let mut walk = room.to_vec();
        walk.push(crate_at(0.5, 4));
        assert_eq!(frame(&lamps, &walk), [true, false]);
        walk[3] = crate_at(0.6, 4);
        assert_eq!(frame(&lamps, &walk), [true, false]);
        walk[3] = crate_at(20.0, 4);
        assert_eq!(frame(&lamps, &walk), [true, false], "gone from the first lamp, not yet at the second");
        assert_eq!(frame(&lamps, &room), [false, false]);
        // The other lamp's map survives while a torch swings about.
        for i in 0..6 {
            let a = i as f32 * 0.3;
            let torch = Lamp::torch(at([0.0, 1.6, 0.0], 20.0), [a.cos(), 0.0, a.sin()], 35.0);
            assert_eq!(frame(&[torch, lamps[1]], &room), [true, false], "swing {i}");
        }
        // The first lamp comes back to a map someone else drew over, or not:
        // either way what it finds is its own.
        frame(&lamps, &room);
        assert_eq!(frame(&lamps, &room), [false, false]);
        assert_eq!(Face::new(0, &face_view_proj(&lamps[0], 0, &s), lamps[0].ball()).content(&[0.0; 16], &[Caster::NONE]) & 1, 1);
    }

    /// Guard: two faces never share a layer, and nobody is left without one.
    #[test]
    fn every_face_has_a_layer_of_its_own() {
        let mut layers = Layers::default();
        layers.reset(7);
        let mut out = Vec::new();
        for f in 0..50u64 {
            let keys: Vec<u64> = (0..7).map(|k| if k % 3 == 0 { f * 100 + k } else { k }).collect();
            layers.assign(&keys, &mut out);
            let mut seen = out.clone();
            seen.sort_unstable();
            assert_eq!(seen, [0, 1, 2, 3, 4, 5, 6], "frame {f}");
        }
        // Two lamps exactly alike.
        layers.assign(&[5, 5], &mut out);
        assert_ne!(out[0], out[1]);
    }

    #[test]
    fn empty_cube_sides_never_sample_a_stale_layer() {
        let s = setup(6);
        let lamp = Lamp::round(at([0.0; 3], 12.0)).shadow();
        let p = Planned { lamp: 0, faces: 6, strength: 1.0 };
        let mut cache = Layers::default();
        cache.reset(1);
        let mut batch = FaceBatch::default();
        let mut frame = |seen, meshes: &[Caster], models: &[Caster], draws, expected_side: Option<usize>| {
            batch.clear();
            batch.push(&lamp, seen, &s, meshes, models);
            assert_eq!(batch.needed(), u32::from(expected_side.is_some()));
            let mut drawn = 0;
            batch.assign(&mut cache, |_, _| drawn += 1);
            assert_eq!(drawn, draws);
            let mut w = [0.0; LAMP_WORDS];
            write_lamp(&mut w, &lamp);
            write_shadow(&mut w, &lamp, &p, batch.layers(), &s);
            if let Some(side) = expected_side {
                assert_eq!(w[12], 1.0);
                for (i, &layer) in w[16..22].iter().enumerate() {
                    assert_eq!(layer, if i == side { 0.0 } else { -1.0 });
                }
            } else {
                assert_eq!(w[12], 0.0, "all empty: bypass the whole lookup");
            }
        };
        let x = Caster { ball: [4.0, 0.0, 0.0, 0.2], hash: 0 };
        let z = Caster { ball: [0.0, 0.0, -4.0, 0.2], hash: 17 };
        frame(true, &[], &[], 0, None);
        frame(true, &[x], &[], 1, Some(0));
        frame(true, &[x], &[], 0, Some(0));
        frame(true, &[x, x], &[], 1, Some(0)); // zero hashes still count
        frame(true, &[x], &[], 1, Some(0));
        frame(true, &[Caster::NONE], &[], 0, None);
        frame(false, &[x], &[], 0, None);
        frame(true, &[x], &[], 0, Some(0)); // still cached and identical
        frame(true, &[], &[z], 1, Some(5)); // the other side reclaims the layer
        frame(true, &[x], &[], 1, Some(0));
        frame(true, &[], &[], 0, None);
        frame(true, &[Caster { hash: 9, ..x }], &[], 1, Some(0));
        let src = crate::shaders::LAMP_SHADOWS;
        assert!(src.find("if (layer < 0)").unwrap() < src.find("lamp_soft(layer, uv, depth)").unwrap());
    }

    #[test]
    fn hidden_and_empty_spots_leave_no_holes_in_physical_layers() {
        let s = setup(4);
        let mut batch = FaceBatch::default();
        let lamp = lamp_at(0.0).1;
        let caster = [Caster { ball: [0.0, 0.5, 0.0, 0.2], hash: 11 }];
        for (seen, occupants) in [(false, &caster[..]), (true, &[]), (true, &caster[..])] {
            batch.push(&lamp, seen, &s, occupants, &[]);
        }
        assert_eq!(batch.needed(), 1);
        let mut cache = Layers::default();
        cache.reset(1);
        let mut draws = 0;
        batch.assign(&mut cache, |face, _| {
            assert_eq!(face.layer, 0);
            draws += 1;
        });
        assert_eq!(draws, 1);
        assert_eq!(batch.layers(), &[u32::MAX, u32::MAX, 0]);
    }

    /// Guard: the ball of a turned, stretched box holds all its corners, and
    /// touches the furthest.
    #[test]
    fn a_boxs_ball_holds_its_corners() {
        let mut d = Dice(11);
        for _ in 0..200 {
            let m: Vec<f32> = (0..12).map(|_| d.roll() * 2.0).collect();
            let (c, h) = (d.point(3.0), d.point(2.0).map(f32::abs));
            let b = box_ball(&m, c, h);
            let mut far = 0.0f32;
            for k in 0..8 {
                let l = [0, 1, 2].map(|i| c[i] + if k >> i & 1 == 1 { h[i] } else { -h[i] });
                let w = [0, 1, 2].map(|r| m[r * 4] * l[0] + m[r * 4 + 1] * l[1] + m[r * 4 + 2] * l[2] + m[r * 4 + 3]);
                let e = sub(w, [b[0], b[1], b[2]]);
                far = far.max(dot(e, e).sqrt());
            }
            assert!((far - b[3]).abs() < 1e-3, "{far} for {}", b[3]);
        }
    }

    #[test]
    fn runs_join_neighbours() {
        let l = lamp_at(0.0).1;
        let face = Face::new(0, &face_view_proj(&l, 0, &setup(4)), l.ball());
        let (inside, outside) = (Caster { ball: [0.0, 0.0, 0.0, 0.5], hash: 1 }, Caster { ball: [50.0, 0.0, 0.0, 0.5], hash: 1 });
        let list = [inside, inside, outside, inside, Caster::NONE, outside, inside];
        let mut runs = Vec::new();
        seen_runs(&face, &list, |f, n| runs.push((f, n)));
        assert_eq!(runs, [(0, 2), (3, 1), (6, 1)]);
    }

    /// Guard: a crate behind the camera still throws its shadow into the
    /// picture, so culling keeps it while its lamp has a map, and only then.
    #[test]
    fn culling_keeps_what_a_lamp_shows() {
        use crate::cull::{CullStats, run};
        use crate::mesh::MeshId;
        use crate::world::MeshInstance;
        let camera = evani_core::camera::CameraPose { eye: [0.0, 1.7, 0.0], target: [0.0, 1.7, -5.0], up: [0.0, 1.0, 0.0], fov_y_deg: 60.0 };
        let kept = |balls: &[[f32; 4]]| {
            let mut rw = RenderWorld { camera, ..RenderWorld::default() };
            rw.meshes.push(MeshInstance::new(MeshId::CUBE, [0.0, 0.5, 4.0]));
            rw.meshes.push(MeshInstance::new(MeshId::CUBE, [0.0, 0.5, 40.0]));
            let mut world = evani_core::ecs::World::new();
            let mut stats = CullStats::default();
            stats.lamps.extend_from_slice(balls);
            world.insert_resource(stats);
            run(&world, &mut rw, [1280, 720], None);
            rw.meshes.len()
        };
        assert_eq!(kept(&[]), 0);
        let lamp = Lamp::spot(at([0.0, 4.0, 4.0], 10.0), [0.0, -0.6, -0.8], 60.0);
        assert_eq!(kept(&[lamp.ball()]), 1, "the near crate stays, the far one goes");
    }

    /// The params reach the setup, and a tier without maps has no shadows.
    #[test]
    fn a_tier_without_maps_casts_none() {
        let tiers = evani_core::tiers::Tiers::builtin().unwrap();
        let mut reg = evani_core::params::ParamRegistry::default();
        let p = ShadeParams::lookup(&reg);
        let read = |id: &str, reg: &evani_core::params::ParamRegistry| {
            let t = tiers.presets().iter().find(|t| t.id == id).unwrap();
            Setup::read(reg, &p, t, 8192, 256)
        };
        assert!(read("low", &reg).is_none() && read("lite", &reg).is_none());
        let (m, h, u) = (read("medium", &reg).unwrap(), read("high", &reg).unwrap(), read("ultra", &reg).unwrap());
        assert!(m.faces < h.faces && h.faces < u.faces && m.res < h.res);
        let tier = |id: &str| tiers.presets().iter().find(|t| t.id == id).unwrap();
        let mut cache = Layers::default();
        cache.reset(u.faces);
        assert!(cache.fits_tier(u.res, tier("ultra")));
        assert!(!cache.fits_tier(u.res, tier("high")), "too many layers after a downgrade");
        cache.reset(1);
        assert!(cache.fits_tier(h.res, tier("high")));
        assert!(!cache.fits_tier(h.res, tier("medium")), "too large even for one layer");
        assert!(!cache.fits_tier(m.res, tier("low")), "no shadow maps on this tier");
        let mut head = [0.0; HEAD_WORDS];
        write_head(&mut head, Some(&m), 1.5);
        assert_eq!((head[0], head[4], head[5]), (1.0 / m.res as f32, 0.0, 1.5), "the narrow filter");
        write_head(&mut head, Some(&u), 1.5);
        assert_eq!(head[4], 1.0, "the wide one");
        let _ = &mut reg;
    }
}
