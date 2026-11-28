//! The generator registry interface (feature `manifest`, off by default:
//! no game turns it on, so no game download carries it; docs/COMMONS_REGISTRY.md).
//!
//! Evani.commons' catalogue (catalog/procedural/library.json) is the one
//! registry of procedural capabilities. This module is its code half: the five
//! standard steps every tool uses on any compiled-in generator, in-process,
//! with no second registry:
//!
//! 1. **discover** ([`discover`], [`describe`]): each generator's code
//!    manifest: its key, category, name, CPU or GPU path, native styles and
//!    its typed parameter schema (the registry's seed first).
//! 2. **configure** ([`configure`]): values from a caller's settings, checked
//!    against that schema. An unknown name, a wrong type, a value that isn't
//!    finite, one outside its limits or a fraction for a whole-number setting
//!    is **refused** (the live params clamp; a registry caller is told).
//! 3. **execute** ([`execute`]): the same `generate` call
//!    [`crate::Registry::generate_at`] makes, from the configured values (the
//!    seed is the `seed` value), at a style and a mesh density (a quality
//!    profile: [`density_of`]).
//! 4. **validate** ([`check`]): the objective checks of one output: counts,
//!    indices, finite positions, degenerate triangles, normals, uvs, the
//!    ground line and whether its surfaced parts write a GLB.
//! 5. **reproduce** ([`fingerprint`], [`compare`], [`reproduce`]): the
//!    structural fingerprint of an output and the documented tolerance
//!    ([`Tolerance::STRUCTURAL`]) the same version, settings and seed must
//!    meet again: the part count and every part's triangle and vertex
//!    counts exactly, bounds, area and centroid within a small relative
//!    tolerance (never exact bytes).
//!
//! Pure Rust over the lightweight mesh type: no renderer, GPU, clock or
//! random source (the generators are deterministic: seeded hashes only).

use crate::asset::{Output, Path, ProcAsset};
use crate::registry::Registry;
use crate::spec::{ParamSpec, SpecKind, Value, Values};
use crate::style::{REALISM, STYLES};

/// The generator interface version a catalogue manifest names as `compat.api`.
pub const API: &str = "evani-procedural/1";

/// The code half of one generator's manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct CodeManifest {
    /// Its library key and Cargo feature (`trees-oak-trees`).
    pub feature: String,
    pub category: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    pub path: Path,
    /// The art styles it builds natively (others fall back to Realism).
    pub styles: Vec<&'static str>,
    /// Its parameter schema: the registry's own (`seed` for a CPU asset) first.
    pub params: Vec<ParamSpec>,
    pub api: &'static str,
}

/// The code manifest of every compiled-in generator.
pub fn discover(r: &Registry) -> Vec<CodeManifest> {
    r.assets().map(code_manifest).collect()
}

/// The code manifest of one compiled-in generator.
pub fn describe(r: &Registry, feature: &str) -> Option<CodeManifest> {
    r.get(feature).map(code_manifest)
}

fn code_manifest(a: &dyn ProcAsset) -> CodeManifest {
    let i = a.info();
    CodeManifest { feature: i.feature(), category: i.category, id: i.id, name: i.name, path: i.path, styles: a.styles().to_vec(), params: Registry::specs(a), api: API }
}

/// A parameter schema as canonical text, one line per setting
/// (`name|num|default|min|max|step|unit` or `name|color|r,g,b`, numbers as
/// f32's shortest form): the same text from the code and from a catalogue
/// snapshot means the same schema.
pub fn schema_lines(params: &[ParamSpec]) -> String {
    let mut s = String::new();
    for p in params {
        match p.kind {
            SpecKind::Num { default, min, max, step, unit } => s.push_str(&format!("{}|num|{default:?}|{min:?}|{max:?}|{step:?}|{unit}\n", p.name)),
            SpecKind::Color(c) => s.push_str(&format!("{}|color|{:?},{:?},{:?}\n", p.name, c[0], c[1], c[2])),
        }
    }
    s
}

/// One refused setting.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub param: String,
    pub why: String,
}

/// Whether a number setting takes whole numbers only (a count: step 1).
pub fn whole(p: &ParamSpec) -> bool {
    matches!(p.kind, SpecKind::Num { step, .. } if step == 1.0)
}

/// Values from `given` over the schema's defaults, or every problem found.
pub fn configure(specs: &[ParamSpec], given: &[(&str, Value)]) -> Result<Values, Vec<Problem>> {
    let mut v = Values::defaults(specs);
    let mut bad = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for (name, val) in given {
        let mut no = |why: String| bad.push(Problem { param: (*name).to_string(), why });
        if seen.contains(name) {
            no("given twice".into());
            continue;
        }
        seen.push(*name);
        let Some(s) = specs.iter().find(|s| s.name == *name) else {
            no(format!("no such setting (this generator has: {})", specs.iter().map(|s| s.name).collect::<Vec<_>>().join(", ")));
            continue;
        };
        match (s.kind, *val) {
            (SpecKind::Num { min, max, .. }, Value::F32(x)) => {
                if !x.is_finite() {
                    no("not a finite number".into());
                } else if x < min || x > max {
                    no(format!("{x} is outside its limits {min}..{max}"));
                } else if whole(s) && x.fract() != 0.0 {
                    no(format!("{x}: a whole number is needed"));
                } else {
                    v.set(s.name, Value::F32(x));
                }
            }
            (SpecKind::Color(_), Value::Color(c)) => {
                if c.iter().any(|x| !x.is_finite() || !(0.0..=1.0).contains(x)) {
                    no(format!("{c:?}: each channel must be a linear value 0..1"));
                } else {
                    v.set(s.name, Value::Color(c));
                }
            }
            (SpecKind::Num { .. }, Value::Color(_)) => no("a number is needed, not a colour".into()),
            (SpecKind::Color(_), Value::F32(_)) => no("a colour [r, g, b] is needed, not a number".into()),
        }
    }
    if bad.is_empty() { Ok(v) } else { Err(bad) }
}

/// The mesh density of a quality profile: `low`, `medium`, `high` (the
/// tiers' own, [`crate::detail::Density::for_tier`]), or `custom` with its
/// own density (0.1..2, as [`Values::with_density`] holds it). None: no such
/// profile, or a custom density out of range.
pub fn density_of(profile: &str, custom: Option<f32>) -> Option<f32> {
    match profile {
        "low" | "medium" | "high" => Some(crate::detail::Density::for_tier(profile)),
        "custom" => custom.filter(|d| d.is_finite() && (0.1..=2.0).contains(d)),
        _ => None,
    }
}

/// One generation through the registry interface.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub feature: String,
    /// The style it was made in, and whether the wanted one fell back to Realism.
    pub style: &'static str,
    pub fallback: bool,
    pub seed: u64,
    pub density: f32,
    pub output: Output,
}

/// Generate `feature` from configured `values` (the seed is its `seed`
/// value) in `style` at mesh density `density`: exactly what
/// [`Registry::generate_at`] makes from the same live values.
pub fn execute(r: &Registry, feature: &str, values: &Values, style: &str, density: f32) -> Option<Run> {
    let a = r.get(feature)?;
    let seed = values.f("seed").max(0.0) as u64;
    let v = values.clone().with_density(density);
    let (style, fallback) = crate::style::resolve(a.styles(), style);
    let style = STYLES.iter().copied().find(|s| *s == style).unwrap_or(REALISM);
    Some(Run { feature: feature.to_string(), style, fallback, seed, density: v.density(), output: a.generate(&v, seed, style) })
}

/// The objective checks of one output (no score, no judgement of looks).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Objective {
    /// The wrapped engine module draws it (a GPU asset): nothing to count.
    pub module: bool,
    pub parts: u32,
    pub triangles: u64,
    pub vertices: u64,
    /// Indices past the vertices, or an index list that isn't whole triangles.
    pub bad_indices: u64,
    /// Positions or normals that aren't finite numbers.
    pub non_finite: u64,
    /// Triangles with a repeated corner or (next to) no area.
    pub degenerate: u64,
    /// Normals more than 1% off unit length.
    pub bad_normals: u64,
    /// Parts with their own uvs whose count isn't their vertex count, and uvs that aren't finite.
    pub uv_mismatched_parts: u32,
    pub uv_non_finite: u64,
    pub surfaced_parts: u32,
    /// The surfaced parts wrote a GLB (none surfaced: true).
    pub glb_ok: bool,
    /// The lowest point is under the ground line (y < -1 mm).
    pub below_ground: bool,
    pub bounds: Option<([f32; 3], [f32; 3])>,
    /// What its meshes take in memory (positions and normals, indices, uvs), in bytes.
    pub mesh_bytes: u64,
}

impl Objective {
    /// Its problems in plain words under the limits: at most `max_degenerate`
    /// of the triangles degenerate (a fraction), at most `budget` triangles.
    pub fn problems(&self, max_degenerate: f64, budget: Option<u64>) -> Vec<String> {
        let mut p = Vec::new();
        if self.module {
            return p;
        }
        if self.triangles == 0 {
            p.push("no triangles".into());
        }
        if self.bad_indices > 0 {
            p.push(format!("{} indices past the vertices or not whole triangles", self.bad_indices));
        }
        if self.non_finite > 0 {
            p.push(format!("{} positions or normals not finite", self.non_finite));
        }
        if self.triangles > 0 && self.degenerate as f64 > max_degenerate * self.triangles as f64 {
            p.push(format!("{} degenerate triangles of {} (the limit is {:.3}%)", self.degenerate, self.triangles, max_degenerate * 100.0));
        }
        if self.bad_normals > 0 {
            p.push(format!("{} normals off unit length", self.bad_normals));
        }
        if self.uv_mismatched_parts > 0 || self.uv_non_finite > 0 {
            p.push(format!("{} parts with a uv count off their vertices, {} uvs not finite", self.uv_mismatched_parts, self.uv_non_finite));
        }
        if !self.glb_ok {
            p.push("its surfaced parts wrote no GLB".into());
        }
        if self.below_ground {
            p.push("it reaches under the ground line".into());
        }
        if let Some(b) = budget.filter(|b| self.triangles > *b) {
            p.push(format!("{} triangles: over its budget of {b}", self.triangles));
        }
        p
    }
}

fn sub(a: [f32; 6], b: [f32; 6]) -> [f64; 3] {
    [f64::from(a[0] - b[0]), f64::from(a[1] - b[1]), f64::from(a[2] - b[2])]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// The meshes of an output with their parts' uvs and surfaces.
/// One mesh with its part's uvs, surface and material.
type Piece<'a> = (&'a crate::geo::Mesh, &'a [[f32; 2]], Option<&'a crate::surface::Surface>, &'static str);

fn pieces(o: &Output) -> Vec<Piece<'_>> {
    match o {
        Output::Mesh(m) => vec![(m, &[][..], None, "")],
        Output::Parts(ps) => ps.iter().map(|p| (&p.mesh, p.uvs.as_slice(), p.surface.as_ref(), p.material)).collect(),
        Output::Module => Vec::new(),
    }
}

/// The objective checks of `o`.
pub fn check(o: &Output) -> Objective {
    if matches!(o, Output::Module) {
        return Objective { module: true, glb_ok: true, ..Objective::default() };
    }
    let mut r = Objective { glb_ok: true, bounds: o.bounds(), ..Objective::default() };
    let diag = r.bounds.map_or(1.0, |(lo, hi)| norm([f64::from(hi[0] - lo[0]), f64::from(hi[1] - lo[1]), f64::from(hi[2] - lo[2])]).max(1e-6));
    // A triangle under a millionth of the size squared has no area to speak of.
    let tiny = (diag * 1e-6) * (diag * 1e-6);
    let mut surfaced: Vec<(&crate::geo::Mesh, &crate::surface::Surface, &[[f32; 2]])> = Vec::new();
    for (m, uvs, surface, _) in pieces(o) {
        r.parts += 1;
        r.vertices += m.vertices.len() as u64;
        r.triangles += u64::from(m.triangles());
        r.mesh_bytes += (m.vertices.len() * 24 + m.indices.len() * 4 + uvs.len() * 8) as u64;
        r.bad_indices += (m.indices.len() % 3) as u64;
        let n = m.vertices.len();
        r.bad_indices += m.indices.iter().filter(|&&i| i as usize >= n).count() as u64;
        for v in &m.vertices {
            if v.iter().any(|x| !x.is_finite()) {
                r.non_finite += 1;
            } else if (norm([f64::from(v[3]), f64::from(v[4]), f64::from(v[5])]) - 1.0).abs() > 0.01 {
                r.bad_normals += 1;
            }
        }
        for t in m.indices.as_chunks::<3>().0 {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            if a >= n || b >= n || c >= n {
                continue;
            }
            if a == b || b == c || a == c || norm(cross(sub(m.vertices[b], m.vertices[a]), sub(m.vertices[c], m.vertices[a]))) * 0.5 <= tiny {
                r.degenerate += 1;
            }
        }
        if !uvs.is_empty() && uvs.len() != n {
            r.uv_mismatched_parts += 1;
        }
        r.uv_non_finite += uvs.iter().filter(|u| u.iter().any(|x| !x.is_finite())).count() as u64;
        if let Some(s) = surface {
            r.surfaced_parts += 1;
            surfaced.push((m, s, uvs));
        }
    }
    if !surfaced.is_empty() {
        r.glb_ok = crate::surface::glb_given(&surfaced).is_some_and(|b| b.len() > 12 && b.starts_with(b"glTF"));
    }
    r.below_ground = r.bounds.is_some_and(|(lo, _)| lo[1] < -1e-3);
    r
}

/// One part's structural fingerprint.
#[derive(Debug, Clone, PartialEq)]
pub struct PartPrint {
    pub triangles: u32,
    pub vertices: u32,
    pub material: &'static str,
    pub surfaced: bool,
    pub uvs: u32,
    pub area: f64,
    pub bounds: ([f32; 3], [f32; 3]),
}

/// The structural fingerprint of an output: what "the same output" means
/// for reproduction (counts and shape, never bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct Fingerprint {
    pub module: bool,
    pub parts: Vec<PartPrint>,
    pub triangles: u64,
    pub vertices: u64,
    pub area: f64,
    /// The area-weighted centre of its triangles.
    pub centroid: [f64; 3],
    pub bounds: Option<([f32; 3], [f32; 3])>,
}

/// How close a reproduction must be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerance {
    /// Lengths (bounds, centroid): this fraction of the bounding diagonal.
    pub length: f64,
    /// Areas: this fraction of the area.
    pub area: f64,
}

impl Tolerance {
    /// The documented tolerance: counts exactly; bounds and centroid within
    /// 0.01% of the bounding diagonal; areas within 0.01%. The generators are
    /// deterministic, so a reproduction on the same build is equal; the
    /// slack is for the last bits of floating point on another compiler or
    /// device, never for a different shape.
    pub const STRUCTURAL: Tolerance = Tolerance { length: 1e-4, area: 1e-4 };
}

fn tri_area_centroid(m: &crate::geo::Mesh) -> (f64, [f64; 3]) {
    let (mut area, mut c) = (0.0, [0.0f64; 3]);
    let n = m.vertices.len();
    for t in m.indices.as_chunks::<3>().0 {
        let (a, b, cc) = (t[0] as usize, t[1] as usize, t[2] as usize);
        if a >= n || b >= n || cc >= n {
            continue;
        }
        let (va, vb, vc) = (m.vertices[a], m.vertices[b], m.vertices[cc]);
        let ar = norm(cross(sub(vb, va), sub(vc, va))) * 0.5;
        area += ar;
        for (k, ck) in c.iter_mut().enumerate() {
            *ck += ar * f64::from(va[k] + vb[k] + vc[k]) / 3.0;
        }
    }
    (area, c)
}

/// The fingerprint of `o`.
pub fn fingerprint(o: &Output) -> Fingerprint {
    let mut f = Fingerprint { module: matches!(o, Output::Module), parts: Vec::new(), triangles: 0, vertices: 0, area: 0.0, centroid: [0.0; 3], bounds: o.bounds() };
    let mut c = [0.0f64; 3];
    for (m, uvs, surface, material) in pieces(o) {
        let (area, pc) = tri_area_centroid(m);
        f.triangles += u64::from(m.triangles());
        f.vertices += m.vertices.len() as u64;
        f.area += area;
        for (ck, p) in c.iter_mut().zip(pc) {
            *ck += p;
        }
        let bounds = if m.vertices.is_empty() { ([0.0; 3], [0.0; 3]) } else { crate::geo::bounds(m) };
        f.parts.push(PartPrint { triangles: m.triangles(), vertices: m.vertices.len() as u32, material, surfaced: surface.is_some(), uvs: uvs.len() as u32, area, bounds });
    }
    if f.area > 0.0 {
        f.centroid = [c[0] / f.area, c[1] / f.area, c[2] / f.area];
    }
    f
}

/// Where `got` differs from `want` beyond `tol` (empty: the same output).
pub fn compare(want: &Fingerprint, got: &Fingerprint, tol: Tolerance) -> Vec<String> {
    let mut d = Vec::new();
    if want.module != got.module {
        d.push(format!("drawn by a module: {} then {}", want.module, got.module));
    }
    if want.parts.len() != got.parts.len() {
        d.push(format!("{} parts then {}", want.parts.len(), got.parts.len()));
        return d;
    }
    let diag = want.bounds.map_or(1.0, |(lo, hi)| norm([f64::from(hi[0] - lo[0]), f64::from(hi[1] - lo[1]), f64::from(hi[2] - lo[2])]).max(1e-6));
    let len_ok = |a: f32, b: f32| (f64::from(a) - f64::from(b)).abs() <= tol.length * diag;
    let area_ok = |a: f64, b: f64| (a - b).abs() <= tol.area * a.abs().max(1e-9);
    let box_ok = |a: ([f32; 3], [f32; 3]), b: ([f32; 3], [f32; 3])| (0..3).all(|k| len_ok(a.0[k], b.0[k]) && len_ok(a.1[k], b.1[k]));
    for (i, (a, b)) in want.parts.iter().zip(&got.parts).enumerate() {
        if (a.triangles, a.vertices, a.uvs) != (b.triangles, b.vertices, b.uvs) {
            d.push(format!("part {i}: {} triangles, {} vertices, {} uvs then {}, {}, {}", a.triangles, a.vertices, a.uvs, b.triangles, b.vertices, b.uvs));
        }
        if (a.material, a.surfaced) != (b.material, b.surfaced) {
            d.push(format!("part {i}: material `{}` (surfaced {}) then `{}` ({})", a.material, a.surfaced, b.material, b.surfaced));
        }
        if !area_ok(a.area, b.area) {
            d.push(format!("part {i}: area {} then {}", a.area, b.area));
        }
        if !box_ok(a.bounds, b.bounds) {
            d.push(format!("part {i}: bounds {:?} then {:?}", a.bounds, b.bounds));
        }
    }
    if !area_ok(want.area, got.area) {
        d.push(format!("area {} then {}", want.area, got.area));
    }
    if (0..3).any(|k| (want.centroid[k] - got.centroid[k]).abs() > tol.length * diag) {
        d.push(format!("centroid {:?} then {:?}", want.centroid, got.centroid));
    }
    match (want.bounds, got.bounds) {
        (Some(a), Some(b)) if !box_ok(a, b) => d.push(format!("bounds {a:?} then {b:?}")),
        (Some(_), None) | (None, Some(_)) => d.push("bounds present only once".into()),
        _ => {}
    }
    d
}

/// Generate again from the same settings, seed, style and density and
/// compare with `want`: Ok with the new fingerprint, or every difference.
pub fn reproduce(r: &Registry, feature: &str, values: &Values, style: &str, density: f32, want: &Fingerprint, tol: Tolerance) -> Result<Fingerprint, Vec<String>> {
    let run = execute(r, feature, values, style, density).ok_or_else(|| vec![format!("`{feature}` is not compiled into this build")])?;
    let got = fingerprint(&run.output);
    let d = compare(want, &got, tol);
    if d.is_empty() { Ok(got) } else { Err(d) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placeholder::{Hint, Placeholder};
    use crate::{Category, Part};
    use evani_core::params::{ParamRegistry, ParamValue};

    fn registry() -> Registry {
        let mut r = Registry::new();
        r.add_category(Category { id: "rocks", name: "Rocks" });
        assert!(r.add(Box::new(Placeholder::new("rocks", "medium-rocks", "Medium rocks", Hint::Blob, [0.3, 0.3, 0.3]))));
        r
    }

    #[test]
    fn discover_gives_the_typed_schema_with_the_seed_first() {
        let r = registry();
        assert_eq!(discover(&r).len(), 1);
        let m = describe(&r, "rocks-medium-rocks").unwrap();
        assert_eq!((m.category, m.id, m.api, m.path), ("rocks", "medium-rocks", API, Path::Cpu));
        assert_eq!(m.params.iter().map(|p| p.name).collect::<Vec<_>>(), ["seed", "size", "color"]);
        assert!(whole(&m.params[0]), "the seed takes whole numbers");
        let text = schema_lines(&m.params);
        assert!(text.starts_with("seed|num|1.0|0.0|9999.0|1.0|\n"), "{text}");
        assert!(text.contains("color|color|0.3,0.3,0.3\n"), "{text}");
        assert!(describe(&r, "rocks-nothing").is_none());
    }

    #[test]
    fn configure_refuses_bad_settings_and_takes_good_ones() {
        let specs = Registry::specs(registry().get("rocks-medium-rocks").unwrap());
        let ok = configure(&specs, &[("seed", Value::F32(42.0)), ("size", Value::F32(3.0)), ("color", Value::Color([0.1, 0.2, 0.3]))]).unwrap();
        assert_eq!((ok.f("seed"), ok.f("size"), ok.color("color")), (42.0, 3.0, [0.1, 0.2, 0.3]));
        assert_eq!(configure(&specs, &[]).unwrap(), Values::defaults(&specs), "nothing given: the defaults");
        let bad = |given: &[(&str, Value)]| configure(&specs, given).unwrap_err();
        let SpecKind::Num { min: lo, max: hi, .. } = specs[1].kind else { panic!("size is a number") };
        // Out of range on either side is refused (the live params would clamp it).
        assert!(bad(&[("size", Value::F32(hi + 0.5))])[0].why.contains("outside its limits"));
        assert!(bad(&[("size", Value::F32(lo - 0.5))])[0].why.contains("outside its limits"));
        assert!(configure(&specs, &[("size", Value::F32(hi))]).is_ok(), "exactly at the limit is in");
        assert!(bad(&[("seed", Value::F32(10_000.0))])[0].why.contains("outside"));
        assert!(bad(&[("seed", Value::F32(1.5))])[0].why.contains("whole number"));
        assert!(bad(&[("size", Value::F32(f32::NAN))])[0].why.contains("finite"));
        assert!(bad(&[("size", Value::F32(f32::INFINITY))])[0].why.contains("finite"));
        assert!(bad(&[("colour", Value::F32(1.0))])[0].why.contains("no such setting"));
        assert!(bad(&[("size", Value::Color([0.5; 3]))])[0].why.contains("a number is needed"));
        assert!(bad(&[("color", Value::F32(0.5))])[0].why.contains("a colour"));
        assert!(bad(&[("color", Value::Color([1.2, 0.0, 0.0]))])[0].why.contains("0..1"));
        assert!(bad(&[("size", Value::F32(2.0)), ("size", Value::F32(3.0))])[0].why.contains("twice"));
        // Every problem is reported at once.
        assert_eq!(bad(&[("size", Value::F32(hi + 1.0)), ("nope", Value::F32(0.0)), ("seed", Value::F32(-1.0))]).len(), 3);
    }

    #[test]
    fn execute_is_exactly_the_registry_generation() {
        let r = registry();
        let mut reg = ParamRegistry::default();
        r.register_params(&mut reg).unwrap();
        reg.set_by_name("procedural.rocks.medium_rocks.seed", ParamValue::F32(7.0)).unwrap();
        reg.set_by_name("procedural.rocks.medium_rocks.size", ParamValue::F32(2.5)).unwrap();
        let live = r.generate_at(&reg, "rocks-medium-rocks", REALISM, 0.7).unwrap();
        let specs = Registry::specs(r.get("rocks-medium-rocks").unwrap());
        let v = configure(&specs, &[("seed", Value::F32(7.0)), ("size", Value::F32(2.5))]).unwrap();
        let run = execute(&r, "rocks-medium-rocks", &v, REALISM, 0.7).unwrap();
        assert_eq!((run.output, run.style, run.fallback, run.seed), (live.output, live.style, live.fallback, 7));
        assert!((run.density - 0.7).abs() < 1e-6);
        let w = execute(&r, "rocks-medium-rocks", &v, "WK08", 1.0).unwrap();
        assert_eq!((w.style, w.fallback), (REALISM, true), "a style it lacks falls back to Realism, and says so");
        assert!(execute(&r, "rocks-none", &v, REALISM, 1.0).is_none());
    }

    #[test]
    fn quality_profiles_are_the_tiers_densities() {
        assert_eq!(density_of("high", None), Some(1.0));
        assert_eq!(density_of("medium", None), Some(0.7));
        assert_eq!(density_of("low", None), Some(0.45));
        assert_eq!(density_of("custom", Some(1.5)), Some(1.5));
        assert_eq!(density_of("custom", Some(5.0)), None);
        assert_eq!(density_of("custom", None), None);
        assert_eq!(density_of("ultra-max", None), None);
    }

    fn tri(vs: &[[f32; 3]], n: [f32; 3], idx: &[u32]) -> crate::geo::Mesh {
        crate::geo::Mesh { vertices: vs.iter().map(|p| [p[0], p[1], p[2], n[0], n[1], n[2]]).collect(), indices: idx.to_vec() }
    }

    const ABC: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    const Z: [f32; 3] = [0.0, 0.0, 1.0];

    #[test]
    fn the_objective_checks_find_each_fault() {
        let c = check(&Output::Mesh(tri(&ABC, Z, &[0, 1, 2])));
        assert_eq!((c.parts, c.triangles, c.vertices, c.degenerate), (1, 1, 3, 0));
        assert!(c.problems(0.0, Some(10)).is_empty(), "{:?}", c.problems(0.0, Some(10)));
        assert!(c.problems(0.0, Some(0)).iter().any(|p| p.contains("over its budget")));
        // A repeated corner and a flat sliver are degenerate; an index past the end is bad.
        let m = tri(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0]], Z, &[0, 1, 2, 0, 0, 3, 0, 1, 9]);
        let c = check(&Output::Mesh(m));
        assert_eq!((c.degenerate, c.bad_indices), (2, 1));
        let ps = c.problems(0.0, None);
        assert!(ps.iter().any(|p| p.contains("degenerate")) && ps.iter().any(|p| p.contains("indices")), "{ps:?}");
        assert!(c.problems(1.0, None).iter().all(|p| !p.contains("degenerate")), "under its limit");
        assert_eq!(check(&Output::Mesh(tri(&[[0.0, f32::NAN, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], Z, &[0, 1, 2]))).non_finite, 1);
        assert_eq!(check(&Output::Mesh(tri(&ABC, [0.0, 0.0, 0.5], &[0, 1, 2]))).bad_normals, 3);
        let under = check(&Output::Mesh(tri(&[[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], Z, &[0, 1, 2])));
        assert!(under.below_ground && under.problems(0.0, None).iter().any(|p| p.contains("ground")));
        // A part whose own uvs don't match its vertices.
        let mut p = Part::new(tri(&ABC, Z, &[0, 1, 2]), [0.5; 3]);
        p.uvs = vec![[0.0, 0.0]];
        assert_eq!(check(&Output::Parts(vec![p])).uv_mismatched_parts, 1);
        let module = check(&Output::Module);
        assert!(module.module && module.problems(0.0, Some(0)).is_empty(), "a module-drawn asset has nothing to count");
    }

    #[test]
    fn a_reproduction_matches_within_the_tolerance_and_a_change_does_not() {
        let r = registry();
        let specs = Registry::specs(r.get("rocks-medium-rocks").unwrap());
        let v = configure(&specs, &[("seed", Value::F32(3.0))]).unwrap();
        let first = fingerprint(&execute(&r, "rocks-medium-rocks", &v, REALISM, 1.0).unwrap().output);
        assert!(first.triangles > 0 && first.area > 0.0);
        assert_eq!(reproduce(&r, "rocks-medium-rocks", &v, REALISM, 1.0, &first, Tolerance::STRUCTURAL).unwrap(), first);
        // Another seed is another output.
        let v2 = configure(&specs, &[("seed", Value::F32(4.0))]).unwrap();
        assert!(reproduce(&r, "rocks-medium-rocks", &v2, REALISM, 1.0, &first, Tolerance::STRUCTURAL).is_err());
        // A last-bit wobble is inside the tolerance; a centimetre on a metre rock is not.
        let mut nudged = first.clone();
        nudged.area *= 1.0 + 1e-6;
        nudged.centroid[0] += 1e-7;
        assert!(compare(&first, &nudged, Tolerance::STRUCTURAL).is_empty());
        let mut moved = first.clone();
        moved.centroid[1] += 0.01;
        assert!(!compare(&first, &moved, Tolerance::STRUCTURAL).is_empty());
        let mut fewer = first.clone();
        fewer.parts[0].triangles -= 1;
        assert!(compare(&first, &fewer, Tolerance::STRUCTURAL)[0].contains("triangles"), "counts must match exactly");
    }
}
