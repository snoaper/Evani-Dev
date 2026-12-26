//! Kit figures (feature `kit-figures`): skinned bodies a kit builds in memory
//! while the game runs and paints with its own code.
//!
//! Models (feature `models`) come from files, one glTF material a part. A game
//! whose crowd is made up as it goes (no two of them alike, each with its own
//! wounds) needs something else: a mesh from memory, a skeleton, a handful of
//! numbers for every body, and shader code of its own that reads them. That is
//! a figure:
//!
//! * [`KitFigures::add_mesh`] takes a [`FigureMesh`]: [`FigureVertex`] records,
//!   16-bit indices and its [`FigurePart`]s (what each is painted with, and its
//!   levels of detail). All meshes share two buffers, so a body that comes or
//!   goes costs its own bytes and nothing else.
//! * [`KitFigures::add_paint`] names the paints. Paint `skin` is the function
//!   `fn figure_skin(f: FigFragment) -> FigSurface` in the kit's code
//!   ([`KitFigures::set_code`]); the engine lights what it returns with the
//!   sun, every lamp with its shadow, the ambient light and the look's fog.
//!   `shaders/kit_figures.wgsl` and `shaders/kit_figures_lit.wgsl` say what a
//!   paint gets and gives, and which other functions the kit may bring.
//! * A paint reads up to [`MAX_TEXTURES`] texture arrays of its own
//!   ([`FigureTexture`]) as `fig_tex0`, `fig_tex1` and so on, and everything
//!   the kit's mesh code reads (`kit_data`, the kit's textures).
//! * Every frame the kit writes each figure's joints and records with
//!   [`KitFigures::push`] and draws it with [`KitFigures::draw`]. They cast into
//!   the sun's and the lamps' shadow maps and the ambient occlusion.
//! * A figure drawn as `hand` (arms, a gun) stands before the camera: it has
//!   its own field of view ([`Hand`]) and never goes into a wall.
//!
//! The GPU side is `gpu/kit_figures.rs`. Games without the feature are byte
//! for byte what they were.

use bytemuck::{Pod, Zeroable};
use evani_core::camera::CameraPose;

use crate::cull::{Planes, inside};
use crate::math::{self, Mat4};
use crate::texture::TexFormat;

#[cfg(any(test, feature = "kit-figures-check"))]
pub mod check;
pub mod pool;

use pool::Pool;

/// Texture arrays a paint can read. With the frame's, the lamps' and the
/// kit's own that is what every WebGPU device can bind at once.
pub const MAX_TEXTURES: usize = 6;
/// Paints a kit can have.
pub const MAX_PAINTS: usize = 64;
/// Levels of detail a part can have.
pub const MAX_LODS: usize = 6;
/// Records (`vec4`) of a draw's header in `fig`.
pub const HEAD: usize = 4;
/// The header's paint number of a figure before the camera has this added.
const HAND: u32 = 64;
/// Vertices and indices the shared buffers hold at most: 256 MiB each, the
/// largest buffer every WebGPU device allows.
const MAX_VERTICES: u32 = (256 << 20) / core::mem::size_of::<FigureVertex>() as u32;
const MAX_INDICES: u32 = (256 << 20) / 2;

/// One vertex of a body at rest, 40 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct FigureVertex {
    /// Position over [`FigureMesh::scale`] (snorm); w is the kit's own.
    pub pos: [i16; 4],
    /// Unit normal, octahedral (snorm).
    pub normal: [i16; 2],
    /// Texture coordinates (unorm).
    pub uv: [u16; 2],
    /// A second pair, up to 4 either way (snorm).
    pub uv2: [i16; 2],
    /// Four numbers of the kit's own, up to 4 either way (snorm).
    pub cut: [i16; 4],
    pub joints: [u8; 4],
    /// Weights (unorm) that add up to 255.
    pub weights: [u8; 4],
    pub color: [u8; 4],
}

fn snorm(v: f32) -> i16 {
    (v.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

fn unorm(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// A unit vector as an octahedral pair.
pub fn octa(n: [f32; 3]) -> [i16; 2] {
    let l = n[0].abs() + n[1].abs() + n[2].abs();
    if l < 1e-12 {
        return [0, 0];
    }
    let (x, y) = (n[0] / l, n[1] / l);
    let sign = |v: f32| if v >= 0.0 { 1.0 } else { -1.0 };
    let (x, y) = if n[2] >= 0.0 { (x, y) } else { ((1.0 - y.abs()) * sign(x), (1.0 - x.abs()) * sign(y)) };
    [snorm(x), snorm(y)]
}

/// Weights that add up to 1 as bytes that add up to 255.
pub fn weights(w: [f32; 4]) -> [u8; 4] {
    let sum = w.iter().map(|v| v.max(0.0)).sum::<f32>();
    if sum <= 1e-6 {
        return [255, 0, 0, 0];
    }
    let mut out = w.map(|v| (v.max(0.0) / sum * 255.0).round() as i32);
    let most = (0..4).max_by_key(|&k| out[k]).unwrap_or(0);
    out[most] += 255 - out.iter().sum::<i32>();
    out.map(|v| v.clamp(0, 255) as u8)
}

impl FigureVertex {
    /// Set the position (metres) for a mesh of `scale`.
    pub fn at(mut self, p: [f32; 3], scale: f32) -> Self {
        let k = 1.0 / scale.max(1e-6);
        [self.pos[0], self.pos[1], self.pos[2]] = p.map(|v| snorm(v * k));
        self
    }

    /// Set the position's spare number (-1 to 1).
    pub fn spare(mut self, v: f32) -> Self {
        self.pos[3] = snorm(v);
        self
    }

    pub fn facing(mut self, n: [f32; 3]) -> Self {
        self.normal = octa(n);
        self
    }

    pub fn uv(mut self, uv: [f32; 2]) -> Self {
        self.uv = uv.map(|v| (v.clamp(0.0, 1.0) * 65535.0).round() as u16);
        self
    }

    pub fn uv2(mut self, uv: [f32; 2]) -> Self {
        self.uv2 = uv.map(|v| snorm(v * 0.25));
        self
    }

    pub fn cut(mut self, c: [f32; 4]) -> Self {
        self.cut = c.map(|v| snorm(v * 0.25));
        self
    }

    pub fn bones(mut self, joints: [u8; 4], w: [f32; 4]) -> Self {
        self.joints = joints;
        self.weights = weights(w);
        self
    }

    pub fn color(mut self, c: [f32; 4]) -> Self {
        self.color = c.map(unorm);
        self
    }
}

/// One paint's share of a mesh.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FigurePart {
    /// The paint ([`KitFigures::add_paint`]).
    pub paint: usize,
    /// `(first index, count)` of each level of detail, the finest first.
    pub lods: Vec<(u32, u32)>,
    /// Casts shadows and occludes.
    pub casts: bool,
}

/// A body, ready to go up.
#[derive(Debug, Clone, Default)]
pub struct FigureMesh {
    /// Metres of a position's 1.0: at least the body's greatest coordinate.
    pub scale: f32,
    pub vertices: Vec<FigureVertex>,
    pub indices: Vec<u16>,
    pub parts: Vec<FigurePart>,
}

impl FigureMesh {
    /// Why the renderer can't take it, if it can't.
    pub fn validate(&self, paints: usize) -> Result<(), String> {
        if !(self.scale.is_finite() && self.scale > 0.0) {
            return Err(format!("scale {}", self.scale));
        }
        if self.vertices.is_empty() || self.vertices.len() > 65_536 {
            return Err(format!("{} vertices (1 to 65,536)", self.vertices.len()));
        }
        if self.parts.is_empty() || self.parts.len() > 32 {
            return Err(format!("{} parts (1 to 32)", self.parts.len()));
        }
        for (k, p) in self.parts.iter().enumerate() {
            if p.paint >= paints {
                return Err(format!("part {k} has paint {} of {paints}", p.paint));
            }
            if p.lods.is_empty() || p.lods.len() > MAX_LODS {
                return Err(format!("part {k} has {} levels of detail (1 to {MAX_LODS})", p.lods.len()));
            }
            if p.lods.iter().any(|&(at, n)| n % 3 != 0 || at as usize + n as usize > self.indices.len()) {
                return Err(format!("part {k} reaches past the {} indices", self.indices.len()));
            }
        }
        let most = self.indices.iter().copied().max().unwrap_or(0);
        if usize::from(most) >= self.vertices.len() {
            return Err(format!("index {most} of {} vertices", self.vertices.len()));
        }
        Ok(())
    }
}

/// A mesh the renderer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FigureId {
    slot: u32,
    turn: u32,
}

/// One paint: a function of the kit's code and what it reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FigurePaint {
    /// Paint `skin` is the kit's function `figure_skin`.
    pub name: String,
    /// Its texture arrays, in the order of `fig_tex0` and on
    /// ([`KitFigures::add_texture`]).
    pub textures: Vec<usize>,
    /// Its edges come from `FigSurface.alpha` (hair, lace), smooth where the
    /// frame has four samples a pixel.
    pub soft: bool,
    /// Draws the back sides of its triangles too.
    pub both_sides: bool,
}

impl FigurePaint {
    pub fn new(name: &str, textures: &[usize]) -> Self {
        Self { name: name.to_owned(), textures: textures.to_vec(), ..Default::default() }
    }

    pub fn soft(mut self) -> Self {
        self.soft = true;
        self
    }

    pub fn both_sides(mut self) -> Self {
        self.both_sides = true;
        self
    }
}

/// A texture array for paints. Every layer is a KTX2 file of the same size and
/// format in the game folder: `<path>.<size>.<bc7|astc|rgba>.ktx2`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FigureTexture {
    pub name: String,
    /// Colours (sRGB), or numbers.
    pub color: bool,
    /// The files, without size and format.
    pub layers: Vec<String>,
    /// `(tier id, pixels a side)`; a tier not listed takes the last.
    pub sizes: Vec<(String, u32)>,
}

impl FigureTexture {
    /// The size it loads at on `tier`.
    pub fn size_for(&self, tier: &str) -> u32 {
        self.sizes.iter().find(|(t, _)| t == tier).or(self.sizes.last()).map_or(0, |(_, s)| *s)
    }

    /// The file of one layer.
    pub fn url(&self, layer: usize, size: u32, format: TexFormat) -> Option<String> {
        Some(format!("{}.{size}.{}.ktx2", self.layers.get(layer)?, format_name(format)))
    }
}

/// The name a format has in a file name.
pub fn format_name(f: TexFormat) -> &'static str {
    match f {
        TexFormat::Astc4x4 => "astc",
        TexFormat::Bc7 => "bc7",
        _ => "rgba",
    }
}

/// One figure in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigureDraw {
    pub mesh: FigureId,
    /// Three rows: from the figure's space to the world, or for a `hand`
    /// figure to the camera's (right, up, back).
    pub place: [[f32; 4]; 3],
    /// Where [`KitFigures::push`] put its joints (three rows each) and its own
    /// records.
    pub joints: u32,
    pub records: u32,
    /// Which parts draw: bit `k` is part `k`.
    pub parts: u32,
    /// Level of detail in the picture and in the depth passes.
    pub lod: usize,
    pub far_lod: usize,
    /// Has holes or lost limbs: the depth passes ask the kit's `figure_gone`.
    pub open: bool,
    /// A ball round all of it, in the world.
    pub ball: [f32; 4],
    /// Held before the camera; casts nothing, and a lamp right at the eye (a
    /// torch in the other hand) passes it by.
    pub hand: bool,
    /// Casts shadows.
    pub casts: bool,
    /// The same number as in the last frame says that nothing about it changed,
    /// so shadow maps with it stay as they are: a number of its own for every
    /// figure and pose. 0: it moves.
    pub still: u64,
}

/// How `hand` figures are seen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hand {
    pub fov_y_deg: f32,
    pub near: f32,
}

impl Default for Hand {
    fn default() -> Self {
        Self { fov_y_deg: 50.0, near: 0.02 }
    }
}

impl Hand {
    /// The hand's own view: from the same place the same way as `cam`.
    pub fn view_proj(&self, cam: &CameraPose, aspect: f32) -> Mat4 {
        let proj = math::perspective(self.fov_y_deg.clamp(1.0, 170.0).to_radians(), aspect, self.near.max(1e-4), HAND_FAR);
        math::mul(&proj, &math::look_at(cam.eye, cam.target, cam.up))
    }
}

/// Far plane of the hand's view, metres.
const HAND_FAR: f32 = 20.0;

/// Three rows from the camera's space (right, up, back) to the world.
pub fn camera_rows(cam: &CameraPose) -> [[f32; 4]; 3] {
    // The view matrix's rotation, column by column, is the inverse's rows.
    let v = math::look_at(cam.eye, cam.target, cam.up);
    core::array::from_fn(|k| [v[k * 4], v[k * 4 + 1], v[k * 4 + 2], cam.eye[k]])
}

/// Where a mesh lies in the shared buffers.
#[derive(Debug, Clone, Default)]
struct Held {
    turn: u32,
    live: bool,
    vertices: (u32, u32),
    indices: (u32, u32),
    scale: f32,
    parts: Vec<FigurePart>,
}

/// Bytes on their way to the GPU: the first vertex or index they go to.
#[derive(Debug, Clone)]
pub struct Upload {
    pub vertices: (u32, Vec<FigureVertex>),
    pub indices: (u32, Vec<u16>),
}

/// One draw of one part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    pub paint: usize,
    /// Its header, which is its instance number.
    pub head: u32,
    pub base_vertex: i32,
    /// Index ranges in the picture and in the depth passes (count 0: none).
    pub lit: (u32, u32),
    pub far: (u32, u32),
    pub open: bool,
    pub hand: bool,
    /// On screen.
    pub seen: bool,
    /// Its part casts, so it occludes too.
    pub solid: bool,
    pub ball: [f32; 4],
    /// Changes with its shadow.
    pub hash: u64,
}

/// A kit's figures (a world resource the renderer inserts with the feature).
#[derive(Debug, Default)]
pub struct KitFigures {
    shared: String,
    paint_code: String,
    code_turn: u64,
    paints: Vec<FigurePaint>,
    textures: Vec<FigureTexture>,
    /// Formats the game's files come in, the best first.
    formats: Vec<TexFormat>,
    held: Vec<Held>,
    spare: Vec<u32>,
    vertices: Pool,
    indices: Pool,
    uploads: Vec<Upload>,
    draws: Vec<FigureDraw>,
    records: Vec<[f32; 4]>,
    frame: u64,
    pub hand: Hand,
    /// Texture layers on the GPU, and how many there are to load.
    pub(crate) loaded: (usize, usize),
    /// Every paint drawn so far has its pipeline.
    pub(crate) painted: bool,
}

impl KitFigures {
    /// The kit's code: `shared` also goes into the depth passes (it may read
    /// `fig`, the textures and `kit_data`, nothing of the frame), `paints` only
    /// into the picture's.
    pub fn set_code(&mut self, shared: &str, paints: &str) {
        if self.shared != shared || self.paint_code != paints {
            self.shared = shared.to_owned();
            self.paint_code = paints.to_owned();
            self.code_turn += 1;
        }
    }

    pub fn code(&self) -> (&str, &str, u64) {
        (&self.shared, &self.paint_code, self.code_turn)
    }

    pub fn add_texture(&mut self, t: FigureTexture) -> usize {
        self.textures.push(t);
        self.textures.len() - 1
    }

    pub fn textures(&self) -> &[FigureTexture] {
        &self.textures
    }

    /// The formats the game's files come in, the best first (BC7 and RGBA8
    /// unless said).
    pub fn set_formats(&mut self, f: &[TexFormat]) {
        self.formats = f.to_vec();
    }

    pub fn formats(&self) -> &[TexFormat] {
        if self.formats.is_empty() { &[TexFormat::Bc7, TexFormat::Rgba] } else { &self.formats }
    }

    pub fn add_paint(&mut self, p: FigurePaint) -> Result<usize, String> {
        if self.paints.len() >= MAX_PAINTS {
            return Err(format!("figure paint {}: there is room for {MAX_PAINTS}", p.name));
        }
        if p.textures.len() > MAX_TEXTURES || p.textures.iter().any(|&t| t >= self.textures.len()) {
            return Err(format!("figure paint {}: textures {:?} (up to {MAX_TEXTURES} of the {} added)", p.name, p.textures, self.textures.len()));
        }
        self.paints.push(p);
        self.code_turn += 1;
        Ok(self.paints.len() - 1)
    }

    pub fn paints(&self) -> &[FigurePaint] {
        &self.paints
    }

    /// Texture layers loaded, and how many there are.
    pub fn loaded(&self) -> (usize, usize) {
        self.loaded
    }

    /// Everything a figure needs is there: all textures, and a pipeline for
    /// every paint that was drawn so far.
    pub fn ready(&self) -> bool {
        self.painted && self.loaded.0 >= self.loaded.1
    }

    /// Hold a mesh. It can be drawn in the same frame.
    pub fn add_mesh(&mut self, mesh: FigureMesh) -> Result<FigureId, String> {
        mesh.validate(self.paints.len()).map_err(|e| format!("figure mesh: {e}"))?;
        let FigureMesh { scale, vertices, mut indices, mut parts } = mesh;
        // The GPU takes writes of four bytes, two indices.
        if indices.len() % 2 == 1 {
            indices.push(0);
        }
        let (nv, ni) = (vertices.len() as u32, indices.len() as u32);
        let Some(v) = self.vertices.take(nv, MAX_VERTICES) else {
            return Err("figure mesh: no room for its vertices".into());
        };
        let Some(i) = self.indices.take(ni, MAX_INDICES) else {
            self.vertices.give(v, nv);
            return Err("figure mesh: no room for its indices".into());
        };
        for l in parts.iter_mut().flat_map(|p| p.lods.iter_mut()) {
            l.0 += i;
        }
        let slot = self.spare.pop().unwrap_or_else(|| {
            self.held.push(Held::default());
            self.held.len() as u32 - 1
        });
        let h = &mut self.held[slot as usize];
        *h = Held { turn: h.turn + 1, live: true, vertices: (v, nv), indices: (i, ni), scale, parts };
        let id = FigureId { slot, turn: h.turn };
        self.uploads.push(Upload { vertices: (v, vertices), indices: (i, indices) });
        Ok(id)
    }

    fn mesh(&self, id: FigureId) -> Option<&Held> {
        self.held.get(id.slot as usize).filter(|h| h.live && h.turn == id.turn)
    }

    /// Let a mesh go. Its id draws nothing from now on.
    pub fn remove_mesh(&mut self, id: FigureId) {
        if self.mesh(id).is_none() {
            return;
        }
        let h = &mut self.held[id.slot as usize];
        h.live = false;
        let (v, i) = (h.vertices, h.indices);
        self.vertices.give(v.0, v.1);
        self.indices.give(i.0, i.1);
        self.spare.push(id.slot);
        // One that never went up must not land on what comes there next.
        self.uploads.retain(|u| u.vertices.0 != v.0 || u.vertices.1.len() as u32 != v.1);
    }

    /// Triangles of a mesh's finest level, for a kit that keeps a budget.
    pub fn triangles(&self, id: FigureId) -> u32 {
        self.mesh(id).map_or(0, |h| h.parts.iter().map(|p| p.lods[0].1 / 3).sum())
    }

    /// Write joints or records for this frame. Returns where they start.
    pub fn push(&mut self, records: &[[f32; 4]]) -> u32 {
        let at = self.records.len() as u32;
        self.records.extend_from_slice(records);
        at
    }

    /// Room for `n` records of this frame, to be filled in place.
    pub fn push_with(&mut self, n: usize, fill: impl FnOnce(&mut [[f32; 4]])) -> u32 {
        let at = self.records.len();
        self.records.resize(at + n, [0.0; 4]);
        fill(&mut self.records[at..]);
        at as u32
    }

    pub fn draw(&mut self, d: FigureDraw) {
        self.draws.push(d);
    }

    /// Figures drawn this frame so far.
    pub fn draws(&self) -> &[FigureDraw] {
        &self.draws
    }

    /// Units the shared buffers must hold: vertices, indices.
    pub fn sizes(&self) -> (u32, u32) {
        (self.vertices.size(), self.indices.size())
    }

    /// The meshes that came since the last frame.
    pub fn take_uploads(&mut self) -> Vec<Upload> {
        core::mem::take(&mut self.uploads)
    }

    /// This frame's figures as the GPU gets them: every draw's header, then
    /// the records, into `data`; the draws themselves into `runs`, by paint
    /// and near to far. `eye` and `views` are the cameras'. `camera` turns a
    /// hand figure's place into the world. Clears the frame.
    pub fn pack(&mut self, eye: [f32; 3], views: &[Planes], camera: &[[f32; 4]; 3], data: &mut Vec<[f32; 4]>, runs: &mut Vec<Run>) {
        runs.clear();
        data.clear();
        self.frame += 1;
        let draws = core::mem::take(&mut self.draws);
        let mut heads: Vec<[[f32; 4]; HEAD]> = Vec::with_capacity(draws.len() * 4);
        for (at, d) in draws.iter().enumerate() {
            let Some(h) = self.mesh(d.mesh) else { continue };
            let seen = d.hand || views.iter().any(|v| inside(v, [d.ball[0], d.ball[1], d.ball[2]], d.ball[3]));
            let casts = d.casts && !d.hand;
            if !seen && !casts {
                continue;
            }
            let place = if d.hand { turn(camera, &d.place) } else { d.place };
            let hash = if d.still != 0 { mix(d.still, 0) } else { mix(self.frame, at as u64 + 1) };
            for (k, p) in h.parts.iter().enumerate() {
                if k < 32 && d.parts & (1 << k) == 0 {
                    continue;
                }
                let level = |want: usize| p.lods.get(want.min(p.lods.len() - 1)).copied().unwrap_or((0, 0));
                let (lit, far) = (level(d.lod), if casts && p.casts { level(d.far_lod) } else { (0, 0) });
                if (!seen || lit.1 == 0) && far.1 == 0 {
                    continue;
                }
                let head = heads.len() as u32;
                let paint = p.paint as u32 + if d.hand { HAND } else { 0 };
                heads.push([place[0], place[1], place[2], [d.joints as f32, d.records as f32, h.scale, paint as f32]]);
                runs.push(Run {
                    paint: p.paint,
                    head,
                    base_vertex: h.vertices.0 as i32,
                    lit: if seen { lit } else { (0, 0) },
                    far,
                    open: d.open,
                    hand: d.hand,
                    seen,
                    solid: p.casts && !d.hand,
                    ball: d.ball,
                    hash: mix(hash, k as u64 + 1),
                });
            }
        }
        // The records follow the headers.
        let base = (heads.len() * HEAD) as f32;
        for h in &mut heads {
            h[3][0] += base;
            h[3][1] += base;
        }
        data.extend(heads.into_iter().flatten());
        data.append(&mut self.records);
        let far = |r: &Run| {
            let v = [r.ball[0] - eye[0], r.ball[1] - eye[1], r.ball[2] - eye[2]];
            v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
        };
        runs.sort_by(|a, b| (b.hand, a.paint).cmp(&(a.hand, b.paint)).then(far(a).total_cmp(&far(b))));
    }

    /// Forget this frame's draws (a frame that is not drawn).
    pub fn clear(&mut self) {
        self.draws.clear();
        self.records.clear();
    }
}

/// `a` after `b`, both three rows of four.
fn turn(a: &[[f32; 4]; 3], b: &[[f32; 4]; 3]) -> [[f32; 4]; 3] {
    core::array::from_fn(|r| core::array::from_fn(|c| a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + if c == 3 { a[r][3] } else { 0.0 }))
}

/// Two numbers into one that changes with either.
fn mix(a: u64, b: u64) -> u64 {
    let x = (a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^ (x >> 29)
}

const HEAD_WGSL: &str = include_str!("../shaders/kit_figures.wgsl");
const LIT_WGSL: &str = include_str!("../shaders/kit_figures_lit.wgsl");
#[cfg(feature = "lamps")]
const LAMPS_WGSL: &str = include_str!("../shaders/kit_figures_lamps.wgsl");
#[cfg(not(feature = "lamps"))]
const LAMPS_WGSL: &str = "\nfn fig_lamps(f: FigFragment, s: FigSurface, side: vec3<f32>) -> vec3<f32> {\n    return vec3<f32>(0.0);\n}\n";
const DEPTH_WGSL: &str = include_str!("../shaders/kit_figures_depth.wgsl");
/// The ambient light on a figure. The occlusion is the room's, at the pixel: a
/// figure before the camera takes none of it.
#[cfg(feature = "ambient")]
const AMBIENT_WGSL: &str = "\nfn fig_ambient(n: vec3<f32>, frag: vec4<f32>, hand: bool) -> vec3<f32> {\n    if (hand) {\n        return frame.ambient.rgb;\n    }\n    return amb_diffuse(n, frag);\n}\n";
#[cfg(not(feature = "ambient"))]
const AMBIENT_WGSL: &str = "\nfn fig_ambient(n: vec3<f32>, frag: vec4<f32>, hand: bool) -> vec3<f32> {\n    return frame.ambient.rgb;\n}\n";
/// Paints sample and take slopes wherever they like, as in other engines.
const FREE: &str = "diagnostic(off, derivative_uniformity);\n";

/// What the kit's code leaves out.
const DEFAULTS: [(&str, &str); 3] = [
    ("fn figure_point(", "\nfn figure_point(paint: u32, figure: u32, p: ptr<function, FigPoint>) -> bool {\n    return true;\n}\n"),
    ("fn figure_gone(", "\nfn figure_gone(paint: u32, figure: u32, p: FigPoint) -> bool {\n    return false;\n}\n"),
    ("fn figure_light(", "\nfn figure_light(s: FigSurface, to: vec3<f32>, view: vec3<f32>, light: vec3<f32>, gloss: f32) -> vec3<f32> {\n    return fig_plain_light(s, to, view, light, gloss);\n}\n"),
];

/// The picture's module: `forward` is the engine's forward module as the
/// meshes draw with it. Each paint has the entry point [`entry`] names.
pub fn lit_source(forward: &str, shared: &str, paint_code: &str, paints: &[FigurePaint]) -> String {
    let mut out = String::with_capacity(forward.len() + shared.len() + paint_code.len() + 16_384);
    for part in [FREE, forward, "\n", HEAD_WGSL, LIT_WGSL, AMBIENT_WGSL, LAMPS_WGSL, shared, "\n", paint_code, "\n"] {
        out.push_str(part);
    }
    for (name, code) in DEFAULTS {
        if !shared.contains(name) && !paint_code.contains(name) {
            out.push_str(code);
        }
    }
    for p in paints {
        let n = &p.name;
        if p.soft {
            out.push_str(&format!(
                "\n@fragment\nfn fig_fs_{n}(in: FigOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {{\n    let f = fig_fragment(in, front);\n    let s = figure_{n}(f);\n    if (s.alpha < 0.5) {{\n        discard;\n    }}\n    return fig_finish(f, s);\n}}\n@fragment\nfn fig_fs4_{n}(in: FigOut, @builtin(front_facing) front: bool) -> FigEdge {{\n    let f = fig_fragment(in, front);\n    let s = figure_{n}(f);\n    let mask = fig_cover(s.alpha, in.pos);\n    if (mask == 0u) {{\n        discard;\n    }}\n    return FigEdge(fig_finish(f, s), mask);\n}}\n"
            ));
        } else {
            out.push_str(&format!("\n@fragment\nfn fig_fs_{n}(in: FigOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {{\n    let f = fig_fragment(in, front);\n    return fig_finish(f, figure_{n}(f));\n}}\n"));
        }
    }
    out
}

/// The fragment entry point of a paint at one or four samples a pixel.
pub fn entry(p: &FigurePaint, four: bool) -> String {
    format!("fig_fs{}_{}", if p.soft && four { "4" } else { "" }, p.name)
}

/// The depth module (shadow maps, ambient occlusion).
pub fn depth_source(shared: &str) -> String {
    let mut out = String::with_capacity(shared.len() + 16_384);
    for part in [FREE, crate::kit_material::BINDING_WGSL, HEAD_WGSL, shared, "\n", DEPTH_WGSL] {
        out.push_str(part);
    }
    for (name, code) in &DEFAULTS[..2] {
        if !shared.contains(name) {
            out.push_str(code);
        }
    }
    out
}

/// Whether the kit cuts holes into what its figures cast.
pub fn has_holes(shared: &str) -> bool {
    shared.contains(DEFAULTS[1].0)
}

#[cfg(test)]
mod tests;
