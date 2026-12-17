//! Rolling, bounded terrain mesh window. The surrounding country is sampled
//! in double precision. Only a tile origin relative to the player is sent
//! to the renderer. The same address regenerates after eviction.
use evani_kit_cinematic_isles::{
    Player,
    range::{Range, Region, Tile, home, tile_of},
};
use evani_look_cinematic_realism::{atelier::*, countryside::Specimens};
#[cfg(feature = "surface")]
use evani_render::kit_textures::{
    MacroArray,
    field::{encode_weight, signed_edge},
};
use evani_render::world::RenderWorld;
use evani_world_engram::expanse::{Kind, Site, TILE};

const R: i64 = 6;
const SIDE: i64 = 2 * R + 1;
const N: usize = 64;
const GRID: usize = N + 1;
const HALO: usize = GRID + 2;
struct Page {
    key: Tile,
    mesh: MeshId,
    edge: Vec<f32>,
    sites: Vec<Site>,
    scatter: Vec<Sprig>,
}
#[derive(Clone, Copy)]
struct Sprig {
    root: P,
    variant: u32,
    scale: f32,
}
pub struct Window {
    pages: Vec<Page>,
    art: Specimens,
    pub total: u64,
    pub recycled: u64,
    centre: Tile,
    missing: Vec<Tile>,
    pub failed: Option<String>,
}
struct Build {
    mesh: Mesh,
    #[cfg(feature = "surface")]
    pixels: Vec<u8>,
    edge: Vec<f32>,
    sites: Vec<Site>,
    scatter: Vec<Sprig>,
}

fn index([i, j]: Tile) -> usize {
    (i.rem_euclid(SIDE) + j.rem_euclid(SIDE) * SIDE) as usize
}
fn square([i, j]: Tile) -> impl Iterator<Item = Tile> {
    (j - R..=j + R).flat_map(move |b| (i - R..=i + R).map(move |a| [a, b]))
}
fn address(key: Tile) -> [f64; 2] {
    key.map(|n| n as f64 * TILE)
}
#[cfg(feature = "surface")]
fn upload(mask: &mut MacroArray, key: Tile, pixels: &[u8]) -> Result<(), String> {
    let [x, z] = key.map(|n| n.rem_euclid(16) as u32 * 64);
    mask.write_rect(2, x, z, 64, 64, pixels)
}

/// All slots have an identical allocation, including slots hidden by the
/// starting district. Replacing a page never doubles a resident GPU buffer.
fn build(region: Region, key: Tile) -> Build {
    let [x0, z0] = address(key);
    let muted = home(key);
    let mut edge = vec![0.; GRID * GRID];
    let mut heights = vec![0.; HALO * HALO];
    let mut mesh = Mesh {
        vertices: Vec::with_capacity(GRID * GRID),
        indices: Vec::with_capacity(N * N * 6),
    };
    #[cfg(feature = "surface")]
    let mut pixels = vec![0u8; N * N * 4];
    let mut scatter = Vec::new();
    {
        let mut r = Rng(region.seed
            ^ (key[0] as u32).wrapping_mul(0x7365b11d)
            ^ (key[1] as u32).rotate_left(17)
            ^ 0xb217203a);
        for j in 0..HALO {
            for i in 0..HALO {
                let u = i as f64 - 1.;
                let v = j as f64 - 1.;
                // The west and north neighbours read the first row or
                // column through bilinear filtering. Empty interior tiles
                // must still supply those texels at the join.
                if muted && i != 1 && j != 1 {
                    continue;
                }
                let sample = region.sample(x0 + u, z0 + v);
                heights[i + j * HALO] = sample.height;
                if (1..=GRID).contains(&i) && (1..=GRID).contains(&j) {
                    edge[(j - 1) * GRID + i - 1] =
                        sample.road.min(sample.path).min(sample.pavement);
                }
                if !(1..=N).contains(&i) || !(1..=N).contains(&j) {
                    continue;
                }
                #[cfg(feature = "surface")]
                {
                    let k = 4 * ((i - 1) + (j - 1) * N);
                    let paint = if sample.road < -0.75 {
                        // A signed centre distance survives bilinear interpolation.
                        // Suppress centre paint on the junction itself.
                        let (x, z) = (x0 + u - 192., z0 + v);
                        let a = z - region.land.east_west((z / 320.).round() as i64, x);
                        let b = x - region.land.north_south((x / 384.).floor() as i64, z);
                        let closest = if a.abs() < b.abs() { a } else { b };
                        signed_edge(closest as f32, 4.)
                    } else {
                        sample.field * 0.43 + sample.woods * 0.32 + sample.moisture * 0.25
                    };
                    let packed = [
                        signed_edge(sample.road, 5.),
                        signed_edge(sample.path, 3.),
                        signed_edge(sample.pavement, 3.),
                        paint,
                    ];
                    pixels[k..k + 4].copy_from_slice(&packed.map(encode_weight));
                }
                if muted {
                    continue;
                }
                let margin = sample.path.min(sample.road).min(sample.pavement);
                if margin > 0.65 && r.unit() < 0.19 + sample.woods * 0.32 {
                    let variant = r.0.rotate_left(11);
                    let scale = r.range(0.47, 1.43) * (1. - 0.42 * sample.village);
                    scatter.push(Sprig {
                        root: [
                            u as f32 + r.range(-0.49, 0.49),
                            0.,
                            v as f32 + r.range(-0.49, 0.49),
                        ],
                        variant,
                        scale,
                    });
                }
            }
        }
        // Each blade is placed on the submitted triangle, including at a seam.
        let h = |i: usize, j: usize| heights[i + j * HALO];
        for plant in &mut scatter {
            let [x, _, z] = plant.root;
            let (i, j) = (
                (x.floor() as i32 + 1) as usize,
                (z.floor() as i32 + 1) as usize,
            );
            let u = x - x.floor();
            let v = z - z.floor();
            plant.root[1] = if v <= u {
                h(i, j) * (1. - u) + h(i + 1, j) * (u - v) + h(i + 1, j + 1) * v
            } else {
                h(i, j) * (1. - v) + h(i, j + 1) * (v - u) + h(i + 1, j + 1) * u
            };
        }
    }
    for j in 0..GRID {
        for i in 0..GRID {
            let k = i + 1 + (j + 1) * HALO;
            let [a, b, c] = unit([
                heights[k - 1] - heights[k + 1],
                2.,
                heights[k - HALO] - heights[k + HALO],
            ]);
            mesh.vertices
                .push([i as f32, heights[k], j as f32, a, b, c]);
            if i >= N || j >= N {
                continue;
            }
            let n = (i + j * GRID) as u32;
            let m = n + GRID as u32;
            mesh.indices.extend([n, m, m + 1, n, m + 1, n + 1]);
        }
    }
    Build {
        mesh,
        edge,
        #[cfg(feature = "surface")]
        pixels,
        sites: if muted { vec![] } else { region.sites(key) },
        scatter,
    }
}
impl Window {
    pub fn turf_support(&self, lib: &MeshLibrary, x: f64, z: f64) -> Option<(f32, P)> {
        let key = tile_of(x, z);
        let page = &self.pages[index(key)];
        if page.key != key {
            return None;
        }
        let m = lib.get(page.mesh)?;
        let [a, b] = address(key);
        let (x, z) = ((x - a) as f32, (z - b) as f32);
        let (i, j) = (
            (x.floor() as usize).min(N - 1),
            (z.floor() as usize).min(N - 1),
        );
        let (u, v) = (x - i as f32, z - j as f32);
        let k = j * GRID + i;
        let (middle, weights) = if v <= u {
            (k + 1, [1. - u, u - v, v])
        } else {
            (k + GRID, [1. - v, v - u, u])
        };
        let indices = [k, middle, k + GRID + 1];
        let h = |id: usize| m.vertices[id][1];
        let y = indices
            .into_iter()
            .zip(weights)
            .map(|(n, w)| h(n) * w)
            .sum();
        let edge = indices
            .into_iter()
            .zip(weights)
            .map(|(n, w)| page.edge[n] * w)
            .sum::<f32>();
        if edge < 0.185 {
            return None;
        }
        // Align the stand with the very triangle supporting it.
        let normal = if v <= u {
            unit([h(k) - h(k + 1), 1., h(k + 1) - h(k + GRID + 1)])
        } else {
            unit([h(k + GRID) - h(k + GRID + 1), 1., h(k) - h(k + GRID)])
        };
        Some((y, normal))
    }

    pub fn install(
        lib: &mut MeshLibrary,
        region: Region,
        at: [f64; 2],
        #[cfg(feature = "surface")] mask: &mut MacroArray,
    ) -> Result<Self, String> {
        let art = Specimens::grow(lib, region.seed)?;
        let centre = tile_of(at[0], at[1]);
        let mut pages = Vec::with_capacity((SIDE * SIDE) as usize);
        for key in square(centre) {
            let b = build(region, key);
            let mesh = lib.try_add(b.mesh).map_err(|e| e.to_string())?;
            #[cfg(feature = "surface")]
            upload(mask, key, &b.pixels)?;
            pages.push(Page {
                edge: b.edge,
                key,
                mesh,
                sites: b.sites,
                scatter: b.scatter,
            });
        }
        pages.sort_by_key(|p| index(p.key));
        Ok(Self {
            total: pages.len() as u64,
            art,
            pages,
            centre,
            recycled: 0,
            missing: vec![],
            failed: None,
        })
    }
    #[cfg(all(feature = "live", target_arch = "wasm32"))]
    pub fn resident(&self) -> usize {
        self.pages.len()
    }
    pub fn refresh(
        &mut self,
        lib: &mut MeshLibrary,
        state: &Range,
        player: &Player,
        #[cfg(feature = "surface")] mask: &mut MacroArray,
    ) -> Result<(), String> {
        let [x, z] = player.absolute();
        let tile = tile_of(x, z);
        if self.centre != tile {
            self.centre = tile;
            self.missing.clear();
            self.missing
                .extend(square(tile).filter(|&t| self.pages[index(t)].key != t));
            self.missing.sort_by_key(|p| {
                std::cmp::Reverse((p[0] - tile[0]).pow(2) + (p[1] - tile[1]).pow(2))
            });
        }
        // Re-centre a portal/landmark immediately. While travelling we
        // normally replace just one far page per frame. Never defer the
        // three rings around a player, even under a long frame.
        let mut changed = 0;
        while let Some(&key) = self.missing.last() {
            let separation = (tile[0] - key[0]).abs().max((tile[1] - key[1]).abs());
            if changed >= 1 && separation > 3 {
                break;
            }
            self.missing.pop();
            let b = build(state.region, key);
            let page = &mut self.pages[index(key)];
            #[cfg(feature = "surface")]
            upload(mask, key, &b.pixels)?;
            if !lib.replace(page.mesh, b.mesh) {
                return Err("Lost exterior terrain mesh".into());
            }
            page.key = key;
            page.sites = b.sites;
            page.edge = b.edge;
            page.scatter = b.scatter;
            self.total += 1;
            self.recycled += 1;
            changed += 1;
        }
        Ok(())
    }
    pub fn draw(&self, r: &mut RenderWorld, state: &Range, player: &Player) {
        let [px, pz] = player.absolute();
        for page in &self.pages {
            if home(page.key) {
                continue;
            }
            let [x, z] = address(page.key);
            let [u, v] = state.local(x, z);
            let mut item = MeshInstance::new(page.mesh, [u, 0., v]);
            item.material = Mat::Meadow.slot();
            item.color = rgb(0x85805c);
            r.draw_mesh(item);
            let near = ((px - x - 32.).abs() - 32.)
                .max(0.)
                .hypot(((pz - z - 32.).abs() - 32.).max(0.));
            if near < 420. {
                for site in &page.sites {
                    let distance = (px - site.x).hypot(pz - site.z);
                    if distance > 420. {
                        continue;
                    }
                    let [a, b] = state.local(site.x, site.z);
                    let root = [a, site.y, b];
                    if distance <= 125. || site.kind != Kind::Tree {
                        self.art.place(&mut r.meshes, site, root);
                    } else {
                        self.art.place_far(&mut r.meshes, site, root);
                    }
                }
            }
            if near < 57. {
                let (dx, dz) = ((px - x) as f32, (pz - z) as f32);
                for herb in &page.scatter {
                    let [a, y, b] = herb.root;
                    let distance = (dx - a).hypot(dz - b);
                    if distance >= 56. {
                        continue;
                    }
                    let amount =
                        herb.scale * evani_kit_cinematic_isles::ease((56. - distance) / 12.);
                    if amount > 0.01 {
                        self.art
                            .grass(&mut r.meshes, [u + a, y, v + b], herb.variant, amount);
                    }
                }
            }
        }
    }
}
pub fn install(
    app: &evani_core::App,
    lib: &mut MeshLibrary,
    region: Region,
) -> Result<Window, String> {
    let at = app.world.res::<Player>().absolute();
    #[cfg(feature = "surface")]
    let mut store = app
        .world
        .res_mut::<evani_render::kit_textures::KitTextures>();
    #[cfg(feature = "surface")]
    let mask = store.macro_mut().ok_or("region maps not installed")?;
    Window::install(
        lib,
        region,
        at,
        #[cfg(feature = "surface")]
        mask,
    )
}
pub fn render(world: &evani_core::ecs::World, state: &Range, player: &Player, r: &mut RenderWorld) {
    let mut window = world.res_mut::<Window>();
    let problem = {
        let mut lib = world.res_mut::<MeshLibrary>();
        #[cfg(feature = "surface")]
        let mut store = world.res_mut::<evani_render::kit_textures::KitTextures>();
        #[cfg(feature = "surface")]
        let Some(mask) = store.macro_mut() else {
            return;
        };
        window
            .refresh(
                &mut lib,
                state,
                player,
                #[cfg(feature = "surface")]
                mask,
            )
            .err()
    };
    if let Some(err) = problem
        && window.failed.is_none()
    {
        world
            .res_mut::<evani_core::overlay::ErrorLog>()
            .error(err.clone());
        window.failed = Some(err);
    }
    window.draw(r, state, player);
}

/// This link owns the last 32m between the old east junction and the first
/// generated centreline. The shoulders overlap the ground, never the road.
pub fn link(b: &mut Batch) {
    for i in 0..64 {
        let x = 160. + i as f32 * 0.5;
        let mut band = |z: f32, width: f32, y: f32, col: u32| {
            b.quad(
                Mat::Asphalt,
                col,
                [x, y, z],
                [x, y, z + width],
                [x + 0.5, y, z + width],
                [x + 0.5, y, z],
            );
        };
        band(-3.5, 7., 5., 0x504e4c);
        band(-3.32, 0.102, 5.007, 0xdedbc9);
        band(3.21, 0.102, 5.007, 0xdedbc9);
        if i % 12 < 5 {
            band(-0.049, 0.098, 5.006, 0xba9251);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_kit_cinematic_isles::range::Region;
    #[test]
    fn neighbouring_pages_share_support_and_normal_despite_key_order() {
        let region = Region::new(514263);
        for at in [[3, 0], [-1002, 732], [295_004, -846_915]] {
            let north = build(region, [at[0], at[1] - 1]).mesh;
            let west = build(region, [at[0] - 1, at[1]]).mesh;
            let page = build(region, at).mesh;
            let [x, z] = address(at);
            for i in 0..GRID {
                let [_, h, _, a, b, c] = page.vertices[i];
                let [_, n, _, p, q, r] = north.vertices[N * GRID + i];
                assert_eq!([h, a, b, c], [n, p, q, r]);
                if !home([at[0] - 1, at[1]]) {
                    let [_, h, _, a, b, c] = page.vertices[i * GRID];
                    let [_, n, _, p, q, r] = west.vertices[i * GRID + N];
                    assert_eq!([h, a, b, c], [n, p, q, r]);
                }
            }
            for i in (0..N).step_by(5) {
                for j in (0..N).step_by(5) {
                    let a = j * GRID + i;
                    let [_, lo, _, ..] = page.vertices[a];
                    let [_, hi, _, ..] = page.vertices[a + GRID + 1];
                    let [_, right, _, ..] = page.vertices[a + 1];
                    let [_, down, _, ..] = page.vertices[a + GRID];
                    let u = x + i as f64;
                    let v = z + j as f64;
                    let check = region.height(u + 0.76, v + 0.28);
                    assert!((check - (lo * 0.24 + right * 0.48 + hi * 0.28)).abs() < 0.0001);
                    assert!(
                        (region.height(u + 0.28, v + 0.76) - (lo * 0.24 + down * 0.48 + hi * 0.28))
                            .abs()
                            < 0.0001
                    );
                }
            }
        }
    }
    #[test]
    fn slot_budget_survives_negative_boundaries_and_turning_round() {
        use std::collections::BTreeSet;
        for i in -30..=30 {
            let s = square([i, -i]).map(index).collect::<BTreeSet<_>>();
            assert_eq!(s.len(), 169);
            assert_eq!(s.last().copied(), Some(168));
        }
    }
}

#[cfg(all(test, feature = "surface"))]
#[test]
fn muted_home_corners_supply_their_half_of_the_shoulder_filter() {
    let region = Region::new(514263);
    for (key, i, j) in [([-3, 1], 0usize, 36usize), ([-1, -4], 43, 0)] {
        let b = build(region, key);
        let [x, z] = address(key);
        let edge = region.sample(x + i as f64, z + j as f64).road;
        assert_eq!(
            b.pixels[4 * (i + j * N)],
            encode_weight(signed_edge(edge, 5.))
        );
        assert!(edge > 0.);
    }
}
