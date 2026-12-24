//! Kit materials (feature `kit-materials`): more of a real material for the
//! surfaces a kit paints itself (`kit-surface`, [`crate::kit_surface`]).
//!
//! * [`crate::MeshInstance::material`] may be any number below
//!   [`MAX_KIT_MATERIALS`], and the kit's code gets it as it is, in the
//!   picture and in the shadow maps. The look's table keeps its 16 slots:
//!   a higher number takes base colour, glow and the unlit flag from the
//!   last one.
//! * `kit_surface` may write three more values. They start at 0, 1 and 1 for
//!   every fragment, and left alone they change nothing:
//!   `kit_metal` (0: stone, paint, cloth; 1: bare metal, which has no
//!   diffuse colour and tints its highlights with its base colour),
//!   `kit_ao` (the share of the ambient light that reaches the point:
//!   joints, cracks; lamps and the sun don't take it) and
//!   `kit_sky` (the share of the sky a smooth surface mirrors: 0 indoors).
//!   `kit_atmosphere` may read them too.
//! * A metal's ambient term stays its base colour times the ambient light:
//!   that is what it mirrors when the light is the same all round.
//!
//! * [`KitMaterial::set_live`] changes a few of the kit's records in place,
//!   for numbers that move with every frame.
//!
//! Spliced in after the kit surface and the lamps' highlights, on lines that
//! are there already, so compiler messages keep their line numbers. Games
//! without the feature are byte for byte what they were.

use core::ops::Range;

use crate::kit_material::KitMaterial;
use crate::kit_surface::{HOOKED_SURFACE, SPEC_WGSL};

/// Material numbers a kit's code can tell apart.
pub const MAX_KIT_MATERIALS: u32 = 4096;

/// What the kit's code may write, in the forward and the shadow module.
pub const DECLARE_WGSL: &str = "\nvar<private> kit_metal: f32 = 0.0;\nvar<private> kit_ao: f32 = 1.0;\nvar<private> kit_sky: f32 = 1.0;\n";

/// `kit_spec` with a metal and a share of the sky.
const METAL_SPEC_WGSL: &str = include_str!("../shaders/kit_materials.wgsl");

/// The vertex stage's material number, and the fragment stage's look slot.
const NUMBER: [(&str, &str); 2] = [
    ("o.material = min(u32(max(in.inst_pos.w, 0.0)), 15u);", "o.material = u32(max(in.inst_pos.w, 0.0));"),
    ("let m = frame.materials[in.material];", "let m = frame.materials[min(in.material, 15u)];"),
];

/// The shadow module's vertex stage: the unlit flag comes from the look's
/// slot, the kit's cut-out gets the number itself.
const SHADOW_NUMBER: (&str, &str) = ("o.material = m;", "o.material = u32(max(in.inst_pos.w, 0.0));");

/// The mesh stage's lit line and its highlights. The ambient splice looks
/// for `frame.ambient.rgb + ` and for the end of the sun's term afterwards,
/// so both stay as they are.
const LIT: [(&str, &str); 3] = [
    ("base * (frame.ambient.rgb + ", "base * ((frame.ambient.rgb + vec3<f32>(0.0)) * kit_ao + "),
    ("frame.light_color.rgb * diffuse)", "(1.0 - kit_metal) * frame.light_color.rgb * diffuse)"),
    ("kit_spec(n, in.world, kit_nr.w, vis)", "kit_spec(n, in.world, kit_nr.w, vis, base)"),
];
/// The lights' part of it: with `lamps` one walk gives both terms, plain
/// lights are diffuse only. A build without either has neither text.
const LIT_LIGHTS: [(&str, &str); 4] = [
    ("point_lights(in.world, n, in.pos) + ", "point_lights(in.world, n, in.pos) * (1.0 - kit_metal) + "),
    ("lamplight.diffuse + ", "lamplight.diffuse * (1.0 - kit_metal) + "),
    ("kit_nr.w, 0.0), kit_nr.w < 0.99)", "kit_nr.w, kit_metal), kit_nr.w < 0.99 || kit_metal > 0.0)"),
    ("lamplight.shine * (1.0 - smoothstep(0.85, 0.99, kit_nr.w))", "lamplight.shine * max(1.0 - smoothstep(0.85, 0.99, kit_nr.w), kit_metal)"),
];

/// Which of a kit's records were changed in place, and how often.
#[derive(Debug, Clone, Default)]
pub struct Live {
    span: Range<usize>,
    count: u64,
}

impl KitMaterial {
    /// Change a few records in place: a clock, a fade, the eye. Only the
    /// records ever changed this way are uploaded, where
    /// [`KitMaterial::data_mut`] uploads the whole table, and the lamps'
    /// shadow maps are not drawn again for it, so the kit's cut-outs must
    /// not read them. Records past the end of the table are left out.
    pub fn set_live(&mut self, first: usize, records: &[[f32; 4]]) {
        let end = (first + records.len()).min(self.data.len());
        let Some(d) = self.data.get_mut(first..end).filter(|d| !d.is_empty()) else { return };
        d.copy_from_slice(&records[..end - first]);
        let was = self.live.span.clone();
        self.live.span = if was.is_empty() { first..end } else { was.start.min(first)..was.end.max(end) };
        self.live.count += 1;
    }

    /// Hand the live records to `write` (a byte offset and the records) when
    /// they changed since `seen`, up to the `room` records of the buffer.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn upload_live(&self, seen: &mut u64, room: usize, write: impl FnOnce(u64, &[[f32; 4]])) {
        if *seen == self.live.count {
            return;
        }
        *seen = self.live.count;
        let Range { start, end } = self.live.span;
        if let Some(d) = self.data.get(start..end.min(self.data.len()).min(room)) {
            write((start * 16) as u64, d);
        }
    }
}

/// Patch a forward source that has the kit's code. A kit without
/// `kit_surface` gets the material numbers only; a source the surface splice
/// does not fit is left as it is. Returns whether it patched.
pub fn patch(source: &mut String) -> bool {
    if !NUMBER.iter().all(|(h, _)| source.contains(h)) {
        return false;
    }
    if source.contains(HOOKED_SURFACE) {
        let Some(at) = source.find("fn fs_main(") else { return false };
        let end = source[at..].find("\n}").map_or(source.len(), |e| at + e);
        let mut stage = source[at..end].to_string();
        if !LIT.iter().all(|(h, _)| stage.contains(h)) || !source.contains(SPEC_WGSL) {
            return false;
        }
        for (h, to) in LIT.iter().chain(&LIT_LIGHTS) {
            stage = stage.replacen(h, to, 1);
        }
        source.replace_range(at..end, &stage);
        *source = source.replacen(SPEC_WGSL, METAL_SPEC_WGSL, 1);
    }
    for (h, to) in NUMBER {
        *source = source.replacen(h, to, 1);
    }
    source.push_str(DECLARE_WGSL);
    true
}

/// Patch the kit's shadow-map module (`kit_material::shadows_source`).
pub fn patch_shadows(source: &mut String) {
    *source = source.replacen(SHADOW_NUMBER.0, SHADOW_NUMBER.1, 1);
    source.push_str(DECLARE_WGSL);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit_material::{patch_forward, shadows_source};

    const KIT: &str = "fn kit_surface(p: vec3<f32>, n: vec3<f32>, material: u32, nr: ptr<function, vec4<f32>>) -> vec4<f32> { (*nr).w = 0.3; kit_metal = select(0.0, 1.0, material == 40u); kit_ao = 0.5; kit_sky = 0.0; return vec4<f32>(0.5, 0.4, 0.3, 1.0); }\nfn kit_material(p: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> { return vec4<f32>(1.0, 1.0, 1.0, select(1.0, 0.0, material == 41u)); }";
    const PLAIN: &str = "fn kit_material(p: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> { return vec4<f32>(1.0); }";

    fn validate(name: &str, src: &str) {
        let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(src)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(src)));
    }

    /// The forward module of this build with its lights in, as
    /// `gpu/pipelines.rs` has it when the kit's turn comes.
    fn forward() -> String {
        use crate::splice::{Bodies, splice};
        let mut slots = evani_core::slots::ShaderSlots::with_builtins();
        #[cfg(feature = "look-surface")]
        for s in [crate::model::surface::SPECULAR, crate::model::surface::SURFACE_PARAMS] {
            slots.declare(s);
        }
        #[cfg(feature = "pcss")]
        slots.declare(crate::shadow_ext::PCSS_PARAMS);
        #[cfg(feature = "relief")]
        slots.declare(evani_core::slots::MICRO_DETAIL);
        let _ = &mut slots;
        let mut src = splice(crate::shaders::FORWARD.source, &slots, Bodies::Current).unwrap().source;
        let _ = &mut src;
        #[cfg(feature = "point-lights")]
        {
            let (hook, hooked) = ("frame.ambient.rgb + frame.light_color.rgb * diffuse", "frame.ambient.rgb + point_lights(in.world, n, in.pos) + frame.light_color.rgb * diffuse");
            #[cfg(feature = "lamps")]
            crate::lamp::wgsl::splice(&mut src, hook, hooked);
            #[cfg(not(feature = "lamps"))]
            {
                src = src.replace(hook, hooked);
                src.push_str("\nfn point_lights(p: vec3<f32>, n: vec3<f32>, frag: vec4<f32>) -> vec3<f32> {\n    return n;\n}\n");
            }
        }
        src
    }

    fn painted(kit: &str) -> (String, bool) {
        let mut src = patch_forward(&forward(), kit).unwrap();
        crate::kit_surface::patch(&mut src, kit);
        #[cfg(feature = "lamps")]
        crate::lamp::wgsl::kit_lights(&mut src);
        let kit_at = |s: &str| s.lines().position(|l| l.contains("fn kit_material("));
        let was = kit_at(&src);
        let done = patch(&mut src);
        assert_eq!(was, kit_at(&src), "no line above the appended code moved");
        (src, done)
    }

    fn stage(src: &str) -> &str {
        let s = &src[src.find("fn fs_main(").unwrap()..];
        &s[..s.find("\n}").unwrap()]
    }

    /// Guard: every term of the lit line takes the metal or the occlusion,
    /// the later splices still find their text, and the module compiles.
    #[test]
    fn a_painted_surface_can_be_metal() {
        let (src, done) = painted(KIT);
        assert!(done);
        let s = stage(&src);
        assert!(s.contains("* kit_ao + ") && s.contains("(1.0 - kit_metal) * frame.light_color.rgb * diffuse)"));
        #[cfg(feature = "lamps")]
        assert!(s.contains("lamplight.diffuse * (1.0 - kit_metal)") && s.contains("kit_nr.w, kit_metal)") && s.contains(", kit_metal) + base"));
        #[cfg(all(feature = "point-lights", not(feature = "lamps")))]
        assert!(s.contains("point_lights(in.world, n, in.pos) * (1.0 - kit_metal)"));
        for h in ["frame.ambient.rgb + ", "frame.light_color.rgb * diffuse)"] {
            assert_eq!(s.matches(h).count(), 1, "the ambient splice finds {h}");
        }
        assert!(s.ends_with(stage(&painted(PLAIN).0).rsplit('\n').next().unwrap()), "the end of the stage is untouched");
        #[cfg(not(any(feature = "ambient", feature = "ibl")))]
        validate("forward", &src);
        let shadow = shadows_source(KIT);
        assert!(shadow.contains(SHADOW_NUMBER.1) && !shadow.contains(SHADOW_NUMBER.0));
        validate("shadow", &shadow);
    }

    /// Guard: numbers past the look's 16 slots reach the kit's code, and never
    /// index the look's table or the shadow pass's flags out of range.
    #[test]
    fn material_numbers_pass_the_look_table() {
        for kit in [KIT, PLAIN] {
            let (src, done) = painted(kit);
            assert!(done);
            assert!(src.contains(NUMBER[0].1) && src.contains(NUMBER[1].1));
            assert!(!src.contains(NUMBER[0].0) && !src.contains(NUMBER[1].0));
        }
        let shadow = shadows_source(PLAIN);
        assert!(shadow.contains("let m = min(u32(max(in.inst_pos.w, 0.0)), 15u);") && shadow.contains("s.unlit[m / 4u][m % 4u]"));
        let mut i = crate::MeshInstance { mesh: crate::MeshId::CUBE, position: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3], material: 300, color: [1.0; 4] };
        assert_eq!(crate::shaders::pack_instance(&i)[3], 300.0);
        i.material = u32::MAX;
        assert_eq!(crate::shaders::pack_instance(&i)[3], (MAX_KIT_MATERIALS - 1) as f32);
    }

    /// Guard: live records go up alone, once a change, and leave the
    /// generation alone that the shadow maps are kept by.
    #[test]
    fn live_records_go_up_alone() {
        let mut k = KitMaterial::default();
        k.data_mut().resize(100, [0.0; 4]);
        let kept = k.generations();
        let up = |k: &KitMaterial, seen: &mut u64| {
            let mut got = None;
            k.upload_live(seen, 64, |at, d| got = Some((at, d.to_vec())));
            got
        };
        let mut seen = 0;
        assert_eq!(up(&k, &mut seen), None, "nothing changed yet");
        k.set_live(2, &[[1.0; 4], [2.0; 4]]);
        assert_eq!(up(&k, &mut seen), Some((32, vec![[1.0; 4], [2.0; 4]])));
        assert_eq!(up(&k, &mut seen), None, "it went up");
        k.set_live(5, &[[3.0; 4]]);
        let (at, d) = up(&k, &mut seen).unwrap();
        assert_eq!((at, d.len(), d[3]), (32, 4, [3.0; 4]), "one span over both");
        k.set_live(99, &[[4.0; 4], [5.0; 4]]);
        assert_eq!(k.data()[99], [4.0; 4]);
        assert_eq!(up(&k, &mut seen).unwrap().1.len(), 62, "no more than the buffer holds");
        k.set_live(100, &[[6.0; 4]]);
        assert_eq!((k.data().len(), up(&k, &mut seen)), (100, None), "past the end");
        assert_eq!(k.generations(), kept);
    }

    /// A shader without the kit's code stays as it is.
    #[test]
    fn other_sources_are_left_alone() {
        let mut other = String::from("@vertex fn vs() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }");
        let was = other.clone();
        assert!(!patch(&mut other));
        assert_eq!(other, was);
    }
}
