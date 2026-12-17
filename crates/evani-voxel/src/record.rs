//! A voxel block's file is a plain block record, nothing else (the owner,
//! 2026-12-10: no voxel cube other than 1 m, 25 cm, 6.25 cm or 3.125 cm, and
//! none scaled; docs/VOXEL_STYLE.md "Only the four sizes, never scaled").
//!
//! A block's cubes are drawn by the engine ([`crate::mesh::shell`]) at its
//! [`Size`](crate::Size), so the only way a block could get another cube is
//! code in its own file. [`file_problem`] reads that file and allows only
//! `use evani_voxel::...;` lines and one `pub const BLOCK: Block = Block {
//! ... };` of plain values: no function, no other item, no arithmetic, no
//! cast, nothing that could scale or move a cube, and a `size:` that is one
//! of the four sizes, named. `cargo xtask commons pack` refuses a round whose
//! block file breaks it (`voxel-size`), and the library's tests hold every
//! block file to it.

/// The field and value names a block record may use.
const WORDS: &[&str] = &[
    // The record and its parts (what `use evani_voxel::{...}` may bring in).
    "pub", "const", "use", "evani_voxel", "block", "size", "Block", "Look", "Size", "Family", "BLOCK", "true", "false",
    // Block's fields.
    "key", "id", "name", "seed", "ramp", "looks", "glow", "light", "dark",
    // Look's fields.
    "family", "cell", "bond", "shift", "tone", "edge", "seam", "grain", "blotch", "line", "swap", "n",
    // The four sizes and the families.
    "Large", "Medium", "Fine", "Tiny", "Mottle",
    // The look families, accents, overlays and lips ported from Satoshi's Deep (2026-12-11).
    "host", "lip", "accent", "overlay", "Overlay", "OverlayKind", "Lip", "Other", "Face", "Some", "None",
    "kind", "wander", "mark", "min", "range", "face",
    "Cracks", "Moss", "Stamp", "Soot", "Top", "Side", "Bottom",
    "Cobble", "Courses", "Grain", "Shingle", "Speckle", "Tufts", "Ore", "Molten", "Strata", "Crystal", "Blobs", "Pits",
    "Flecks", "Gills", "Plates", "Slots", "Traces", "Stripes", "Veins", "Rings", "Weave", "Spines", "Facets",
];

/// The four sizes a `size:` may name.
const SIZES: [&str; 4] = ["Large", "Medium", "Fine", "Tiny"];

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Word(String),
    Num,
    Str,
    Punct(char),
}

/// A block file's code as tokens with their line (from 1), comments left
/// out. `Err`: the line and what can't be in a block record.
fn tokens(text: &str) -> Result<Vec<(usize, Tok)>, (usize, String)> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let c: Vec<char> = raw.chars().collect();
        let mut k = 0;
        while k < c.len() {
            let ch = c[k];
            if ch.is_whitespace() {
                k += 1;
            } else if ch == '/' && c.get(k + 1) == Some(&'/') {
                break;
            } else if ch == '"' {
                let mut j = k + 1;
                while j < c.len() && c[j] != '"' {
                    if c[j] == '\\' {
                        return Err((n, "an escape in a string".into()));
                    }
                    j += 1;
                }
                if j >= c.len() {
                    return Err((n, "a string that runs on past its line".into()));
                }
                out.push((n, Tok::Str));
                k = j + 1;
            } else if ch.is_ascii_digit() {
                let hex = ch == '0' && c.get(k + 1) == Some(&'x');
                let mut j = if hex { k + 2 } else { k };
                while j < c.len() && (if hex { c[j].is_ascii_hexdigit() || c[j] == '_' } else { c[j].is_ascii_digit() || c[j] == '_' || (c[j] == '.' && c.get(j + 1).is_some_and(char::is_ascii_digit)) }) {
                    j += 1;
                }
                // A number ends in a digit; a type suffix (`2.0f32`, `3u8`) is a cast in all but name.
                if c.get(j).is_some_and(|x| x.is_alphanumeric()) {
                    return Err((n, format!("`{}`: a number with a suffix", c[k..=j].iter().collect::<String>())));
                }
                out.push((n, Tok::Num));
                k = j;
            } else if ch.is_alphabetic() || ch == '_' {
                let mut j = k;
                while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') {
                    j += 1;
                }
                let w: String = c[k..j].iter().collect();
                let look_const = w.chars().all(|x| x.is_ascii_uppercase() || x.is_ascii_digit() || x == '_') && out.ends_with(&[(n, Tok::Word("Look".into())), (n, Tok::Punct(':')), (n, Tok::Punct(':'))]);
                if !WORDS.contains(&w.as_str()) && !look_const {
                    return Err((n, format!("`{w}`")));
                }
                out.push((n, Tok::Word(w)));
                k = j;
            } else if "{}[](),:;.=".contains(ch) || (ch == '-' && c.get(k + 1).is_some_and(char::is_ascii_digit)) {
                if ch != '-' {
                    out.push((n, Tok::Punct(ch)));
                }
                k += 1;
            } else {
                return Err((n, format!("`{ch}`")));
            }
        }
    }
    Ok(out)
}

/// Whether a block file is a plain block record whose cubes are one of the
/// four sizes. `None`: it is; else the line (from 1) and why not, in plain
/// words.
pub fn file_problem(text: &str) -> Option<(usize, String)> {
    let t = match tokens(text) {
        Ok(t) => t,
        Err((n, what)) => return Some((n, format!("{what} is not part of a plain block record (a block file holds only `use evani_voxel::...;` and its `pub const BLOCK: Block = Block {{ ... }};` of plain values)"))),
    };
    let word = |i: usize, w: &str| matches!(t.get(i), Some((_, Tok::Word(x))) if x == w);
    let punct = |i: usize, p: char| matches!(t.get(i), Some((_, Tok::Punct(x))) if *x == p);
    let line = |i: usize| t.get(i).or(t.last()).map_or(1, |(n, _)| *n);
    // `use evani_voxel::...;` lines first.
    let mut i = 0;
    while word(i, "use") {
        if !(word(i + 1, "evani_voxel") && punct(i + 2, ':') && punct(i + 3, ':')) {
            return Some((line(i), "a `use` line brings in only evani_voxel's own names".into()));
        }
        while i < t.len() && !punct(i, ';') {
            if matches!(t.get(i), Some((_, Tok::Num | Tok::Str))) {
                return Some((line(i), "a `use` line holds names only".into()));
            }
            i += 1;
        }
        i += 1;
    }
    // Then the one record, and nothing after it.
    let head = [Tok::Word("pub".into()), Tok::Word("const".into()), Tok::Word("BLOCK".into()), Tok::Punct(':'), Tok::Word("Block".into()), Tok::Punct('='), Tok::Word("Block".into()), Tok::Punct('{')];
    if t.len() < i + head.len() || t[i..i + head.len()].iter().map(|(_, x)| x).ne(head.iter()) {
        return Some((line(i), "a block file holds one `pub const BLOCK: Block = Block { ... };` after its `use` lines".into()));
    }
    let start = i + head.len() - 1;
    let mut depth = 0i32;
    let mut end = None;
    for (j, (_, x)) in t.iter().enumerate().skip(start) {
        match x {
            Tok::Punct('{' | '[' | '(') => depth += 1,
            Tok::Punct('}' | ']' | ')') => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            end = Some(j);
            break;
        }
    }
    let Some(end) = end else {
        return Some((line(t.len()), "the block record is not closed".into()));
    };
    if !(punct(end + 1, ';') && t.len() == end + 2) {
        return Some((line(end + 1), "nothing may follow the block record but its `;`".into()));
    }
    if t.iter().filter(|(_, x)| *x == Tok::Word("const".into())).count() != 1 {
        return Some((line(start), "a block file holds one const, BLOCK".into()));
    }
    // `size: Size::<one of the four>`, once, and `Size` nowhere else.
    let sizes: Vec<usize> = (start..end).filter(|&j| word(j, "size") && punct(j + 1, ':') && depth_at(&t, start, j) == 1).collect();
    let [s] = sizes[..] else {
        return Some((line(start), format!("the block record names its size {} times; it names it once: `size: Size::Large` (1 m), `Medium` (25 cm), `Fine` (6.25 cm) or `Tiny` (3.125 cm)", sizes.len())));
    };
    // size : Size : : <one of the four> , (or the record's closing brace)
    let named = matches!(t.get(s + 5), Some((_, Tok::Word(w))) if word(s + 2, "Size") && punct(s + 3, ':') && punct(s + 4, ':') && SIZES.contains(&w.as_str()) && (punct(s + 6, ',') || punct(s + 6, '}')));
    // `Size::X` must sit there and nowhere else (each `Size` is followed by `::`; `use` lines don't count).
    let size_words = (start..end).filter(|&j| word(j, "Size")).count();
    if !named || size_words != 1 {
        return Some((line(s), "a voxel block's cubes are one of four sizes, never scaled: its size is `size: Size::Large` (1 m), `Medium` (25 cm), `Fine` (6.25 cm) or `Tiny` (3.125 cm), named, nothing else".into()));
    }
    None
}

/// How deep token `j` sits inside the record that opens at `start` (1: a
/// field of the record itself).
fn depth_at(t: &[(usize, Tok)], start: usize, j: usize) -> i32 {
    t[start..j]
        .iter()
        .map(|(_, x)| match x {
            Tok::Punct('{' | '[' | '(') => 1,
            Tok::Punct('}' | ']' | ')') => -1,
            _ => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const STONE: &str = r#"// evani-block mod: feature = "voxel-block-stone"
// evani-block voxel: voxel_block_stone::BLOCK
//! Stone.

use evani_voxel::{Block, Look, Size};

/// The block.
pub const BLOCK: Block = Block {
    key: "voxel-block-stone",
    id: "block-stone",
    name: "Stone",
    seed: 2,
    ramp: [0x6f5f73, 0x877486, 0x9c8794, 0xb59fa7],
    size: Size::Large,
    looks: [Look::MOTTLE, Look::MOTTLE, Look::MOTTLE],
    glow: 0.0,
    light: 0,
    dark: false,
};
"#;

    #[test]
    fn a_plain_block_record_of_one_of_the_four_sizes_passes() {
        assert_eq!(file_problem(STONE), None);
        for s in SIZES {
            assert_eq!(file_problem(&STONE.replace("Size::Large", &format!("Size::{s}"))), None, "{s}");
        }
        // A look spelled out field by field is plain data too.
        let spelled = STONE.replace("looks: [Look::MOTTLE, Look::MOTTLE, Look::MOTTLE]", "looks: [Look { tone: 0.3, edge: -0.5, ..Look::MOTTLE }, Look::FINE, Look::MEDIUM]");
        assert_eq!(file_problem(&spelled), None);
        // The ported families' fields: options, an overlay with a repeated mark, a lip.
        let full = STONE.replace(
            "    dark: false,\n",
            "    dark: false,\n    host: None,\n    lip: Some(Lip { face: Face::Top, min: 1.0 }),\n    other: Some(Overlay { kind: OverlayKind::Cracks, wander: 0.5, mark: [0; 32], range: [1.0, 2.0] }),\n",
        );
        assert!(file_problem(&full).is_some_and(|p| p.1.contains("`other`")), "a field the engine has no name for is refused: {:?}", file_problem(&full));
        assert_eq!(file_problem(&full.replace("    other:", "    overlay:")), None);
    }

    #[test]
    fn any_other_size_or_a_scaled_cube_is_refused() {
        let refused = |text: &str| file_problem(text).unwrap_or_else(|| panic!("passed:\n{text}"));
        // Another size, or none.
        assert!(refused(&STONE.replace("Size::Large", "Size::Huge")).1.contains("`Huge`"));
        assert!(refused(&STONE.replace("    size: Size::Large,\n", "")).1.contains("0 times"));
        assert!(refused(&STONE.replace("size: Size::Large,", "size: Size::Large, size: Size::Fine,")).1.contains("2 times"));
        // Scaled: arithmetic, a function, a cast, a suffix, another item.
        assert!(refused(&STONE.replace("glow: 0.0", "glow: 0.0 * 2.0")).1.contains("`*`"));
        assert!(refused(&STONE.replace("seed: 2", "seed: scale(2)")).1.contains("`scale`"));
        assert!(refused(&STONE.replace("light: 0", "light: 0 as u8")).1.contains("`as`"));
        assert!(refused(&STONE.replace("glow: 0.0", "glow: 0.0f32")).1.contains("suffix"));
        assert!(refused(&format!("{STONE}pub const EDGE: f32 = 0.3;\n")).1.contains("`EDGE`"));
        assert!(refused(&format!("{STONE}const BLOCK: Block = Block {{}};\n")).1.contains("nothing may follow"));
        assert!(refused(&STONE.replace("use evani_voxel::{Block, Look, Size};", "use evani_voxel::{Block, Look, Size};\nuse std::f32;")).1.contains("`std`"));
        assert!(refused(&STONE.replace("pub const BLOCK", "pub static BLOCK")).1.contains("`static`"));
        assert!(refused(&format!("fn edge() -> f32 {{ 0.3 }}\n{STONE}")).1.contains("`fn`"));
        // `Size` used anywhere but the size field.
        assert!(refused(&STONE.replace("light: 0", "light: Size::Tiny")).1.contains("never scaled"));
        // Its line is the record's own.
        assert_eq!(refused(&STONE.replace("glow: 0.0", "glow: 0.0 + 1.0")).0, 16);
    }
}
