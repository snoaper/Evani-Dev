//! Small, deterministic turf cells for the shoulders and the expanding
//! country. The survey is independent from visibility and draw direction.
use super::countryside::Window;
use evani_kit_cinematic_isles::{
    Layout, Player, Surface, ease,
    range::{Range, district_distance},
};
use evani_look_cinematic_realism::{atelier::*, overlook::Verge};
use evani_render::math::{quat_axis_angle, quat_mul};
use std::collections::BTreeMap;

const WIDTH: f64 = 2.296;
const DEPTH: f64 = 1.988;
const RADIUS: f32 = 15.0;
type Key = [i64; 2];
struct Stand {
    at: P,
    id: usize,
    scale: f32,
    height: f32,
    orientation: [f32; 4],
    gain: f32,
    end: f32,
    site: u32,
}
pub struct TurfWindow {
    sets: Vec<Parts>,
    planted: BTreeMap<Key, Vec<Stand>>,
    focus: Option<(Key, Key)>,
}
impl TurfWindow {
    pub fn new(lib: &mut MeshLibrary, seed: u32) -> Result<Self, String> {
        let sets = (0..54usize)
            .map(|i| Verge::short_turf_lod(seed, (i % 18) as u32, i / 18).install(lib))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            sets,
            planted: BTreeMap::new(),
            focus: None,
        })
    }
    fn plant(
        key: Key,
        layout: &Layout,
        state: &Range,
        window: &Window,
        lib: &MeshLibrary,
    ) -> Vec<Stand> {
        let [ix, iz] = key;
        let mut r = Rng(state.region.seed
            ^ 0x7f713281
            ^ (ix as u32).wrapping_mul(1879885201)
            ^ (iz as u32).wrapping_mul(2719400477));
        let mut stands = vec![];
        for j in 0..8 {
            for i in 0..8 {
                let x = (ix as f64
                    + (f64::from(i)
                        + if j % 2 == 0 { 0.25 } else { 0.75 }
                        + f64::from(r.range(-0.177, 0.177)))
                        / 8.)
                    * WIDTH;
                let z =
                    (iz as f64 + (j as f64 + 0.5 + f64::from(r.range(-0.176, 0.176))) / 8.) * DEPTH;
                let inside = district_distance(x, z);
                let [u, v] = state.local(x, z);
                let (y, n) = if inside < 0. {
                    let Some(pair) = window.turf_support(lib, x, z) else {
                        continue;
                    };
                    pair
                } else {
                    // Cambria maintains its own canopy-aware stands. The
                    // remaining districts use the walkable contact surfaces.
                    if (x <= 35.93 && (x > -47.9 || z < -38.) && z < 15.9
                        || z <= -150. && x <= 112.)
                        && inside > 32.
                    {
                        continue;
                    }
                    if (x.abs() <= 10. && (41. ..81.).contains(&z))
                        || ((32. ..78.).contains(&x) && (40. ..84.).contains(&z))
                    {
                        continue;
                    }
                    let Some(hit) = layout.ground(u, v) else {
                        continue;
                    };
                    if hit.surface != Surface::Grass {
                        continue;
                    }
                    let h = |x, z| layout.floor(x, z).unwrap_or(hit.y);
                    let n = unit([
                        h(u - 0.11, v) - h(u + 0.11, v),
                        0.22,
                        h(u, v - 0.11) - h(u, v + 0.11),
                    ]);
                    (hit.y, n)
                };
                if n[1] < 0.67 {
                    continue;
                }
                let axis = cross([0., 1., 0.], n);
                let slope = if n[1] > 0.99999 {
                    [0., 0., 0., 1.]
                } else {
                    quat_axis_angle(unit(axis), n[1].clamp(0., 1.).acos())
                };
                let yaw = quat_axis_angle(
                    [0., 1., 0.],
                    r.range(-std::f32::consts::PI, std::f32::consts::PI),
                );
                let scale = r.range(0.82, 1.08) / (n[1].sqrt());
                // Use absolute coordinates so patches of longer, greener
                // grass cross cell edges and survive world-origin rebases.
                let site = r.0.rotate_left(11) as usize;
                let formation = &state.region.formation;
                let shade = 2. * formation.woodland(x, z) - 1.;
                let hummock = 2. * formation.woodland(x * 38., z * 47.) - 1.;
                let wet = 0.55 * shade + 0.37 * hummock - 0.23 * n[0];
                let pigment = ((0.48 - wet * 0.81 + ((site % 101) as f32 - 50.) * 0.003)
                    .clamp(0., 0.999)
                    * 6.) as usize;
                let variation = (site % 3) * 6 + pigment;
                let height = (1.17 + wet * 0.49 + hummock * 0.33).clamp(0.74, 1.84);
                stands.push(Stand {
                    at: [u, y - 0.004, v],
                    id: variation,
                    site: r.0,
                    scale,
                    height,
                    orientation: quat_mul(slope, yaw),
                    gain: r.range(0.84, 1.05) * (1. - shade * 0.18),
                    end: r.range(10.3, RADIUS),
                });
            }
        }
        stands
    }
    pub fn draw(
        &mut self,
        out: &mut Parts,
        layout: &Layout,
        state: &Range,
        player: &Player,
        window: &Window,
        lib: &MeshLibrary,
    ) {
        let [x, z] = player.absolute();
        let k = [(x / WIDTH).floor() as i64, (z / DEPTH).floor() as i64];
        if self.focus != Some((k, state.offset)) {
            if self.focus.is_none_or(|(_, off)| off != state.offset) {
                self.planted.clear();
            }
            let [a, b] = k;
            self.planted
                .retain(|[i, j], _| (i - a).abs() <= 7 && (j - b).abs() <= 8);
            for j in b - 8..=b + 8 {
                for i in a - 7..=a + 7 {
                    self.planted
                        .entry([i, j])
                        .or_insert_with(|| Self::plant([i, j], layout, state, window, lib));
                }
            }
            self.focus = Some((k, state.offset));
        }
        let [x, _, z] = player.location();
        for roots in self.planted.values() {
            for root in roots {
                let [u, _, v] = root.at;
                let d = (u - x).hypot(v - z);
                if d >= root.end {
                    continue;
                }
                let Some((levels, phase)) = Verge::short_turf_bands(d, root.site) else {
                    continue;
                };
                let scale = root.scale * phase * ease((root.end - d) / 3.7);
                if scale < 0.04 {
                    continue;
                }
                for (i, band) in levels.into_iter().enumerate() {
                    let mut m = self.sets[band * 18 + root.id][i];
                    m.rotation = root.orientation;
                    m.position = root.at;
                    m.position[1] -= 0.047 * (root.scale - scale);
                    m.scale = [root.scale, scale * root.height, root.scale];
                    for c in &mut m.color[..3] {
                        *c *= root.gain;
                    }
                    out.push(m);
                }
            }
        }
    }
}
