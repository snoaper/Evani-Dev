//! Join the installed Valdora districts to the surrounding one-metre grid.
//! All distances and heights here are in unre-based world metres. Do this
//! once, after building the original contact surfaces, before streaming.
use crate::atelier::*;
use std::collections::{BTreeMap, BTreeSet};

mod cut;
#[cfg(test)]
mod tests;

pub const WEST: f32 = -192.;
pub const EAST: f32 = 192.;
pub const NORTH: f32 = -256.;
pub const SOUTH: f32 = 192.;
pub const WIDTH: f32 = 32.;
type Field<'a> = &'a dyn Fn(f32, f32) -> f32;

fn smooth(u: f32) -> f32 {
    let t = u.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn edge(x: f32, z: f32) -> f32 {
    (x - WEST).min(EAST - x).min(z - NORTH).min(SOUTH - z)
}

/// Shared support blend. The whole inner rectangle is exactly unchanged.
pub fn weight(x: f32, z: f32) -> f32 {
    smooth(1. - edge(x, z) / WIDTH)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    if t <= 0. {
        a
    } else if t >= 1. {
        b
    } else {
        a + (b - a) * t
    }
}

/// A narrow runoff around the outgoing seven-metre carriageway also
/// catches the diagonals of the irregular eastern meadow triangles.
fn road(x: f32, z: f32) -> f32 {
    smooth((x - 155.) / 4.) * smooth((11. - z.abs()) / 5.)
}

fn underlay(x: f32, z: f32, h: f32) -> f32 {
    mix(h, h.min(4.965), road(x, z))
}

/// Interpolate *along* the clipped edge. A vertex half way between two
/// generated knots must not be sampled from a different analytic surface.
fn boundary(x: f32, z: f32, field: Field<'_>, lower: bool) -> f32 {
    let read = |x, z| {
        let y = field(x, z);
        if lower { underlay(x, z, y) } else { y }
    };
    if x == WEST || x == EAST {
        let a = z.floor();
        if z == a {
            read(x, z)
        } else {
            mix(read(x, a), read(x, a + 1.), z - a)
        }
    } else {
        let a = x.floor();
        if x == a {
            read(x, z)
        } else {
            mix(read(a, z), read(a + 1., z), x - a)
        }
    }
}

/// Apply the same grade to the original (unblended) contact height as to
/// the render mesh. The road surface itself stays at its separate elevation.
pub fn grade(x: f32, z: f32, original_y: f32, field: Field<'_>) -> f32 {
    if edge(x, z) == 0. {
        return boundary(x, z, field, true);
    }
    let w = weight(x, z);
    let height = if w > 0. {
        mix(original_y, field(x, z), w)
    } else {
        original_y
    };
    underlay(x, z, height)
}

fn rotate(q: [f32; 4], p: P) -> P {
    let [x, y, z, w] = q;
    let v = [x, y, z];
    let twice = mul(cross(v, p), 2.);
    add(p, add(mul(twice, w), cross(v, twice)))
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    low: P,
    high: P,
}

impl Bounds {
    fn new() -> Self {
        Self {
            low: [f32::INFINITY; 3],
            high: [f32::NEG_INFINITY; 3],
        }
    }
    fn include(&mut self, p: P) {
        for (i, &v) in p.iter().enumerate() {
            self.low[i] = self.low[i].min(v);
            self.high[i] = self.high[i].max(v);
        }
    }
    fn of(mesh: &Mesh) -> Self {
        let mut b = Self::new();
        for &[x, y, z, ..] in &mesh.vertices {
            b.include([x, y, z]);
        }
        b
    }
    fn at(self, pose: Pose) -> Self {
        if pose.simple {
            return Self {
                low: add(self.low, pose.at),
                high: add(self.high, pose.at),
            };
        }
        let mut bounds = Self::new();
        for i in 0..8 {
            let p = std::array::from_fn(|k| {
                if i & (1 << k) == 0 {
                    self.low[k]
                } else {
                    self.high[k]
                }
            });
            bounds.include(pose.point(p));
        }
        bounds
    }
    fn touches(self) -> bool {
        self.low[0] < WEST + WIDTH
            || self.high[0] > EAST - WIDTH
            || self.low[2] < NORTH + WIDTH
            || self.high[2] > SOUTH - WIDTH
            || self.lane()
    }
    fn lane(self) -> bool {
        self.high[0] > 155. && self.low[2] < 11. && self.high[2] > -11.
    }
    fn outside(self) -> bool {
        self.high[0] < WEST || self.low[0] > EAST || self.high[2] < NORTH || self.low[2] > SOUTH
    }
    fn crosses(self) -> bool {
        self.low[0] < WEST || self.high[0] > EAST || self.low[2] < NORTH || self.high[2] > SOUTH
    }
    fn extent(self) -> f32 {
        (self.high[0] - self.low[0]).max(self.high[2] - self.low[2])
    }
}

#[derive(Clone, Copy)]
struct Pose {
    at: P,
    rotation: [f32; 4],
    scale: P,
    simple: bool,
}
impl Pose {
    fn of(part: &MeshInstance) -> Self {
        Self {
            at: part.position,
            rotation: part.rotation,
            scale: part.scale,
            simple: part.rotation == [0., 0., 0., 1.] && part.scale == [1.; 3],
        }
    }
    fn point(self, p: P) -> P {
        if self.simple {
            return add(p, self.at);
        }
        add(
            self.at,
            rotate(self.rotation, std::array::from_fn(|i| self.scale[i] * p[i])),
        )
    }
    fn normal(self, n: P) -> P {
        if self.simple {
            return n;
        }
        unit(rotate(
            self.rotation,
            std::array::from_fn(|i| n[i] / self.scale[i]),
        ))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Role {
    Ground,
    Water,
    Paved,
    Prop,
}

impl Role {
    fn of(part: &MeshInstance, bounds: Bounds, near_plot: bool) -> Self {
        let m = part.material;
        if m == Mat::Water.slot() {
            return Self::Water;
        }
        if m == Mat::Asphalt.slot() {
            return Self::Paved;
        }
        // Local, vertical masonry groups at the eastern farmsteads move
        // rigidly. Even a small sloping limestone patch elsewhere is land.
        let masonry = near_plot && bounds.extent() < 72. && bounds.high[1] - bounds.low[1] > 0.18;
        if m == Mat::Meadow.slot()
            || (!masonry && (m == Mat::Rock.slot() || m == Mat::Plaster.slot()))
        {
            return Self::Ground;
        }
        Self::Prop
    }
}

/// The eastern farms were batched by material, not by building. Recover
/// their rigid bases from the actual rectangular stone plinths, so both a
/// chimney and its footings move by one amount when the bank is regraded.
#[derive(Clone, Copy)]
struct Footing {
    centre: P,
    radius: f32,
    shift: f32,
}
fn footings(lib: &MeshLibrary, parts: &Parts, field: Field<'_>) -> Vec<Footing> {
    let mut result = Vec::<Footing>::new();
    for part in parts {
        // Reserved plinth pigment in bend/fields.rs.
        if part.material != Mat::Rock.slot() || part.color != rgb(0x756d5a) {
            continue;
        }
        let pose = Pose::of(part);
        let Some(mesh) = lib.get(part.mesh) else {
            continue;
        };
        let at = |i: u32| {
            let v = mesh.vertices[i as usize];
            pose.point([v[0], v[1], v[2]])
        };
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(at);
            if a[0] < 150.
                || (a[1] - b[1]).abs() > 0.0001
                || (a[1] - c[1]).abs() > 0.0001
                || cross(sub(b, a), sub(c, a))[1] < 18.
            {
                continue;
            }
            let mut diameter = 0.;
            let mut centre = a;
            for (u, v) in [(a, b), (b, c), (a, c)] {
                let d = dot(sub(u, v), sub(u, v));
                if d > diameter {
                    diameter = d;
                    centre = lerp(u, v, 0.5);
                }
            }
            centre[1] -= 0.48;
            let [x, y, z] = centre;
            if result
                .iter()
                .any(|f| dot(sub(f.centre, centre), sub(f.centre, centre)) < 0.01)
            {
                continue;
            }
            result.push(Footing {
                centre,
                radius: diameter.sqrt() * 0.5 + 0.82,
                shift: grade(x, z, y, field) - y,
            });
        }
    }
    result
}

fn rooted_at(part: &MeshInstance) -> [u32; 3] {
    part.position.map(|x| if x == 0. { 0 } else { x.to_bits() })
}

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Draw {
    mesh: u16,
    role: Role,
    at: [u32; 3],
    rotation: [u32; 4],
    scale: [u32; 3],
}

impl Draw {
    fn new(p: &MeshInstance, role: Role) -> Self {
        Self {
            mesh: p.mesh.0,
            role,
            at: rooted_at(p),
            rotation: p.rotation.map(f32::to_bits),
            scale: p.scale.map(f32::to_bits),
        }
    }
}

/// Clip a static world exactly once. A source lives in place unless a
/// distinct transform needs an independent cut. Never overwrite an
/// unmodified placement of a shared shape or a sky dome.
pub fn join(lib: &mut MeshLibrary, parts: &mut Parts, field: Field<'_>) -> Result<(), String> {
    let mut groups = BTreeMap::<u16, Vec<usize>>::new();
    let mut untouched = BTreeSet::<u16>::new();
    for (i, part) in parts.iter().enumerate() {
        if part.material == Mat::Sky.slot() {
            untouched.insert(part.mesh.0);
            continue;
        }
        groups.entry(part.mesh.0).or_default().push(i);
    }
    let bases = footings(lib, parts, field);
    let mut omit = vec![false; parts.len()];
    let mut cull = BTreeSet::new();
    let mut vegetation = Vec::new();
    let mut cuts = BTreeMap::<Draw, Vec<usize>>::new();
    // Only the bounds of a prototype are scanned. Individual trees,
    // stones and shrubs can then be admitted or dropped as complete poses.
    for (&id, refs) in &groups {
        let local = match lib.get(MeshId(id)) {
            Some(m) if m.indices.is_empty() => continue,
            Some(m) => Bounds::of(m),
            None if usize::from(id) < evani_render::mesh::BUILTIN_MESH_COUNT => Bounds {
                low: [-0.5; 3],
                high: [0.5; 3],
            },
            None => return Err(format!("missing static mesh {id}")),
        };
        for &i in refs {
            let part = &parts[i];
            let pose = Pose::of(part);
            let area = local.at(pose);
            let builtin = usize::from(id) < evani_render::mesh::BUILTIN_MESH_COUNT;
            let repeated = refs.len() > 1;
            let posed = !pose.simple
                && part.material != Mat::Meadow.slot()
                && part.material != Mat::Water.slot();
            let model = builtin
                || (area.extent() < 35.
                    && (repeated
                        || posed
                        || part.material == Mat::Leaf.slot() && local.extent() < 10.));
            if model {
                let [x, _, z] = pose.at;
                if edge(x, z) < 0.
                    || area.crosses()
                    || (area.high[0] >= 160.
                        && area.low[2] <= 3.65
                        && area.high[2] >= -3.65
                        && part.material != Mat::Asphalt.slot())
                {
                    cull.insert(rooted_at(part));
                }
                untouched.insert(id);
                vegetation.push(i);
                continue;
            }
            if area.outside() {
                omit[i] = true;
                continue;
            }
            let near_plot = bases.iter().any(|base| {
                let [x, _, z] = base.centre;
                let r = base.radius;
                area.low[0] <= x + r
                    && area.high[0] >= x - r
                    && area.low[2] <= z + r
                    && area.high[2] >= z - r
            });
            let role = Role::of(part, area, near_plot);
            if !area.touches()
                || (!area.crosses() && (role == Role::Paved || (role == Role::Prop && !near_plot)))
            {
                untouched.insert(id);
                continue;
            }
            cuts.entry(Draw::new(part, role)).or_default().push(i);
        }
    }
    // Preserve each shared original until the final use. The common path
    // of one baked mesh per surface needs no second slot.
    let mut left = BTreeMap::<u16, usize>::new();
    for key in cuts.keys() {
        *left.entry(key.mesh).or_default() += 1;
    }
    let need = left
        .iter()
        .map(|(id, &n)| n - usize::from(!untouched.contains(id)))
        .sum::<usize>();
    if need + lib.live_count() > evani_render::mesh::MAX_CUSTOM_MESHES {
        return Err(format!(
            "the boundary needs {need} extra mesh slots for shared terrain"
        ));
    }
    for i in vegetation {
        let p = &mut parts[i];
        if cull.contains(&rooted_at(p)) {
            omit[i] = true;
            continue;
        }
        let [x, y, z] = p.position;
        if weight(x, z) > 0. || road(x, z) > 0. {
            p.position[1] = grade(x, z, y, field);
            if !p.position[1].is_finite() {
                return Err("non-finite height under a boundary instance".into());
            }
        }
    }
    for (key, indices) in cuts {
        let source = MeshId(key.mesh);
        let pose = Pose::of(&parts[indices[0]]);
        let mesh = lib
            .get(source)
            .ok_or("lost static surface while clipping")?;
        let cut = cut::surface(mesh, pose, key.role, field, &bases)?;
        let count = left.get_mut(&key.mesh).ok_or("missing cut count")?;
        *count -= 1;
        if cut.indices.is_empty() {
            for i in indices {
                omit[i] = true;
            }
            continue;
        }
        let target = if *count == 0 && !untouched.contains(&key.mesh) {
            if !lib.replace(source, cut) {
                return Err("could not update static terrain".into());
            }
            source
        } else {
            lib.try_add(cut).map_err(|e| e.to_string())?
        };
        for index in indices {
            let part = &mut parts[index];
            part.mesh = target;
            // Cut surfaces are emitted in world coordinates. Their pigment
            // and material stay attached to the original draw.
            part.position = [0.; 3];
            part.rotation = [0., 0., 0., 1.];
            part.scale = [1.; 3];
        }
    }
    let mut i = 0;
    parts.retain(|_| {
        let keep = !omit[i];
        i += 1;
        keep
    });
    Ok(())
}
