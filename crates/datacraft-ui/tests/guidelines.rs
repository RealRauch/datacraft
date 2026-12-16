//! Structural guard for the usability rulebook (phase 155, item M180).
//!
//! The rulebook is only useful if its rules stay citable and checkable, so
//! its shape is pinned mechanically: numbered ids, one provenance tag per
//! rule, a check line and a source or observation, a review that cites only
//! existing rules, and a traceability matrix whose surface groups all point
//! at a real UI module.
//!
//! Document contract (docs/UI-GUIDELINES.md):
//!
//! ```text
//! ### R<n> — <title>
//!
//! - **Provenance:** `[TAG]`
//! - **Rule:** <statement>
//! - **Check:** <checkable condition>
//! - **Source:** <source and read date>      (or **Observed:** <test/path>)
//! ```
//!
//! The traceability matrix is one table with the header
//! `| Surface group | UI module | Status | Evidence |`.

use std::fs;
use std::path::PathBuf;

const RULE_COUNT: usize = 36;
const RULE_CAP: usize = 40;
const TAGS: [&str; 5] = [
    "[MS-OFFICE]",
    "[MS-WINDOWS]",
    "[ACCESS-DOC]",
    "[OBSERVED]",
    "[HOUSE]",
];
const MATRIX_HEADER: &str = "| Surface group | UI module | Status | Evidence |";
const STATUSES: [&str; 3] = ["met", "gap", "unverified"];
const SURFACE_GROUPS: [&str; 8] = [
    "Ribbon + Quick Access Toolbar",
    "Navigation pane",
    "Datasheet",
    "Backstage",
    "Tabbed workspace",
    "Tool windows",
    "Form designer + form runtime",
    "Report designer + print preview",
];

fn repo_path(parts: &[&str]) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop();
    path.pop();
    for part in parts {
        path.push(part);
    }
    path
}

fn read_repo_file(parts: &[&str]) -> String {
    let path = repo_path(parts);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn rulebook() -> String {
    read_repo_file(&["docs", "UI-GUIDELINES.md"])
}

struct Rule {
    id: u32,
    body: String,
}

fn heading_id(line: &str) -> Option<u32> {
    let rest = line.strip_prefix("### R")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    // A separator after the number keeps headings like "### Roadmap" out.
    rest[digits.len()..].strip_prefix(' ')?;
    digits.parse().ok()
}

fn rules(text: &str) -> Vec<Rule> {
    let mut out: Vec<Rule> = Vec::new();
    for line in text.lines() {
        if let Some(id) = heading_id(line) {
            out.push(Rule {
                id,
                body: String::new(),
            });
            continue;
        }
        if line.starts_with("## ") || line.starts_with("### ") {
            // Any other heading closes the current rule block.
            out.push(Rule {
                id: 0,
                body: String::new(),
            });
            continue;
        }
        if let Some(rule) = out.last_mut().filter(|rule| rule.id != 0) {
            rule.body.push_str(line);
            rule.body.push('\n');
        }
    }
    out.retain(|rule| rule.id != 0);
    out
}

fn field<'a>(body: &'a str, label: &str) -> Option<&'a str> {
    let marker = format!("- **{label}:**");
    body.lines().find_map(|line| {
        let value = line.trim().strip_prefix(&marker)?.trim();
        (!value.is_empty()).then_some(value)
    })
}

fn provenance_tag(body: &str) -> Option<&str> {
    let value = field(body, "Provenance")?;
    Some(value.trim_matches('`').trim())
}

fn cited_rule_ids(text: &str) -> Vec<u32> {
    let mut ids = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let starts_word = index == 0 || !bytes[index - 1].is_ascii_alphanumeric();
        if starts_word && bytes[index] == b'R' {
            let digits: String = text[index + 1..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            if !digits.is_empty() {
                let after = index + 1 + digits.len();
                let ends_word = after >= bytes.len() || !bytes[after].is_ascii_alphanumeric();
                if ends_word && let Ok(id) = digits.parse() {
                    ids.push(id);
                }
            }
        }
        index += 1;
    }
    ids
}

fn all_tags(text: &str) -> Vec<&str> {
    TAGS.iter()
        .copied()
        .filter(|tag| text.contains(tag))
        .collect()
}

#[test]
fn the_rulebook_states_exactly_36_unique_sequential_rule_ids() {
    let text = rulebook();
    let parsed = rules(&text);
    assert_eq!(
        parsed.len(),
        RULE_COUNT,
        "the rulebook carries {} rules, expected {RULE_COUNT}",
        parsed.len()
    );
    assert!(
        parsed.len() <= RULE_CAP,
        "the rulebook exceeds the {RULE_CAP}-rule cap with {} rules",
        parsed.len()
    );
    let ids: Vec<u32> = parsed.iter().map(|rule| rule.id).collect();
    let expected: Vec<u32> = (1..=RULE_COUNT as u32).collect();
    assert_eq!(
        ids, expected,
        "rule ids must be unique, contiguous and in document order"
    );
}

#[test]
fn every_rule_carries_a_provenance_tag_a_check_and_a_source() {
    let text = rulebook();
    for rule in rules(&text) {
        let tag = provenance_tag(&rule.body)
            .unwrap_or_else(|| panic!("R{} has no provenance tag", rule.id));
        assert!(
            TAGS.contains(&tag),
            "R{} uses the unknown provenance tag {tag}",
            rule.id
        );
        assert!(
            field(&rule.body, "Check").is_some(),
            "R{} has no check line",
            rule.id
        );
        assert!(
            field(&rule.body, "Source").is_some() || field(&rule.body, "Observed").is_some(),
            "R{} cites neither a source nor an observation",
            rule.id
        );
    }
}

#[test]
fn every_provenance_tag_in_the_catalog_is_one_of_the_five() {
    let text = rulebook();
    let catalog = text
        .split("## Traceability matrix")
        .next()
        .expect("catalog section");
    for line in catalog.lines() {
        if let Some(value) = line.trim().strip_prefix("- **Provenance:**") {
            let tag = value.trim().trim_matches('`').trim();
            assert!(
                TAGS.contains(&tag),
                "provenance line {line:?} names a tag outside the fixed set"
            );
        }
    }
    assert_eq!(
        all_tags(&text),
        TAGS,
        "the rulebook must use all five provenance tags"
    );
}

#[test]
fn the_review_cites_only_rules_that_exist() {
    let known: Vec<u32> = rules(&rulebook()).iter().map(|rule| rule.id).collect();
    let review = read_repo_file(&["docs", "UI-DESIGN-REVIEW.md"]);
    for id in cited_rule_ids(&review) {
        assert!(
            known.contains(&id),
            "UI-DESIGN-REVIEW.md cites R{id}, which the rulebook does not define"
        );
    }
}

#[test]
fn the_traceability_matrix_covers_all_surface_groups() {
    let text = rulebook();
    let matrix = text
        .split("## Traceability matrix")
        .nth(1)
        .expect("the rulebook carries a '## Traceability matrix' section");
    assert!(
        matrix.contains(MATRIX_HEADER),
        "the matrix header must be exactly {MATRIX_HEADER:?}"
    );
    let lower = matrix.to_lowercase();
    for group in SURFACE_GROUPS {
        assert!(
            lower.contains(&group.to_lowercase()),
            "the matrix does not cover the surface group {group:?}"
        );
    }
}

#[test]
fn every_matrix_surface_maps_to_a_ui_module() {
    let text = rulebook();
    let matrix = text
        .split("## Traceability matrix")
        .nth(1)
        .expect("the rulebook carries a '## Traceability matrix' section");
    let prefix = "crates/datacraft-ui/src/";
    let mut rows = 0;
    for line in matrix.lines() {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() != 4 {
            continue;
        }
        let Some(start) = cells[1].find(prefix) else {
            continue;
        };
        rows += 1;
        let rest = &cells[1][start..];
        let end = rest
            .find(|c: char| c == '`' || c.is_whitespace())
            .unwrap_or(rest.len());
        let module = &rest[..end];
        assert!(
            repo_path(&[]).join(module).exists(),
            "matrix row {module:?} does not map to a real UI module"
        );
        assert!(
            STATUSES.contains(&cells[2]),
            "matrix row {module:?} has status {:?}, expected one of {STATUSES:?}",
            cells[2]
        );
        assert!(
            !cells[3].is_empty(),
            "matrix row {module:?} carries no evidence or gap note"
        );
    }
    assert_eq!(
        rows,
        SURFACE_GROUPS.len(),
        "the matrix carries {rows} module rows, expected one per surface group"
    );
}
