//! Composition from typed building-block links (docs/PROCEDURAL.md
//! "Composition from typed links"; DECISIONS.md "Typed building-block
//! links").
//!
//! The building-block graph (catalog/procedural/blocks.json, version 2) says
//! what each landscape and block is made of AND how each child feeds its
//! parent. tools/procedural/gen_blocks.mjs writes it as Rust data
//! (evani-procedural-lib's `blocks_table`, feature `compose`); this module
//! assembles an asset from it:
//!
//! * [`Kind::Layer`]: a material layer blended into the parent's surface by
//!   a mask. Drawn through the engine's existing per-surface layering, the
//!   catalogue materials' condition layers ([`Surface::condition`]: snow,
//!   growth for moss, mud...), on the parent's own surfaced parts: a layer
//!   never adds a mesh or a draw. Its mask terms are evaluated on the CPU
//!   ([`LayerUse::coverage`]) and carried in the [`Assembly`].
//! * [`Kind::Scatter`]: instanced copies of the child over the parent's
//!   ground (density per m2, scale range, slope band, height band, water),
//!   seeded and deterministic; [`Assembly::place`] puts them in the
//!   [`ProcScene`]. Only scatter links make instances.
//! * [`Kind::Base`]: the parent's geometry. [`Join::Merge`] joins the
//!   child's meshes into the parent's own parts (no new draw);
//!   [`Join::Part`] is its own draw at the parent's spot (sky, sea, a separate
//!   piece); [`Join::Surface`] dresses the parent's bare parts in the child's
//!   surface (the stone a rock is proven on).
//!
//! A planned block (`planned:<id>`, no generator yet) is a grouping: its own
//! links apply to the parent, inside the mask of the layer that brought it.
//!
//! A merged block with links of its own (a composite: the Mountains massif
//! merged into Mountain ranges) brings them along: its parts keep their own
//! look as parts of the parent ([`merge_parts`]), its own base joins are
//! the parent's, and its layers and scatters dress the merged ground, so it
//! looks inside its parent as it does alone. A leaf merges as before.
//!
//! A scene or game that draws the parent itself (its own module: the parent
//! is [`Output::Module`]) still takes its links: its parts, the surfaces its
//! mixes bring and the covers of module-drawn blocks come back in the
//! [`Assembly`] for it to use, and a link that needs the parent's meshes says
//! so plainly. [`assemble_in`] checks every block against the build
//! ([`Build`]): a block that isn't compiled in is listed in
//! [`Assembly::missing`], never drawn as a stand-in; a scatter of a block an
//! engine module draws (grass) is a [`Cover`], laid by that module over the
//! parent's ground, not copies; a material surface resolves to its folded
//! paint ([`Build::surface`]).
//!
//! What has no engine path yet is listed in [`Assembly::missing`] instead of
//! being guessed: a layer with no condition layer (blending a second
//! catalogue material by a mask; a parent whose own parts already wear that
//! material's recipe and variant has laid the layer itself, part by part,
//! and it counts as drawn), a material named as a surface (the
//! catalogue row's block is not compiled in), per-edge height, curvature and
//! noise masks in the shader (the condition shader masks snow by slope only,
//! through the global `material.cond.snow.angle`), and the scatter's LOD and
//! impostor distances (the procedural module draws every placement at full
//! detail).

use evani_render::mesh::Mesh;

use crate::asset::{Output, Part};
use crate::noise;
use crate::scene::ProcScene;
use crate::surface::{CONDITIONS, Surface};

/// What a layer's mask term reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mask {
    /// Degrees from flat (0..90).
    Slope,
    /// A fraction of the parent's height span (0 at its lowest point, 1 at its highest).
    Height,
    /// -1..1, below 0 concave (cracks, hollows, valley floors).
    Curvature,
    /// Seeded value noise (0..1) at [`Term::scale`] patches per metre.
    Noise,
}

impl Mask {
    /// The term's range: a layer's falloff is a fraction of it.
    pub const fn range(self) -> (f32, f32) {
        match self {
            Mask::Slope => (0.0, 90.0),
            Mask::Height | Mask::Noise => (0.0, 1.0),
            Mask::Curvature => (-1.0, 1.0),
        }
    }
}

/// One mask term: where the layer shows (above `min`, below `max`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Term {
    pub by: Mask,
    pub min: Option<f32>,
    pub max: Option<f32>,
    /// Noise patches per metre (noise terms only; 1 otherwise).
    pub scale: f32,
}

/// A material layer blended into the parent's surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    /// Every term must hold (they multiply).
    pub mask: &'static [Term],
    /// The layer's weight (0..1]: its condition amount.
    pub blend: f32,
    /// The soft edge, as a fraction of each term's range.
    pub falloff: f32,
    /// The engine's condition layer that draws it ([`CONDITIONS`]).
    pub condition: Option<&'static str>,
}

/// Instanced copies of the child.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scatter {
    /// Copies per square metre where the rules allow.
    pub density: f32,
    /// Uniform scale range.
    pub scale: [f32; 2],
    /// Metres to the lower detail.
    pub lod: f32,
    /// Metres to the impostor (0: none).
    pub impostor: f32,
    /// Allowed slope, degrees.
    pub slope: [f32; 2],
    /// Allowed height band (fractions of the parent's height span).
    pub height: [f32; 2],
    /// Keep out of water (below [`Options::water_level`]).
    pub avoid_water: bool,
}

/// How a base child joins its parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    /// Joined into the parent's own parts: no new draw.
    Merge,
    /// Its own draw at the parent's spot.
    Part,
    /// The parent's bare parts wear its surface.
    Surface,
}

/// How a child feeds its parent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Layer(Layer),
    Scatter(Scatter),
    Base(Join),
}

impl Kind {
    /// The scatter's numbers, if it is a scatter link.
    pub fn scatter(&self) -> Option<Scatter> {
        match self {
            Kind::Scatter(s) => Some(*s),
            _ => None,
        }
    }
}

/// One typed link: the child block's id and how it is used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    /// A library asset key, `material:<id>` or `planned:<id>`.
    pub block: &'static str,
    pub kind: Kind,
}

/// A block and its links.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub id: &'static str,
    pub edges: &'static [Edge],
}

/// The typed graph (a DAG: gen_blocks refuses cycles).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Graph {
    pub nodes: &'static [Node],
}

impl Graph {
    /// The links of `id` (none when it has no node).
    pub fn edges(&self, id: &str) -> &'static [Edge] {
        self.nodes.iter().find(|n| n.id == id).map_or(&[], |n| n.edges)
    }

    /// Every block under `id`, at any depth (through planned mixes too),
    /// each once, in the order first reached.
    pub fn under(&self, id: &str) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        let mut todo: Vec<&'static str> = self.edges(id).iter().rev().map(|e| e.block).collect();
        while let Some(b) = todo.pop() {
            if b == id || out.contains(&b) {
                continue;
            }
            out.push(b);
            todo.extend(self.edges(b).iter().rev().map(|e| e.block));
        }
        out
    }

    /// The top items of a build's assets (an Evani.commons load plan
    /// compiles an item with every block under it): those that are not a
    /// block of another one in `features`, in their order. With none
    /// linked, all of them.
    pub fn roots<'a>(&self, features: &'a [String]) -> Vec<&'a str> {
        let below: Vec<&'static str> = features.iter().flat_map(|f| self.under(f)).collect();
        features.iter().map(String::as_str).filter(|f| !below.contains(f)).collect()
    }
}

/// The world resource that turns composition on in [`crate::ProcModule`]:
/// each placed asset with links is drawn with its layers and base joins
/// applied ([`apply`]). Without it nothing changes.
#[derive(Debug, Clone, Copy)]
pub struct Composition {
    pub graph: &'static Graph,
    /// A material block's folded paint in an art style (`None`: not compiled
    /// in), so a surface link dresses the parent's bare parts in it.
    pub surface: fn(&str, &str) -> Option<Surface>,
}

/// No material block resolves (a build with no material items).
pub fn no_surface(_block: &str, _style: &str) -> Option<Surface> {
    None
}

/// What the build holds, for [`assemble_in`].
#[derive(Clone, Copy)]
pub struct Build<'a> {
    /// Whether a block is compiled into this build (a library asset key, or
    /// `material:<id>` for a catalogue material's folded paint).
    pub has: &'a dyn Fn(&str) -> bool,
    /// Whether an engine module draws the block (a wrapped GPU asset: the
    /// sky dome, grass), so a scatter of it is a [`Cover`], not copies.
    pub module: &'a dyn Fn(&str) -> bool,
    /// A material block's folded paint (`None`: not compiled in).
    pub surface: &'a dyn Fn(&str) -> Option<Surface>,
    /// Whether a block that isn't compiled in is reported. Off for
    /// [`assemble`]'s open build, which knows nothing of the build.
    pub strict: bool,
}

fn yes(_: &str) -> bool {
    true
}

fn no(_: &str) -> bool {
    false
}

fn none(_: &str) -> Option<Surface> {
    None
}

impl Build<'static> {
    /// Knows nothing of the build: every block counts as there, none is
    /// module-drawn and no material resolves ([`assemble`]'s behaviour).
    pub fn open() -> Self {
        Build { has: &yes, module: &no, surface: &none, strict: false }
    }
}

/// Whether `registry` compiles `block` in (a material: whether `surface`
/// resolves it), for a [`Build`]'s `has`.
pub fn compiled_in(registry: &crate::Registry, surface: &dyn Fn(&str) -> Option<Surface>, block: &str) -> bool {
    if block.starts_with(MATERIAL) { surface(block).is_some() } else { registry.get(block).is_some() }
}

/// Whether an engine module draws `block` in `registry` (its path is a GPU
/// host's), for a [`Build`]'s `module`.
pub fn module_drawn(registry: &crate::Registry, block: &str) -> bool {
    registry.get(block).is_some_and(|a| matches!(a.info().path, crate::asset::Path::Gpu { .. }))
}

/// A scatter link whose block an engine module draws: the module lays it
/// over the parent's ground (where the link's bands and the masks of the
/// mixes it sits in allow), at the block's own density; the link's density
/// and scale are carried for the host.
#[derive(Debug, Clone, PartialEq)]
pub struct Cover {
    pub block: &'static str,
    pub scatter: Scatter,
    /// The masks of the planned layers it sits in.
    pub mask: Vec<Term>,
}

/// How [`assemble`] runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    pub seed: u32,
    /// World height of the water surface, for `avoid_water`; `None`: no water.
    pub water_level: Option<f32>,
    /// The most instances in all (0: no scatter at all).
    pub max_instances: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { seed: 1, water_level: None, max_instances: 4096 }
    }
}

/// A layer as used.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerUse {
    pub block: &'static str,
    pub condition: Option<&'static str>,
    pub amount: f32,
    /// Its own terms with those of the planned layers it sits in.
    pub mask: Vec<Term>,
    pub falloff: f32,
    /// The mean mask weight over the parent's vertices (0..1).
    pub coverage: f32,
    /// Whether a shader layer draws it on the parent's parts.
    pub drawn: bool,
}

/// One scattered copy, relative to the parent's base.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instance {
    pub block: &'static str,
    pub position: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
    pub lod: f32,
    pub impostor: f32,
}

/// An asset assembled from its typed links.
#[derive(Debug, Clone, PartialEq)]
pub struct Assembly {
    /// The parent's output with its layers and base joins applied.
    pub output: Output,
    pub layers: Vec<LayerUse>,
    /// Scatter links only.
    pub instances: Vec<Instance>,
    /// Base children drawn on their own ([`Join::Part`]).
    pub parts: Vec<&'static str>,
    /// Base children whose surface the parent wears ([`Join::Surface`]).
    pub surfaces: Vec<&'static str>,
    /// Scatter links of module-drawn blocks, for their module to lay over
    /// the parent's ground (only from [`assemble_in`] with a [`Build`] that
    /// knows which blocks a module draws).
    pub covers: Vec<Cover>,
    /// Base merges of module-drawn blocks into a parent its engine module
    /// draws too (Oceans' ocean waves: the spectral sea draws both): there
    /// are no meshes to join, so the module draws the block as the parent's
    /// own surface, in the block's folded recipe (only from [`assemble_in`]
    /// with a [`Build`] that knows which blocks a module draws).
    pub modules: Vec<&'static str>,
    /// What has no engine path yet, or isn't compiled into this build, one
    /// plain line each.
    pub missing: Vec<String>,
}

impl Assembly {
    /// The meshes it draws (layers never add one).
    pub fn meshes(&self) -> usize {
        self.output.meshes().len()
    }

    /// The condition layers on its parts: (part, layer names).
    pub fn material_layers(&self) -> Vec<Vec<&'static str>> {
        match &self.output {
            Output::Parts(ps) => ps.iter().map(|p| p.surface.map_or_else(Vec::new, |s| conditions_of(&s))).collect(),
            Output::Mesh(_) => vec![Vec::new()],
            Output::Module => Vec::new(),
        }
    }

    /// Place its own parts at `at` and every instance round it; the parent
    /// itself is placed by the caller. Returns how many placements it added.
    pub fn place(&self, scene: &mut ProcScene, at: [f32; 3]) -> usize {
        let n0 = scene.placements.len();
        for f in &self.parts {
            scene.place(f, at);
        }
        for i in &self.instances {
            let k = scene.place(i.block, [at[0] + i.position[0], at[1] + i.position[1], at[2] + i.position[2]]);
            if let Some(p) = scene.placements.get_mut(k) {
                p.yaw = i.yaw;
                p.scale = i.scale;
            }
        }
        scene.placements.len() - n0
    }
}

/// The condition layers a surface carries: on in its mask (byte 3, the
/// layers the material reacts to) with a default amount above 0 (bytes
/// 24..32), so they show without a global amount.
pub fn conditions_of(s: &Surface) -> Vec<&'static str> {
    CONDITIONS.iter().enumerate().filter(|(i, _)| s.block[3] & (1 << i) != 0 && s.block.get(24 + i).is_some_and(|a| *a > 0)).map(|(_, c)| *c).collect()
}

/// [`assemble`] without scatter: the parent's output with its layers and
/// base joins (what [`crate::ProcModule`] draws under a [`Composition`]).
pub fn apply(graph: &Graph, id: &str, parent: Output, child: &mut dyn FnMut(&str) -> Option<Output>) -> Output {
    apply_in(graph, id, parent, child, &Build::open())
}

/// [`apply`] against `build` (a material surface link dresses the parent's
/// bare parts in the material's folded paint when the build resolves it).
pub fn apply_in(graph: &Graph, id: &str, parent: Output, child: &mut dyn FnMut(&str) -> Option<Output>, build: &Build) -> Output {
    if graph.edges(id).is_empty() {
        return parent;
    }
    assemble_in(graph, id, parent, child, build, &Options { max_instances: 0, ..Options::default() }).output
}

/// Assemble `id` from its links: `parent` is its own generated output,
/// `child` generates a child asset by key (`None`: not compiled in).
/// Deterministic for the same inputs and seed. Knows nothing of the build
/// ([`Build::open`]); [`assemble_in`] checks every block against it.
pub fn assemble(graph: &Graph, id: &str, parent: Output, child: &mut dyn FnMut(&str) -> Option<Output>, opts: &Options) -> Assembly {
    assemble_in(graph, id, parent, child, &Build::open(), opts)
}

/// [`assemble`] against what `build` holds: a block that isn't compiled in is
/// reported in [`Assembly::missing`] and left out (never a stand-in); a
/// scatter of a module-drawn block is a [`Cover`]; a material surface link
/// takes the material's folded paint. `parent` may be [`Output::Module`]: a
/// scene or game that draws the parent itself takes its parts, surfaces and
/// covers from the assembly, and each link that needs the parent's meshes
/// (a merge of real geometry, a scatter of copies, a condition layer) says
/// so plainly.
pub fn assemble_in(graph: &Graph, id: &str, parent: Output, child: &mut dyn FnMut(&str) -> Option<Output>, build: &Build, opts: &Options) -> Assembly {
    assemble_at(graph, id, parent, child, build, opts, None)
}

/// [`assemble_in`] with its scatter links laid only round a player's point:
/// on the parent's ground within `near.1` m (plan) of `near.0` (x, z, in the
/// parent's frame), at each link's own density, slope and height bands and
/// masks (the height fractions still the whole parent's). For a parent too
/// big to scatter whole (a mountain kilometres across): a game lays the
/// copies round its player, as the procedural module has no LOD or
/// impostor path yet. Layers, base joins and covers are as [`assemble_in`]'s.
pub fn assemble_near(graph: &Graph, id: &str, parent: Output, child: &mut dyn FnMut(&str) -> Option<Output>, build: &Build, opts: &Options, near: ([f32; 2], f32)) -> Assembly {
    assemble_at(graph, id, parent, child, build, opts, Some(near))
}

fn assemble_at(graph: &Graph, id: &str, parent: Output, child: &mut dyn FnMut(&str) -> Option<Output>, build: &Build, opts: &Options, near: Option<([f32; 2], f32)>) -> Assembly {
    let mut c = Ctx {
        graph,
        opts: *opts,
        build: *build,
        left: opts.max_instances,
        ground: None,
        scatter_ground: None,
        merged: Vec::new(),
        a: Assembly { output: parent, layers: Vec::new(), instances: Vec::new(), parts: Vec::new(), surfaces: Vec::new(), covers: Vec::new(), modules: Vec::new(), missing: Vec::new() },
    };
    c.shape(id, child, 0);
    let g = Ground::of(&c.a.output);
    c.scatter_ground = near.map(|(p, r)| g.near(p, r));
    c.ground = Some(g);
    c.dress(id, &[], 0);
    c.a
}

const MAX_DEPTH: usize = 8;
const PLANNED: &str = "planned:";
const MATERIAL: &str = "material:";

struct Ctx<'g> {
    graph: &'g Graph,
    opts: Options,
    build: Build<'g>,
    left: usize,
    ground: Option<Ground>,
    /// The ground round a player's point, when the scatter is laid only
    /// there ([`assemble_near`]).
    scatter_ground: Option<Ground>,
    /// The composite blocks merged in (pass 1), whose own layers and
    /// scatters dress the merged ground in pass 2.
    merged: Vec<&'static str>,
    a: Assembly,
}

impl Ctx<'_> {
    /// Pass 1: base links (merge, part, surface), through planned groupings.
    fn shape(&mut self, id: &str, child: &mut dyn FnMut(&str) -> Option<Output>, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        for e in self.graph.edges(id) {
            let planned = e.block.starts_with(PLANNED);
            let material = e.block.starts_with(MATERIAL);
            match e.kind {
                Kind::Base(Join::Merge | Join::Part) | Kind::Layer(_) if planned => self.shape(e.block, child, depth + 1),
                Kind::Base(Join::Merge) => match (material, child(e.block)) {
                    (true, _) => self.a.missing.push(format!("{}: a material has no geometry to merge", e.block)),
                    // Both drawn by an engine module (Oceans and its ocean
                    // waves, the spectral sea): the module draws the block as
                    // the parent's own surface. Only a build that knows which
                    // blocks a module draws says so; an open one reports it.
                    (false, Some(Output::Module)) if matches!(self.a.output, Output::Module) && (self.build.module)(e.block) => {
                        if !self.a.modules.contains(&e.block) {
                            self.a.modules.push(e.block);
                        }
                    }
                    (false, Some(o)) => {
                        // A composite keeps its parts' own looks and brings
                        // its links (its base joins now, the rest in pass 2).
                        let composite = !self.graph.edges(e.block).is_empty();
                        let why = if composite { merge_parts(&mut self.a.output, o) } else { merge_into(&mut self.a.output, o) };
                        match why {
                            Some(why) => self.a.missing.push(format!("{}: not merged ({why})", e.block)),
                            None if composite && !self.merged.contains(&e.block) => {
                                self.merged.push(e.block);
                                self.shape(e.block, child, depth + 1);
                            }
                            None => {}
                        }
                    }
                    (false, None) => self.a.missing.push(format!("{}: not compiled into this build, so it can't be merged", e.block)),
                },
                Kind::Base(Join::Part) => {
                    if (self.build.has)(e.block) {
                        // One draw for a part both the parent and a block it
                        // merged link (the sky dome, the distance fog).
                        if !self.a.parts.contains(&e.block) {
                            self.a.parts.push(e.block);
                        }
                    } else if self.build.strict {
                        self.a.missing.push(format!("{}: not compiled into this build, so it isn't drawn", e.block));
                    }
                }
                Kind::Base(Join::Surface) => {
                    if material {
                        match (self.build.surface)(e.block) {
                            Some(s) => {
                                self.a.surfaces.push(e.block);
                                dress_bare(&mut self.a.output, s);
                            }
                            None if self.build.strict => self.a.missing.push(format!("{}: its folded paint isn't compiled into this build, so nothing wears it", e.block)),
                            None => {
                                self.a.surfaces.push(e.block);
                                if has_bare(&self.a.output) {
                                    self.a.missing.push(format!("{}: the catalogue row's block isn't compiled into the engine, so the bare parts stay flat", e.block));
                                }
                            }
                        }
                    } else if self.build.strict && !planned && !(self.build.has)(e.block) {
                        self.a.missing.push(format!("{}: not compiled into this build, so nothing wears its surface", e.block));
                    } else {
                        self.a.surfaces.push(e.block);
                        if !planned && let Some(s) = child(e.block).as_ref().and_then(first_surface) {
                            dress_bare(&mut self.a.output, s);
                        }
                    }
                }
                Kind::Layer(_) | Kind::Scatter(_) => {}
            }
        }
    }

    /// Pass 2: layers and scatters, inside the masks of the planned layers
    /// they sit in.
    fn dress(&mut self, id: &str, mask: &[Term], depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        for (k, e) in self.graph.edges(id).iter().enumerate() {
            let planned = e.block.starts_with(PLANNED);
            match e.kind {
                Kind::Layer(l) => {
                    let mut m = mask.to_vec();
                    m.extend_from_slice(l.mask);
                    let coverage = self.ground.as_ref().map_or(0.0, |g| g.coverage(&m, l.falloff, self.opts.seed));
                    // A parent in several painted parts (a massif in height
                    // bands and covers) wears the layer part by part: each at
                    // the link's blend times its own share of the mask, so a
                    // height, curvature or noise term is drawn too. A
                    // one-part parent wears it whole at the blend, as before.
                    // The snow shader lays its own slope cut pixel by pixel
                    // (the amount reaches down to steeper faces), so a snow
                    // layer's share leaves its slope terms to it.
                    let by_part: Vec<Term> = if l.condition == Some("snow") { m.iter().filter(|t| t.by != Mask::Slope).copied().collect() } else { m.clone() };
                    let shares = self.ground.as_ref().filter(|_| painted_parts(&self.a.output) >= 2).map(|g| g.coverage_by_mesh(&self.a.output, &by_part, l.falloff, self.opts.seed));
                    let mut drawn = l.condition.is_some_and(|c| layer_parts(&mut self.a.output, c, l.blend, shares.as_deref()));
                    // A material layer the parent lays itself, part by part:
                    // parts of its own already wear the layer material's
                    // folded paint where its shape puts the layer (a cobbled
                    // road's real joints wear the packed dirt), so no shader
                    // blend is needed and nothing is added or changed.
                    if l.condition.is_none() && !planned && e.block.starts_with(MATERIAL) && (self.build.surface)(e.block).is_some_and(|s| wears(&self.a.output, &s)) {
                        drawn = true;
                    }
                    match l.condition {
                        Some(c) if !drawn => self.a.missing.push(format!("{}: its {c} layer needs catalogue-material parts; this parent has none", e.block)),
                        None if !planned && !drawn => self.a.missing.push(format!("{}: no shader layer draws it yet (blending a second catalogue material by a mask has no engine path)", e.block)),
                        _ => {}
                    }
                    if drawn && shares.is_none() && l.mask.iter().any(|t| t.by != Mask::Slope) {
                        self.note_once("the condition shader masks by slope only (global material.cond.snow.angle); height, curvature and noise terms are carried in the assembly but not drawn per link yet");
                    }
                    self.a.layers.push(LayerUse { block: e.block, condition: l.condition, amount: l.blend, mask: m.clone(), falloff: l.falloff, coverage, drawn });
                    if planned {
                        self.dress(e.block, &m, depth + 1);
                    }
                }
                Kind::Base(Join::Merge | Join::Part) if planned => self.dress(e.block, mask, depth + 1),
                // A merged composite's own layers and scatters dress the
                // merged ground, as it is dressed alone.
                Kind::Base(Join::Merge) if self.merged.contains(&e.block) => self.dress(e.block, mask, depth + 1),
                Kind::Base(_) => {}
                Kind::Scatter(s) => {
                    if planned || e.block.starts_with(MATERIAL) {
                        self.a.missing.push(format!("{}: has no generator to scatter yet", e.block));
                    } else if !(self.build.has)(e.block) {
                        if self.build.strict {
                            self.a.missing.push(format!("{}: not compiled into this build, so it isn't scattered", e.block));
                        }
                    } else if (self.build.module)(e.block) {
                        // Its engine module lays it over the ground (grass):
                        // a cover, not copies.
                        if !self.a.covers.iter().any(|c| c.block == e.block) {
                            self.a.covers.push(Cover { block: e.block, scatter: s, mask: mask.to_vec() });
                        }
                    } else if matches!(self.a.output, Output::Module) {
                        self.a.missing.push(format!("{}: the parent draws through its engine module, so there is no ground here to scatter its copies on", e.block));
                    } else if self.left > 0 {
                        let salt = noise::hash((depth as u32).wrapping_mul(0x9e37_79b9) ^ (k as u32).wrapping_mul(0x85eb_ca6b) ^ fnv(e.block));
                        self.scatter(e.block, &s, mask, salt);
                    }
                }
            }
        }
    }

    fn note_once(&mut self, line: &str) {
        if !self.a.missing.iter().any(|m| m == line) {
            self.a.missing.push(line.to_string());
        }
    }

    fn scatter(&mut self, block: &'static str, s: &Scatter, mask: &[Term], salt: u32) {
        if let Some(g) = self.scatter_ground.take() {
            self.scatter_on(&g, block, s, mask, salt);
            self.scatter_ground = Some(g);
            return;
        }
        let Some(g) = self.ground.take() else { return };
        self.scatter_on(&g, block, s, mask, salt);
        self.ground = Some(g);
    }

    fn scatter_on(&mut self, g: &Ground, block: &'static str, s: &Scatter, mask: &[Term], salt: u32) {
        let area = g.cum.last().copied().unwrap_or(0.0);
        if area <= 0.0 {
            return;
        }
        let want = (s.density.max(0.0) * area).round();
        let n = (want as usize).min(self.left);
        let mut rng = Rng(self.opts.seed ^ salt);
        let mut out = Vec::new();
        for _ in 0..n {
            let r = rng.next() * area;
            let t = g.cum.partition_point(|&c| c < r).min(g.tris.len().saturating_sub(1));
            let Some(tri) = g.tris.get(t) else { continue };
            let (u, v) = (rng.next(), rng.next());
            let su = u.sqrt();
            let w = [1.0 - su, su * (1.0 - v), su * v];
            let site = g.site_in(tri, w);
            let keep = site.slope >= s.slope[0] && site.slope <= s.slope[1] && site.height >= s.height[0] && site.height <= s.height[1] && !(s.avoid_water && self.opts.water_level.is_some_and(|wl| site.p[1] < wl));
            let weight = mask_weight(mask, &site, 0.0, self.opts.seed);
            let (yaw, sc) = (rng.next() * std::f32::consts::TAU, rng.next());
            if keep && weight > 0.5 {
                out.push(Instance { block, position: site.p, yaw, scale: s.scale[0] + (s.scale[1] - s.scale[0]) * sc, lod: s.lod, impostor: s.impostor });
            }
        }
        if want as usize > n {
            self.a.missing.push(format!("{block}: capped at {n} of {want} copies (Options::max_instances)"));
        }
        self.left -= n.min(self.left);
        self.a.instances.extend(out);
        if s.lod > 0.0 || s.impostor > 0.0 {
            self.note_once("scatter LOD and impostor distances are carried on each instance; the procedural module draws every placement at full detail (no LOD or impostor path yet)");
        }
    }
}

/// A seeded counter hash: 0..1.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = noise::hash(self.0.wrapping_add(0x9e37_79b9));
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

fn fnv(s: &str) -> u32 {
    s.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

/// What a mask reads at one point.
#[derive(Debug, Clone, Copy)]
struct Site {
    p: [f32; 3],
    slope: f32,
    height: f32,
    curvature: f32,
}

/// The parent's ground: every vertex of every mesh, with its slope, height
/// fraction and curvature, and its triangles by area.
struct Ground {
    sites: Vec<Site>,
    tris: Vec<[usize; 3]>,
    /// Running triangle area (m2).
    cum: Vec<f32>,
}

fn slope_of(ny: f32) -> f32 {
    ny.clamp(-1.0, 1.0).acos().to_degrees()
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn len(a: [f32; 3]) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

impl Ground {
    fn of(out: &Output) -> Self {
        let meshes = out.meshes();
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for m in &meshes {
            for v in &m.vertices {
                lo = lo.min(v[1]);
                hi = hi.max(v[1]);
            }
        }
        let span = (hi - lo).max(1e-6);
        let mut sites = Vec::new();
        let mut tris = Vec::new();
        let mut cum = Vec::new();
        let mut total = 0.0f32;
        for m in &meshes {
            let base = sites.len();
            let (curv, count) = curvature(m);
            for (i, v) in m.vertices.iter().enumerate() {
                let c = curv.get(i).copied().unwrap_or(0.0) / count.get(i).copied().unwrap_or(1.0).max(1.0);
                sites.push(Site { p: [v[0], v[1], v[2]], slope: slope_of(v[4]), height: (v[1] - lo) / span, curvature: (-4.0 * c).clamp(-1.0, 1.0) });
            }
            for t in m.indices.as_chunks::<3>().0 {
                let ix = [t[0] as usize + base, t[1] as usize + base, t[2] as usize + base];
                let (Some(a), Some(b), Some(c)) = (sites.get(ix[0]), sites.get(ix[1]), sites.get(ix[2])) else { continue };
                let area = 0.5 * len(cross(sub(b.p, a.p), sub(c.p, a.p)));
                if area > 0.0 && area.is_finite() {
                    total += area;
                    tris.push(ix);
                    cum.push(total);
                }
            }
        }
        Self { sites, tris, cum }
    }

    /// The same ground with only the triangles whose middle lies within `r`
    /// m (plan) of `c` left to scatter on: the sites (and so every height
    /// fraction) stay the whole parent's. Each kept triangle is weighed by
    /// its own area, never by the difference of the whole ground's running
    /// f32 sum (see below).
    fn near(&self, c: [f32; 2], r: f32) -> Self {
        let r2 = r.max(0.0).powi(2);
        let mut tris = Vec::new();
        let mut cum = Vec::new();
        let mut total = 0.0f32;
        for t in &self.tris {
            let p = |i: usize| self.sites.get(t[i]).map_or([f32::MAX; 3], |s| s.p);
            let (a, b, d) = (p(0), p(1), p(2));
            let (x, z) = ((a[0] + b[0] + d[0]) / 3.0, (a[2] + b[2] + d[2]) / 3.0);
            if (x - c[0]).powi(2) + (z - c[1]).powi(2) > r2 {
                continue;
            }
            // Each triangle's own area. The difference of the whole ground's
            // running f32 sum loses it on a big ground: over 18 km of land
            // that sum reaches 1.6e8 m2, where an f32 step is about 16 m2, so
            // a 3 m2 triangle near the middle of one big grid read 0 and the
            // square got no copies at all (2026-12-08, the Gothic hills
            // flown). Since the owner's decision of 2026-12-08 every near
            // scatter (round scenes, studio captures, flown builds) weighs
            // so; there is no switch back to the sum (DECISIONS.md).
            let area = 0.5 * len(cross(sub(b, a), sub(d, a)));
            if area > 0.0 && area.is_finite() {
                total += area;
                tris.push(*t);
                cum.push(total);
            }
        }
        Self { sites: self.sites.clone(), tris, cum }
    }

    /// The mean mask weight over each mesh's own vertices, in mesh order
    /// (the sites are laid down mesh by mesh).
    fn coverage_by_mesh(&self, out: &Output, mask: &[Term], falloff: f32, seed: u32) -> Vec<f32> {
        let mut at = 0usize;
        out.meshes()
            .iter()
            .map(|m| {
                let n = m.vertices.len();
                let sites = self.sites.get(at..at + n).unwrap_or(&[]);
                at += n;
                if sites.is_empty() { 0.0 } else { sites.iter().map(|s| mask_weight(mask, s, falloff, seed)).sum::<f32>() / sites.len() as f32 }
            })
            .collect()
    }

    /// The site at barycentric `w` in a triangle (slope from its face).
    fn site_in(&self, t: &[usize; 3], w: [f32; 3]) -> Site {
        let s = |i: usize| self.sites.get(t[i]).copied().unwrap_or(Site { p: [0.0; 3], slope: 0.0, height: 0.0, curvature: 0.0 });
        let (a, b, c) = (s(0), s(1), s(2));
        let p = std::array::from_fn(|k| a.p[k] * w[0] + b.p[k] * w[1] + c.p[k] * w[2]);
        let n = cross(sub(b.p, a.p), sub(c.p, a.p));
        let l = len(n).max(1e-9);
        Site { p, slope: slope_of((n[1] / l).abs()), height: a.height * w[0] + b.height * w[1] + c.height * w[2], curvature: a.curvature * w[0] + b.curvature * w[1] + c.curvature * w[2] }
    }

    /// The mean mask weight over the vertices.
    fn coverage(&self, mask: &[Term], falloff: f32, seed: u32) -> f32 {
        if self.sites.is_empty() {
            return 0.0;
        }
        self.sites.iter().map(|s| mask_weight(mask, s, falloff, seed)).sum::<f32>() / self.sites.len() as f32
    }
}

/// Per vertex: the summed sine of the angle each neighbour makes above the
/// vertex's tangent plane, and the neighbour count (positive: the ground
/// rises round it, a hollow).
fn curvature(m: &Mesh) -> (Vec<f32>, Vec<f32>) {
    let mut sum = vec![0.0f32; m.vertices.len()];
    let mut n = vec![0.0f32; m.vertices.len()];
    for t in m.indices.as_chunks::<3>().0 {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0]), (t[1], t[0]), (t[2], t[1]), (t[0], t[2])] {
            let (Some(va), Some(vb)) = (m.vertices.get(a as usize), m.vertices.get(b as usize)) else { continue };
            let d = [vb[0] - va[0], vb[1] - va[1], vb[2] - va[2]];
            let l = len(d);
            if l > 1e-9
                && let (Some(s), Some(c)) = (sum.get_mut(a as usize), n.get_mut(a as usize))
            {
                *s += (va[3] * d[0] + va[4] * d[1] + va[5] * d[2]) / l;
                *c += 1.0;
            }
        }
    }
    (sum, n)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One term's weight at a value: 1 inside, 0 outside, a soft edge `falloff`
/// of the term's range wide.
fn term_weight(t: &Term, v: f32, falloff: f32) -> f32 {
    let (lo, hi) = t.by.range();
    let w = (hi - lo) * falloff.clamp(0.0, 1.0) * 0.5;
    let above = |m: f32| if w > 0.0 { smoothstep(m - w, m + w, v) } else if v >= m { 1.0 } else { 0.0 };
    t.min.map_or(1.0, above) * t.max.map_or(1.0, |m| 1.0 - above(m))
}

fn mask_weight(mask: &[Term], s: &Site, falloff: f32, seed: u32) -> f32 {
    mask.iter()
        .map(|t| {
            let v = match t.by {
                Mask::Slope => s.slope,
                Mask::Height => s.height,
                Mask::Curvature => s.curvature,
                Mask::Noise => noise::value2(s.p[0] * t.scale, s.p[2] * t.scale, seed ^ 0x6d61_736b),
            };
            term_weight(t, v, falloff)
        })
        .product()
}

/// How many surfaced, non-card parts `out` has (the parts a layer paints).
fn painted_parts(out: &Output) -> usize {
    match out {
        Output::Parts(ps) => ps.iter().filter(|p| p.surface.is_some_and(|s| !s.card)).count(),
        _ => 0,
    }
}

/// Turn condition `layer` on every surfaced, non-card part at `amount` (or
/// the part's own amount if larger). With `shares` (one per part, in part
/// order: its share of the layer's mask), each part at `amount` times its
/// share, and a part with no share of it is left without the layer. Whether
/// any part took it.
fn layer_parts(out: &mut Output, layer: &str, amount: f32, shares: Option<&[f32]>) -> bool {
    let Some(i) = CONDITIONS.iter().position(|c| *c == layer) else { return false };
    let Output::Parts(ps) = out else { return false };
    let mut any = false;
    for (k, p) in ps.iter_mut().enumerate() {
        let share = shares.map_or(1.0, |s| s.get(k).copied().unwrap_or(0.0).clamp(0.0, 1.0));
        let a = amount * share;
        if a < 0.5 / 255.0 {
            continue;
        }
        if let Some(s) = p.surface.as_mut().filter(|s| !s.card) {
            let cur = s.block.get(24 + i).map_or(0.0, |b| f32::from(*b) / 255.0);
            *s = s.condition(layer, a.max(cur));
            any = true;
        }
    }
    any
}

/// Whether a part of `out` wears material `s`: the same recipe and variant
/// (its colours, numbers and seed may be the part's own).
fn wears(out: &Output, s: &Surface) -> bool {
    match out {
        Output::Parts(ps) => ps.iter().any(|p| p.surface.is_some_and(|w| !w.card && w.block[0] == s.block[0] && w.block[1] == s.block[1])),
        _ => false,
    }
}

fn has_bare(out: &Output) -> bool {
    match out {
        Output::Mesh(_) => true,
        Output::Parts(ps) => ps.iter().any(|p| p.surface.is_none()),
        Output::Module => false,
    }
}

fn first_surface(o: &Output) -> Option<Surface> {
    match o {
        Output::Parts(ps) => ps.iter().find_map(|p| p.surface),
        _ => None,
    }
}

/// The parent's bare parts wear `s` (a single mesh becomes one surfaced part).
fn dress_bare(out: &mut Output, s: Surface) {
    match out {
        Output::Mesh(m) => *out = Output::Parts(vec![Part::surfaced(std::mem::take(m), s)]),
        Output::Parts(ps) => {
            for p in ps.iter_mut().filter(|p| p.surface.is_none()) {
                let c = s.base_rgb();
                p.surface = Some(s);
                p.color = [c[0], c[1], c[2], p.color[3]];
            }
        }
        Output::Module => {}
    }
}

/// [`merge_into`] for a composite block (one with links of its own): a child
/// part goes into the parent part with the same surface (and no uvs of its
/// own), else it stays a part of its own with its look, so the block's own
/// layers lay on it part by part (the massif's snow in its height bands).
fn merge_parts(out: &mut Output, child: Output) -> Option<&'static str> {
    let Output::Parts(ps) = out else { return merge_into(out, child) };
    let Output::Parts(cs) = child else { return merge_into(out, child) };
    if ps.is_empty() {
        return Some("the parent has no parts");
    }
    for c in cs {
        let same = ps.iter().position(|p| p.surface.is_some() && p.surface == c.surface && p.uvs.is_empty() && c.uvs.is_empty() && p.material == c.material);
        match same.and_then(|at| ps.get_mut(at)) {
            Some(p) => crate::geo::merge(&mut p.mesh, &c.mesh),
            None => ps.push(c),
        }
    }
    None
}

/// Join the child's meshes into the parent's parts: a child part goes into
/// the parent part with the same surface, else into the parent's first part
/// (taking its look). Never adds a mesh. `Some(why)` when it can't.
fn merge_into(out: &mut Output, child: Output) -> Option<&'static str> {
    let pieces: Vec<(Mesh, Option<Surface>)> = match child {
        Output::Mesh(m) => vec![(m, None)],
        Output::Parts(ps) => ps.into_iter().map(|p| (p.mesh, p.surface)).collect(),
        Output::Module => return Some("it draws through its engine module: use join part"),
    };
    match out {
        Output::Mesh(m) => pieces.iter().for_each(|(c, _)| crate::geo::merge(m, c)),
        Output::Parts(ps) => {
            if ps.is_empty() {
                return Some("the parent has no parts");
            }
            for (c, s) in &pieces {
                let at = s.and_then(|s| ps.iter().position(|p| p.surface == Some(s))).unwrap_or(0);
                if let Some(p) = ps.get_mut(at) {
                    crate::geo::merge(&mut p.mesh, c);
                }
            }
        }
        Output::Module => return Some("the parent draws through its engine module"),
    }
    None
}

/// Generate `feature` from its live values, assemble it from `graph` and
/// place it at `at` with its own parts and scattered copies (the scatter
/// path: each copy is a [`ProcScene`] placement of the child asset).
/// Returns the assembly, or `None` when `feature` is not compiled in.
pub fn place(graph: &Graph, registry: &crate::Registry, reg: &evani_core::params::ParamRegistry, feature: &str, at: [f32; 3], opts: &Options, scene: &mut ProcScene) -> Option<Assembly> {
    place_in(graph, registry, reg, feature, at, &Build::open(), opts, scene)
}

/// [`place`] against what `build` holds ([`assemble_in`]): a scatter of a
/// block an engine module draws (the turf's short grass) comes back as a
/// [`Cover`] for that module to lay over the ground, not as copies no CPU
/// path draws, and a block not compiled in is not scattered. A community
/// scene places its blocks so (2026-11-25: through [`place`] the rolling
/// hills' grass became about 4000 placements nothing drew, and no cover).
#[allow(clippy::too_many_arguments)]
pub fn place_in(graph: &Graph, registry: &crate::Registry, reg: &evani_core::params::ParamRegistry, feature: &str, at: [f32; 3], build: &Build, opts: &Options, scene: &mut ProcScene) -> Option<Assembly> {
    place_in_near(graph, registry, reg, feature, at, build, opts, None, scene)
}

/// [`place_in`] with its scatter laid only within `near.1` m (plan) of
/// `near.0` (x, z, in the feature's own frame) when given
/// ([`assemble_near`]): a land that runs on kilometres past the square a
/// scene shows keeps its copies on that square, at each link's own density,
/// instead of spending every copy thinly over the whole land (a flown
/// round, 2026-12-08).
#[allow(clippy::too_many_arguments)]
pub fn place_in_near(graph: &Graph, registry: &crate::Registry, reg: &evani_core::params::ParamRegistry, feature: &str, at: [f32; 3], build: &Build, opts: &Options, near: Option<([f32; 2], f32)>, scene: &mut ProcScene) -> Option<Assembly> {
    let g = registry.generate(reg, feature, &scene.style)?;
    let style = scene.style.clone();
    let a = assemble_at(graph, feature, g.output, &mut |f| registry.generate(reg, f, &style).map(|g| g.output), build, opts, near);
    scene.place(feature, at);
    a.place(scene, at);
    Some(a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo;
    use crate::surface::Surface;

    const GREY: Surface = Surface::hex("060003dd9c9c9a5c5c5ee8e6e099001a980099000000005d0000000000000000", 0.6, 0.0);

    /// A 40 m square hill, 10 m high in the middle, as one surfaced part.
    fn hill() -> Output {
        let m = geo::height_grid([40.0, 40.0], 24, |x, z| 10.0 * (1.0 - ((x * x + z * z).sqrt() / 20.0).min(1.0)));
        Output::Parts(vec![Part::surfaced(m, GREY)])
    }

    static SNOW: [Term; 2] = [Term { by: Mask::Height, min: Some(0.6), max: None, scale: 1.0 }, Term { by: Mask::Slope, min: None, max: Some(35.0), scale: 1.0 }];
    static G: Graph = Graph {
        nodes: &[
            Node {
                id: "land",
                edges: &[
                    Edge { block: "material:snow", kind: Kind::Layer(Layer { mask: &SNOW, blend: 0.9, falloff: 0.15, condition: Some("snow") }) },
                    Edge { block: "rocks", kind: Kind::Scatter(Scatter { density: 0.05, scale: [0.5, 1.5], lod: 30.0, impostor: 0.0, slope: [0.0, 90.0], height: [0.0, 1.0], avoid_water: true }) },
                    Edge { block: "sky", kind: Kind::Base(Join::Part) },
                    Edge { block: "boulder", kind: Kind::Base(Join::Merge) },
                    Edge { block: "planned:nothing", kind: Kind::Scatter(Scatter { density: 1.0, scale: [1.0, 1.0], lod: 1.0, impostor: 0.0, slope: [0.0, 90.0], height: [0.0, 1.0], avoid_water: false }) },
                ],
            },
            Node { id: "bare", edges: &[Edge { block: "stone", kind: Kind::Base(Join::Surface) }] },
        ],
    };

    fn kid(f: &str) -> Option<Output> {
        match f {
            "boulder" => Some(Output::Parts(vec![Part::surfaced(geo::segmented_box([1.0; 3], 1), GREY)])),
            "stone" => Some(Output::Parts(vec![Part::surfaced(geo::segmented_box([1.0; 3], 1), GREY)])),
            _ => None,
        }
    }

    #[test]
    fn layers_add_no_mesh_merges_add_no_draw_and_only_scatters_make_instances() {
        let a = assemble(&G, "land", hill(), &mut kid, &Options::default());
        assert_eq!(a.meshes(), 1, "{a:?}");
        assert_eq!(a.material_layers(), vec![vec!["snow"]]);
        let snow = &a.layers[0];
        assert!(snow.drawn && snow.coverage > 0.0 && snow.coverage < 0.5, "{snow:?}");
        assert!(!a.instances.is_empty() && a.instances.iter().all(|i| i.block == "rocks"));
        assert_eq!(a.parts, vec!["sky"]);
        assert!(a.missing.iter().any(|m| m.starts_with("planned:nothing: has no generator")), "{:?}", a.missing);
        let b = assemble(&G, "land", hill(), &mut kid, &Options::default());
        assert_eq!(a, b, "deterministic");
        let none = assemble(&G, "land", hill(), &mut kid, &Options { max_instances: 0, ..Options::default() });
        assert!(none.instances.is_empty());
        let mut scene = ProcScene::default();
        assert_eq!(a.place(&mut scene, [5.0, 0.0, 0.0]), 1 + a.instances.len());
    }

    /// Scatter laid near a point (`assemble_near`, `place_in_near`): every
    /// copy within the reach, at the link's own density there, so a land far
    /// bigger than the part a scene shows keeps its copies on that part.
    #[test]
    fn scatter_near_a_point_stays_within_its_reach_at_its_own_density() {
        let opts = Options { max_instances: 100_000, ..Options::default() };
        let whole = assemble(&G, "land", hill(), &mut kid, &opts);
        let near = assemble_near(&G, "land", hill(), &mut kid, &Build::open(), &opts, ([10.0, 10.0], 6.0));
        assert!(!near.instances.is_empty(), "{near:?}");
        // Triangle middles within 6 m: a copy within a cell (~1.7 m) more.
        assert!(near.instances.iter().all(|i| (i.position[0] - 10.0).hypot(i.position[2] - 10.0) < 6.0 + 2.0), "{:?}", near.instances);
        // About the share of the whole the reach covers (pi 36 of 1600 m2), not all of it.
        assert!(near.instances.len() * 10 < whole.instances.len(), "{} near of {} in all", near.instances.len(), whole.instances.len());
    }

    /// A small ground after a huge one (an 18 km horizon summed before the
    /// square in the middle): weighed by their own areas the square's
    /// triangles are kept to scatter on; by the difference of the running
    /// f32 sum (3.2e8 m2, a step of 32 m2) each read 0 and none was
    /// (2026-12-08, the Gothic hills flown, no trees or hedges at all).
    #[test]
    fn a_small_ground_after_a_huge_one_keeps_its_triangles_near_a_point() {
        let huge = geo::height_grid([18_000.0, 18_000.0], 1, |_, _| 0.0);
        let square = geo::height_grid([2.0, 2.0], 1, |_, _| 0.0);
        let out = Output::Parts(vec![Part::surfaced(huge, GREY), Part::surfaced(square, GREY)]);
        let g = Ground::of(&out);
        let near = g.near([0.0, 0.0], 10.0);
        assert_eq!(near.tris.len(), 2);
        assert!((near.cum.last().copied().unwrap_or(0.0) - 4.0).abs() < 1e-3, "{:?}", near.cum);
        // Why the own areas: the whole ground's running sum gives the
        // square's two triangles no area at all (what every near scatter
        // read before 2026-12-08).
        let n = g.cum.len();
        assert_eq!(n, 4, "{:?}", g.cum);
        let lost = |k: usize| g.cum.get(k).copied().unwrap_or(0.0) - g.cum.get(k - 1).copied().unwrap_or(0.0);
        assert_eq!((lost(n - 2), lost(n - 1)), (0.0, 0.0), "{:?}", g.cum);
    }

    /// The round scenes' path (`assemble_near`, the Gothic hills' rocks,
    /// the mountains', ranges' and grain's copies) scatters on a small
    /// square after a huge ground at the link's own density: before the
    /// owner's decision of 2026-12-08 only the flown builds weighed the
    /// triangles by their own areas, and this square got no copies.
    #[test]
    fn a_round_scene_scatters_its_square_after_a_huge_ground() {
        let huge = geo::height_grid([18_000.0, 18_000.0], 1, |_, _| 0.0);
        let square = geo::height_grid([200.0, 200.0], 100, |_, _| 0.0);
        let land = Output::Parts(vec![Part::surfaced(huge, GREY), Part::surfaced(square, GREY)]);
        let opts = Options { max_instances: 100_000, ..Options::default() };
        let a = assemble_near(&G, "land", land, &mut kid, &Build::open(), &opts, ([0.0, 0.0], 50.0));
        let rocks: Vec<&Instance> = a.instances.iter().filter(|i| i.block == "rocks").collect();
        // 0.05 a m2 over the reach's ~7850 m2: about 390 copies.
        assert!((300..=480).contains(&rocks.len()), "{} rocks", rocks.len());
        assert!(rocks.iter().all(|i| i.position[0].hypot(i.position[2]) < 50.0 + 3.0), "{rocks:?}");
    }

    /// A module-drawn block merged into a parent a module draws (Oceans'
    /// ocean waves): a build that knows the module draws it lists it in
    /// `modules`; an open build, or a block no module draws, is still
    /// reported, and a mesh parent is untouched by the rule.
    #[test]
    fn a_module_block_merges_into_a_module_parent_only_where_a_module_draws_it() {
        static SEA: Graph = Graph {
            nodes: &[Node { id: "ocean", edges: &[Edge { block: "waves", kind: Kind::Base(Join::Merge) }, Edge { block: "sky", kind: Kind::Base(Join::Part) }] }],
        };
        let mut module = |f: &str| (f == "waves").then_some(Output::Module);
        let yes_b = |_: &str| true;
        let waves = |b: &str| b == "waves";
        let built = Build { has: &yes_b, module: &waves, surface: &none, strict: true };
        let a = assemble_in(&SEA, "ocean", Output::Module, &mut module, &built, &Options::default());
        assert_eq!(a.modules, vec!["waves"], "{a:?}");
        assert!(a.missing.is_empty(), "{:?}", a.missing);
        assert_eq!(a.parts, vec!["sky"]);
        let open = assemble(&SEA, "ocean", Output::Module, &mut module, &Options::default());
        assert!(open.modules.is_empty() && open.missing.iter().any(|m| m.starts_with("waves: not merged")), "{open:?}");
        let mesh = assemble_in(&SEA, "ocean", hill(), &mut module, &built, &Options::default());
        assert!(mesh.modules.is_empty() && mesh.missing.iter().any(|m| m.starts_with("waves: not merged")), "{mesh:?}");
    }

    #[test]
    fn a_surface_link_dresses_bare_parts() {
        let m = geo::segmented_box([2.0; 3], 2);
        let out = apply(&G, "bare", Output::Mesh(m), &mut kid);
        let Output::Parts(ps) = out else { panic!("parts") };
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].surface, Some(GREY));
        let same = apply(&G, "no-links", Output::Mesh(geo::segmented_box([2.0; 3], 2)), &mut kid);
        assert!(matches!(same, Output::Mesh(_)));
    }

    #[test]
    fn masks_weigh_terms_with_a_soft_edge() {
        let t = Term { by: Mask::Slope, min: Some(30.0), max: None, scale: 1.0 };
        assert_eq!(term_weight(&t, 10.0, 0.1), 0.0);
        assert_eq!(term_weight(&t, 60.0, 0.1), 1.0);
        assert!((term_weight(&t, 30.0, 0.1) - 0.5).abs() < 1e-6);
        assert_eq!(term_weight(&t, 29.9, 0.0), 0.0);
        let band = Term { by: Mask::Height, min: Some(0.2), max: Some(0.6), scale: 1.0 };
        assert_eq!(term_weight(&band, 0.4, 0.0), 1.0);
        assert_eq!(term_weight(&band, 0.7, 0.0), 0.0);
    }

    /// A load plan builds an item with every block under it: the item is the
    /// one top item, its blocks (through mixes too) are not; an unlinked
    /// asset stays a top item.
    #[test]
    fn the_top_items_of_a_build_are_those_no_other_one_is_built_from() {
        let under = G.under("land");
        for b in ["material:snow", "rocks", "sky", "boulder", "planned:nothing"] {
            assert!(under.contains(&b), "{b} is under land: {under:?}");
        }
        assert!(G.under("rocks").is_empty());
        assert_eq!(G.under("bare"), vec!["stone"]);
        let build: Vec<String> = ["rocks", "land", "sky", "lamp"].iter().map(|s| s.to_string()).collect();
        assert_eq!(G.roots(&build), vec!["land", "lamp"]);
        let one = vec!["rocks".to_string()];
        assert_eq!(G.roots(&one), vec!["rocks"], "a one-asset build (the server's) keeps its asset");
    }
}
