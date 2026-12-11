//! Files git merges with `merge=union` (`.gitattributes`) must still parse.
//!
//! Every Evani.commons round adds its own feature block to the same three
//! `Cargo.toml` files, and git keeps both sides' new blocks there by itself
//! (`merge=union`). Git's union merge, in its default conflict style, first
//! trims the lines both sides' new text shares at the start and end of a
//! clash and writes them once: two new feature lists that both end in `]`
//! lose one `]`. The fences' fold (3d4f5304f, 2026-12-04) dropped the
//! closing `]` of `gstones` that way, and every `cargo metadata` and build of
//! the proof game failed after it. Merged in git's `diff3` conflict style the
//! union keeps each side's block whole (`cargo xtask commons fold` merges so).
//!
//! This check reads `.gitattributes`, and every TOML file it marks
//! `merge=union` that does not parse is an ERROR naming the line.

use std::path::Path;

/// One union-merged file that no longer parses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub what: String,
    pub fix: String,
}

/// The paths `.gitattributes` at `root` marks `merge=union` (exact paths only:
/// a pattern with `*`, `?` or `[` is skipped, as is a commented line).
pub fn union_paths(root: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root.join(".gitattributes")) else {
        return Vec::new();
    };
    union_paths_in(&text)
}

fn union_paths_in(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(path) = parts.next() else { continue };
        if parts.any(|a| a == "merge=union") && !path.contains(['*', '?', '[']) {
            out.push(path.trim_start_matches('/').to_string());
        }
    }
    out
}

/// What is wrong with one union-merged TOML text, if anything.
pub fn toml_problem(file: &str, text: &str) -> Option<Problem> {
    let err = match text.parse::<toml::Table>() {
        Ok(_) => return None,
        Err(e) => e,
    };
    let line = err
        .span()
        .map(|s| text[..s.start.min(text.len())].lines().count().max(1));
    let at = line.map_or(String::new(), |l| format!(" (line {l})"));
    let msg = err.message().trim().to_string();
    Some(Problem {
        file: file.to_string(),
        what: format!(
            "{file} does not parse{at}: {msg}. It is merged with `merge=union` (.gitattributes), and git's union merge drops or repeats a line both sides end a new block with, most often a feature list's closing `]`"
        ),
        fix: format!(
            "Open {file} at the line named and the block just above it: put back the dropped `]` (or remove the repeated line), then run `cargo metadata --format-version 1 --no-deps` in that workspace until it passes. Merge rounds with `git -c merge.conflictStyle=diff3 merge <main>`, which keeps each side's block whole"
        ),
    })
}

/// Every TOML file `.gitattributes` marks `merge=union` that does not parse.
pub fn problems(root: &Path) -> Vec<Problem> {
    union_paths(root)
        .into_iter()
        .filter(|p| p.ends_with(".toml"))
        .filter_map(|p| {
            let text = std::fs::read_to_string(root.join(&p)).ok()?;
            toml_problem(&p, &text)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_exact_union_paths_only() {
        let t = "# a note\nexamples/a/Cargo.toml merge=union\n*.png binary\ncrates/b/Cargo.toml   merge=union\n*.toml merge=union\n/c/Cargo.toml text merge=union\n";
        assert_eq!(
            union_paths_in(t),
            vec![
                "examples/a/Cargo.toml",
                "crates/b/Cargo.toml",
                "c/Cargo.toml"
            ]
        );
    }

    /// The fences' fold as it happened: the stones' list lost its `]`.
    #[test]
    fn a_dropped_closing_bracket_is_named_with_its_line() {
        let broken = "[features]\ngstones = [\n    \"pebbles\",\n    \"evani-fx/vignette\",\n# The fence\ngfence = [\n    \"pebbles\",\n]\n";
        let p = toml_problem("examples/proc-field/apps/proc-field/Cargo.toml", broken)
            .expect("a problem");
        assert!(p.what.contains("does not parse (line 6)"), "{}", p.what);
        assert!(
            p.fix.contains("`]`") && p.fix.contains("conflictStyle=diff3"),
            "{}",
            p.fix
        );
        let fixed = broken.replace("vignette\",\n#", "vignette\",\n]\n#");
        assert_eq!(toml_problem("x.toml", &fixed), None);
    }

    #[test]
    fn a_repeated_block_is_a_problem_too() {
        let dup = "[features]\na = [\"x\"]\na = [\"x\"]\n";
        assert!(toml_problem("x.toml", dup).is_some());
    }

    /// The project's own union-merged manifests parse (the files this guards).
    #[test]
    fn this_projects_union_merged_manifests_parse() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let paths = union_paths(&root);
        assert!(
            paths.iter().any(|p| p.ends_with("Cargo.toml")),
            "no union-merged Cargo.toml in .gitattributes: {paths:?}"
        );
        let bad = problems(&root);
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
