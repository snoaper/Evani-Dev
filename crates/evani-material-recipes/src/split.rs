//! Per-material shader composition (feature `split`; evani-render's
//! `material-recipes` turns it on, so every build with catalogue recipes
//! uses it).
//!
//! An all-in-one model module would carry every compiled recipe behind one
//! `switch b.recipe`, so the browser would compile all of them into every
//! model pipeline (measured on an RTX 4060 Ti: about 30 s cold for the
//! viewer's 25 recipes, 237 KB of WGSL). Instead a pipeline is made for one
//! [`SplitKey`]: one recipe, one character kind, one pass ([`OPAQUE`],
//! [`BLEND`] or [`GLASS`]). The condition layers stay the build's whole set
//! behind the runtime mask (`b.cond_mask`), so turning a layer on never
//! needs a new shader and layers never multiply the permutations. Each
//! module must stay under [`MODULE_BUDGET`] and a game under
//! [`GAME_PERMUTATIONS`] (`cargo xtask check`).
//!
//! [`shake`] then keeps only what the pipeline's entry points reach, so the
//! text the browser parses and validates is that material's code only. It is
//! the engine's own WGSL assembly (no new dependency); the approach follows
//! the shader-def + permutation-key idea of naga_oil and Bevy's shader cache
//! (both MIT/Apache-2.0), with no code taken from either.

use crate::shader::{self, COMPILED, LAYERS, PIECES, Pick, RC_LAYOUT};

/// One material's shader permutation: its recipe code (block byte 0; 0 for
/// no recipe), its character kind (`surface.kind.z`: 0 plain, 1 skin,
/// 2 eye, 3 hair) and its pass ([`OPAQUE`], [`BLEND`], [`GLASS`]). The
/// sample count is the pipeline's own (1x and 4x; glass is always 1x).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SplitKey {
    /// The recipe code.
    pub recipe: u8,
    /// The character kind.
    pub kind: u8,
    /// The pass.
    pub see: u8,
}

/// Which model pipeline a material's module is for: the opaque one, the
/// see-through (blend) one, or the refracting glass one.
pub const OPAQUE: u8 = 0;
/// The blend pipeline (`REC_BLEND = 1`, the refraction stub).
pub const BLEND: u8 = 1;
/// The glass pipeline (one sample, the copy's `mat_refract`).
pub const GLASS: u8 = 2;

/// Whether this build draws `see` at all (blend and glass need the
/// see-through pass and a recipe compiled; glass also the refraction).
pub fn see_built(see: u8) -> bool {
    match see {
        OPAQUE => true,
        BLEND => shader::BLEND_BUILT,
        GLASS => shader::BLEND_BUILT && cfg!(feature = "refract"),
        _ => false,
    }
}

/// The recipe key a material's shader is keyed by: its recipe code (block
/// byte 0) when this build compiles it as a stage recipe, else 0, with the
/// piece that draws its variant (block byte 1; [`shader::PieceSrc`]) in the
/// top three bits, so each piece is its own shader. A code with no case in
/// the dispatch (a character recipe, one not listed) falls through to the
/// lit stage's own values in either text, so it shares the no-recipe
/// shader. A recipe without pieces, and a recipe's default piece 0, keep the
/// bare code, so their keys are what they were before pieces.
pub fn key_code(code: u8, variant: u8) -> u8 {
    if COMPILED.iter().any(|r| r.code == code) && shader::stage_recipe(code).is_some() { code | (shader::piece_of(code, variant, PIECES) << PIECE_SHIFT) } else { 0 }
}

/// Where a key's piece starts: recipe codes are under 32 (a test holds
/// every [`shader::STAGE`] code to it), so a key's low five bits are its
/// recipe and its top three its piece (up to eight pieces a recipe).
pub const PIECE_SHIFT: u8 = 5;

/// A key's recipe code.
pub fn key_recipe(key: u8) -> u8 {
    key & ((1 << PIECE_SHIFT) - 1)
}

/// A key's piece.
pub fn key_piece(key: u8) -> u8 {
    key >> PIECE_SHIFT
}

/// Every key this build can make for recipe `code` (one per compiled piece,
/// or the bare code for a recipe without pieces); empty when the recipe is
/// not compiled in as a stage recipe.
pub fn keys_of(code: u8) -> Vec<u8> {
    if key_code(code, 0) == 0 {
        return Vec::new();
    }
    let ids: Vec<u8> = PIECES.iter().filter(|p| p.code == code).map(|p| p.id).collect();
    if ids.is_empty() { vec![code] } else { ids.into_iter().map(|id| code | (id << PIECE_SHIFT)).collect() }
}

/// The recipe stage for one recipe key ([`key_code`]; `None` if its recipe
/// or piece is not compiled in, or not a stage recipe), with this build's
/// layers and cut-out, for pipeline `see` ([`OPAQUE`], [`BLEND`] or
/// [`GLASS`]): that recipe alone, and of its pieces only the key's own (the
/// others' stand-ins). The opaque text has no see-through code: in the
/// all-in-one module it ran with `REC_BLEND = 0`, where every line of it
/// returns its input, so leaving it out draws the same.
pub fn stage_one(key: u8, see: u8) -> Option<String> {
    if !see_built(see) {
        return None;
    }
    if key == 0 {
        return Some(shader::stage_text(&[], LAYERS, RC_LAYOUT, false, see, Pick::BUILD));
    }
    let (code, piece) = (key_recipe(key), key_piece(key));
    let r = COMPILED.iter().find(|r| r.code == code)?;
    shader::stage_recipe(r.code)?;
    let pieced = PIECES.iter().any(|p| p.code == code);
    if (pieced && !PIECES.iter().any(|p| p.code == code && p.id == piece)) || (!pieced && piece != 0) {
        return None;
    }
    Some(shader::stage_text(core::slice::from_ref(r), LAYERS, RC_LAYOUT, shader::CUT_BUILT, see, Pick { pieces: PIECES, one: Some(piece) }))
}

/// [`crate::shader::patch_lit`] (`entry` `"fn model_lit_fs("`) or
/// [`crate::shader::patch_layered`] (`"fn model_layered_fs("`) for one
/// recipe key ([`key_code`]) and pipeline `see`. Recipe 0 never cuts holes
/// (the cut-out's kinds all name a recipe), so its text has no cut-out.
pub fn patch_one(template: &str, entry: &str, msaa: u32, code: u8, see: u8) -> Option<String> {
    let cut = code != 0 && shader::CUT_BUILT;
    let msaa = if see == GLASS { 1 } else { msaa };
    shader::patch_entry(template, entry, msaa, &stage_one(code, see)?, cut, see != OPAQUE)
}

/// [`patch_one`] on `model_lit_fs`, opaque.
pub fn patch_lit_one(template: &str, msaa: u32, code: u8) -> Option<String> {
    patch_one(template, "fn model_lit_fs(", msaa, code, OPAQUE)
}

/// [`patch_one`] on `model_layered_fs`, opaque.
pub fn patch_layered_one(template: &str, msaa: u32, code: u8) -> Option<String> {
    patch_one(template, "fn model_layered_fs(", msaa, code, OPAQUE)
}

/// The largest module a material may compile to (60 KB): about what the
/// browser parses, validates and compiles in well under a second. `cargo
/// xtask check` errors past it (docs/materials/SHADER_BUDGET.md).
pub const MODULE_BUDGET: usize = 60 * 1024;

/// The most distinct material shaders (recipe, character kind and
/// see-through pass, each once per sample count) a game may list (`cargo
/// xtask check`); a tool app (`kind = "tool"`, the material viewer) may list
/// up to [`TOOL_PERMUTATIONS`].
pub const GAME_PERMUTATIONS: usize = 12;
/// The cap for tool apps (the viewer draws the whole catalogue).
pub const TOOL_PERMUTATIONS: usize = 64;

/// What a plain material's module holds besides its recipe stage (the
/// forward module's model entry points, the lit or layered stage, the
/// shadows, lights and sky, the web build's light and sky patches), at most.
/// Measured in the material viewer, which builds every family (2026-10-29,
/// comments stripped): 23.3 KB, plus up to 3.3 KB of web patches; 28 KB
/// keeps about 1 KB to grow. evani-render's recipe shader test keeps every
/// real module's share under it.
pub const TEMPLATE_ALLOWANCE: usize = 28 * 1024;

/// The same for a character material (skin, eye or hair): its kind's
/// shading is in the module and the recipe stage is the no-recipe one.
/// Measured 30.1 KB plus the web patches; 36 KB.
pub const CHAR_ALLOWANCE: usize = 36 * 1024;

/// A plain material's recipe stage share of the budget (`cargo xtask check`
/// errors past it): 32 KB; the largest stage the viewer builds today is
/// 29.6 KB.
pub const STAGE_BUDGET: usize = MODULE_BUDGET - TEMPLATE_ALLOWANCE;

/// A character material's stage share (the no-recipe stage, 14.5 KB today).
pub const CHAR_STAGE_BUDGET: usize = MODULE_BUDGET - CHAR_ALLOWANCE;

/// The functions the patched lit stage calls: the stage's entry points.
pub fn stage_entries(cut: bool, see: u8) -> Vec<&'static str> {
    let mut e = vec!["mat_frame", "mat_surface", "mat_extra"];
    if cut {
        e.push("mat_cut");
    }
    if see != OPAQUE {
        e.extend(["mat_premul", "mat_blend"]);
    }
    e
}

/// One material's recipe stage as `cargo xtask check` sizes it, for any
/// game whatever this crate's features: recipe `r` (`None`: no recipe) with
/// only its piece `piece` (the others' stand-ins; 0 for a recipe without
/// pieces), `layers`, the cut-out when `cut` (recipes only), the style step
/// when `style`, for pass `see`, cut down to what the patched stage calls
/// (its share of the material's module).
pub fn stage_for(r: Option<&shader::RecipeSrc>, piece: u8, layers: &[shader::LayerSrc], cut: bool, style: bool, see: u8) -> String {
    let rs: &[shader::RecipeSrc] = r.map_or(&[], core::slice::from_ref);
    let cut = cut && r.is_some();
    let s = shader::stage_text_style(rs, layers, shader::ALL_LAYOUT, cut, see, style, Pick { pieces: &shader::ALL_PIECES, one: Some(piece) });
    shake(&s, &stage_entries(cut, see))
}

/// The character family's `char_shade` cut down to `kind`'s own branch
/// (plain: `char_none` only), so a plain material carries no skin, eye or
/// hair shading and the skin carries no eye or hair. The source is returned
/// unchanged when `char_shade` or the branch is not found in the expected
/// shape, so the material then draws as on the all-in-one path.
pub fn char_only(src: &str, kind: u8) -> String {
    let Some(at) = src.find("fn char_shade(") else {
        return src.to_string();
    };
    let Some(open) = src[at..].find('{').map(|i| at + i + 1) else {
        return src.to_string();
    };
    let Some(close) = src[open..].find("\n}").map(|i| open + i) else {
        return src.to_string();
    };
    let body = &src[open..close];
    let pick = |k: &str| -> Option<String> {
        // `if (abs(kind - K.0) < 0.5) { return char_x(...); }`
        let i = body.find(&format!("abs(kind - {k}.0) < 0.5"))?;
        let r = i + body[i..].find("return ")?;
        let e = r + body[r..].find(';')? + 1;
        Some(body[r..e].to_string())
    };
    let none = "return char_none(base, n);";
    let branch = match kind {
        0 => Some(none.to_string()),
        1 => pick("1"),
        2 => pick("2"),
        3 => pick("3"),
        _ => None,
    };
    let Some(branch) = branch else {
        return src.to_string();
    };
    let new_body = if kind == 0 {
        format!("\n{none}")
    } else {
        format!("\nlet p0 = char_p(0u);\nif (p0.x < 0.5) {{\n{none}\n}}\n{branch}")
    };
    let out = format!("{}{new_body}{}", &src[..open], &src[close..]);
    if kind == 0 { plain_char_io(out) } else { out }
}

/// A plain material's character input and output, cut to what it uses:
/// `char_none` reads no surface frame and always returns alpha 1, so
/// `char_frame` (six derivatives, about 0.5 KB) builds a frame nothing reads
/// and `char_out` never reaches its alpha-to-coverage mask (about 0.5 KB with
/// its noise). Both get a one-line body that returns exactly what they
/// returned for a plain material (an unread frame; the colour with every
/// sample on), and the shake then drops the noise. Measured on the viewer's
/// plain modules: about 0.9 KB less in each. A body that is not in the
/// expected shape is kept whole.
fn plain_char_io(src: String) -> String {
    let src = replace_body(&src, "fn char_frame(", "-> CharFrame {", "\nvar cf: CharFrame;\nreturn cf;\n").unwrap_or(src);
    replace_body(&src, "fn char_out(c: vec4<f32>, a: f32,", "-> CharOut {", "\nvar o: CharOut;\no.color = c;\no.mask = 0xffffffffu;\nreturn o;\n").unwrap_or(src)
}

/// `src` with the body of the function whose head starts `head` and ends
/// `ret` (its return type and `{`) replaced by `body`, matching braces.
/// `None` when the head or its closing brace is not found.
fn replace_body(src: &str, head: &str, ret: &str, body: &str) -> Option<String> {
    let at = src.find(head)?;
    let line_end = at + src[at..].find('\n')?;
    if !src[at..line_end].trim_end().ends_with(ret) {
        return None;
    }
    let open = at + src[at..].find('{')? + 1;
    let mut depth = 1usize;
    let mut close = None;
    for (i, c) in src[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close?;
    Some(format!("{}{body}{}", &src[..open], &src[close..]))
}

/// A top-level WGSL item: its text (with the comments before it) and its
/// name (empty for directives and anything unnamed).
struct Item<'a> {
    text: &'a str,
    name: &'a str,
}

/// `src` split into its top-level items by brace depth (`//` comments run to
/// the end of the line; WGSL has no strings).
fn items(src: &str) -> Vec<Item<'_>> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let (mut depth, mut braced) = (0i32, false);
        while i < b.len() {
            if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            match b[i] {
                b'{' => {
                    depth += 1;
                    braced = true;
                }
                b'}' => {
                    depth -= 1;
                    if depth == 0 && braced {
                        i += 1;
                        if b.get(i) == Some(&b';') {
                            i += 1;
                        }
                        break;
                    }
                }
                b';' if depth == 0 => {
                    i += 1;
                    break;
                }
                _ => {}
            }
            i += 1;
        }
        let text = &src[start..i];
        let code = strip_comments_head(text);
        if code.is_empty() {
            continue;
        }
        out.push(Item { text, name: head(code) });
    }
    out
}

/// `t` from its first character that is neither blank nor in a comment.
fn strip_comments_head(t: &str) -> &str {
    let mut s = t;
    loop {
        s = s.trim_start();
        if s.starts_with("//") {
            match s.find('\n') {
                Some(n) => s = &s[n + 1..],
                None => return "",
            }
        } else {
            return s;
        }
    }
}

/// The name of an item's code: attributes (`@x` or `@x(..)`)
/// skipped, then `fn`, `struct`, `const`, `var` (with its `<..>`),
/// `override`, `alias`; directives (`enable`, `diagnostic`, `requires`) and
/// anything else have no name.
fn head(code: &str) -> &str {
    let mut s = code;
    while let Some(rest) = s.strip_prefix('@') {
        let w = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        s = rest[w..].trim_start();
        if s.starts_with('(') {
            let mut d = 0;
            let mut end = s.len();
            for (k, c) in s.char_indices() {
                match c {
                    '(' => d += 1,
                    ')' => {
                        d -= 1;
                        if d == 0 {
                            end = k + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            s = s[end..].trim_start();
        }
    }
    let w = s.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(s.len());
    let kind = &s[..w];
    let mut rest = s[w..].trim_start();
    if kind == "var" && rest.starts_with('<') {
        rest = rest.find('>').map_or("", |e| rest[e + 1..].trim_start());
    }
    match kind {
        "fn" | "struct" | "const" | "var" | "override" | "alias" => {
            let n = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
            &rest[..n]
        }
        _ => "",
    }
}

/// `src` with only the top-level items `entries` reach (by name, through
/// every identifier in their text that is not a `.member`), in their order,
/// without comments or indentation ([`push_code`]). Directives and unnamed
/// items always stay. A name no item declares is ignored, so an entry that
/// is missing just keeps less.
pub fn shake(src: &str, entries: &[&str]) -> String {
    let items = items(src);
    let mut by_name = std::collections::HashMap::new();
    for (k, it) in items.iter().enumerate() {
        if !it.name.is_empty() {
            by_name.insert(it.name, k);
        }
    }
    let mut keep = vec![false; items.len()];
    let mut stack: Vec<usize> = entries.iter().filter_map(|e| by_name.get(e).copied()).collect();
    for (k, it) in items.iter().enumerate() {
        if it.name.is_empty() {
            keep[k] = true;
        }
    }
    while let Some(k) = stack.pop() {
        if keep[k] && !items[k].name.is_empty() {
            continue;
        }
        keep[k] = true;
        for id in idents(items[k].text) {
            if let Some(&d) = by_name.get(id)
                && !keep[d]
            {
                stack.push(d);
            }
        }
    }
    let mut out = String::with_capacity(src.len() / 3);
    for (it, k) in items.iter().zip(keep) {
        if k {
            push_code(&mut out, it.text);
        }
    }
    out
}

/// Append one reachable item per line. Material modules include the engine's
/// own model and shadow WGSL too. Apply the same whitespace rules to all of
/// it as to the recipes (shader::wgsl_strip), including across line breaks.
/// WGSL has no strings and the sources use only line comments.
fn push_code(out: &mut String, text: &str) {
    use shader::{opish, wordy};
    let start = out.len();
    for line in text.lines() {
        let code = line.split_once("//").map_or(line, |(s, _)| s);
        for part in code.split_ascii_whitespace() {
            if let Some(&prev) = out.as_bytes().last() {
                let next = part.as_bytes()[0];
                if (wordy(prev) && wordy(next)) || (opish(prev) && opish(next)) || !prev.is_ascii() || !next.is_ascii() {
                    out.push(' ');
                }
            }
            // Standard WGSL vector aliases (vec3<f32> -> vec3f). Match
            // complete types only, never part of a longer identifier.
            let bytes = part.as_bytes();
            let mut from = 0;
            for (at, _) in part.match_indices("vec") {
                if let [b'v', b'e', b'c', b'2'..=b'4', b'<', ty @ (b'f' | b'i' | b'u'), b'3', b'2', b'>', ..] = &bytes[at..]
                    && (at == 0 || (bytes[at - 1].is_ascii() && !wordy(bytes[at - 1])))
                    && bytes.get(at + 9).is_none_or(|&b| b.is_ascii() && !wordy(b))
                {
                    out.push_str(&part[from..at + 4]);
                    out.push(char::from(*ty));
                    from = at + 9;
                }
            }
            out.push_str(&part[from..]);
        }
    }
    if out.len() > start {
        out.push('\n');
    }
}

/// The identifiers of `t` outside comments that are not `.member` names.
fn idents(t: &str) -> impl Iterator<Item = &str> {
    let b = t.as_bytes();
    let mut i = 0;
    core::iter::from_fn(move || {
        while i < b.len() {
            if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            let c = b[i];
            if c.is_ascii_alphabetic() || c == b'_' {
                let s = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                if s > 0 && b[s - 1] == b'.' {
                    continue;
                }
                return Some(&t[s..i]);
            }
            if c.is_ascii_digit() {
                // A number literal (and its suffix): never a name.
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.') {
                    i += 1;
                }
                continue;
            }
            i += 1;
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shake_keeps_what_the_entries_reach() {
        let src = "enable f16;\n// a note\nstruct S {\n a: f32,\n};\n@group(0) @binding(1) var<uniform> u: S;\nconst K: f32 = 2.0;\nfn used(x: f32) -> f32 {\n return x * K + u.a;\n}\nfn unused() -> f32 {\n return 1.0;\n}\n@fragment\nfn fs_main() -> @location(0) vec4<f32> {\n let s = S(1.0);\n return vec4<f32>(used(s.a));\n}\n";
        let out = shake(src, &["fs_main"]);
        assert!(out.contains("enable f16;"));
        assert!(out.contains("struct S") && out.contains("var<uniform>u") && out.contains("const K") && out.contains("fn used("));
        assert!(!out.contains("fn unused("));
        assert!(out.contains("@fragment fn fs_main("));
        // Comments and indentation are not sent; the code is.
        let c = shake("// head\nfn f() -> f32 {\n    // why\n    let a = 1.0; // trailing\n\n    return a;\n}\n", &["f"]);
        assert_eq!(c, "fn f()->f32{let a=1.0;return a;}\n");
        // A member named like a function does not keep it.
        let m = shake("fn a() -> f32 {\n return 1.0;\n}\nfn e() {\n let v = x.a;\n}\n", &["e"]);
        assert!(!m.contains("fn a("));
    }

    #[test]
    fn compact_items_preserve_separate_tokens_and_vector_types() {
        let src = "fn f(a: vec2<f32>) -> vec3<i32> {\n let uv: vec4<u32> = vec4<u32>(1u); // note\n let x = -a.x;\n return vec3<i32>(i32(x - -a.y));\n}";
        assert_eq!(shake(src, &["f"]), "fn f(a:vec2f)->vec3i{let uv:vec4u=vec4u(1u);let x= -a.x;return vec3i(i32(x- -a.y));}\n");
        let mut code = String::new();
        push_code(&mut code, "λvec3<f32> my_vec3<f32> / *p > = n\n+ +k");
        assert_eq!(code, "λvec3<f32>my_vec3<f32> / *p> =n+ +k\n");
    }

    #[test]
    fn char_only_keeps_one_branch() {
        let src = "fn char_shade(kind: f32, base: vec3<f32>, n: vec3<f32>) -> CharShade {\n    let p0 = char_p(0u);\n    if (p0.x < 0.5) {\n        return char_none(base, n);\n    }\n    if (abs(kind - 2.0) < 0.5) {\n        return char_eye(base, n, p0.y);\n    }\n    if (abs(kind - 1.0) < 0.5) {\n        return char_skin(base, n, p0.y);\n    }\n    return char_none(base, n);\n}\nfn after() {}\n";
        let plain = char_only(src, 0);
        assert!(!plain.contains("char_skin") && !plain.contains("char_eye") && plain.contains("return char_none(base, n);\n}\nfn after()"));
        let skin = char_only(src, 1);
        assert!(skin.contains("return char_skin(base, n, p0.y);") && !skin.contains("char_eye"));
        assert_eq!(char_only(src, 3), src, "no hair branch: unchanged");
        assert_eq!(char_only("fn other() {}", 1), "fn other() {}");
    }

    /// A plain material keeps no character frame or coverage mask (it reads
    /// neither); the other kinds keep both whole.
    #[test]
    fn plain_materials_carry_no_character_frame_or_mask() {
        let src = "fn char_frame(p: vec3<f32>, uv: vec2<f32>, n: vec3<f32>) -> CharFrame {\nlet dp1 = dpdx(p);\nvar cf: CharFrame;\ncf.px = length(dp1);\nreturn cf;\n}\nfn char_out(c: vec4<f32>, a: f32, frag: vec2<f32>) -> CharOut {\nvar o: CharOut;\no.color = c;\no.mask = 0xffffffffu;\nif (a >= 0.999) {\nreturn o;\n}\nlet z = char_ign(frag);\nif (CHAR_MSAA > 1u) {\no.mask = 15u;\n} else {\n_ = z;\n}\nreturn o;\n}\nfn char_shade(kind: f32, base: vec3<f32>, n: vec3<f32>) -> CharShade {\nif (abs(kind - 1.0) < 0.5) {\nreturn char_skin(base, n, p0.y);\n}\nreturn char_none(base, n);\n}\nfn after() {}\n";
        let plain = char_only(src, 0);
        assert!(!plain.contains("dpdx") && !plain.contains("char_ign") && !plain.contains("CHAR_MSAA"), "{plain}");
        assert!(plain.contains("-> CharFrame {\nvar cf: CharFrame;\nreturn cf;\n}\nfn char_out("), "{plain}");
        assert!(plain.contains("-> CharOut {\nvar o: CharOut;\no.color = c;\no.mask = 0xffffffffu;\nreturn o;\n}\nfn char_shade("), "{plain}");
        assert!(plain.ends_with("return char_none(base, n);\n}\nfn after() {}\n"), "{plain}");
        let skin = char_only(src, 1);
        assert!(skin.contains("dpdx(p)") && skin.contains("char_ign(frag)"), "the skin keeps its frame and mask");
        // An unexpected head keeps the body whole.
        assert_eq!(replace_body("fn char_out(c: vec4<f32>, a: f32) -> Other {\nreturn 1;\n}", "fn char_out(c: vec4<f32>, a: f32,", "-> CharOut {", ""), None);
    }

    /// Each piece of a recipe is its own key and its own stage: only its own
    /// paint in it (the others' stand-ins), the default piece's key the bare
    /// code, and every key's recipe and piece read back.
    #[test]
    fn each_piece_is_its_own_shader() {
        const { assert!(shader::STAGE[shader::STAGE.len() - 1].code < 1 << PIECE_SHIFT, "recipe codes fit under the piece bits") };
        for p in shader::ALL_PIECES {
            assert!(p.id < 1 << (8 - PIECE_SHIFT), "{}: piece number fits", p.name);
            assert_eq!(p.id == 0, p.variants.is_empty(), "{}: piece 0 and only piece 0 is the default", p.name);
            assert_eq!(shader::STUBS.iter().filter(|s| s.code == p.code && s.id == p.id).count(), 1, "{}: one stand-in", p.name);
            let key = p.code | (p.id << PIECE_SHIFT);
            assert_eq!((key_recipe(key), key_piece(key)), (p.code, p.id));
        }
        assert_eq!(shader::STUBS.len(), shader::ALL_PIECES.len());
        if !PIECES.iter().any(|p| p.code == 6) {
            assert_eq!(key_code(6, 9) & ((1 << PIECE_SHIFT) - 1), key_code(6, 9));
            return;
        }
        // Stone: granular (0-8, 10) is the bare code, crystalline and water-worn their own.
        for v in [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 10] {
            assert_eq!(key_code(6, v), 6, "variant {v}");
        }
        let mut keys = vec![6];
        for (variant, piece, enabled) in [
            (9, 1, true),
            (11, 2, true),
            (12, 3, cfg!(feature = "recipe-stone-broken")),
            (13, 4, cfg!(feature = "recipe-stone-foam")),
            (14, 5, cfg!(feature = "recipe-stone-ink")),
        ] {
            let key = if enabled { 6 | (piece << PIECE_SHIFT) } else { 6 };
            assert_eq!(key_code(6, variant), key, "variant {variant}");
            if enabled {
                keys.push(key);
            }
        }
        assert_eq!(keys_of(6), keys);
        assert!(stage_one(6 | (7 << PIECE_SHIFT), OPAQUE).is_none(), "no piece 7");
        let gran = stage_one(6, OPAQUE).unwrap_or_default();
        let xtal = stage_one(key_code(6, 9), OPAQUE).unwrap_or_default();
        let worn = stage_one(key_code(6, 11), OPAQUE).unwrap_or_default();
        for (s, has, hasnt) in [(&gran, "fn rc_stone_bed(", ["fn rc_stone_gp(", "fn rc_stone_wb("]), (&xtal, "fn rc_stone_gp(", ["fn rc_stone_bed(", "fn rc_stone_wb("]), (&worn, "fn rc_stone_wb(", ["fn rc_stone_bed(", "fn rc_stone_gp("])] {
            assert!(s.contains(has) && hasnt.iter().all(|h| !s.contains(h)), "{has}");
            assert_eq!(s.matches("fn rc_stone(").count(), 1);
        }
        if cfg!(feature = "recipe-stone-ink") {
            let ink = stage_one(key_code(6, 14), OPAQUE).unwrap_or_default();
            assert!(ink.contains("let quartz") && !gran.contains("let quartz"));
        }
        // The all-in-one text keeps every piece's own code and no stand-in.
        let all = shader::stage_wgsl();
        assert!(["fn rc_stone_bed(", "fn rc_stone_gp(", "fn rc_stone_wb("].iter().all(|f| all.contains(f)));
        assert_eq!(all.matches("fn rc_stone_t(").count(), 1);
    }

    #[test]
    #[cfg(feature = "recipe-glass")]
    fn water_variants_share_their_own_glass_shader_when_listed() {
        let water = cfg!(feature = "recipe-glass-water");
        let water_key = 24 | (1 << PIECE_SHIFT);
        assert_eq!(keys_of(24), if water { vec![24, water_key] } else { vec![24] });
        for v in 0..=10 {
            assert_eq!(key_code(24, v), if water && v >= 7 { water_key } else { 24 }, "glass variant {v}");
        }
        let panes = stage_one(24, OPAQUE).unwrap();
        assert!(panes.contains("fn rc_glass_h(") && !panes.contains("fn rc_glass_pool("));
        let waves = stage_one(water_key, OPAQUE);
        assert_eq!(waves.is_some(), water);
        if let Some(s) = waves {
            assert!(s.contains("fn rc_glass_pool(") && s.contains("let sea=") && !s.contains("fn rc_glass_h("));
        }
    }

    /// Each piece keeps the all-in-one shader's functions byte for byte,
    /// except stand-ins for other pieces.
    #[test]
    fn a_piece_runs_only_the_recipes_own_code() {
        for p in shader::ALL_PIECES {
            let r = shader::ALL_RECIPES.iter().find(|r| r.code == p.code).unwrap();
            let whole = shake(&shader::stage_text_style(core::slice::from_ref(r), &[], shader::ALL_LAYOUT, false, OPAQUE, false, Pick::ALL), &stage_entries(false, OPAQUE));
            let all_items: Vec<&str> = items(&whole).iter().map(|i| i.text.trim()).collect();
            let mut stub_text = String::new();
            for stub in shader::STUBS.iter().filter(|s| s.code == p.code && s.id != p.id) {
                for item in items(stub.wgsl) {
                    push_code(&mut stub_text, item.text);
                }
            }
            let stubs: Vec<_> = items(&stub_text).iter().map(|i| i.text.trim()).collect();
            let one = stage_for(Some(r), p.id, &[], false, false, OPAQUE);
            assert!(!one.is_empty());
            for it in items(&one) {
                let text = it.text.trim();
                assert!(stubs.contains(&text) || all_items.contains(&text), "{}: `{}` is not the recipe's own code", p.name, it.name);
            }
        }
    }

    #[test]
    fn one_recipe_stage_has_only_that_recipe() {
        let all = crate::shader::stage_wgsl();
        let Some(first) = COMPILED.first() else {
            return;
        };
        let one = stage_one(first.code, OPAQUE).unwrap_or_default();
        assert!(one.len() <= all.len());
        assert_eq!(one.matches("case ").count(), 1);
        assert!(stage_one(0, OPAQUE).is_some_and(|s| !s.contains("case ")));
        assert!(!one.contains("fn mat_blend("), "the opaque text has no see-through code");
        if see_built(BLEND) {
            let b = stage_one(first.code, BLEND).unwrap_or_default();
            assert!(b.contains("fn mat_blend(") && b.contains("override REC_BLEND"));
            assert!(stage_one(0, BLEND).is_some_and(|s| s.contains("fn mat_blend(")));
        } else {
            assert!(stage_one(first.code, BLEND).is_none());
        }
    }
}
