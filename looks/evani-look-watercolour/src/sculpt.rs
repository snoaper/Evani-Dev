//! The Apricot Coast. All distances are in world metres. The washes are
//! real surfaces grouped by pigment, so a moving camera can see around them.
use super::{Parts, Point as P, R, day, place, style};
use evani_render::{
    math::normalize,
    mesh::{MAX_CUSTOM_MESHES, Mesh, MeshLibrary},
};
use evani_world_engram::{
    Definition,
    contour::{lathe, rounded_box, sweep},
};
use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
};

mod flowering;
mod traveller;
mod valley;

type Paint = (R, u32);
const CEDAR: Paint = (R::Wood, 0x68423d);
const TEAL: Paint = (R::Leaf, 0x406e67);
const OLIVE: Paint = (R::Leaf, 0x929354);
const HONEY: Paint = (R::Ground, 0xe7b152);
const PAPER: Paint = (R::Wall, 0xffefd4);
const ROSE: Paint = (R::Accent, 0xd95666);

fn plus(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn mul(a: P, s: f32) -> P {
    a.map(|x| x * s)
}
fn mix(a: P, b: P, t: f32) -> P {
    plus(a, mul(sub(b, a), t))
}
fn cross([a, b, c]: P, [x, y, z]: P) -> P {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

struct Dabs(u32);
impl Dabs {
    fn sample(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    fn spread(&mut self) -> f32 {
        2. * self.sample() - 1.
    }
}

#[derive(Default)]
struct Layers(BTreeMap<(u32, u32), Mesh>);
impl Layers {
    fn layer(&mut self, (role, tone): Paint) -> &mut Mesh {
        self.0.entry((role as u32, tone)).or_default()
    }
    fn append(&mut self, paint: Paint, m: Mesh) {
        let dst = self.layer(paint);
        let first = dst.vertices.len() as u32;
        dst.vertices.extend(m.vertices);
        dst.indices.extend(m.indices.into_iter().map(|x| x + first));
    }
    fn model(&mut self, paint: Paint, mut m: Mesh, p: P, s: P) {
        for v in &mut m.vertices {
            for i in 0..3 {
                v[i] = v[i] * s[i] + p[i];
            }
            let n = normalize(std::array::from_fn(|i| v[3 + i] / s[i]));
            v[3..].copy_from_slice(&n);
        }
        self.append(paint, m)
    }
    fn line(&mut self, paint: Paint, path: &[(P, f32)], sides: usize) {
        self.append(paint, sweep(path, sides));
    }
    fn block(&mut self, paint: Paint, p: P, size: P, r: f32) {
        self.model(paint, rounded_box(size, r, 5), p, [1.; 3]);
    }
    fn turn(&mut self, paint: Paint, origin: P, profile: &[[f32; 2]], scale: P) {
        self.model(paint, lathe(profile, 32), origin, scale);
    }
    // Parametric strips. Wrap U for seamless bark, stone and garments.
    // The thin folds get distinct back normals, including their curved hems.
    fn surface(
        &mut self,
        paint: Paint,
        nu: usize,
        nv: usize,
        wrap: bool,
        two: bool,
        f: impl Fn(f32, f32) -> P,
    ) {
        let m = self.layer(paint);
        let w = nu + usize::from(!wrap);
        let start = m.vertices.len();
        let base = m.indices.len();
        for j in 0..=nv {
            for i in 0..w {
                let [x, y, z] = f(i as f32 / nu as f32, j as f32 / nv as f32);
                m.vertices.push([x, y, z, 0., 0., 0.]);
            }
        }
        for j in 0..nv {
            for i in 0..nu {
                let a = start + j * w + i;
                let b = start + j * w + (i + 1) % w;
                for [i0, i1, i2] in [[a, b, b + w], [a, b + w, a + w]] {
                    let p = |i: usize| {
                        let v = m.vertices[i];
                        [v[0], v[1], v[2]]
                    };
                    let n = cross(sub(p(i1), p(i0)), sub(p(i2), p(i0)));
                    if n == [0.; 3] {
                        continue;
                    }
                    for q in [i0, i1, i2] {
                        for (a, b) in m.vertices[q][3..].iter_mut().zip(n) {
                            *a += b;
                        }
                        m.indices.push(q as u32);
                    }
                }
            }
        }
        for v in &mut m.vertices[start..] {
            let l = v[3].hypot(v[4]).hypot(v[5]);
            if l > 0. {
                for c in &mut v[3..] {
                    *c /= l;
                }
            } else {
                v[4] = 1.;
            }
        }
        if two {
            let count = m.vertices.len() - start;
            for k in start..start + count {
                let [x, y, z, a, b, c] = m.vertices[k];
                m.vertices.push([x, y, z, -a, -b, -c]);
            }
            for k in (base..m.indices.len()).step_by(3) {
                let a = m.indices[k];
                let b = m.indices[k + 1];
                let c = m.indices[k + 2];
                m.indices.extend([a, c, b].map(|x| x + count as u32));
            }
        }
    }
    fn finish(self, out: &mut Parts, lib: &mut MeshLibrary) -> bool {
        if lib.live_count() + self.0.len() > MAX_CUSTOM_MESHES {
            return false;
        }
        let palette = day().palette.map(style::linear);
        for ((key, tone), mesh) in self.0 {
            let Some(id) = lib.add(mesh) else {
                return false;
            };
            let rgb = style::linear(tone);
            let tint = std::array::from_fn::<_, 3, _>(|i| rgb[i] / palette[key as usize][i]);
            place(out, id, R::Wall, [0.; 3], [1.; 3], 1.);
            if let Some(m) = out.last_mut() {
                m.material = key;
                m.color = [tint[0], tint[1], tint[2], 1.];
            }
        }
        true
    }
}
pub(super) fn landscape(
    o: &mut Parts,
    lib: &mut MeshLibrary,
    w: &Definition,
    h: &dyn Fn(f32, f32) -> f32,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) -> bool {
    let mut art = Layers::default();
    let mut d = Dabs(w.stream("apricot-blossom"));
    valley::hill_town(&mut art, &mut d, h, contacts);
    valley::watercourse(&mut art, w, h);
    flowering::apricot(&mut art, &mut d, h, contacts);
    flowering::meadow(&mut art, &mut d, h);
    art.finish(o, lib)
}
pub(super) fn actor(o: &mut Parts, lib: &mut MeshLibrary, jump: f32) -> bool {
    let mut art = Layers::default();
    traveller::figure(&mut art, jump);
    art.finish(o, lib)
}
