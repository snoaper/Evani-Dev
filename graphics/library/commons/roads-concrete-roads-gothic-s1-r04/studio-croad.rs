//! The concrete road's live scene (feature `croad`, Evani.commons column
//! 150, Gothic Hand-Drawn): the procedural library's concrete road
//! (`roads-concrete-roads`) as its reference shows it, from where a player
//! stands on it: a standing eye 1.7 m over the slabs at the road's near
//! end, by its middle joint, tilted down 6 degrees, a 60 degree view across,
//! so the horizon sits on the upper third and the road leads away and bends
//! right between its kerbs and verges. Overcast midday after rain: a dim
//! light from high above and an even cold sky light; the road's concrete
//! is painted by the recipe stage (a pebbled stone on the slabs' tops, the
//! plaster recipe's cast concrete on the kerbs and gutters), damp in
//! patches (the wet condition: darker, with small firm-edged damp spots
//! and hardly a sheen, so the road is as bright far off as near; soft
//! overcast shadows); the distance fades
//! into a pale blue-grey mist, hill behind hill (the look's haze into the
//! backdrop), and the engine's ink outline draws the kerb stones',
//! boulders', leaves' and grasses' edges. In the pebbles' scene slot (its
//! modules), the floor pass off.
//!
//! `kit.proc_field.croad_view`: 0 the reference's view, 1 down onto the
//! slabs at the player's feet (the joints, tones and cracks), 2 low along
//! the left gutter, kerb and verge.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::concrete_road as road;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Croad {
    view: F32Param,
    pitch: F32Param,
    hfov: F32Param,
    exposure: F32Param,
    sun: F32Param,
    sky: F32Param,
    gloom: F32Param,
    ink: F32Param,
    wet: F32Param,
    sheen: F32Param,
    sun_az: F32Param,
    line: F32Param,
    spec: F32Param,
    shade: F32Param,
    spots: F32Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on: it is made a few frames
    /// running after any change, the tier's among them (a tier change puts
    /// the effects back to the tier's own list, the ink outline off, in an
    /// order the scene does not choose).
    again: u32,
}

/// The reference picture's width over its height (1672 x 941).
const ASPECT: f32 = 1672.0 / 941.0;
/// The road's near end (x, m) and how far along it the player stands (m).
const START: f32 = -road::LENGTH * 0.5;
const STAND: f32 = 1.4;
/// The mist the distance fades into (linear): the overcast's pale
/// blue-grey.
const GLOOM: [f32; 3] = [0.25, 0.29, 0.365];
/// The land behind the road (context, not the road): hills as low domes
/// (x, z, their half sizes across, up and deep, m) that the mist layers by
/// distance, each paler than the one before it, the nearest closing the
/// view where the road bends out of sight.
const HILLS: [[f32; 5]; 13] = [
    [84.0, 58.0, 30.0, 7.0, 26.0],
    [66.0, -66.0, 30.0, 8.0, 26.0],
    [128.0, -64.0, 60.0, 15.0, 50.0],
    [150.0, 96.0, 70.0, 16.0, 60.0],
    [205.0, 10.0, 90.0, 22.0, 70.0],
    [215.0, 75.0, 60.0, 30.0, 50.0],
    [250.0, -150.0, 120.0, 34.0, 90.0],
    [300.0, 190.0, 150.0, 40.0, 110.0],
    [340.0, -20.0, 150.0, 46.0, 110.0],
    [430.0, -260.0, 210.0, 70.0, 160.0],
    [470.0, 170.0, 230.0, 78.0, 170.0],
    [600.0, -40.0, 300.0, 110.0, 220.0],
    [820.0, 240.0, 380.0, 150.0, 260.0],
];
/// Cypresses beside the road and out on the hills (context): how far
/// along the road (m), how far to its side (m; negative: left) and their
/// height (m).
const TREES: [[f32; 3]; 30] = [
    [30.0, -13.0, 8.0],
    [36.0, -17.0, 10.0],
    [43.0, -21.0, 13.0],
    [47.0, -14.0, 7.0],
    [58.0, -15.0, 10.0],
    [63.0, -19.0, 8.0],
    [70.0, -24.0, 12.0],
    [84.0, -16.0, 11.0],
    [48.0, 16.0, 9.0],
    [55.0, 21.0, 12.0],
    [61.0, 14.0, 7.0],
    [72.0, 15.0, 10.0],
    [80.0, 24.0, 13.0],
    [90.0, 18.0, 12.0],
    [104.0, -34.0, 14.0],
    [112.0, -52.0, 16.0],
    [120.0, 30.0, 14.0],
    [126.0, -20.0, 12.0],
    [138.0, 44.0, 15.0],
    [146.0, -70.0, 17.0],
    [150.0, -6.0, 13.0],
    [164.0, 60.0, 16.0],
    [176.0, -40.0, 15.0],
    [188.0, 18.0, 15.0],
    [204.0, -86.0, 18.0],
    [214.0, 84.0, 18.0],
    [232.0, -22.0, 16.0],
    [250.0, 40.0, 18.0],
    [270.0, -70.0, 19.0],
    [296.0, 6.0, 19.0],
];
/// Banks of cloud low over the land (context): how far ahead (m), how far
/// to the side (m), how high (m) and their half sizes ahead, up and across
/// (m). The mist layers them as it does the hills.
const CLOUDS: [[f32; 6]; 22] = [
    [176.0, -70.0, 37.0, 30.0, 2.4, 80.0],
    [200.0, -10.0, 44.0, 30.0, 2.6, 60.0],
    [228.0, -130.0, 52.0, 36.0, 3.0, 100.0],
    [244.0, -80.0, 58.0, 40.0, 3.0, 70.0],
    [276.0, -10.0, 66.0, 46.0, 3.2, 60.0],
    [296.0, -150.0, 74.0, 50.0, 3.6, 110.0],
    [150.0, -80.0, 30.0, 26.0, 2.2, 60.0],
    [160.0, 10.0, 34.0, 26.0, 2.0, 44.0],
    [172.0, -150.0, 24.0, 30.0, 2.6, 70.0],
    [186.0, -40.0, 42.0, 30.0, 2.4, 66.0],
    [196.0, 170.0, 30.0, 30.0, 2.6, 50.0],
    [204.0, -120.0, 46.0, 34.0, 3.0, 80.0],
    [214.0, 6.0, 50.0, 30.0, 2.2, 40.0],
    [224.0, -60.0, 26.0, 30.0, 2.2, 70.0],
    [236.0, -170.0, 36.0, 40.0, 3.4, 90.0],
    [246.0, 190.0, 44.0, 40.0, 3.0, 60.0],
    [252.0, -20.0, 62.0, 44.0, 3.0, 70.0],
    [262.0, -110.0, 58.0, 46.0, 3.6, 90.0],
    [270.0, 210.0, 60.0, 46.0, 3.6, 70.0],
    [280.0, -200.0, 30.0, 50.0, 3.4, 100.0],
    [290.0, -60.0, 70.0, 50.0, 3.4, 90.0],
    [300.0, 150.0, 74.0, 50.0, 3.4, 50.0],
];
/// The land's dark (linear).
const DARK: [f32; 3] = [0.02, 0.023, 0.031];
/// A castle on the far hill to the right (context): its parts as boxes
/// (0), round towers (1) and spires (2): the kind, then where it stands
/// from the castle's middle (ahead, to the right, m), its foot's height (m)
/// and its size across and up (m; drawn at half these sizes).
const CASTLE: [[f32; 6]; 15] = [
    [0.0, 0.0, 0.0, 0.0, 46.0, 14.0],
    [0.0, 0.0, -4.0, 14.0, 20.0, 18.0],
    [0.0, 0.0, 12.0, 14.0, 12.0, 11.0],
    [1.0, 0.0, -18.0, 0.0, 7.0, 26.0],
    [2.0, 0.0, -18.0, 26.0, 8.0, 14.0],
    [1.0, 0.0, 21.0, 0.0, 6.0, 22.0],
    [2.0, 0.0, 21.0, 22.0, 7.0, 11.0],
    [1.0, 0.0, -6.0, 32.0, 5.0, 12.0],
    [2.0, 0.0, -6.0, 44.0, 6.0, 16.0],
    [1.0, 0.0, 2.0, 32.0, 4.0, 7.0],
    [2.0, 0.0, 2.0, 39.0, 5.0, 12.0],
    [2.0, 0.0, 12.0, 25.0, 9.0, 9.0],
    [1.0, 0.0, -29.0, 0.0, 5.0, 13.0],
    [2.0, 0.0, -29.0, 13.0, 6.0, 8.0],
    [0.0, 0.0, 34.0, 0.0, 16.0, 8.0],
];
/// Where the castle stands (ahead of the road's start, to the right, its
/// foot's height, m).
const CASTLE_AT: [f32; 3] = [236.0, 70.0, 21.0];

fn knob(kit: &mut PluginContext, name: &'static str, d: f32, lo: f32, hi: f32, what: &'static str) -> Result<F32Param, PluginError> {
    Ok(kit.param_f32(ParamDef::f32(name, d).range(lo, hi).describe(what))?)
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.croad_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the concrete road's reference view, 1 down onto the slabs at the player's feet, 2 low along the left kerb and verge"),
    )?;
    let scene = Croad {
        view,
        pitch: knob(kit, "kit.proc_field.croad_pitch", 6.0, -10.0, 89.0, "The reference view's pitch (degrees down)")?,
        hfov: knob(kit, "kit.proc_field.croad_hfov", 60.0, 10.0, 120.0, "The reference view's horizontal field of view (degrees)")?,
        exposure: knob(kit, "kit.proc_field.croad_exposure", 1.45, 0.05, 4.0, "The picture's exposure")?,
        sun: knob(kit, "kit.proc_field.croad_sun", 4.0, 0.0, 10.0, "The overcast's light from high above")?,
        sky: knob(kit, "kit.proc_field.croad_sky", 1.5, 0.0, 3.0, "The overcast sky's even light on everything")?,
        gloom: knob(kit, "kit.proc_field.croad_gloom", 380.0, 20.0, 2000.0, "Where the distance has faded into the mist (m)")?,
        ink: knob(kit, "kit.proc_field.croad_ink", 0.9, 0.0, 1.0, "How dark the ink outlines are")?,
        wet: knob(kit, "kit.proc_field.croad_wet", 0.9, 0.0, 1.0, "How much of the damp concrete shows darker, firm-edged damp spots")?,
        sheen: knob(kit, "kit.proc_field.croad_sheen", 0.05, 0.0, 1.0, "How strongly the wet concrete mirrors the sky")?,
        sun_az: knob(kit, "kit.proc_field.croad_sun_az", 250.0, 0.0, 360.0, "Where the overcast's light comes from (degrees from ahead-left round to the right; behind the player, so the wet road does not glare)")?,
        line: knob(kit, "kit.proc_field.croad_line", 1.5, 0.0, 4.0, "The ink outline's width (px)")?,
        spec: knob(kit, "kit.proc_field.croad_spec", 0.05, 0.0, 2.0, "How strongly the overcast's light glances off the road (its highlight; low, so the road does not pale into the distance)")?,
        shade: knob(kit, "kit.proc_field.croad_shade", 0.55, 0.0, 1.0, "How dark the overcast's soft shadows are")?,
        spots: knob(kit, "kit.proc_field.croad_spots", 4.0, 0.05, 4.0, "The damp spots on the concrete, per metre (more is smaller)")?,
        set_for: f32::NAN,
        again: 0,
    };
    kit.resource(scene);
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg
            .value(id)
            .and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera at `eye` looking `pitch` degrees down along `heading` (degrees
/// from -z towards +x), its vertical field of view from `hfov` at the
/// reference's aspect.
fn look(eye: [f32; 3], pitch: f32, heading: f32, hfov: f32) -> CameraPose {
    let (p, h) = (pitch.to_radians(), heading.to_radians());
    let dir = [p.cos() * h.sin(), -p.sin(), -p.cos() * h.cos()];
    let fov_y = 2.0 * ((hfov.to_radians() * 0.5).tan() / ASPECT).atan();
    CameraPose {
        eye,
        target: [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov_y.to_degrees(),
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Croad>();
    let k = {
        let reg = world.res::<ParamRegistry>();
        [
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.pitch),
            reg.f32(g.hfov),
            reg.f32(g.exposure),
            reg.f32(g.sun),
            reg.f32(g.sky),
            reg.f32(g.gloom),
            reg.f32(g.ink),
            reg.f32(g.wet),
            reg.f32(g.sheen),
            reg.f32(g.sun_az),
            reg.f32(g.line),
            reg.f32(g.spec),
            reg.f32(g.shade),
            reg.f32(g.spots),
        ]
    };
    let [view, pitch, hfov, exposure, sun, sky, gloom, ink, wet, sheen, sun_az, line, spec, shade, spots] = k;
    let stand = START + STAND;
    let cam = match view as u32 {
        1 => look([stand + 1.0, road::TOP + 1.7, -0.9], 30.0, 78.0, 55.0),
        2 => look([stand + 1.0, road::TOP + 0.75, -road::WIDTH * 0.5 + 1.3], 9.0, 78.0, 55.0),
        _ => look([stand, road::TOP + 1.7, -0.06], pitch, 90.0, hfov),
    };
    // Set up again whenever the view or a light knob changes.
    let key = k.iter().enumerate().fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37));
    let key = key + world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if key != g.set_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Overcast midday: a dim, cold light from high above and behind the
        // player, soft-edged, and an even cold sky light; no studio panels,
        // no mirror of the room.
        let (el, az) = (72f32.to_radians(), sun_az.to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([el.cos() * az.sin(), el.sin(), -el.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([0.93, 0.96, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(sun));
        set(&mut reg, "render.ambient", ParamValue::Color([sky * 0.95, sky * 0.975, sky * 1.04]));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        // The sky the wet mirrors: the mist's own blue-grey, darker overhead.
        set(&mut reg, "render.sky.zenith", ParamValue::Color([GLOOM[0] * 0.6, GLOOM[1] * 0.6, GLOOM[2] * 0.6]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color(GLOOM));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.05, 0.055, 0.07]));
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        // The sky's light is the ambient above; its mirror image is kept
        // for the wet concrete's sheen.
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.15));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(sheen));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(sheen));
        // After rain: the damp concrete shows small, firm-edged darker spots.
        set(&mut reg, "material.cond.wet.puddles", ParamValue::F32(wet));
        set(&mut reg, "material.cond.wet.puddle_scale", ParamValue::F32(spots));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.7));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.25));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.4));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(spec));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(12.0));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(60.0));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shade));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        // The mist: the distance fades into the backdrop's blue-grey.
        set(&mut reg, "render.clear_color", ParamValue::Color(GLOOM));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(40.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(gloom));
        set(&mut reg, "look.stylizedpbr.haze_curve", ParamValue::F32(0.0));
        // The ink: drawn lines on every edge the depth shows.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(1.0));
        set(&mut reg, "fx.outline.color", ParamValue::Color([0.02, 0.022, 0.035]));
        // The asset's own verges are the ground: no studio floor pass.
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(false));
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Croad>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("roads-concrete-roads", [0.0, 0.0, 0.0]);
    }
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Dark land under and beyond the verges, on into the mist.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.01, 0.0]);
    f.scale = [2400.0, 1.0, 2400.0];
    f.material = floor;
    f.color = [0.024, 0.027, 0.036, 1.0];
    rw.draw_mesh(f);
    // The mist's own share of a thing `d` metres off (over the look's
    // haze): each hill and far tree is drawn a step paler than the one
    // before it, as a wash drawing layers its distance.
    let pale = |d: f32| {
        let k = ((d - 40.0) / 420.0).clamp(0.0, 1.0).sqrt() * 0.8;
        [DARK[0] + (GLOOM[0] * 0.5 - DARK[0]) * k, DARK[1] + (GLOOM[1] * 0.5 - DARK[1]) * k, DARK[2] + (GLOOM[2] * 0.5 - DARK[2]) * k, 1.0]
    };
    for h in HILLS {
        let mut m = MeshInstance::new(MeshId::DOME, [h[0], -0.02, h[1]]);
        m.scale = [h[2] * 2.0, h[3] * 2.0, h[4] * 2.0];
        m.material = floor;
        m.color = pale(h[0] - START);
        rw.draw_mesh(m);
    }
    for c in CLOUDS {
        let mut m = MeshInstance::new(MeshId::SPHERE, [START + c[0], c[2], c[1]]);
        m.scale = [c[3] * 2.0, c[4] * 2.0, c[5] * 2.0];
        m.material = floor;
        m.color = [DARK[0] * 1.6, DARK[1] * 1.6, DARK[2] * 1.6, 1.0];
        rw.draw_mesh(m);
    }
    for t in TREES {
        // Beside the road's line where it has bent (as the asset bends
        // it), and on beyond its end along its last heading.
        let z = |x: f32| road::CURVE * road::bend((x / road::LENGTH - road::STRAIGHT) / (1.0 - road::STRAIGHT));
        let (lean, h) = ((z(t[0] + 0.5) - z(t[0] - 0.5)).max(0.0), t[2]);
        let l = (1.0 + lean * lean).sqrt();
        let at = [START + t[0] - lean / l * t[1], h * 0.5, z(t[0]) + t[1] / l];
        // A cypress in layers: a tall, narrow body, a lobe low on either
        // side of it and a pointed crown, each tree its own girth and lean.
        let k = 0.8 + 0.4 * ((t[0] * 12.9898 + t[1] * 78.233).sin() * 43_758.547).fract().abs();
        let (w, p) = (h * 0.15 * k, pale(t[0]));
        let c = [DARK[0] * 0.45 + (p[0] - DARK[0]) * 0.55, DARK[1] * 0.45 + (p[1] - DARK[1]) * 0.55, DARK[2] * 0.45 + (p[2] - DARK[2]) * 0.55, 1.0];
        let mut part = |mesh: MeshId, dx: f32, dz: f32, y: f32, sx: f32, sy: f32| {
            let mut m = MeshInstance::new(mesh, [at[0] + dx, y, at[2] + dz]);
            m.scale = [sx, sy, sx];
            m.material = floor;
            m.color = c;
            rw.draw_mesh(m);
        };
        part(MeshId::SPHERE, 0.0, 0.0, h * 0.4, w, h * 0.8);
        part(MeshId::SPHERE, w * 0.3, w * 0.25, h * 0.27, w * 0.8, h * 0.5);
        part(MeshId::SPHERE, -w * 0.25, -w * 0.3, h * 0.33, w * 0.7, h * 0.56 * k);
        part(MeshId::CONE, w * 0.04, 0.0, h * 0.76, w * 0.62, h * 0.5);
    }
    // The castle: darker than its hill, a silhouette in the mist.
    let c = [DARK[0] * 0.5, DARK[1] * 0.5, DARK[2] * 0.5, 1.0];
    for p in CASTLE {
        let mesh = if p[0] < 0.5 { MeshId::CUBE } else if p[0] < 1.5 { MeshId::CYLINDER } else { MeshId::CONE };
        let mut m = MeshInstance::new(mesh, [START + CASTLE_AT[0] + p[1] * 0.5, CASTLE_AT[2] + (p[3] + p[5] * 0.5) * 0.5, CASTLE_AT[1] + p[2] * 0.5]);
        m.scale = [p[4] * 0.5, p[5] * 0.5, if p[0] < 0.5 { p[4] * 0.25 } else { p[4] * 0.5 }];
        m.material = floor;
        m.color = c;
        rw.draw_mesh(m);
    }
}
