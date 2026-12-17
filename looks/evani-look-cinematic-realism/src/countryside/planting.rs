//! Small meadow herbs and a canopy derived from the actual leaf cloud.
use super::*;
use std::collections::BTreeMap;

fn radial(a: f32) -> P {
    [a.cos(), 0., a.sin()]
}
fn lift(p: P, y: f32) -> P {
    add(p, mul(UP, y))
}

/// A folded leaf or petal, curved on its own midrib. Opposing margins turn
/// through different angles so entire stands do not catch identical glints.
fn blade(mesh: &mut Mesh, base: P, end: P, bow: P, wing: P, roll: f32) {
    let v = sub(end, base);
    let tangent = unit(v);
    let side = unit(wing);
    let n = unit(cross(side, tangent));
    let first = vertex(mesh, base, n);
    let mut last_n = n;
    for (t, radius) in [(0.23, 0.64), (0.53, 1.), (0.82, 0.62)] {
        let centre = add(lerp(base, end, t), mul(bow, 4. * t * (1. - t)));
        let spine = unit(add(v, mul(bow, 4. - 8. * t)));
        let (s, c) = (roll * (t - 0.18)).sin_cos();
        let outward = add(mul(side, c), mul(n, s));
        let normal = unit(cross(outward, spine));
        let width = dot(wing, wing).sqrt() * radius;
        let edge = add(centre, mul(normal, width * 0.22));
        let k = vertex(
            mesh,
            sub(edge, mul(outward, width)),
            unit(add(normal, mul(outward, 0.31))),
        );
        vertex(mesh, centre, normal);
        vertex(
            mesh,
            add(edge, mul(outward, width * 0.91)),
            unit(sub(normal, mul(outward, 0.31))),
        );
        if k == first + 1 {
            mesh.indices.extend([first, k + 1, k, first, k + 2, k + 1]);
        } else {
            mesh.indices.extend([
                k - 3,
                k - 2,
                k,
                k,
                k - 2,
                k + 1,
                k - 2,
                k - 1,
                k + 1,
                k + 1,
                k - 1,
                k + 2,
            ]);
        }
        last_n = normal;
    }
    let tip = vertex(mesh, end, last_n);
    mesh.indices
        .extend([tip - 3, tip - 2, tip, tip - 2, tip - 1, tip]);
}

#[derive(Default)]
struct Spray {
    centre: P,
    tint: P,
    count: u32,
}

fn pigment(rgb: P, brightness: f32) -> u32 {
    let [r, g, b] = rgb.map(|c| {
        let linear = (c * brightness).clamp(0., 1.);
        let srgb = if linear <= 0.0031308 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1. / 2.4) - 0.055
        };
        (255. * srgb).round() as u32
    });
    r << 16 | g << 8 | b
}

/// Keep whole connected branches, preserving the original ring positions.
/// Small tip twigs merge into their foliage groups beyond 200 m. Filtering
/// entire connected components avoids holes in stems from per-face culling.
fn scaffold(source: &Mesh, dst: &mut Mesh, h: f32) {
    fn root(parent: &mut [u32], mut i: u32) -> u32 {
        while parent[i as usize] != i {
            let next = parent[i as usize];
            parent[i as usize] = parent[next as usize];
            i = parent[i as usize];
        }
        i
    }
    let mut group: Vec<_> = (0..source.vertices.len() as u32).collect();
    for &[a, b, c] in source.indices.as_chunks::<3>().0 {
        let i = root(&mut group, a);
        let j = root(&mut group, b);
        let k = root(&mut group, c);
        group[j as usize] = i;
        group[k as usize] = i;
    }
    let mut area = vec![0.; group.len()];
    for &tri in source.indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|k| {
            let p = source.vertices[k as usize];
            [p[0], p[1], p[2]]
        });
        let n = cross(sub(b, a), sub(c, a));
        let id = root(&mut group, tri[0]);
        area[id as usize] += 0.5 * dot(n, n).sqrt();
    }
    let mut remap = vec![u32::MAX; group.len()];
    for &tri in source.indices.as_chunks::<3>().0 {
        let id = root(&mut group, tri[0]);
        if area[id as usize] < 0.0038 * h * h {
            continue;
        }
        for k in tri {
            let target = &mut remap[k as usize];
            if *target == u32::MAX {
                *target = dst.vertices.len() as u32;
                dst.vertices.push(source.vertices[k as usize]);
            }
            dst.indices.push(*target);
        }
    }
}

/// Derive clusters from the specimen's occupied volume. Unoccupied gaps,
/// each individual lean and each branch tip survive at the horizon. Every
/// cluster remains a three-dimensional group of folded leaves.
pub(super) fn distant(lib: &MeshLibrary, canopy: &Parts, h: f32, seed: u32) -> Batch {
    let mut b = Batch::new();
    let mut r = Rng(seed);
    let pitch = 0.126 * h;
    let mut sprays = BTreeMap::<[i32; 3], Spray>::new();
    let mut tint = [0.; 3];
    let mut size = 0u32;
    for p in canopy {
        if p.material == Mat::Wood.slot()
            && let Some(mesh) = lib.get(p.mesh)
        {
            let [r, g, blue, _] = p.color;
            scaffold(mesh, b.mesh(Mat::Wood, pigment([r, g, blue], 1.)), h);
        }
        if p.material != Mat::Leaf.slot() {
            continue;
        }
        let Some(mesh) = lib.get(p.mesh) else {
            continue;
        };
        let [red, green, blue, _] = p.color;
        let albedo = [red, green, blue];
        for &[x, y, z, ..] in &mesh.vertices {
            let at = [x, y, z];
            let cell = at.map(|v| (v / pitch).floor() as i32);
            let record = sprays.entry(cell).or_default();
            record.count += 1;
            record.centre = add(record.centre, at);
            record.tint = add(record.tint, albedo);
            tint = add(tint, albedo);
            size += 1;
        }
    }
    let mean = mul(tint, 1. / size.max(1) as f32);
    let colors = [pigment(mean, 0.67), pigment(mean, 1.34)];
    for sample in sprays.into_values() {
        let weight = 1. / sample.count as f32;
        let centre = mul(sample.centre, weight);
        let shade = mul(sample.tint, weight);
        let density = (sample.count as f32 / 149.).sqrt().clamp(0.35, 1.24);
        let phase = r.range(0., TAU);
        for k in 0..3 {
            let a = phase + 2.39 * k as f32;
            let side = radial(a);
            let reach = pitch * density * r.range(0.46, 0.96);
            let dir = unit(lift(side, r.range(-0.88, 0.76)));
            let base = sub(centre, mul(dir, 0.13 * reach));
            let end = add(centre, mul(dir, reach));
            let wide = mul(cross(side, UP), 0.38 * reach);
            let bow = mul(UP, reach * r.range(-0.17, 0.29));
            let color = colors[usize::from(shade[1] * r.range(0.62, 1.46) > mean[1])];
            blade(
                b.mesh(Mat::Leaf, color),
                base,
                end,
                bow,
                wide,
                r.range(-0.73, 0.81),
            );
        }
    }
    b
}

fn bloom(b: &mut Batch, r: &mut Rng, at: P, stem: u32, color: u32) {
    let height = r.range(0.19, 0.32);
    let axis = unit(lift(mul(radial(r.range(0., TAU)), 0.21), 1.));
    let tip = add(at, mul(axis, height));
    spindle(
        b.mesh(Mat::Leaf, stem),
        at,
        axis,
        &[(0., 0.002), (height, 0.0011)],
        5,
    );
    let dir = unit(lift(mul(radial(r.range(0., TAU)), 0.49), 1.));
    let x = unit(cross(dir, EAST));
    let z = cross(dir, x);
    let radius = r.range(0.013, 0.026);
    let n = if color == 0xe6b449 { 5 } else { 10 };
    let phase = r.range(-PI, PI);
    for j in 0..n {
        let a = phase + TAU * j as f32 / n as f32;
        let out = add(mul(x, a.sin()), mul(z, a.cos()));
        let petal = add(add(tip, mul(out, radius)), mul(dir, r.range(-0.004, 0.008)));
        let wing = mul(cross(out, dir), radius * if n == 5 { 0.44 } else { 0.26 });
        blade(
            b.mesh(Mat::Leaf, color),
            tip,
            petal,
            mul(dir, 0.003),
            wing,
            r.range(-0.27, 0.28),
        );
    }
    spindle(
        b.mesh(Mat::Leaf, 0xd39829),
        tip,
        dir,
        &[(0., 0.0061), (0.004, 0.0055), (0.006, 0.0028)],
        8,
    );
}

pub(super) fn meadow(seed: u32, kind: u32) -> Batch {
    let mut b = Batch::new();
    let mut r = Rng(seed);
    let palette = match kind {
        0..=2 => [0x475825, 0x84953e],
        3..=5 => [0x7e762c, 0xbaa055],
        _ => [0x4c6228, 0x83954b],
    };
    let extent = r.range(0.085, 0.224);
    let phase = r.range(0., TAU);
    let drift = mul(radial(phase), r.range(0.014, 0.052));
    for i in 0..7 {
        let top = phase + i as f32 * 2.39;
        let root = [
            extent * top.sin() * r.range(0.17, 1.),
            -0.047,
            extent * 0.65 * top.cos(),
        ];
        let length = r.range(0.094, 0.291);
        for k in 0..10 {
            let age = (k as f32 + r.unit()) / 10.;
            let dir = radial(top + 2.397 * k as f32 + r.range(-0.39, 0.43));
            let start = add(root, mul(dir, r.range(0.002, 0.028)));
            let reach = add(mul(dir, length * (0.14 + age * 0.69)), drift);
            let end = lift(
                add(start, reach),
                length * (1. - age.powi(3) * 0.63) * r.range(0.65, 1.23),
            );
            let bow = lift(mul(reach, -0.21), length * r.range(0.095, 0.232));
            let width = if kind % 3 == 2 {
                r.range(0.006, 0.012)
            } else {
                r.range(0.0023, 0.0055)
            };
            let col = palette[usize::from(age + r.range(-0.24, 0.27) > 0.54)];
            blade(
                b.mesh(Mat::Leaf, col),
                start,
                end,
                bow,
                mul(cross(dir, UP), width),
                r.range(-0.67, 0.71),
            );
        }
        if kind >= 6 && i % 3 == 0 {
            bloom(
                &mut b,
                &mut r,
                root,
                palette[0],
                [0xf1dfbd, 0xe6b449, 0xb992b9][kind as usize - 6],
            );
        } else if (3..=5).contains(&kind) && i % 2 == 1 {
            let dir = unit(lift(drift, 0.28));
            let head = add(root, mul(dir, length * 1.22));
            let mesh = b.mesh(Mat::Leaf, palette[1]);
            spindle(
                mesh,
                root,
                dir,
                &[(0., 0.0018), (length * 1.22, 0.00077)],
                4,
            );
            for k in 0..8 {
                let out = radial(top + k as f32 * 2.4);
                let from = add(head, mul(dir, 0.004 * k as f32));
                let to = add(lift(from, 0.021), mul(out, 0.008));
                blade(
                    mesh,
                    from,
                    to,
                    mul(out, 0.002),
                    mul(cross(out, UP), 0.0023),
                    0.46,
                );
            }
        }
    }
    b
}
