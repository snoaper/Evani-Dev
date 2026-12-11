//! Alpine meadow (`planned:alpine-meadow`, the block tree's mix: short grass,
//! low shrubs and moss in one mountain meadow): a mix has no generator of its
//! own, so it is laid as an assembly of its three finished parts
//! (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an assembly"), here in the
//! photoreal style (Cinematic Realism `WK24`, Evani.commons column 155). Each
//! part keeps its own recipe; this file says only how they are laid.
//!
//! * The ground is a thin square slab cut out of a mountain meadow: its top
//!   rises and falls in low swells and sinks into shallow hollows a stride
//!   across; its four cut sides show a few centimetres of dry soil with small
//!   stones set in it.
//! * The moss is the link's layer: it grows where the link's own mask holds
//!   on this ground (low, in the hollows: the height share and the curvature
//!   the composer reads, the curvature taken at the hollows' own size). There
//!   the ground wears the moss patch's own carpet paint, and the library's
//!   moss patches ([`crate::moss`], unchanged, `plants` 0: the moss alone)
//!   are laid over it, one group of cushions per hollow, draped on the
//!   ground and cut off at the slab's edge.
//! * The shrubs are the library's shrubs ([`crate::shrubs`], unchanged,
//!   `undergrowth` 0: the shrub alone), one bush per copy at a low alpine
//!   height, each at the link's scale range and only where the ground is
//!   within the link's slope band, in a deep green with red-brown stems (its
//!   `color` and `wood` params). The moss is a mountain moss's bright
//!   yellow-green (its `color` param).
//! * The grass is the library's short grass in its photoreal recipe, the
//!   pasture ([`crate::wrapped::short_grass_recipe`]), drawn by evani-grass
//!   on the slab's own top ([`photoreal::grass_ground`]) at the low end of
//!   its link's scale range: everywhere but under a stone or a moss cushion,
//!   and thinner where the moss is thick.
//! * What the parts bring with them is laid with them, as the reference
//!   shows it: the shrub group's grey stones half sunk in the ground, and
//!   its daisies and buttercups in small clumps of one kind, with a few
//!   clumps of blue-violet bellflowers in the same petal's paint.
//!
//! The large things are laid first and the grass last, so the grass keeps out
//! of what is already there. [`photoreal::lay`] is the mesh (what `commons
//! stats` counts for `mix-alpine-meadow` with no style named, as for every
//! photoreal item); the proc-field kit's `ameadow` scene draws it on the grey
//! studio set and hands [`photoreal::grass_ground`] to evani-grass.

use evani_procedural::Part;

/// The mix's Evani.commons item key.
pub const KEY: &str = "mix-alpine-meadow";
/// Its block id in the tree (catalog/procedural/blocks.json).
pub const MIX: &str = "planned:alpine-meadow";
/// The scattered part an engine module draws: the sward.
pub const GRASS: &str = "vegetation-short-grass";
/// The scattered part: the low shrubs.
pub const SHRUBS: &str = "vegetation-shrubs";
/// The layered part: the moss in the hollows.
pub const MOSS: &str = "vegetation-moss-patches";
/// The art style this build lays the mix in (photoreal: Cinematic Realism).
pub const PHOTOREAL: &str = evani_procedural::style::REALISM;

pub mod gothic;

/// The mix's parts as laid in art style `style` (`None`: photoreal, the
/// style an item is counted in when none is named): the mesh `commons stats`
/// counts. An error names a style the build has no laying for.
pub fn parts(style: Option<&str>) -> Result<Vec<Part>, String> {
    match style {
        None => Ok(photoreal::lay(photoreal::Lay::default())),
        Some(s) if s == PHOTOREAL => Ok(photoreal::lay(photoreal::Lay::default())),
        Some(gothic::STYLE) => Ok(gothic::laid(photoreal::Lay::default()).parts),
        Some(s) => Err(format!("{KEY}: no laying for style {s}")),
    }
}

/// The alpine meadow in the photoreal style.
pub mod photoreal {
    use evani_procedural::compose::{Kind, Mask, Term};
    use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize, smooth_normals};
    use evani_procedural::noise::{self, smoothstep};
    use evani_procedural::shapes as sh;
    use evani_procedural::surface::{Surface, presets as sp};
    use evani_procedural::{Output, Part, Registry, Value, Values};

    type V3 = [f32; 3];
    const UP: V3 = [0.0, 1.0, 0.0];

    /// The patch's side (m) by default.
    pub const SIDE: f32 = 2.6;
    /// Grid cells along each side of the slab's top: 3.4 cm each at the
    /// default side.
    pub const CELLS: usize = 76;
    /// Rows down each cut side.
    pub const ROWS: usize = 3;
    /// The meadow's own noise seed.
    pub const SEED: u32 = 0x616c_7069;
    /// Where the grass is set where none grows (m below the floor): under
    /// the slab and the floor, never seen, and the grass module's flat
    /// carpet (drawn at a patch's lowest point) with it.
    pub const BURY: f32 = -1.0;
    /// How far under the ground's top the blades' feet stand (m).
    pub const ROOT: f32 = 0.004;
    /// The samples along a side of the map of what stands on the ground
    /// (evani-grass's largest height grid).
    pub const GRID: usize = 129;
    /// A low alpine shrub's height (m) at the link's scale 1: the shrubs'
    /// own `height` param, near its low end.
    pub const SHRUB_HEIGHT: f32 = 0.42;
    /// The shrubs' woody stems (their `stems` param): a bushy dwarf shrub.
    pub const SHRUB_STEMS: f32 = 8.0;
    /// The shrubs' leaf colour (their `color` param, linear): a deep,
    /// leathery green.
    pub const SHRUB_LEAF: V3 = [0.06, 0.1, 0.022];
    /// The shrubs' stem colour (their `wood` param, linear): red-brown
    /// young wood.
    pub const SHRUB_WOOD: V3 = [0.115, 0.045, 0.032];
    /// The mesh density each shrub and each moss group is made at (the
    /// generators' tier density): a meadow holds several of each.
    pub const SHRUB_DENSITY: f32 = 0.8;
    pub const MOSS_DENSITY: f32 = 0.25;
    /// How far a moss group is let into the ground it is draped on (m).
    pub const MOSS_SINK: f32 = 0.014;
    /// The ring the ground's curvature is read on (m): the hollows' own size.
    pub const RING: f32 = 0.22;
    /// The moss's colour (its `color` param, linear): a mountain moss in
    /// the open, a bright yellow-green.
    pub const MOSS_COLOUR: V3 = [0.22, 0.21, 0.024];
    /// The stones' paint tint (linear): a pale, lichen-warmed grey.
    pub const STONE: V3 = [0.36, 0.335, 0.24];

    /// How the parts are laid.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Lay {
        /// The patch's side (m).
        pub side: f32,
        /// How high the slab's top stands over the floor before its relief
        /// (m): its cut sides.
        pub depth: f32,
        /// The low swells of the whole patch (m, up and down).
        pub swell: f32,
        /// How deep the hollows lie (m).
        pub hollow: f32,
        /// How many shrubs grow on it (the layout's first ones).
        pub shrubs: f32,
        /// How many hollows carry a group of moss cushions.
        pub moss: f32,
        /// How many stones lie in it.
        pub stones: f32,
        /// How many flowers bloom in it (1: the layout's clumps in full).
        pub flowers: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { side: SIDE, depth: 0.11, swell: 0.03, hollow: 0.07, shrubs: 4.0, moss: 7.0, stones: 5.0, flowers: 1.0 }
        }
    }

    /// The layout, read off the reference (shares of the half side: x right,
    /// z towards the viewer). The hollows (x, z, radius), deepest first.
    const HOLLOWS: [[f32; 3]; 9] = [
        [-0.74, 0.72, 0.47],
        [-0.36, 0.88, 0.39],
        [0.63, 0.88, 0.39],
        [0.86, -0.02, 0.33],
        [-0.84, -0.8, 0.31],
        [0.28, -0.38, 0.26],
        [-0.92, 0.42, 0.26],
        [0.2, 0.92, 0.29],
        [0.86, -0.74, 0.26],
    ];
    /// The shrubs (x, z, where in the link's scale range 0..1), largest
    /// first.
    const BUSHES: [[f32; 3]; 5] = [[0.62, 0.5, 1.0], [-0.76, -0.08, 0.8], [-0.62, -0.7, 0.5], [0.45, -0.62, 0.3], [-0.6, 0.36, 0.0]];
    /// The stones (x, z, length m).
    const STONES: [[f32; 3]; 5] = [[0.05, 0.8, 0.34], [-0.41, 0.2, 0.26], [-0.84, -0.6, 0.26], [0.82, -0.41, 0.24], [0.3, -0.52, 0.2]];
    /// The flower clumps (x, z, flowers at most): bellflowers, daisies,
    /// buttercups.
    const BELLS: [[f32; 3]; 3] = [[0.55, -0.76, 6.0], [0.17, -0.3, 5.0], [-0.28, 0.45, 6.0]];
    const DAISIES: [[f32; 3]; 8] = [[-0.88, 0.82, 3.0], [-0.58, 0.78, 2.0], [-0.5, 0.69, 2.0], [0.45, 0.08, 3.0], [0.24, 0.52, 2.0], [-0.11, 0.85, 2.0], [0.9, 0.81, 2.0], [0.54, -0.41, 2.0]];
    const BUTTERCUPS: [[f32; 3]; 16] = [
        [-0.54, -0.32, 3.0],
        [-0.23, -0.88, 2.0],
        [0.22, -0.9, 2.0],
        [0.66, -0.9, 3.0],
        [-0.13, 0.02, 2.0],
        [-0.18, 0.1, 2.0],
        [0.02, 0.15, 3.0],
        [-0.86, 0.22, 2.0],
        [-0.93, 0.3, 2.0],
        [0.79, -0.06, 2.0],
        [0.9, 0.01, 2.0],
        [-0.14, 0.93, 2.0],
        [0.54, 0.83, 3.0],
        [-0.22, 0.88, 1.0],
        [-0.08, -0.71, 2.0],
        [0.87, -0.93, 2.0],
    ];

    fn add(a: V3, b: V3) -> V3 {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }

    fn sub(a: V3, b: V3) -> V3 {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn mul(a: V3, k: f32) -> V3 {
        [a[0] * k, a[1] * k, a[2] * k]
    }

    fn mul3(a: V3, b: V3) -> V3 {
        [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
    }

    fn dot(a: V3, b: V3) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn cross(a: V3, b: V3) -> V3 {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }

    /// What the tree's links say (`blocks.json`
    /// `needs["planned:alpine-meadow"]`): each scattered part's scale range
    /// and the steepest slope (degrees) it is laid on, and the moss layer's
    /// mask, blend and falloff.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Links {
        pub grass: [f32; 2],
        pub grass_slope: f32,
        pub shrubs: [f32; 2],
        pub shrub_slope: f32,
        pub moss: Vec<Term>,
        pub blend: f32,
        pub falloff: f32,
    }

    /// The mix's links, from the tree.
    pub fn links() -> Links {
        let mut l = Links { grass: [0.8, 1.2], grass_slope: 40.0, shrubs: [0.7, 1.3], shrub_slope: 40.0, moss: Vec::new(), blend: 0.8, falloff: 0.2 };
        for e in crate::blocks_table::GRAPH.edges(super::MIX) {
            match &e.kind {
                Kind::Scatter(s) if e.block == super::GRASS => {
                    l.grass = s.scale;
                    l.grass_slope = s.slope[1];
                }
                Kind::Scatter(s) if e.block == super::SHRUBS => {
                    l.shrubs = s.scale;
                    l.shrub_slope = s.slope[1];
                }
                Kind::Layer(y) if e.block == super::MOSS => {
                    l.moss = y.mask.to_vec();
                    l.blend = y.blend;
                    l.falloff = y.falloff;
                }
                _ => {}
            }
        }
        l
    }

    /// The patch's half side (m).
    pub fn half(lay: &Lay) -> f32 {
        lay.side.max(0.5) * 0.5
    }

    /// How far into a hollow plan point (x, z) lies (0 outside, 1 at its
    /// middle), the hollows' edges wandering a little.
    fn hollow(x: f32, z: f32, lay: &Lay) -> f32 {
        let h = half(lay);
        let (wx, wz) = noise::warp(x, z, evani_procedural::seed::shifted(SEED) ^ 0x21, 1.6, 0.1);
        HOLLOWS.iter().fold(0.0_f32, |d, c| {
            let r = c[2] * h;
            let q = ((wx - c[0] * h).powi(2) + (wz - c[1] * h).powi(2)) / (r * r);
            d.max((1.0 - q).max(0.0).powi(2))
        })
    }

    /// The ground's top at plan point (x, z) (m over the floor).
    pub fn top(x: f32, z: f32, lay: &Lay) -> f32 {
        let swell = lay.swell * noise::fbm(x * 0.55 + 1.3, z * 0.55 - 0.7, evani_procedural::seed::shifted(SEED), 3, 2.0, 0.5);
        let lumps = 0.3 * lay.swell * noise::fbm(x * 2.3 - 0.4, z * 2.3 + 2.2, evani_procedural::seed::shifted(SEED) ^ 0x13, 2, 2.0, 0.5);
        let crumbs = 0.004 * noise::fbm(x * 11.0, z * 11.0, evani_procedural::seed::shifted(SEED) ^ 7, 2, 2.0, 0.5);
        (lay.depth + lay.swell + swell + lumps - lay.hollow * hollow(x, z, lay) + crumbs).max(0.012)
    }

    /// The ground's normal at plan point (x, z).
    pub fn normal(x: f32, z: f32, lay: &Lay) -> V3 {
        let e = 0.05;
        let gx = (top(x + e, z, lay) - top(x - e, z, lay)) / (2.0 * e);
        let gz = (top(x, z + e, lay) - top(x, z - e, lay)) / (2.0 * e);
        normalize([-gx, 1.0, -gz])
    }

    /// One term's weight at a value, as the composer weighs it: 1 inside, 0
    /// outside, a soft edge `falloff` of the term's range wide.
    fn term(t: &Term, v: f32, falloff: f32) -> f32 {
        let (lo, hi) = t.by.range();
        let w = (hi - lo) * falloff.clamp(0.0, 1.0) * 0.5;
        let above = |m: f32| {
            if w > 0.0 {
                smoothstep(m - w, m + w, v)
            } else if v >= m {
                1.0
            } else {
                0.0
            }
        };
        t.min.map_or(1.0, above) * t.max.map_or(1.0, |m| 1.0 - above(m))
    }

    /// The patch's ground with what the links' masks read on it.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Ground {
        pub lay: Lay,
        pub links: Links,
        lo: f32,
        span: f32,
    }

    impl Ground {
        pub fn new(lay: Lay) -> Self {
            let h = half(&lay);
            const N: usize = 40;
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for j in 0..=N {
                for i in 0..=N {
                    let y = top(-h + 2.0 * h * i as f32 / N as f32, -h + 2.0 * h * j as f32 / N as f32, &lay);
                    lo = lo.min(y);
                    hi = hi.max(y);
                }
            }
            Self { lay, links: links(), lo, span: (hi - lo).max(1e-4) }
        }

        /// The ground's top (m over the floor).
        pub fn top(&self, x: f32, z: f32) -> f32 {
            top(x, z, &self.lay)
        }

        /// The ground's height as a share of the patch's own height span.
        pub fn height(&self, x: f32, z: f32) -> f32 {
            ((self.top(x, z) - self.lo) / self.span).clamp(0.0, 1.0)
        }

        /// The ground's slope (degrees).
        pub fn slope(&self, x: f32, z: f32) -> f32 {
            normal(x, z, &self.lay)[1].clamp(-1.0, 1.0).acos().to_degrees()
        }

        /// The ground's curvature as the composer reads it (-1..1, below 0
        /// concave), taken on a ring [`RING`] round the point: the mean sine
        /// of the angle the ring makes above the tangent plane.
        pub fn curvature(&self, x: f32, z: f32) -> f32 {
            let y = self.top(x, z);
            let n = normal(x, z, &self.lay);
            let mut c = 0.0;
            for k in 0..8 {
                let a = k as f32 * sh::TAU / 8.0;
                let d = [RING * a.cos(), 0.0, RING * a.sin()];
                let d = [d[0], self.top(x + d[0], z + d[2]) - y, d[2]];
                c += dot(n, d) / dot(d, d).sqrt().max(1e-6);
            }
            (-4.0 * c / 8.0).clamp(-1.0, 1.0)
        }

        /// The moss layer's weight at plan point (x, z) (0..1): the link's
        /// own mask terms on this ground.
        pub fn moss(&self, x: f32, z: f32) -> f32 {
            let f = self.links.falloff;
            self.links
                .moss
                .iter()
                .map(|t| {
                    let v = match t.by {
                        Mask::Slope => self.slope(x, z),
                        Mask::Height => self.height(x, z),
                        Mask::Curvature => self.curvature(x, z),
                        Mask::Noise => noise::value2(x * t.scale, z * t.scale, evani_procedural::seed::shifted(SEED) ^ 0x6d),
                    };
                    term(t, v, f)
                })
                .product()
        }
    }

    /// A mesh with a uv per vertex.
    #[derive(Debug, Default)]
    struct Leafy {
        m: Mesh,
        uv: Vec<[f32; 2]>,
    }

    impl Leafy {
        fn part(self, s: Surface) -> Option<Part> {
            (!self.m.indices.is_empty()).then(|| Part::surfaced_uv(self.m, s, self.uv))
        }
    }

    /// The outline of a petal: (along 0..1, across -0.5..0.5 of its width),
    /// ovate, and its four triangles. (After shrubs.rs.)
    const OUTLINE: [[f32; 2]; 6] = [[0.0, 0.0], [0.3, -0.5], [0.3, 0.5], [0.7, -0.36], [0.7, 0.36], [1.0, 0.0]];
    const PETAL_TRIS: [[u32; 3]; 4] = [[0, 2, 1], [1, 2, 4], [1, 4, 3], [3, 4, 5]];

    /// One petal from `base` along `d`, its upper face towards `f`: `len`
    /// long, `w` wide, drawn from both sides, its light normals half way to
    /// straight up so a flower reads as one bright spot. `cell` slides its
    /// uvs so each takes its own shade of the paint.
    fn petal(l: &mut Leafy, base: V3, d: V3, f: V3, len: f32, w: f32, cell: f32) {
        let d = normalize(d);
        let f = sub(f, mul(d, dot(f, d)));
        let f = if dot(f, f) < 1e-8 { normalize(cross(d, [1.0, 0.0, 0.0])) } else { normalize(f) };
        let side = normalize(cross(d, f));
        for sgn in [1.0_f32, -1.0] {
            let n = normalize(add(mul(f, 0.5 * sgn), mul(UP, 0.5)));
            let b0 = l.m.vertices.len() as u32;
            for p in OUTLINE {
                let q = add(add(base, mul(d, p[0] * len)), mul(side, p[1] * w));
                l.m.vertices.push([q[0], q[1], q[2], n[0], n[1], n[2]]);
                l.uv.push([p[1] + 0.5, 1.0 - p[0] + cell]);
            }
            for t in PETAL_TRIS {
                // Counter-clockwise seen from the side it faces.
                if sgn > 0.0 {
                    l.m.indices.extend_from_slice(&[b0 + t[0], b0 + t[1], b0 + t[2]]);
                } else {
                    l.m.indices.extend_from_slice(&[b0 + t[0], b0 + t[2], b0 + t[1]]);
                }
            }
        }
    }

    /// A mesh with no uvs of its own, every vertex at the paint's midrib.
    fn plain(l: &mut Leafy, m: &Mesh, cell: f32) {
        let base = l.m.vertices.len() as u32;
        l.m.vertices.extend_from_slice(&m.vertices);
        l.m.indices.extend(m.indices.iter().map(|i| i + base));
        l.uv.extend(std::iter::repeat_n([0.5, 0.5 + cell], m.vertices.len()));
    }

    /// The petals' and stalks' paint: the parts' own leaf paint (the
    /// catalogue's oak leaf as single blades, back-lit) in colour `c`.
    /// (After shrubs.rs.)
    fn foliage(c: V3, veins: f32, gloss: f32, s: u32) -> Surface {
        sp::LEAF_OAK
            .set_colour(0, c)
            .set_colour(1, mul3(c, [1.3, 1.22, 0.85]))
            .set_colour(2, mul3(c, [1.7, 1.6, 0.7]))
            .variant(0)
            .extras(0b0011)
            .number(0, 0.7)
            .number(1, 0.72)
            .number(2, veins)
            .number(3, gloss)
            .number(4, 0.0)
            .number(5, 0.045)
            .number(6, 0.0)
            .number(7, 0.35)
            .number(8, 0.0)
            .seed(s)
            .scale(1.0)
    }

    /// The flowers' kinds.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Bloom {
        Daisy,
        Buttercup,
        Bell,
    }

    /// The flowers laid: stalks, white, yellow and violet petals.
    #[derive(Debug, Default)]
    struct Flowers {
        stalks: Leafy,
        white: Leafy,
        yellow: Leafy,
        violet: Leafy,
        count: u32,
    }

    /// One flower on its stalk, `h` tall, its foot at `foot`. (After the
    /// shrub group's daisy and buttercup, shrubs.rs.)
    fn flower(fl: &mut Flowers, foot: V3, h: f32, kind: Bloom, s: u32) {
        let a = sh::rnd(s, 0, 1) * sh::TAU;
        let lean = [a.cos() * 0.14, 0.0, a.sin() * 0.14];
        let path: Vec<V3> = (0..=3)
            .map(|k| {
                let t = k as f32 / 3.0;
                add(foot, add(mul(UP, t * h), mul(lean, t * t * h)))
            })
            .collect();
        let cell = sh::rnd(s, 0, 2) * 0.6;
        plain(&mut fl.stalks, &sh::tube(&path, |_| 0.0022, 3), cell);
        let top = path.last().copied().unwrap_or(foot);
        // Petals round the eye: a daisy's flat white rays, a buttercup's five
        // cupped petals, a bellflower's five pointing up and out.
        let (n, pl, pw, cup): (u32, f32, f32, f32) = match kind {
            Bloom::Daisy => (9, 0.024, 0.009, 0.12),
            Bloom::Buttercup => (5, 0.015, 0.013, 0.5),
            Bloom::Bell => (5, 0.026, 0.014, 0.95),
        };
        for k in 0..n {
            let az = k as f32 / n as f32 * sh::TAU + sh::rnd(s, k, 3) * 0.2;
            let out = [az.cos(), 0.0, az.sin()];
            let d = normalize(add(mul(out, cup.cos()), mul(UP, cup.sin() + sh::range(s, k, 4, -0.1, 0.1))));
            let f = sub(UP, mul(d, dot(UP, d)));
            let l = match kind {
                Bloom::Daisy => &mut fl.white,
                Bloom::Buttercup => &mut fl.yellow,
                Bloom::Bell => &mut fl.violet,
            };
            petal(l, add(top, mul(out, 0.003)), d, f, pl * sh::range(s, k, 5, 0.85, 1.1), pw, sh::rnd(s, k, 6) * 0.6);
        }
        // The eye: a small yellow button.
        let r = if kind == Bloom::Daisy { 0.006 } else { 0.0035 };
        let mut eye = sh::icosphere(0);
        for v in &mut eye.vertices {
            *v = [top[0] + v[0] * r, top[1] + 0.002 + v[1] * r * 0.55, top[2] + v[2] * r, v[3], v[4], v[5]];
        }
        plain(&mut fl.yellow, &eye, 0.3);
        fl.count += 1;
    }

    /// A part's triangles outside the square `hx` each way cut away (by
    /// their middles), its unused vertices and their uvs with them.
    fn clip(p: &mut Part, hx: f32) {
        let m = &p.mesh;
        let mut map = vec![u32::MAX; m.vertices.len()];
        let mut out = Mesh::default();
        let mut uvs = Vec::new();
        for t in m.indices.as_chunks::<3>().0 {
            let v = t.map(|i| m.vertices.get(i as usize).copied().unwrap_or([0.0; 6]));
            let (cx, cz) = ((v[0][0] + v[1][0] + v[2][0]) / 3.0, (v[0][2] + v[1][2] + v[2][2]) / 3.0);
            if cx.abs() > hx || cz.abs() > hx {
                continue;
            }
            for (k, i) in t.iter().enumerate() {
                let Some(slot) = map.get_mut(*i as usize) else { continue };
                if *slot == u32::MAX {
                    *slot = out.vertices.len() as u32;
                    out.vertices.push(v[k]);
                    if let Some(uv) = p.uvs.get(*i as usize) {
                        uvs.push(*uv);
                    }
                }
                out.indices.push(*slot);
            }
        }
        p.mesh = out;
        p.uvs = uvs;
    }

    /// A generator's parts set down on the ground at plan point `at`:
    /// scaled, turned, then either draped on the ground (every vertex
    /// follows the ground under it, `sink` m let in) or stood on it at `at`.
    fn set_down(parts: Vec<Part>, scale: f32, yaw: f32, at: [f32; 2], sink: f32, drape: bool, g: &Ground) -> Vec<Part> {
        let foot = g.top(at[0], at[1]) - sink;
        let edge = half(&g.lay) - 0.006;
        parts
            .into_iter()
            .filter_map(|mut p| {
                p.mesh = sh::place(&p.mesh, scale, yaw, 0.0, [at[0], 0.0, at[1]]);
                for v in &mut p.mesh.vertices {
                    v[1] += if drape { g.top(v[0], v[2]) - sink } else { foot };
                }
                if drape {
                    clip(&mut p, edge);
                }
                (!p.mesh.indices.is_empty()).then_some(p)
            })
            .collect()
    }

    /// One part of the library as its generator makes it, with the values
    /// `set` over its defaults, at mesh density `density`.
    fn made(reg: &Registry, block: &str, set: &[(&str, Value)], density: f32, seed: u32) -> Vec<Part> {
        let Some(a) = reg.get(block) else { return Vec::new() };
        let mut v = Values::defaults(&Registry::specs(a)).with_density(density);
        for (name, value) in set {
            v.set(name, *value);
        }
        match a.generate(&v, u64::from(seed), super::PHOTOREAL) {
            Output::Parts(p) => p,
            _ => Vec::new(),
        }
    }

    /// Whether two paints are one paint (all but the pattern's seed).
    fn like(a: &Surface, b: &Surface) -> bool {
        let (mut x, mut y) = (a.block, b.block);
        if let (Some(p), Some(q)) = (x.get_mut(23), y.get_mut(23)) {
            *p = 0;
            *q = 0;
        }
        x == y && a.uv == b.uv && a.scale == b.scale && a.card == b.card && a.blend == b.blend
    }

    /// Gather laid copies' parts by paint: every copy's leaves of one tone
    /// are one part, drawn once (in the first copy's own seed of the paint).
    fn gather(parts: Vec<Part>) -> Vec<Part> {
        let mut out: Vec<Part> = Vec::new();
        for p in parts {
            let found = out.iter_mut().find(|o| o.uvs.is_empty() == p.uvs.is_empty() && matches!((&o.surface, &p.surface), (Some(a), Some(b)) if like(a, b)));
            match found {
                Some(o) => {
                    geo::merge(&mut o.mesh, &p.mesh);
                    o.uvs.extend(p.uvs);
                }
                None => out.push(p),
            }
        }
        out
    }

    /// One shrub laid: its plan point (m), the link's scale it is laid at,
    /// its heading (radians) and the generator's seed.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Bush {
        pub at: [f32; 2],
        pub scale: f32,
        pub yaw: f32,
        pub seed: u32,
    }

    /// The shrubs the meadow holds: the layout's, each at the link's scale
    /// range and never where the ground is steeper than the link's slope
    /// band.
    pub fn bushes(g: &Ground) -> Vec<Bush> {
        let h = half(&g.lay);
        let [lo, hi] = g.links.shrubs;
        let want = g.lay.shrubs.round().clamp(0.0, BUSHES.len() as f32) as usize;
        BUSHES
            .iter()
            .take(want)
            .enumerate()
            .filter(|(_, b)| g.slope(b[0] * h, b[1] * h) <= g.links.shrub_slope)
            .map(|(i, b)| {
                let i = i as u32;
                Bush { at: [b[0] * h, b[1] * h], scale: lo + (hi - lo) * b[2].clamp(0.0, 1.0), yaw: sh::rnd(evani_procedural::seed::shifted(SEED), i, 61) * sh::TAU, seed: 0x0155_0000 ^ i.wrapping_mul(0x9e37_79b9) }
            })
            .collect()
    }

    /// One shrub as the library makes it alone (`undergrowth` 0), its root
    /// moved to the origin.
    fn bush_parts(reg: &Registry, seed: u32) -> Vec<Part> {
        let set = [("height", Value::F32(SHRUB_HEIGHT)), ("stems", Value::F32(SHRUB_STEMS)), ("undergrowth", Value::F32(0.0)), ("color", Value::Color(SHRUB_LEAF)), ("wood", Value::Color(SHRUB_WOOD))];
        let mut parts = made(reg, super::SHRUBS, &set, SHRUB_DENSITY, seed);
        // The stems' feet: where the shrub stands.
        let (mut sx, mut sz, mut n) = (0.0_f32, 0.0_f32, 0.0_f32);
        for v in parts.iter().flat_map(|p| p.mesh.vertices.iter()).filter(|v| v[1] < 0.03) {
            sx += v[0];
            sz += v[2];
            n += 1.0;
        }
        if n > 0.0 {
            for p in &mut parts {
                geo::transform(&mut p.mesh, [1.0; 3], [-sx / n, 0.0, -sz / n]);
            }
        }
        parts
    }

    /// One group of moss cushions laid: its plan point (m), the moss
    /// patch's half width (m), its cushions, heading and seed.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Cushions {
        pub at: [f32; 2],
        pub spread: f32,
        pub count: u32,
        pub yaw: f32,
        pub seed: u32,
    }

    /// The moss groups: one per hollow, where the layer's mask holds at its
    /// middle, over the middle of the hollow's mossy floor.
    pub fn cushions(g: &Ground) -> Vec<Cushions> {
        let h = half(&g.lay);
        let want = g.lay.moss.round().clamp(0.0, HOLLOWS.len() as f32) as usize;
        HOLLOWS
            .iter()
            .take(want)
            .enumerate()
            .filter(|(_, c)| g.moss(c[0] * h, c[1] * h) > 0.5)
            .map(|(i, c)| {
                let i = i as u32;
                let spread = c[2] * h * 0.5;
                Cushions { at: [c[0] * h, c[1] * h], spread, count: (3.0 + spread * 10.0).round().clamp(3.0, 9.0) as u32, yaw: sh::rnd(evani_procedural::seed::shifted(SEED), i, 71) * sh::TAU, seed: 0x0111_0000 ^ i.wrapping_mul(0x85eb_ca6b) }
            })
            .collect()
    }

    /// One stone laid: its plan point (m), size (m) and seed.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Stone {
        pub at: [f32; 2],
        pub size: V3,
        pub seed: u32,
    }

    /// The stones lying in the meadow.
    pub fn stones(g: &Ground) -> Vec<Stone> {
        let h = half(&g.lay);
        let want = g.lay.stones.round().clamp(0.0, STONES.len() as f32) as usize;
        STONES
            .iter()
            .take(want)
            .enumerate()
            .map(|(i, s)| {
                let i = i as u32;
                let len = s[2] * h / (SIDE * 0.5);
                Stone { at: [s[0] * h, s[1] * h], size: [len, len * sh::range(evani_procedural::seed::shifted(SEED), i, 81, 0.5, 0.66), len * sh::range(evani_procedural::seed::shifted(SEED), i, 82, 0.62, 0.8)], seed: 0x0570_0000 ^ i.wrapping_mul(0x9e37_79b9) }
            })
            .collect()
    }

    /// The ground: its top in two paints (the sward's floor, and the moss
    /// carpet where the layer's mask holds) and its four cut sides of soil.
    fn ground(g: &Ground) -> Vec<Part> {
        let lay = &g.lay;
        let h = half(lay);
        let n = CELLS;
        let row = n + 1;
        let pos = |k: usize| -h + 2.0 * h * k as f32 / n as f32;
        let mut tops = vec![0.0_f32; row * row];
        let mut b = MeshBuilder::new();
        for j in 0..row {
            for i in 0..row {
                let y = top(pos(i), pos(j), lay);
                if let Some(t) = tops.get_mut(j * row + i) {
                    *t = y;
                }
                b.vertex([pos(i), y, pos(j)], UP);
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = (j * row + i) as u32;
                let r = row as u32;
                b.quad(a, a + r, a + r + 1, a + 1);
            }
        }
        let mut whole = b.finish();
        smooth_normals(&mut whole);
        // The moss layer: each triangle by the mask at its middle, at the
        // link's blend.
        let mut sward = Part::surfaced(whole.clone(), sward_floor());
        let mut moss = Part::surfaced(whole, moss_floor());
        let cut = 0.5 * 0.8 / g.links.blend.max(0.05);
        let mossy = |m: &Mesh| -> Vec<bool> {
            m.indices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|t| {
                    let v = t.map(|i| m.vertices.get(i as usize).copied().unwrap_or([0.0; 6]));
                    g.moss((v[0][0] + v[1][0] + v[2][0]) / 3.0, (v[0][2] + v[1][2] + v[2][2]) / 3.0) > cut
                })
                .collect()
        };
        let flags = mossy(&sward.mesh);
        keep(&mut sward.mesh, &flags, false);
        keep(&mut moss.mesh, &flags, true);
        // The cut sides: from the top's edge down to the floor, each row
        // pushed in or out a little (crumbs and roots in the cut).
        let mut s = MeshBuilder::new();
        let outs: [V3; 4] = [[0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        for (side, out) in outs.iter().enumerate() {
            let first = s.mesh.vertices.len() as u32;
            for k in 0..row {
                let (i, j) = match side {
                    0 => (k, 0),
                    1 => (k, n),
                    2 => (0, k),
                    _ => (n, k),
                };
                let (x, z) = (pos(i), pos(j));
                let y0 = tops.get(j * row + i).copied().unwrap_or(lay.depth);
                for r in 0..=ROWS {
                    let t = r as f32 / ROWS as f32;
                    let y = y0 * (1.0 - t);
                    let push = if r == 0 { 0.0 } else { 0.006 * noise::fbm(x * 17.0 + z * 17.0, y * 60.0, evani_procedural::seed::shifted(SEED) ^ 6, 2, 2.0, 0.5) };
                    s.vertex([x + out[0] * push, y, z + out[2] * push], *out);
                }
            }
            let col = (ROWS + 1) as u32;
            for k in 0..n as u32 {
                for r in 0..ROWS as u32 {
                    let a = first + k * col + r;
                    let c = first + (k + 1) * col + r;
                    let v = |i: u32| s.mesh.vertices.get(i as usize).map_or([0.0; 3], |p| [p[0], p[1], p[2]]);
                    let turn = cross(sub(v(a + 1), v(a)), sub(v(c + 1), v(a)));
                    if turn[0] * out[0] + turn[2] * out[2] >= 0.0 {
                        s.quad(a, a + 1, c + 1, c);
                    } else {
                        s.quad(a, c, c + 1, a + 1);
                    }
                }
            }
        }
        let mut sides = s.finish();
        smooth_normals(&mut sides);
        // Small stones set in the cut, half out of the soil.
        let mut grit = Mesh::default();
        for i in 0..10_u32 {
            let side = (sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 50) * 4.0) as usize % 4;
            let a = (sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 51) * 2.0 - 1.0) * (h - 0.04);
            let (x, z, out) = match side {
                0 => (a, -h, outs[0]),
                1 => (a, h, outs[1]),
                2 => (-h, a, outs[2]),
                _ => (h, a, outs[3]),
            };
            let wall = top(x, z, lay);
            let size = 0.014 + 0.03 * sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 52).powi(2);
            if wall < size * 1.8 {
                continue;
            }
            let y = sh::range(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 53, 0.0, wall - size * 1.5);
            let r = sh::rock([size, size * 0.7, size * 0.85], evani_procedural::seed::shifted(SEED) ^ i.wrapping_mul(977), 0.7, true);
            geo::merge(&mut grit, &sh::place(&r, 1.0, sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 54) * sh::TAU, 0.0, [x + out[0] * size * 0.1, y, z + out[2] * size * 0.1]));
        }
        let mut out = vec![sward, moss, Part::surfaced(sides, soil())];
        if !grit.indices.is_empty() {
            out.push(Part::surfaced(grit, sp::ROCK_GRANITE_GREY.tint(mul(STONE, 0.8)).seed(evani_procedural::seed::shifted(SEED) ^ 0x53).scale(0.15)));
        }
        out.retain(|p| !p.mesh.indices.is_empty());
        out
    }

    /// Keep the triangles of `m` whose flag is `want`, with only the
    /// vertices they use.
    fn keep(m: &mut Mesh, flags: &[bool], want: bool) {
        let mut map = vec![u32::MAX; m.vertices.len()];
        let mut out = Mesh::default();
        for (t, f) in m.indices.as_chunks::<3>().0.iter().zip(flags) {
            if *f != want {
                continue;
            }
            for i in t {
                let (Some(slot), Some(v)) = (map.get_mut(*i as usize), m.vertices.get(*i as usize)) else { continue };
                if *slot == u32::MAX {
                    *slot = out.vertices.len() as u32;
                    out.vertices.push(*v);
                }
                out.indices.push(*slot);
            }
        }
        *m = out;
    }

    /// The sward's floor: a low, deeper moss under the blades (the moss
    /// patch's carpet paint again, darker and greener), so where the
    /// pasture opens the ground reads as moss among the grass, never bare.
    fn sward_floor() -> Surface {
        let c = MOSS_COLOUR;
        sp::GROUND_MOSS_CARPET.set_colour(0, mul3(c, [0.2, 0.3, 0.7])).set_colour(1, mul3(c, [0.34, 0.42, 0.9])).set_colour(2, [0.035, 0.03, 0.016]).seed(evani_procedural::seed::shifted(SEED) ^ 0x41).scale(0.12)
    }

    /// The moss layer's floor: the moss patch's own carpet paint (moss.rs),
    /// in the meadow's moss colour.
    fn moss_floor() -> Surface {
        let c = MOSS_COLOUR;
        sp::GROUND_MOSS_CARPET.set_colour(0, mul3(c, [0.36, 0.45, 0.9])).set_colour(1, mul3(c, [0.55, 0.6, 1.1])).set_colour(2, [0.04, 0.03, 0.016]).seed(evani_procedural::seed::shifted(SEED) ^ 0x55).scale(0.12)
    }

    /// The cut sides' soil: the parts' own loam (the shrub group's mound),
    /// dry.
    fn soil() -> Surface {
        sp::GROUND_SOIL_LOAM.set_colour(0, [0.16, 0.12, 0.078]).set_colour(1, [0.25, 0.22, 0.18]).set_colour(2, [0.32, 0.26, 0.165]).condition("wet", 0.0).seed(evani_procedural::seed::shifted(SEED) ^ 0x51).scale(0.4)
    }

    /// The meadow laid, and what stands on its ground.
    #[derive(Debug, Default)]
    pub struct Laid {
        /// The mesh: the ground, the stones, the shrubs, the moss, the
        /// flowers.
        pub parts: Vec<Part>,
        /// How far a stone or a moss cushion stands over the ground (m), on
        /// [`GRID`] x [`GRID`] samples over the patch (row by row from the
        /// -x, -z corner, x fastest).
        pub rise: Vec<f32>,
        /// The shrubs, moss groups, stones and flowers laid.
        pub counts: [u32; 4],
    }

    /// The alpine meadow laid: standing on the floor (y = 0), its centre
    /// over the origin. The large things first: the ground, the stones, the
    /// shrubs, the moss, then the flowers.
    pub fn laid(lay: Lay) -> Laid {
        let g = Ground::new(lay);
        let h = half(&lay);
        let reg = crate::registry();
        let mut parts = ground(&g);
        let mut rise = vec![0.0_f32; GRID * GRID];
        let cell = |x: f32, z: f32| -> Option<usize> {
            let f = |v: f32| ((v + h) / (2.0 * h) * (GRID - 1) as f32).round();
            let (c, r) = (f(x), f(z));
            (c >= 0.0 && r >= 0.0 && c < GRID as f32 && r < GRID as f32).then(|| r as usize * GRID + c as usize)
        };
        // The stones, half sunk.
        let stones = stones(&g);
        let mut rocks = Mesh::default();
        for s in &stones {
            let r = sh::rock(s.size, s.seed, 0.55, false);
            let y = g.top(s.at[0], s.at[1]) - s.size[1] * 0.36;
            geo::merge(&mut rocks, &sh::place(&r, 1.0, sh::rnd(s.seed, 0, 1) * sh::TAU, 0.0, [s.at[0], y, s.at[1]]));
            let reach = s.size[0] * 0.5;
            let step = 2.0 * h / (GRID - 1) as f32;
            let n = (reach / step).ceil() as i32;
            for dz in -n..=n {
                for dx in -n..=n {
                    let (x, z) = (s.at[0] + dx as f32 * step, s.at[1] + dz as f32 * step);
                    if (x - s.at[0]).powi(2) + (z - s.at[1]).powi(2) < (reach * 0.85).powi(2)
                        && let Some(slot) = cell(x, z).and_then(|k| rise.get_mut(k))
                    {
                        *slot = slot.max(s.size[1] * 0.6);
                    }
                }
            }
        }
        if !rocks.indices.is_empty() {
            parts.push(Part::surfaced(rocks, sp::ROCK_MOSSY_BOULDER.tint(STONE).seed(evani_procedural::seed::shifted(SEED) ^ 0x52).scale(0.25)));
        }
        // The shrubs, each standing at its root.
        let bushes = bushes(&g);
        let mut grown = Vec::new();
        for b in &bushes {
            grown.extend(set_down(bush_parts(&reg, b.seed), b.scale, b.yaw, b.at, 0.012, false, &g));
        }
        parts.extend(gather(grown));
        // The moss, draped over its hollow: the cushions, the carpet between
        // them and their spore stalks; the moss patch's own slab rim (its
        // soil and grit) is left out, the meadow's ground in its place.
        let groups = cushions(&g);
        let loam = sp::GROUND_SOIL_LOAM.block.first().copied();
        let mut mossed = Vec::new();
        for c in &groups {
            let set = [("spread", Value::F32(c.spread)), ("patches", Value::F32(c.count as f32)), ("plants", Value::F32(0.0)), ("color", Value::Color(MOSS_COLOUR))];
            let mut made = made(&reg, super::MOSS, &set, MOSS_DENSITY, c.seed);
            made.retain(|p| p.surface.is_some_and(|s| s.block.first().copied() != loam));
            let moss = set_down(made, 1.0, c.yaw, c.at, MOSS_SINK, true, &g);
            for v in moss.iter().flat_map(|p| p.mesh.vertices.iter()) {
                if let Some(slot) = cell(v[0], v[2]).and_then(|k| rise.get_mut(k)) {
                    *slot = slot.max(v[1] - g.top(v[0], v[2]));
                }
            }
            mossed.extend(moss);
        }
        parts.extend(gather(mossed));
        // The flowers: clumps of one kind, each flower its own height, none
        // on a stone or past the edge.
        let mut fl = Flowers::default();
        let amount = lay.flowers.clamp(0.0, 1.0);
        let clumps = BELLS.iter().map(|c| (c, Bloom::Bell)).chain(DAISIES.iter().map(|c| (c, Bloom::Daisy))).chain(BUTTERCUPS.iter().map(|c| (c, Bloom::Buttercup)));
        for (ci, (c, kind)) in clumps.enumerate() {
            let ci = ci as u32;
            let n = (c[2] * amount).round() as u32;
            let radius = if kind == Bloom::Bell { 0.11 } else { 0.07 };
            for k in 0..n {
                let s = evani_procedural::seed::shifted(SEED) ^ ci.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b);
                let a = sh::rnd(s, k, 1) * sh::TAU;
                let r = radius * sh::rnd(s, k, 2).sqrt();
                let (x, z) = (c[0] * h + r * a.cos(), c[1] * h + r * a.sin());
                if x.abs() > h - 0.04 || z.abs() > h - 0.04 || stones.iter().any(|st| (st.at[0] - x).powi(2) + (st.at[1] - z).powi(2) < (st.size[0] * 0.5).powi(2)) {
                    continue;
                }
                let tall = match kind {
                    Bloom::Daisy => sh::range(s, k, 3, 0.15, 0.2),
                    Bloom::Buttercup => sh::range(s, k, 3, 0.14, 0.19),
                    Bloom::Bell => sh::range(s, k, 3, 0.12, 0.18),
                };
                flower(&mut fl, [x, g.top(x, z) - 0.005, z], tall, kind, s);
            }
        }
        let flowers = fl.count;
        parts.extend(fl.stalks.part(foliage([0.05, 0.09, 0.022], 0.3, 0.3, evani_procedural::seed::shifted(SEED) ^ 0x68)));
        parts.extend(fl.white.part(foliage([0.78, 0.78, 0.72], 0.05, 0.2, evani_procedural::seed::shifted(SEED) ^ 0x79)));
        parts.extend(fl.yellow.part(foliage([0.7, 0.48, 0.02], 0.05, 0.7, evani_procedural::seed::shifted(SEED) ^ 0x7a)));
        parts.extend(fl.violet.part(foliage([0.2, 0.17, 0.62], 0.05, 0.3, evani_procedural::seed::shifted(SEED) ^ 0x7b)));
        Laid { parts, rise, counts: [bushes.len() as u32, groups.len() as u32, stones.len() as u32, flowers] }
    }

    /// The alpine meadow's mesh ([`laid`]'s parts).
    pub fn lay(lay: Lay) -> Vec<Part> {
        laid(lay).parts
    }

    /// The grass's ground over the patch as a height grid for evani-grass
    /// (`n` x `n` samples over the patch's square, row by row from the -x,
    /// -z corner, x fastest; world y, m): the ground's top, the blades' feet
    /// [`ROOT`] into it, where the sward grows; under the floor ([`BURY`])
    /// under a stone or a moss cushion and, in ragged patches, where the
    /// moss is thick.
    pub fn grass_ground(n: usize, laid: &Laid, lay: Lay) -> Vec<f32> {
        let g = Ground::new(lay);
        let h = half(&lay);
        let n = n.clamp(2, GRID);
        let mut out = Vec::with_capacity(n * n);
        for r in 0..n {
            for c in 0..n {
                let (fx, fz) = (c as f32 / (n - 1) as f32, r as f32 / (n - 1) as f32);
                let (x, z) = (-h + 2.0 * h * fx, -h + 2.0 * h * fz);
                let k = (fz * (GRID - 1) as f32).round() as usize * GRID + (fx * (GRID - 1) as f32).round() as usize;
                let stands = laid.rise.get(k).copied().unwrap_or(0.0);
                let moss = g.moss(x, z);
                let thin = noise::value2(x * 6.0 + 2.7, z * 6.0 - 5.1, evani_procedural::seed::shifted(SEED) ^ 0x33) < 0.3 * smoothstep(0.5, 0.95, moss);
                // A stone or a cushion stands here; the low moss carpet round
                // the cushions lets the grass through.
                out.push(if stands > 0.05 || thin { BURY } else { g.top(x, z) - ROOT });
            }
        }
        out
    }

    /// The share of the patch the moss layer's mask covers, on an `n` x `n`
    /// grid.
    pub fn moss_cover(lay: Lay, n: usize) -> f32 {
        let g = Ground::new(lay);
        let h = half(&lay);
        let n = n.max(2);
        let mut hit = 0usize;
        for r in 0..n {
            for c in 0..n {
                if g.moss(-h + 2.0 * h * c as f32 / (n - 1) as f32, -h + 2.0 * h * r as f32 / (n - 1) as f32) > 0.5 {
                    hit += 1;
                }
            }
        }
        hit as f32 / (n * n) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::photoreal::*;

    fn tris(p: &[evani_procedural::Part]) -> u32 {
        p.iter().map(|x| x.mesh.triangles()).sum()
    }

    /// The meadow is laid from its three parts as the tree links them: the
    /// short grass and the shrubs scattered at their links' scale ranges
    /// inside their slope bands, the moss a layer where its mask holds.
    #[test]
    fn alpine_meadow_lays_its_three_parts_as_the_tree_links_them() {
        let edges = crate::blocks_table::GRAPH.edges(super::MIX);
        for part in [super::GRASS, super::SHRUBS, super::MOSS] {
            assert!(edges.iter().any(|e| e.block == part), "{part}");
        }
        let l = links();
        assert!(!l.moss.is_empty() && l.blend > 0.0);
        let g = Ground::new(Lay::default());
        let bushes = bushes(&g);
        assert!(bushes.len() >= 3, "{} shrubs", bushes.len());
        for b in &bushes {
            assert!(b.scale >= l.shrubs[0] - 1e-4 && b.scale <= l.shrubs[1] + 1e-4, "{b:?}");
            assert!(g.slope(b.at[0], b.at[1]) <= l.shrub_slope, "{b:?}");
        }
        // The moss: in the hollows only, a good share of the patch but not
        // most of it; every group of cushions where the mask holds.
        let cover = moss_cover(Lay::default(), 65);
        println!("alpine meadow: moss over {:.0}% of the patch", cover * 100.0);
        assert!(cover > 0.1 && cover < 0.5, "{cover}");
        let groups = cushions(&g);
        assert!(groups.len() >= 5, "{} moss groups", groups.len());
        for c in &groups {
            assert!(g.moss(c.at[0], c.at[1]) > 0.5, "{c:?}");
        }
        // A swell's top carries none.
        let h = half(&g.lay);
        let mut high = (0.0_f32, 0.0_f32, f32::MIN);
        for j in 0..40 {
            for i in 0..40 {
                let (x, z) = (-h + 2.0 * h * i as f32 / 39.0, -h + 2.0 * h * j as f32 / 39.0);
                if g.top(x, z) > high.2 {
                    high = (x, z, g.top(x, z));
                }
            }
        }
        assert!(g.moss(high.0, high.1) < 0.05);
    }

    /// A thin slab on the floor, inside its square; the grass stands on the
    /// ground and keeps off the stones and the cushions.
    #[test]
    fn alpine_meadow_is_a_slab_on_the_floor_with_its_grass_on_it() {
        let lay = Lay::default();
        let h = half(&lay);
        let l = laid(lay);
        println!("alpine meadow: {:?} shrubs, moss groups, stones, flowers", l.counts);
        assert!(l.counts[0] >= 3 && l.counts[1] >= 5 && l.counts[2] >= 4 && l.counts[3] >= 30, "{:?}", l.counts);
        for p in &l.parts {
            assert!(p.surface.is_some());
            assert!(p.uvs.is_empty() || p.uvs.len() == p.mesh.vertices.len());
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            for v in &p.mesh.vertices {
                assert!(v.iter().all(|x| x.is_finite()));
                assert!(v[1] > -0.2 && v[1] < 1.2, "{v:?}");
                assert!(v[0].abs() < h + 0.45 && v[2].abs() < h + 0.45, "{v:?}");
            }
        }
        let ground = grass_ground(GRID, &l, lay);
        assert_eq!(ground.len(), GRID * GRID);
        let grown = ground.iter().filter(|y| **y > BURY).count() as f32 / ground.len() as f32;
        println!("alpine meadow: the sward over {:.0}% of the patch", grown * 100.0);
        assert!(grown > 0.55 && grown < 0.97, "{grown}");
        assert!(ground.iter().all(|y| *y == BURY || (*y > 0.0 && *y < 0.3)));
    }

    /// Under the object budget (100,000 triangles at the High tier), the same
    /// each time, and no other style laid.
    #[test]
    fn alpine_meadow_is_under_the_budget_and_repeatable() {
        let a = super::parts(None).unwrap_or_default();
        let b = super::parts(Some(super::PHOTOREAL)).unwrap_or_default();
        let t = tris(&a);
        println!("alpine meadow: {t} triangles in {} parts: {:?}", a.len(), a.iter().map(|p| p.mesh.triangles()).collect::<Vec<_>>());
        assert!(t > 40_000 && t < 98_000, "{t}");
        assert_eq!(t, tris(&b));
        assert_eq!(a.len(), b.len());
        assert!(super::parts(Some("WK08")).is_err());
    }
}
