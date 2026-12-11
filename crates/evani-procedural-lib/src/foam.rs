//! Wave foam (`water-wave-foam`, Evani.commons column 143, photoreal): the
//! foam a broken wave leaves on the sea, lying on plain, dark, nearly flat
//! water. Along the front of the plot a band of fresh froth; behind it lace
//! streaks along curving lines; further back only faint, thin, broken lines,
//! fading out at `reach`.
//!
//! Since round 11 the foam is painted, not cut out of triangles (rounds 1 to
//! 10 cut it into nine flat tones by marching triangles: flat, faceted
//! patches with hard edges, however fine the grid). The asset is one sheet,
//! the water's surface with its low swell, and the foam is the sheet's
//! material: the stone recipe's foam piece (`stone-foam`, variant 13,
//! evani-material-recipes `shaders/rc_stone_foam.wgsl`), which paints the
//! water and the foam on it on the GPU, per pixel, over the sheet's own uv
//! (metres across the plot, metres back from its front edge). So the foam's
//! edges are soft, its thin places see-through, its bubbles as small as the
//! screen shows, and the sheet is a few thousand triangles. A game lists
//! `stone-foam` in `[materials] recipes`; without the recipe stage the sheet
//! draws as plain water (colour A).
//!
//! The paint reads the asset's params from the material's block: colour A
//! the water, colour B the foam; number 1 `fresh` (over 2), number 2 `lace`
//! (over 2), number 3 `reach` (over 200 m); the block's seed moves the
//! pattern.
//!
//! The front of the plot is +z (the plot's `size` square is centred on the
//! origin). Written fresh for Evani.Dev; nothing copied.

use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec as P, Part, ProcAsset, Values, geo, noise, surface::Surface};

/// Gothic Hand-Drawn uses the same water sheet and its own foam paint.
pub const GOTHIC: &str = "WK16";

pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[P] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::REALISM, GOTHIC]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            FnAsset { make: make_gothic, ..self.0 }.generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

/// Fresh foam (linear): a soft, neutral white, as wet foam under an
/// overcast sky is.
pub const FOAM: [f32; 3] = [0.47, 0.468, 0.474];
/// The plain dark water under it (linear, a dark grey-teal).
pub const WATER: [f32; 3] = [0.046, 0.055, 0.054];
/// The plot's width by default (m).
pub const SIZE: f32 = 60.0;
/// How far back from the front the foam reaches by default (m).
pub const REACH: f32 = 50.0;

pub const PARAMS: [P; 6] = [
    P::num("size", SIZE, 8.0, 200.0)
        .unit("m")
        .describe("Width of the square of water (m)"),
    P::num("reach", REACH, 6.0, 190.0)
        .unit("m")
        .describe("How far back from the front the foam reaches before it fades out (m)"),
    P::num("fresh", 1.0, 0.0, 2.0).describe(
        "Depth of the fresh, bubbly foam along the front (1: it breaks up about 3 m back; 0: none)",
    ),
    P::num("lace", 1.0, 0.0, 2.0).describe("Width of the foam's lace and streaks (0: none)"),
    P::color("color", FOAM).describe("Foam colour"),
    P::color("water", WATER).describe("Water colour"),
];

/// The foam paint: stone (6), its foam piece (variant 13), no extras or
/// conditions; colours and numbers are set from the params ([`paint`]).
const PAINT: Surface = Surface::hex(
    "060d0000000000ffffff80808000000000000000000000000000000000000000",
    0.12,
    0.0,
);

/// The sheet's material for these params: the water (A) and the foam (B),
/// how deep the fresh foam is, how wide the lace, how far it reaches.
pub fn paint(v: &Values, seed: u32) -> Surface {
    PAINT
        .set_colour(0, v.color("water"))
        .set_colour(1, v.color("color"))
        .number(0, 0.9)
        .number(1, v.f("fresh").max(0.0) / 2.0)
        .number(2, v.f("lace").max(0.0) / 2.0)
        .number(3, v.f("reach").max(0.0) / 200.0)
        .seed(seed ^ 0x5f0a)
        .scale(1.0)
}

/// The water's surface height (m): a low swell from the sea (crests along x)
/// and two shorter wave trains across it, a few centimetres in all, its
/// troughs over y = 0 (the asset's base: a host's ground plane there would
/// hide anything under it).
pub fn surface(x: f32, z: f32, seed: u32) -> f32 {
    let p = |k: u32| noise::hash2(k as i32, 7, seed) * std::f32::consts::TAU;
    0.11 + 0.04 * (0.55 * z + 0.08 * x + p(1)).sin()
        + 0.014 * (1.3 * z - 0.5 * x + p(2)).sin()
        + 0.006 * (1.1 * x + 1.6 * z + p(3)).sin()
}

/// The surface's normal at (x, z).
fn normal(x: f32, z: f32, seed: u32) -> [f32; 3] {
    let p = |k: u32| noise::hash2(k as i32, 7, seed) * std::f32::consts::TAU;
    let (a, b, c) = (
        (0.55 * z + 0.08 * x + p(1)).cos(),
        (1.3 * z - 0.5 * x + p(2)).cos(),
        (1.1 * x + 1.6 * z + p(3)).cos(),
    );
    let dx = 0.04 * 0.08 * a - 0.014 * 0.5 * b + 0.006 * 1.1 * c;
    let dz = 0.04 * 0.55 * a + 0.014 * 1.3 * b + 0.006 * 1.6 * c;
    let l = (dx * dx + 1.0 + dz * dz).sqrt();
    [-dx / l, 1.0 / l, -dz / l]
}

/// The sheet over the plot (rows closer together at the front, where the
/// swell is seen from close by) and its uv: metres across the plot, metres
/// back from its front edge.
fn sheet(half: f32, density: f32, seed: u32) -> (geo::Mesh, Vec<[f32; 2]>) {
    let k = density.max(0.05).sqrt();
    let nx = ((32.0 * k).round() as usize).max(8);
    let mut rows = vec![0.0f32];
    let mut d = 0.0f32;
    while d < half * 2.0 {
        d = (d + (0.16 + 0.028 * d) / k).min(half * 2.0);
        rows.push(d);
    }
    let mut b = geo::MeshBuilder::new();
    let mut uvs = Vec::with_capacity(rows.len() * (nx + 1));
    let row = nx + 1;
    for &d in &rows {
        for i in 0..row {
            let x = -half + 2.0 * half * i as f32 / nx as f32;
            let z = half - d;
            b.vertex([x, surface(x, z, seed), z], normal(x, z, seed));
            uvs.push([x, d]);
        }
    }
    let row = row as u32;
    for j in 0..rows.len() as u32 - 1 {
        for i in 0..nx as u32 {
            let a = j * row + i;
            // z falls with j, so (a, a+1, a+row+1) is counter-clockwise from
            // above: the sheet faces up.
            b.tri(a, a + 1, a + row + 1);
            b.tri(a, a + row + 1, a + row);
        }
    }
    (b.finish(), uvs)
}

/// The asset: the water's sheet in the foam paint.
pub fn make(v: &Values, seed: u32) -> Output {
    painted_sheet(v, seed, paint(v, seed))
}

fn make_gothic(v: &Values, seed: u32) -> Output {
    painted_sheet(v, seed, paint(v, seed).number(4, 1.0))
}

fn painted_sheet(v: &Values, seed: u32, paint: Surface) -> Output {
    let half = v.f("size").max(1.0) * 0.5;
    let (mesh, uvs) = sheet(half, v.density(), seed);
    Output::Parts(vec![Part::surfaced_uv(mesh, paint, uvs)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        Values::defaults(&PARAMS)
    }

    fn tris(o: &Output) -> usize {
        o.meshes().iter().map(|m| m.indices.len() / 3).sum()
    }

    /// Far inside the 100,000-triangle budget at High, lighter at Low, the
    /// same every run: one sheet, with a uv for every vertex.
    #[test]
    fn foam_builds_light_and_repeatable() {
        let high = make(&values().with_density(1.0), 3);
        let low = make(
            &values().with_density(evani_procedural::detail::Density::for_tier("low")),
            3,
        );
        let (h, l) = (tris(&high), tris(&low));
        println!("wave foam: {h} triangles at High, {l} at Low");
        let Output::Parts(parts) = &high else {
            panic!("parts")
        };
        assert_eq!(parts.len(), 1, "one sheet");
        assert_eq!(parts[0].uvs.len(), parts[0].mesh.vertices.len());
        assert!(high.is_valid());
        assert!(h < 100_000, "{h} triangles at High");
        assert!(l < h, "{l} at Low, {h} at High");
        assert_eq!(high, make(&values().with_density(1.0), 3));
    }

    /// The sheet is the water's surface, base over y = 0, and its uv is the
    /// plot's own metres: across, and back from the front edge.
    #[test]
    fn foam_lies_in_the_surface() {
        let Output::Parts(parts) = make(&values().with_density(0.5), 5) else {
            panic!("parts")
        };
        let p = &parts[0];
        for (v, uv) in p.mesh.vertices.iter().zip(&p.uvs) {
            assert!((v[1] - surface(v[0], v[2], 5)).abs() < 1e-5 && v[1] > 0.0, "{v:?}");
            assert!((uv[0] - v[0]).abs() < 1e-4 && (uv[1] - (SIZE * 0.5 - v[2])).abs() < 1e-4, "{v:?} {uv:?}");
            assert!(v[4] > 0.99, "the swell is low: {v:?}");
        }
    }

    /// The paint is the stone recipe's foam piece and carries the params:
    /// the water and foam colours, the fresh depth, the lace and the reach.
    #[test]
    fn foam_paint_carries_the_params() {
        let s = paint(&values(), 1);
        assert_eq!((s.block[0], s.block[1], s.block[2], s.block[3]), (6, 13, 0, 0));
        assert_eq!(s.scale, 1.0);
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01);
        assert!(near(s.colour(0), WATER) && near(s.colour(1), FOAM));
        assert!((s.number_of(1) - 0.5).abs() < 0.01 && (s.number_of(2) - 0.5).abs() < 0.01);
        assert!((s.number_of(3) - REACH / 200.0).abs() < 0.01);
        let mut v = values();
        v.set("fresh", evani_procedural::Value::F32(0.0));
        assert_eq!(paint(&v, 1).number_of(1), 0.0);
        assert_ne!(paint(&values(), 2).shader_seed(), s.shader_seed());
    }

    #[test]
    fn gothic_selects_ink_on_the_same_sheet() {
        let base = FnAsset {
            info: AssetInfo::cpu("water", "wave-foam", "Wave foam"),
            params: &PARAMS,
            make,
        };
        let styled = Styled(base);
        let v = values();
        let realism = styled.generate(&v, 3, evani_procedural::REALISM);
        assert_eq!(realism, base.generate(&v, 3, evani_procedural::REALISM));
        assert!(styled.styles().contains(&GOTHIC));
        let gothic = styled.generate(&v, 3, GOTHIC);
        assert_ne!(gothic, realism);
        assert_eq!(gothic.meshes(), realism.meshes());
        assert_eq!(gothic, styled.generate(&v, 3, GOTHIC));
    }
}
