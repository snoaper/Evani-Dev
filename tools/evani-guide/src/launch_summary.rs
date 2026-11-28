//! The two launch summaries in `docs/ASSET_STUDIO_GUIDE.md`: the lines between
//! `<!-- launch-summary:author -->` and `<!-- /launch-summary:author -->` (Part 1),
//! and the same for `reviewer` (Part 2). The Evani.commons tab pastes each one
//! into the first prompt of its helper (tools/evani-commons-tab/as2.js
//! `fitSummary`).
//!
//! Found 2026-11-14: the tab cut each summary at 5,200 characters, both were
//! longer, and the last lines (about 660 and 730 characters) never reached the
//! helpers. The tab now takes up to [`LIMIT`] characters of a summary (a margin
//! inside Evani.App's 30,000 characters for a whole brief). The lines above
//! `<!-- launch-summary-optional -->` must always arrive: if they alone do not
//! fit, the tab starts no helper. This check runs the same sums on the guide, so
//! an edit that pushes lines past the limit is an error here, not a silent cut.
//!
//! A placeholder (`<project>`, `<worktrees>`, `<main>`, `<run-low>`) grows when
//! the tab fills it in; it is counted as [`FILLED`] characters.

/// The tab's `LAUNCH_SUMMARY_MAX` (tools/evani-commons-tab/as2.js); a unit test
/// keeps the two numbers equal.
pub const LIMIT: usize = 9000;

/// The line in a summary that ends the lines which must always arrive.
pub const DIVIDER: &str = "<!-- launch-summary-optional -->";

/// What a placeholder is counted as once the tab has filled it in (a long path).
pub const FILLED: usize = 80;

const PLACEHOLDERS: [&str; 4] = ["<project>", "<worktrees>", "<main>", "<run-low>"];

/// One summary's size, placeholders counted as [`FILLED`] characters each.
#[derive(Debug, PartialEq, Eq)]
pub struct Size {
    /// The lines above the divider (all of them when there is no divider).
    pub required: usize,
    /// The whole summary, divider line left out.
    pub total: usize,
    pub has_divider: bool,
}

fn grown(text: &str) -> usize {
    let mut n = text.chars().count();
    for p in PLACEHOLDERS {
        let hits = text.matches(p).count();
        n = n + hits * FILLED - hits * p.chars().count();
    }
    n
}

fn body<'a>(guide: &'a str, kind: &str) -> Option<&'a str> {
    let open = format!("<!-- launch-summary:{kind} -->");
    let close = format!("<!-- /launch-summary:{kind} -->");
    let a = guide.find(&open)? + open.len();
    let b = a + guide[a..].find(&close)?;
    Some(&guide[a..b])
}

/// The size of the `kind` ("author" or "reviewer") summary, or `None` when its
/// markers are missing.
pub fn size(guide: &str, kind: &str) -> Option<Size> {
    let text = guide.replace('\r', "");
    let lines: Vec<&str> = body(&text, kind)?.trim().lines().collect();
    let at = lines.iter().position(|l| l.trim() == DIVIDER);
    let keep = |ls: &[&str]| grown(&ls.iter().copied().filter(|l| l.trim() != DIVIDER).collect::<Vec<_>>().join("\n"));
    Some(Size { required: keep(&lines[..at.unwrap_or(lines.len())]), total: keep(&lines), has_divider: at.is_some() })
}

/// Problems with the two summaries (empty when they fit): each one says what to do.
pub fn problems(guide: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (kind, part) in [("author", "Part 1"), ("reviewer", "Part 2")] {
        let Some(s) = size(guide, kind) else {
            out.push(format!("the {kind} launch summary ({part}) has no `<!-- launch-summary:{kind} -->` ... `<!-- /launch-summary:{kind} -->` markers, so the tab sends its helper no summary"));
            continue;
        };
        if !s.has_divider {
            out.push(format!("the {kind} launch summary ({part}) has no `{DIVIDER}` divider: the tab cannot tell which lines must always arrive"));
        }
        if s.required > LIMIT {
            out.push(format!("the {kind} launch summary ({part}): the lines above the divider are about {} characters, over the tab's limit of {LIMIT}; the tab would start no {kind} helper", s.required));
        } else if s.total > LIMIT {
            out.push(format!("the {kind} launch summary ({part}) is about {} characters, over the tab's limit of {LIMIT}: its last lines would never reach the {kind} helper", s.total));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guide(author: &str, reviewer: &str) -> String {
        format!("# g\n<!-- launch-summary:author -->\n{author}\n<!-- /launch-summary:author -->\n<!-- launch-summary:reviewer -->\n{reviewer}\n<!-- /launch-summary:reviewer -->\n")
    }

    #[test]
    fn a_short_pair_with_dividers_is_sound() {
        let g = guide(&format!("- a\n{DIVIDER}\n- b"), &format!("- c\n{DIVIDER}\n- d"));
        assert!(problems(&g).is_empty(), "{:?}", problems(&g));
        assert_eq!(size(&g, "author"), Some(Size { required: 3, total: 7, has_divider: true }));
    }

    #[test]
    fn placeholders_count_as_their_filled_length() {
        let g = guide(&format!("- <project>\n{DIVIDER}\n- x"), &format!("- c\n{DIVIDER}"));
        assert_eq!(size(&g, "author").map(|s| s.required), Some(2 + FILLED));
    }

    #[test]
    fn a_missing_divider_or_marker_is_named() {
        let p = problems(&guide("- a", "- c"));
        assert!(p.iter().any(|x| x.contains("author") && x.contains("divider")), "{p:?}");
        assert!(problems("# no summaries").iter().any(|x| x.contains("no `<!-- launch-summary:author -->`")));
    }

    #[test]
    fn a_summary_over_the_limit_is_an_error_and_names_which_part_is_over() {
        let long = "- filler filler filler filler\n".repeat(400);
        let p = problems(&guide(&format!("- a\n{DIVIDER}\n{long}"), &format!("{long}{DIVIDER}\n- d")));
        assert!(p.iter().any(|x| x.contains("author") && x.contains("last lines would never reach")), "{p:?}");
        assert!(p.iter().any(|x| x.contains("reviewer") && x.contains("above the divider")), "{p:?}");
    }

    #[test]
    fn the_guide_in_this_checkout_fits_and_the_tab_uses_the_same_limit() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let Ok(g) = std::fs::read_to_string(root.join("docs").join("ASSET_STUDIO_GUIDE.md")) else { return };
        assert!(problems(&g).is_empty(), "{:?}", problems(&g));
        let tab = std::fs::read_to_string(root.join("tools").join("evani-commons-tab").join("as2.js")).unwrap_or_default();
        assert!(tab.contains(&format!("LAUNCH_SUMMARY_MAX = {LIMIT}")), "tools/evani-commons-tab/as2.js must say LAUNCH_SUMMARY_MAX = {LIMIT}");
    }
}
