//! A style builds a small library of its existing tree, home and tower
//! models. Bake the parts once, preserving the look's material slots, then
//! share the finished meshes wherever the survey asks for that variety.
use super::{Key, Mesh, MeshId, MeshInstance, MeshLibrary, P, Parts, Site};
use evani_world_engram::style::Role;
use evani_world_engram::{expanse::Kind, style::transform};
use std::collections::BTreeMap;
mod groves;
mod market;
mod roofs;
pub(super) use market::hit as garden_hit;

pub struct Models {
    objects: Vec<Model>,
    market: Vec<Model>,
    trees: Vec<usize>,
    homes: Vec<usize>,
    towers: Vec<usize>,
    blocks: bool,
    style: String,
    builtins: Vec<Mesh>,
}
#[derive(Clone)]
struct Model {
    parts: Parts,
    width: f32,
    depth: f32,
    top: f32,
    steps: Vec<[P; 3]>,
}

fn rotate(q: [f32; 4], p: P) -> P {
    let [x, y, z, s] = q;
    let [a, b, c] = p;
    let [u, v, w] = [
        2. * (y * c - z * b),
        2. * (z * a - x * c),
        2. * (x * b - y * a),
    ];
    [
        a + s * u + y * w - z * v,
        b + s * v + z * u - x * w,
        c + s * w + x * v - y * u,
    ]
}

type Surface = (Mesh, [f32; 4], usize);
impl Models {
    pub fn new(style: &str) -> Self {
        let builtins = (0..evani_render::mesh::BUILTIN_MESH_COUNT)
            .filter_map(|i| evani_render::mesh::builtin(MeshId(i as u16)))
            .collect();
        Self {
            objects: Vec::new(),
            market: Vec::new(),
            trees: Vec::new(),
            homes: Vec::new(),
            towers: Vec::new(),
            blocks: style == "WK08",
            style: style.to_owned(),
            builtins,
        }
    }

    /// Keep distinct light and dark values for each named material. For
    /// small repeated objects a colour per primitive would exhaust the
    /// mesh slots. The bands preserve characteristic pigments of the look.
    fn bake(
        &self,
        lib: &mut MeshLibrary,
        source: Parts,
        stretch: P,
        footprint: [f32; 2],
    ) -> Result<Model, String> {
        let mut groups = BTreeMap::<(u32, u8, usize), Surface>::new();
        // The voxel shader tracks the closest seven light pivots. Merging
        // glowing windows into the wall origin puts the lamps underground.
        let mut pivots = vec![[0.; 3]];
        let mut high = f32::NEG_INFINITY;
        for piece in source {
            let shape = self
                .builtins
                .get(piece.mesh.0 as usize)
                .or_else(|| lib.get(piece.mesh))
                .ok_or_else(|| format!("Missing settlement mesh {:?}", piece.mesh))?;
            let [r, g, b, _] = piece.color;
            let intensity = (0.24 * r + 0.59 * g + 0.17 * b).max(0.001);
            let band = if intensity < 0.701 {
                0
            } else if intensity < 0.941 {
                1
            } else if intensity < 1.135 {
                2
            } else {
                3
            };
            let light = if self.blocks && piece.material == Role::Glow as u32 {
                pivots.push(piece.position.map(|q| (q * 32.).round() / 32.));
                pivots.len() - 1
            } else {
                0
            };
            let (m, tint, total) = groups.entry((piece.material, band, light)).or_default();
            let base = m.vertices.len() as u32;
            for &[x, y, z, nx, ny, nz] in &shape.vertices {
                let [a, b, c] = piece.scale;
                let local = rotate(piece.rotation, [x * a, y * b, z * c]);
                let p: P = std::array::from_fn(|i| {
                    let value = (piece.position[i] + local[i]) * stretch[i];
                    if self.blocks {
                        (value * 32.).round() / 32. - pivots[light][i]
                    } else {
                        value
                    }
                });
                let n = rotate(piece.rotation, [nx / a, ny / b, nz / c]);
                let [u, v, w] = std::array::from_fn(|i| n[i] / stretch[i]);
                let inv = (u * u + v * v + w * w).max(1.0e-12).sqrt().recip();
                high = high.max(p[1] + pivots[light][1]);
                m.vertices
                    .push([p[0], p[1], p[2], u * inv, v * inv, w * inv]);
            }
            m.indices.extend(shape.indices.iter().map(|idx| base + idx));
            let weight = shape.vertices.len();
            *total += weight;
            for (dst, value) in tint.iter_mut().zip(piece.color) {
                *dst += value * weight as f32;
            }
        }
        let mut parts = Vec::new();
        if groups.is_empty() || !high.is_finite() || high <= 0. {
            return Err("Empty settlement model".into());
        }
        let mut steps = Vec::new();
        for ((material, _, light), (m, tint, n)) in groups {
            if footprint[0] > 2. && matches!(material, 9 | 12) {
                for tri in m.indices.as_chunks::<3>().0 {
                    let v = tri.map(|k| m.vertices[k as usize]);
                    if v.iter()
                        .all(|p| p[4] > 0.49 && p[1] > 0.032 && p[1] < 0.647)
                        && v.iter().any(|p| p[2] > footprint[1] * 0.5 + 0.09)
                    {
                        steps.push(v.map(|q| [q[0], q[1], q[2]]));
                    }
                }
            }
            let id = lib.try_add(m).map_err(|e| e.to_string())?;
            parts.push(MeshInstance {
                material,
                color: tint.map(|v| v / n as f32),
                ..MeshInstance::new(id, pivots[light])
            });
        }
        Ok(Model {
            parts,
            width: footprint[0],
            depth: footprint[1],
            steps,
            top: high,
        })
    }

    /// Width is the full trunk diameter at the bottom of the model.
    pub fn tree(&mut self, lib: &mut MeshLibrary, pieces: Parts, width: f32) -> Result<(), String> {
        let mut pieces = pieces;
        groves::grow(&self.style, self.trees.len(), &mut pieces);
        let item = self.bake(lib, pieces, [1.; 3], [width, width])?;
        self.trees.push(self.objects.len());
        self.objects.push(item);
        Ok(())
    }

    /// Houses face local -Z in all five galleries. Rotate them once into
    /// the +Z-frontage convention of the regional survey. Block buildings
    /// keep the exact grid and use their measured footprint for collision.
    pub fn home(
        &mut self,
        lib: &mut MeshLibrary,
        mut pieces: Parts,
        source: [f32; 2],
        tower: bool,
    ) -> Result<(), String> {
        if !tower {
            self.fit_out(lib)?;
        }
        let target = if self.blocks {
            source
        } else if tower {
            [4., 4.]
        } else {
            [6.4, 5.8]
        };
        let stretch = [target[0] / source[0], 1., target[1] / source[1]];
        if !self.blocks {
            // Sink a narrow stone skirt into the site. The original island
            // houses sat on market paving a little above the local surface.
            let mut footing = MeshInstance::new(MeshId::BEVEL_CUBE, [0., -0.123, 0.]);
            footing.scale = [source[0] - 0.029, 0.316, source[1] - 0.037];
            footing.material = if self.style == "WK01" {
                9
            } else {
                Role::Rock as u32
            };
            pieces.push(footing);
        }
        transform(&mut pieces, [0.; 3], std::f32::consts::PI, 1.);
        let item = self.bake(lib, pieces, stretch, target)?;
        let base = self.objects.len();
        self.objects.push(item);
        if tower {
            self.towers.push(base);
        } else {
            self.homes.push(base);
            // The body and its actual stair triangles stay shared. Only
            // the upper silhouette gets another set of material meshes.
            for cut in 0..2 {
                let mut extra = roofs::build(&self.style, source[0], cut);
                transform(&mut extra, [0.; 3], std::f32::consts::PI, 1.);
                let roof = self.bake(lib, extra, stretch, target)?;
                let mut house = self.objects[base].clone();
                house.parts.extend(roof.parts);
                house.top = house.top.max(roof.top);
                self.homes.push(self.objects.len());
                self.objects.push(house);
            }
        }
        Ok(())
    }
    pub(super) fn ready(&self) -> bool {
        !self.trees.is_empty() && !self.homes.is_empty() && !self.towers.is_empty()
    }

    // The survey sets the plot area. Small lots must still clear a
    // standing traveller below the awnings. Keep vertical fitting identical
    // in the renderer, the collision envelope and on each stair tread.
    fn rise(&self, site: &Site) -> f32 {
        if self.blocks || site.kind == Kind::Tree {
            return site.scale;
        }
        let base = if self.style == "WK01" { 1.105 } else { 1. };
        let course = ((site.variant >> 7) & 15) as f32 * 0.008;
        (base + course).max(site.scale)
    }

    /// The source models use different step counts and depths. Sample the
    /// actual exposed tread triangles in model coordinates to retain those
    /// differences after fitting the building to its parcel.
    pub(super) fn walk_surface(&self, p: &super::survey::Plot, x: f64, z: f64, base: f32) -> f32 {
        let s = &p.site;
        if s.kind == Kind::Tree || (x - s.x).abs() > 8. || (z - s.z).abs() > 8. {
            return base;
        }
        let m = &self.objects[p.model];
        let (a, b) = ((x - s.x) as f32 / s.scale, (z - s.z) as f32 / s.scale);
        let (sin, cos) = s.yaw.sin_cos();
        let (x, z) = (cos * a - sin * b, sin * a + cos * b);
        if z < m.depth * 0.5 - 0.05 || x.abs() > m.width * 0.52 {
            return base;
        }
        let area = |u: P, v: P| (u[0] - x) * (v[2] - z) - (u[2] - z) * (v[0] - x);
        let mut surface = base;
        for &[a, b, c] in &m.steps {
            let (w0, w1, w2) = (area(b, c), area(c, a), area(a, b));
            let det = w0 + w1 + w2;
            if det.abs() > 1.0e-8 && [w0, w1, w2].iter().all(|w| w * det >= -1.0e-10) {
                let h = (w0 * a[1] + w1 * b[1] + w2 * c[1]) / det;
                surface = surface.max(s.y + h * self.rise(s));
            }
        }
        surface
    }

    pub(super) fn choose(&self, s: &Site) -> usize {
        let choices = match s.kind {
            Kind::Tree => &self.trees,
            Kind::House => &self.homes,
            Kind::Tower => &self.towers,
        };
        let key = if s.kind == Kind::House {
            s.variant.rotate_left(9).wrapping_mul(0x9e37_79b9)
        } else {
            s.variant
        };
        choices[key as usize % choices.len()]
    }
    pub(super) fn fit(&self, id: usize, s: &mut Site) -> f32 {
        let m = &self.objects[id];
        if self.blocks {
            let turn = std::f32::consts::FRAC_PI_2;
            s.yaw = (s.yaw / turn).round() * turn;
            s.x = (s.x * 16.).floor() / 16.;
            s.z = (s.z * 16.).floor() / 16.;
            s.scale = 1.;
        } else if s.kind == Kind::Tree {
            s.scale /= m.top;
        }
        s.width = m.width * s.scale;
        s.depth = m.depth * s.scale;
        m.top * self.rise(s)
    }

    pub(super) fn draw(&self, parts: &mut Parts, origin: Key, p: &super::survey::Plot) {
        let s = p.site;
        let pos = [
            (s.x - origin[0] as f64) as f32,
            s.y,
            (s.z - origin[1] as f64) as f32,
        ];
        self.frontage(parts, &s, pos);
        let first = parts.len();
        parts.extend_from_slice(&self.objects[p.model].parts);
        transform(&mut parts[first..], pos, s.yaw, s.scale);
        let rise = self.rise(&s);
        let value = 0.91 + 0.18 * ((s.variant >> 16) as f32 / 65535.);
        for item in &mut parts[first..] {
            item.scale[1] = rise;
            let tint = pigment(&self.style, &s, item.material);
            for (c, hue) in item.color[..3].iter_mut().zip(tint) {
                *c *= value * hue;
            }
        }
    }
}
// Shift compatible pigments independently so that a pair of houses of
// the same form need not have identical plaster, glazing or roof tiles.
fn pigment(style: &str, site: &Site, slot: u32) -> P {
    let a = ((site.variant >> 4) & 255) as f32 / 127.5 - 1.;
    let b = ((site.variant >> 12) & 255) as f32 / 127.5 - 1.;
    let tree = site.kind == Kind::Tree;
    match (style, tree, slot) {
        ("WK01", true, 3) => [1. + a * 0.49, 1. + b * 0.084, 1. - a * 0.32],
        ("WK01", false, 0) => [1., 1. + a * 0.16, 1. + a * 0.28],
        ("WK01", false, 2) => [1. + a * 0.088, 1. + b * 0.45, 1. - b * 0.46],
        ("WK04", _, 4 | 10) => [1. + a * 0.31, 1. + b * 0.12, 1. - a * 0.15],
        ("WK04", false, 3) => [1. + b * 0.062, 1., 1. - b * 0.117],
        ("WK08", false, 4) => [1. + b * 0.118, 1. + a * 0.083, 1. - b * 0.179],
        ("WK14", _, 4 | 10) => [1. + a * 0.107, 1. + b * 0.293, 1. + b * 0.403],
        ("WK14", _, 1 | 8) => [1. + a * 0.31, 1. + b * 0.09, 1. - a * 0.217],
        ("WK22", false, 14) => [1. + a * 0.29, 1. + a * 0.25, 1. + a * 0.184],
        _ => [1.; 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn block_windows_keep_their_own_light_origins_after_batching() {
        let mut lib = MeshLibrary::default();
        let geometry = lib
            .try_add(evani_render::mesh::builtin(MeshId::CUBE).unwrap())
            .unwrap();
        let positions = [[-1.25, 2., -1.8125], [1.25, 1.6875, -1.8125]];
        let pieces = positions.map(|p| MeshInstance {
            material: Role::Glow as u32,
            ..MeshInstance::new(geometry, p)
        });
        let mut models = Models::new("WK08");
        models
            .home(&mut lib, pieces.to_vec(), [5., 3.375], false)
            .unwrap();
        let home = &models.objects[0];
        assert_eq!(home.parts.len(), 2);
        for (light, [x, y, z]) in home.parts.iter().zip(positions) {
            assert_eq!(light.position, [-x, y, -z]);
            let window = lib.get(light.mesh).unwrap();
            assert!(
                window
                    .vertices
                    .iter()
                    .all(|v| v[..3].iter().all(|n| n.abs() == 0.5))
            );
        }
        assert_eq!(home.top, 2.5);
    }

    #[test]
    fn alternate_crowns_remain_rooted_and_grid_aligned() {
        for style in ["WK04", "WK08", "WK14"] {
            let mut pieces = vec![];
            groves::grow(style, if style == "WK08" { 1 } else { 2 }, &mut pieces);
            assert!(pieces.len() > 10);
            assert!(
                pieces
                    .iter()
                    .any(|m| m.position[1] - 0.5 * m.scale[1].max(m.scale[2]) < 0.)
            );
            for m in pieces {
                assert!(m.scale.iter().all(|n| *n > 0. && n.is_finite()));
                if style == "WK08" {
                    assert_eq!(m.mesh, MeshId::CUBE);
                    for i in 0..3 {
                        for s in [-0.5, 0.5] {
                            let corner = 16. * (m.position[i] + m.scale[i] * s);
                            assert_eq!(corner, corner.round());
                        }
                    }
                }
            }
        }
    }
}
