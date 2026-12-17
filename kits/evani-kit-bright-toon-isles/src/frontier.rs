//! A resident window around the traveller. Positions used for sampling and
//! placement are absolute metres. Rendering and fixed-step movement stay close
//! to zero by changing the common origin in whole multiples of a tile.
mod approaches;
mod flora;
mod models;
mod staging;
mod survey;
mod terrain;
#[cfg(test)]
mod tests;
mod wayside;
use crate::{Definition, Player};
pub use approaches::footway;
use evani_core::{
    App,
    ecs::{Stage, SystemDesc, World},
};
use evani_render::{
    mesh::{MAX_CUSTOM_MESHES, Mesh, MeshId, MeshLibrary},
    world::{MeshInstance, RenderWorld},
};
use evani_world_engram::expanse::{Expanse, Site, TILE};
pub use models::Models;
use std::collections::BTreeMap;
use survey::Grid;

type P = [f32; 3];
type Key = [i64; 2];
type Parts = Vec<MeshInstance>;
/// Ground, meadow, road, trail, paving, bank, stripe, shoulder, shoots and two flowers.
pub type Palette = [(u32, P); 11];
pub const SIDE: i64 = 4;
const TILES: usize = (SIDE * SIDE) as usize;
pub const BOUNDS: [f32; 4] = [-44., 52., -36., 52.];

struct Page {
    grid: Grid,
    land: Parts,
    fixtures: wayside::Fixtures,
}

impl Page {
    fn new(ready: staging::Ready, lib: &mut MeshLibrary, inks: &Palette) -> Result<Self, String> {
        let mut land = Vec::new();
        let staging::Ready { grid, meshes } = ready;
        for (role, m) in meshes {
            let id = lib.try_add(m).map_err(|e| e.to_string())?;
            let (material, [r, g, b]) = inks[role];
            land.push(MeshInstance {
                material,
                color: [r, g, b, 1.],
                ..MeshInstance::new(id, [0.; 3])
            });
        }
        let fixtures = wayside::Fixtures::grow(&grid);
        Ok(Self {
            grid,
            land,
            fixtures,
        })
    }
    fn release(self, lib: &mut MeshLibrary) {
        for m in self.land {
            lib.remove(m.mesh);
        }
    }
}

pub struct Region {
    markers: bool,
    survey: Expanse,
    approaches: Parts,
    horizon: terrain::Horizon,
    parcels: BTreeMap<Key, Vec<Site>>,
    pages: BTreeMap<Key, Page>,
    centre: Key,
    origin: Key,
    models: Models,
    palette: Palette,
    generated: u64,
    prepared: u64,
    pending: staging::Queue,
    voxel: bool,
    parked: [f64; 2],
    was_driving: bool,
}
impl Region {
    pub fn prepared(&self) -> u64 {
        self.prepared
    }
    pub fn pending(&self) -> usize {
        self.pending.ready.len() + usize::from(self.pending.sampling.is_some())
    }
    pub fn origin(&self) -> [i64; 2] {
        self.origin
    }
    /// Keep a sub-centimetre texture grid at large world addresses.
    /// The pattern phase repeats each 65,536 m, independent of geometry.
    pub fn pattern_origin(&self) -> [f32; 2] {
        self.origin
            .map(|v| ((v + 32768).rem_euclid(65536) - 32768) as f32)
    }
    pub fn absolute(&self, p: P) -> [f64; 3] {
        [
            p[0] as f64 + self.origin[0] as f64,
            p[1] as f64,
            p[2] as f64 + self.origin[1] as f64,
        ]
    }
    /// A compass back to the original trailhead, relative to the facing
    /// direction so the same words work with a stick or a keyboard.
    pub fn location(&self, p: P, yaw: f32) -> Option<String> {
        let [x, _, z] = self.absolute(p);
        if survey::hub(x, z) {
            return None;
        }
        let g = self.survey.sample(x, z);
        let zone = if (survey::margin(x, z) - 13.).abs() <= 3.5 {
            "Ring road"
        } else if self.on_road(p) {
            "Country road"
        } else if g.village > 0.78 {
            "Village"
        } else if g.path < 0. {
            "Footpath"
        } else if g.woods > 0.52 {
            "Woods"
        } else {
            "Meadow"
        };
        let a = crate::SPAWN[0] as f64 - x;
        let b = crate::SPAWN[2] as f64 - z;
        let heading = (a.atan2(b) - yaw as f64) / std::f64::consts::FRAC_PI_4;
        let index = heading.round().rem_euclid(8.) as usize;
        let direction = [
            "ahead",
            "ahead left",
            "left",
            "back left",
            "behind",
            "back right",
            "right",
            "ahead right",
        ][index];
        let distance = a.hypot(b);
        Some(format!("{zone} · trailhead {distance:0.0} m {direction}"))
    }

    pub fn resident(&self) -> usize {
        self.pages.len()
    }
    pub fn generated(&self) -> u64 {
        self.generated
    }
    pub fn surface_mesh(&self, id: MeshId) -> bool {
        self.pages
            .values()
            .any(|p| p.land.iter().any(|m| m.mesh == id))
    }
    pub fn sites(&self) -> impl Iterator<Item = &Site> {
        self.pages
            .values()
            .flat_map(|p| p.grid.plots.iter().map(|q| &q.site))
    }
    pub fn shelf(&self, x: f64, z: f64) -> Option<f32> {
        if survey::hub(x, z) {
            return None;
        }
        let mut height = self.pages.get(&survey::key(x, z))?.grid.surface(x, z);
        let lo = survey::key(x - 8., z - 8.);
        let hi = survey::key(x + 8., z + 8.);
        for i in lo[0]..=hi[0] {
            for j in lo[1]..=hi[1] {
                if let Some(page) = self.pages.get(&[i, j]) {
                    for p in &page.grid.plots {
                        height = self.models.walk_surface(p, x, z, height);
                    }
                }
            }
        }
        Some(height)
    }
    pub(crate) fn stepped(&self) -> bool {
        self.voxel
    }
    pub(crate) fn on_road(&self, p: P) -> bool {
        let [x, _, z] = self.absolute(p);
        self.pages
            .get(&survey::key(x, z))
            .is_some_and(|page| page.grid.road_distance(x, z) <= 0.)
    }
    pub fn supports(&self, p: P) -> Option<f32> {
        let [x, _, z] = self.absolute(p);
        self.shelf(x, z)
    }
    pub fn occupied(&self, p: P, pad: f32) -> bool {
        let [x, y, z] = self.absolute(p);
        !survey::hub(x, z)
            && (survey::blocked(&self.pages, x, y as f32, z, pad)
                || (self.markers
                    && self
                        .pages
                        .get(&survey::key(x, z))
                        .is_some_and(|page| page.fixtures.blocks(x, y as f32, z, pad))))
    }
    pub(crate) fn original(&self, p: P) -> Option<P> {
        let [x, _, z] = self.absolute(p);
        survey::hub(x, z).then_some([x as f32, p[1], z as f32])
    }
    fn rebase(&mut self, p: &mut Player) {
        if p.driving || self.was_driving {
            let [x, _, z] = self.absolute(p.kart.pos);
            self.parked = [x, z];
        }
        self.was_driving = p.driving;
        let focus = if p.driving { p.kart.pos } else { p.pos };
        let [x, _, z] = self.absolute(focus);
        let destination = if x.abs() < 52. && z.abs() < 52. {
            [0, 0]
        } else {
            let component = |i: usize, v: f32| {
                if v.abs() > 56. {
                    self.origin[i] + (v as f64 / TILE).round() as i64 * TILE as i64
                } else {
                    self.origin[i]
                }
            };
            [component(0, focus[0]), component(1, focus[2])]
        };
        if destination == self.origin {
            return;
        }
        for (axis, k) in [(0, 0), (2, 1)] {
            let shift = (destination[k] - self.origin[k]) as f32;
            p.pos[axis] -= shift;
            p.safe[axis] -= shift;
            p.kart.pos[axis] = (self.parked[k] - destination[k] as f64) as f32;
            p.kart.prev_pos[axis] -= shift;
        }
        p.dynamics.translate(std::array::from_fn(|i| {
            (self.origin[i] - destination[i]) as f32
        }));
        self.origin = destination;
    }

    fn emit(&self, r: &mut RenderWorld, scene: &[MeshInstance]) {
        let [x, _, z] = self.absolute(r.camera.eye);
        let offset = [-(self.origin[0] as f32), 0., -(self.origin[1] as f32)];
        let near = survey::margin(x, z) < 176.;
        for &piece in scene.iter().chain(&self.approaches) {
            let dome = piece.scale[0] > 300. && piece.scale[1] > 300.;
            if !near && !dome {
                continue;
            }
            let mut item = piece;
            if dome
                && (piece.material == evani_world_engram::style::Role::Mist as u32
                    || survey::margin(x, z) > 0.)
            {
                // Gallery skies take a radial direction. The Bright Toon
                // gradient is attached to its own model-space centre.
                if piece.material == evani_world_engram::style::Role::Mist as u32 {
                    item.position = r.camera.eye;
                }
            } else {
                item.position[0] += offset[0];
                item.position[2] += offset[2];
            }
            r.meshes.push(item);
        }
        self.horizon.emit(&mut r.meshes, self.centre, self.origin);
        for page in self.pages.values() {
            let [ox, oz] = page.grid.local;
            let position = [
                (ox - self.origin[0] as f64) as f32,
                0.,
                (oz - self.origin[1] as f64) as f32,
            ];
            if self.markers {
                page.fixtures.draw(&mut r.meshes, position);
            }
            for &m in &page.land {
                r.meshes.push(MeshInstance { position, ..m });
            }
            for p in &page.grid.plots {
                let dx = p.site.x - x;
                let dz = p.site.z - z;
                if dx * dx + dz * dz < 90. * 90. {
                    self.models.draw(&mut r.meshes, self.origin, p);
                }
            }
        }
    }
}

/// Use in both gallery-style and bespoke applications. This is the only
/// stream update. No input, app or renderer runs a second placement plan.
fn maintain(world: &mut World) {
    let mut terrain = world.res_mut::<Region>();
    let mut p = world.res_mut::<Player>();
    terrain.markers = world
        .res::<evani_core::params::ParamRegistry>()
        .bool(world.res::<super::Actions>().wayside);
    terrain.rebase(&mut p);
    let at = if p.driving { p.kart.pos } else { p.pos };
    let mut lib = world.res_mut::<MeshLibrary>();
    if let Err(message) = terrain.sync(&mut lib, &world.res::<Definition>(), at) {
        world
            .res_mut::<evani_core::overlay::ErrorLog>()
            .error(message);
    }
}

pub fn install(app: &mut App, models: Models, palette: Palette, voxel: bool) -> Result<(), String> {
    let w = app.world.res::<Definition>();
    let mut lib = app.world.res_mut::<MeshLibrary>();
    if !models.ready() {
        return Err("Missing regional vegetation or building model".into());
    }
    if lib.live_count() + 4 + (TILES + 1) * palette.len() > MAX_CUSTOM_MESHES {
        return Err("Not enough mesh slots for the island's terrain window".into());
    }
    let mut p = app.world.res_mut::<Player>();
    let mut region = Region {
        markers: true,
        horizon: terrain::Horizon::default(),
        approaches: approaches::build(&app.world, &w, &mut lib, &palette, voxel)?,
        survey: Expanse::new(w.seed).with_verge_trees(match w.style.as_str() {
            "WK01" => 0.32,
            "WK04" => 0.27,
            "WK14" => 0.24,
            "WK22" => 0.18,
            _ => 0.21,
        }),
        parcels: BTreeMap::new(),
        pages: BTreeMap::new(),
        centre: [0, 0],
        origin: [0, 0],
        models,
        palette,
        generated: 0,
        prepared: 0,
        pending: staging::Queue::default(),
        voxel,
        parked: [p.kart.pos[0] as f64, p.kart.pos[2] as f64],
        was_driving: p.driving,
    };
    // Alternative entrances only change the spawn. The district and road
    // are still generated by the normal streaming path and remain walkable.
    let entry = evani_world_engram::attribute("data-evani-start");
    match entry.as_deref().filter(|_| p.viewpoint.is_none()) {
        Some("road") => {
            p.driving = true;
            p.kart.pos = [46., 0.0625, 0.];
            p.kart.yaw = std::f32::consts::FRAC_PI_2;
            p.kart.prev_pos = p.kart.pos;
            region.parked = [46., 0.];
            region.was_driving = true;
            region.sync(&mut lib, &w, p.kart.pos)?;
        }
        Some("village") => {
            let [x, z] = region
                .survey
                .village_centre(0, 0)
                .ok_or("Missing first village")?;
            p.pos = [x as f32, 0., z as f32];
            p.yaw = 0.;
            region.rebase(&mut p);
            region.sync(&mut lib, &w, p.pos)?;
            p.pos[1] = region.supports(p.pos).ok_or("Missing village paving")?;
            p.safe = p.pos;
        }
        _ => region.sync(&mut lib, &w, p.pos)?,
    }
    drop(lib);
    drop(w);
    drop(p);
    let mut ctx = app.context("bright-toon-isles");
    ctx.resource(region);
    ctx.system(SystemDesc::new("isles.stream", Stage::Update, maintain).order(-61));
    Ok(())
}

pub fn draw(world: &World, r: &mut RenderWorld, scenery: &[MeshInstance]) {
    world.res::<Region>().emit(r, scenery);
}

/// Convert an original island landmark to the current render coordinates.
pub fn anchor(world: &World, mut p: P) -> P {
    let [x, z] = world.res::<Region>().origin;
    p[0] -= x as f32;
    p[2] -= z as f32;
    p
}
