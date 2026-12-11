//! Category 4, Grass, plants and ground vegetation: basic generators (batch A).
//! Short and long grass are evani-grass, wrapped as it is (crate::wrapped).
//! Blades, leaves and lumpy crowns scattered by seed. Inspired by
//! threejs-grass and three.js (MIT) PlaneGeometry blades bent along their
//! height; written fresh here.

use evani_procedural::Registry;

#[allow(unused_imports, dead_code)]
pub fn register(_r: &mut Registry) {
    use evani_procedural::{Output, ParamSpec as P, Part, Values, geo, noise, shapes as sh};
    const LEAF: [f32; 3] = [0.1, 0.24, 0.05];

    // Not started: found in a scene's picture (catalog/procedural/scene_elements.json). The smallest
    // honest starting shapes; their own Evani.commons columns design them.
    // Water lilies (`vegetation-water-lilies`): round pads with a notch cut to the centre, lying flat at the
    // water line (y = 0), and a star-shaped cup flower on every third pad.
    basic!(_r, "vegetation-water-lilies", "vegetation", "water-lilies", "Water lilies", "grass",
        [P::num("pads", 8.0, 2.0, 24.0).step(1.0).describe("Lily pads"), P::num("size", 0.3, 0.1, 0.6).unit("m").describe("Pad radius (m)"), P::num("spread", 1.5, 0.5, 4.0).unit("m").describe("Patch radius (m)"), P::color("color", [0.14, 0.32, 0.1]).describe("Pad colour"), P::color("flower", [0.95, 0.82, 0.86]).describe("Flower colour")],
        |v: &Values, s: u32| {
            use evani_procedural::build as b;
            let (n, size, r) = (v.f("pads").round().max(1.0) as u32, v.f("size"), v.f("spread"));
            let (mut pads, mut flowers) = (geo::Mesh::default(), geo::Mesh::default());
            for (i, p) in sh::scatter_disc(n, r, s).iter().enumerate() {
                let i = i as u32;
                let k = size * sh::range(s, i, 1, 0.7, 1.2);
                let yaw = sh::range(s, i, 2, 0.0, sh::PI * 2.0);
                let mut outline = vec![[0.0f32, 0.0f32]];
                outline.extend((0..=16).map(|j| {
                    let a = 0.3 + (sh::PI * 2.0 - 0.6) * j as f32 / 16.0;
                    [k * a.cos(), k * a.sin()]
                }));
                let mut pad = b::extrude(&outline, 0.012);
                sh::rotate(&mut pad, [1.0, 0.0, 0.0], -sh::PI * 0.5);
                geo::merge(&mut pads, &sh::place(&pad, 1.0, yaw, 0.0, [p[0], 0.008, p[1]]));
                if i.is_multiple_of(3) {
                    let mut cup = b::extrude(&b::star(8, k * 0.3, 0.45), k * 0.12);
                    sh::rotate(&mut cup, [1.0, 0.0, 0.0], -sh::PI * 0.5);
                    geo::merge(&mut flowers, &sh::place(&cup, 1.0, yaw, 0.0, [p[0], 0.014 + k * 0.06, p[1]]));
                }
            }
            Output::Parts(vec![Part::new(pads, v.color("color")), Part::new(flowers, v.color("flower"))])
        });

    // Creeping ground plants (`vegetation-creeping-ground-plants`): a low mat of three-leaflet clusters
    // (clover, trefoil) close to the ground, with a round white flower head on every seventh.
    basic!(_r, "vegetation-creeping-ground-plants", "vegetation", "creeping-ground-plants", "Creeping ground plants", "grass",
        [P::num("spread", 0.6, 0.2, 1.5).unit("m").describe("Mat radius (m)"), P::num("leaves", 40.0, 10.0, 120.0).step(1.0).describe("Leaf clusters"), P::color("color", [0.16, 0.34, 0.1]).describe("Leaf colour"), P::color("flower", [0.92, 0.9, 0.86]).describe("Flower colour")],
        |v: &Values, s: u32| {
            let (r, n) = (v.f("spread"), v.f("leaves").round().max(1.0) as u32);
            let (mut leaves, mut flowers) = (geo::Mesh::default(), geo::Mesh::default());
            let leaflet = sh::leaf(0.03, 0.026);
            for (i, p) in sh::scatter_disc(n, r, s).iter().enumerate() {
                let i = i as u32;
                let (h, yaw) = (sh::range(s, i, 1, 0.02, 0.07), sh::range(s, i, 2, 0.0, sh::PI * 2.0));
                for j in 0..3 {
                    geo::merge(&mut leaves, &sh::place(&leaflet, 1.0, yaw + j as f32 * 2.094, -0.15, [p[0], h, p[1]]));
                }
                if i.is_multiple_of(7) {
                    geo::merge(&mut flowers, &sh::blob([0.012, 0.012, 0.012], [p[0] + 0.01, h + 0.03, p[1]], 0.3, s.wrapping_add(i), 1));
                }
            }
            Output::Parts(vec![Part::new(leaves, v.color("color")), Part::new(flowers, v.color("flower"))])
        });

    // Gothic Hand-Drawn since Evani.commons column 192 (crate::wildflowers):
    // a square mound of dark soil with two angular rocks, out of it a tall
    // clump of grass, curling blades, pale lobed leaves, bud spikes and
    // crooked stems that hang glowing bell flowers.
    basic!(_r, "vegetation-wildflowers", "vegetation", "wildflowers", "Wildflowers", "grass",
        [P::num("spread", crate::wildflowers::SPREAD, 0.15, 3.0).unit("m").describe("The mound's half size (m)"),
         P::num("growth", crate::wildflowers::GROWTH, 0.2, 2.0).describe("The plants' size (1: as drawn)"),
         P::color("color", crate::wildflowers::LIGHT).describe("The bells' light"),
         P::color("leaf", crate::wildflowers::LEAF).describe("The pale leaves' colour"),
         P::color("stone", crate::wildflowers::STONE).describe("Rock colour"),
         P::color("soil", crate::wildflowers::SOIL).describe("Soil colour")],
        crate::wildflowers::make);

    // Gothic Hand-Drawn since Evani.commons column 172 (crate::flower_beds): a
    // ring of rough-hewn stones round a mound of soil, with glowing bell
    // flowers on crooked stems, strap leaves, leafy stems, spikes of buds,
    // grass, a boulder and ivy spilling over the stones.
    basic!(_r, "vegetation-flower-beds", "vegetation", "flower-beds", "Flower beds", "grass",
        [P::num("length", crate::flower_beds::LENGTH, 0.5, 20.0).unit("m").describe("Bed length over its stones (m)"),
         P::num("width", crate::flower_beds::WIDTH, 0.3, 6.0).unit("m").describe("Bed width over its stones (m)"),
         P::num("wall", crate::flower_beds::WALL, 0.05, 0.6).unit("m").describe("The stones' height (m)"),
         P::num("growth", crate::flower_beds::GROWTH, 0.2, 2.0).describe("The plants' size (1: as drawn)"),
         P::num("ivy", crate::flower_beds::IVY, 0.0, 2.0).describe("How much ivy creeps over the bed (1: as drawn)"),
         P::color("color", crate::flower_beds::LIGHT).describe("The bells' light"),
         P::color("leaf", crate::flower_beds::LEAF).describe("The pale leaves' colour"),
         P::color("stone", crate::flower_beds::STONE).describe("Stone colour"),
         P::color("soil", crate::flower_beds::SOIL).describe("Soil colour")],
        crate::flower_beds::make);

    basic!(_r, "vegetation-weeds", "vegetation", "weeds", "Weeds", "grass",
        [P::num("count", 6.0, 1.0, 40.0).step(1.0).describe("Weeds"), P::num("size", 0.25, 0.05, 1.0).unit("m").describe("Leaf length (m)"), P::color("color", [0.16, 0.3, 0.07]).describe("Leaf colour")],
        |v: &Values, s: u32| {
            let mut m = geo::Mesh::default();
            let k = v.f("size");
            for (i, p) in sh::scatter_disc(v.f("count") as u32, k * 3.0, s).into_iter().enumerate() {
                // A rosette of leaves lifted at their tips, and a seed stalk.
                for j in 0..7u32 {
                    let mut lf = sh::leaf(k * sh::range(s, i as u32 * 9 + j, 1, 0.7, 1.1), k * 0.35);
                    sh::rotate(&mut lf, [0.0, 0.0, 1.0], 0.35);
                    geo::merge(&mut m, &sh::place(&lf, 1.0, j as f32 / 7.0 * sh::TAU + sh::rnd(s, i as u32, 2), 0.0, [p[0], 0.01, p[1]]));
                }
                geo::merge(&mut m, &sh::place(&sh::blade(0.01, k * 1.6, [0.03, 0.02], 3), 1.0, 0.0, 0.0, [p[0], 0.0, p[1]]));
            }
            Output::Mesh(m)
        });

    #[cfg(feature = "vegetation-ferns")]
    {
        const PARAMS: &[P] = &[
            P::num("size", 0.8, 0.1, 3.0).unit("m").describe("Frond length (m)"),
            P::num("fronds", 10.0, 3.0, 30.0).step(1.0).describe("Fronds"),
            P::color("color", [0.1, 0.27, 0.05]).describe("Frond colour"),
        ];
        let make = |v: &Values, s: u32| {
            let (l, n) = (v.f("size"), v.f("fronds") as u32);
            let mut m = geo::Mesh::default();
            for i in 0..n {
                // A frond arching out and down, with leaflets along it.
                let yaw = i as f32 / n as f32 * sh::TAU + sh::rnd(s, i, 1) * 0.4;
                let pts: Vec<[f32; 3]> = (0..=8).map(|j| {
                    let t = j as f32 / 8.0;
                    [t * l * 0.85, l * (0.55 * t - 0.5 * t * t), 0.0]
                }).collect();
                let mut fr = sh::tube(&pts, |t| 0.008 * (1.0 - t) + 0.002, 4);
                for (j, p) in pts.iter().enumerate().skip(1) {
                    let t = j as f32 / 8.0;
                    for side in [-1.0f32, 1.0] {
                        let mut lf = sh::leaf(l * 0.22 * (1.0 - t * 0.7), l * 0.06);
                        sh::rotate(&mut lf, [0.0, 1.0, 0.0], side * 1.3);
                        geo::merge(&mut fr, &sh::place(&lf, 1.0, 0.0, 0.0, *p));
                    }
                }
                geo::merge(&mut m, &sh::place(&fr, 1.0, yaw, 0.0, [0.0, 0.02, 0.0]));
            }
            Output::Mesh(m)
        };
        _r.add(Box::new(crate::ferns_gothic::Styled(evani_procedural::FnAsset {
            info: evani_procedural::AssetInfo::cpu("vegetation", "ferns", "Ferns").material("grass"),
            params: PARAMS,
            make,
        })));
    }

    // Gothic Hand-Drawn since Evani.commons column 193 (crate::bushes): a
    // patch of undergrowth, a thorny bramble arching over broad ribbed
    // leaves, strap grass, glowing bluebells and sprigs on low ground.
    basic!(_r, "vegetation-bushes", "vegetation", "bushes", "Bushes", "grass",
        [P::num("height", crate::bushes::HEIGHT, 0.3, 6.0).unit("m").describe("The bramble's height to its highest leaf (m)"),
         P::num("leaves", crate::bushes::LEAVES, 0.2, 1.5).describe("How leafy it is (1: as its reference)"),
         P::num("bells", crate::bushes::BELLS, 0.0, 8.0).step(1.0).describe("Bluebells among the plants"),
         P::color("color", crate::bushes::COLOR).describe("Leaf colour"),
         P::color("stem", crate::bushes::STEM).describe("Cane colour"),
         P::color("light", crate::bushes::LIGHT).describe("The bluebells' light")],
        crate::bushes::make);

    // Photoreal since Evani.commons column 101 (shrubs.rs): a shrub group on
    // its mound, with the long grass, herbs, flowers and stones under it.
    #[cfg(feature = "vegetation-shrubs")]
    {
        const PARAMS: &[evani_procedural::ParamSpec] = &[P::num("height", 1.6, 0.3, 6.0).unit("m").describe("Shrub height (m)"), P::num("stems", 5.0, 1.0, 16.0).step(1.0).describe("Woody stems"), P::num("spread", crate::shrubs::SPREAD, 0.3, 6.0).unit("m").describe("Patch half width (m)"), P::num("undergrowth", 1.0, 0.0, 1.0).describe("Grass, herbs, flowers and stones under the shrubs (0: the shrubs alone)"), P::color("color", crate::shrubs::LEAF).describe("Leaf colour"), P::color("wood", crate::shrubs::WOOD).describe("Stem colour")];
        _r.add(Box::new(crate::shrubs_gothic::Styled(evani_procedural::FnAsset {
            info: evani_procedural::AssetInfo::cpu("vegetation", "shrubs", "Shrubs").material("grass"),
            params: PARAMS,
            make: crate::shrubs::make,
        })));
    }

    basic!(_r, "vegetation-reeds", "vegetation", "reeds", "Reeds", "grass",
        [P::num("height", 1.8, 0.3, 4.0).unit("m").describe("Reed height (m)"), P::num("density", 70.0, 5.0, 400.0).step(1.0).describe("Reeds"), P::color("color", [0.22, 0.3, 0.1]).describe("Reed colour"), P::color("heads", [0.25, 0.14, 0.06]).describe("Seed head colour")],
        |v: &Values, s: u32| {
            let h = v.f("height");
            let (mut reeds, mut heads) = (geo::Mesh::default(), geo::Mesh::default());
            for (i, p) in sh::scatter_disc(v.f("density") as u32, h * 0.35, s).into_iter().enumerate() {
                let i = i as u32;
                let t = h * sh::range(s, i, 1, 0.6, 1.1);
                let bend = [sh::range(s, i, 2, -0.12, 0.12), sh::range(s, i, 3, -0.12, 0.12)];
                geo::merge(&mut reeds, &sh::place(&sh::blade(0.03, t, bend, 4), 1.0, sh::rnd(s, i, 4) * sh::TAU, 0.0, [p[0], 0.0, p[1]]));
                if i.is_multiple_of(3) {
                    geo::merge(&mut heads, &sh::blob([0.022, 0.09, 0.022], [p[0] + bend[0], t * 0.9, p[1] + bend[1]], 0.1, s, 1));
                }
            }
            Output::Parts(vec![Part::new(reeds, v.color("color")), Part::new(heads, v.color("heads"))])
        });

    // Photoreal since Evani.commons column 111 (moss.rs): moss cushions on a
    // thin slab of soil, with the small plants that grow through them.
    // Gothic Hand-Drawn (WK16) since Evani.commons column 210: the same
    // asset's second native style, crate::moss_gothic (a raised patch of
    // dark earth with a slab rim, frosted moss cushions, strap grass, bells,
    // fiddleheads and pale leaves, drawn in ink and wash); Cinematic Realism
    // and every other style's fallback stay the photoreal moss.
    #[cfg(feature = "vegetation-moss-patches")]
    {
        const PARAMS: &[evani_procedural::ParamSpec] = &[P::num("spread", crate::moss::SPREAD, 0.1, 8.0).unit("m").describe("Patch half width (m)"), P::num("patches", 12.0, 1.0, 40.0).step(1.0).describe("Moss cushions"), P::num("plants", 1.0, 0.0, 1.0).describe("Grass, strawberry, sprigs, dead leaves and stones in the moss (0: the moss alone)"), P::color("color", crate::moss::MOSS).describe("Moss colour")];
        _r.add(Box::new(crate::moss_gothic::Styled(evani_procedural::FnAsset {
            info: evani_procedural::AssetInfo::cpu("vegetation", "moss-patches", "Moss patches").material("grass"),
            params: PARAMS,
            make: crate::moss::make,
        })));
    }

    // Gothic Hand-Drawn since Evani.commons column 173 (crate::vines): an old
    // ivy, two rope-like stems twined up out of a mound of leaves and bent
    // over into an arching limb with hanging runners, bluebells under it.
    basic!(_r, "vegetation-vines", "vegetation", "vines", "Vines", "grass",
        [P::num("height", crate::vines::HEIGHT, 0.5, 8.0).unit("m").describe("Height to its highest leaf (m)"),
         P::num("leaves", crate::vines::LEAVES, 0.2, 1.5).describe("How leafy it is (1: as its reference)"),
         P::num("bells", crate::vines::BELLS, 0.0, 6.0).step(1.0).describe("Bluebells in the mound"),
         P::color("color", crate::vines::COLOR).describe("Leaf colour"),
         P::color("stem", crate::vines::STEM).describe("Stem colour"),
         P::color("light", crate::vines::LIGHT).describe("The bluebells' light")],
        crate::vines::make);

    basic!(_r, "vegetation-ground-cover-plants", "vegetation", "ground-cover-plants", "Ground cover plants", "grass",
        [P::num("spread", 1.5, 0.2, 10.0).unit("m").describe("Patch radius (m)"), P::num("plants", 30.0, 2.0, 200.0).step(1.0).describe("Plants"), P::color("color", [0.11, 0.28, 0.07]).describe("Leaf colour")],
        |v: &Values, s: u32| {
            let mut m = geo::Mesh::default();
            for (i, p) in sh::scatter_disc(v.f("plants") as u32, v.f("spread"), s).into_iter().enumerate() {
                let i = i as u32;
                let k = sh::range(s, i, 1, 0.06, 0.12);
                for j in 0..5u32 {
                    let mut lf = sh::leaf(k, k * 0.6);
                    sh::rotate(&mut lf, [0.0, 0.0, 1.0], 0.25);
                    geo::merge(&mut m, &sh::place(&lf, 1.0, j as f32 * 1.256 + sh::rnd(s, i, 2) * 3.0, 0.0, [p[0], 0.01, p[1]]));
                }
            }
            Output::Mesh(m)
        });
}
