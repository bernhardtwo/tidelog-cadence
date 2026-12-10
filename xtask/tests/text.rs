#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::path::Path;

use xtask::text::{Rule, scan};

fn rules(path: &str, contents: &str) -> Vec<(usize, Rule)> {
    scan(Path::new(path), contents)
        .into_iter()
        .map(|finding| (finding.line, finding.rule))
        .collect()
}

#[test]
fn an_em_dash_is_reported_in_any_text_file() {
    let text = format!("first line\nsecond {} line\n", '\u{2014}');
    assert_eq!(rules("docs/a.md", &text), vec![(2, Rule::EmDash)]);
}

#[test]
fn work_markers_are_reported() {
    let marker = ["TO", "DO"].concat();
    let fixme = ["FIX", "ME"].concat();
    let text = format!("let a = 1;\nlet b = 2; {marker}\n{fixme}: later\n");
    assert_eq!(
        rules("src/lib.rs", &text),
        vec![(2, Rule::Marker), (3, Rule::Marker)]
    );
}

#[test]
fn a_marker_inside_a_word_is_not_reported() {
    assert_eq!(
        rules("src/lib.rs", "let todos = 1;\nlet mastodon = 2;\n"),
        vec![]
    );
}

#[test]
fn comments_in_code_are_reported() {
    let text = "fn a() {}\n// explains a\n    /* block */\nlet url = \"https://x\";\n";
    assert_eq!(
        rules("src/lib.rs", text),
        vec![(2, Rule::Comment), (3, Rule::Comment)]
    );
    assert_eq!(rules("ui/a.tsx", "// note\n"), vec![(1, Rule::Comment)]);
    assert_eq!(rules("ui/a.css", "/* note */\n"), vec![(1, Rule::Comment)]);
}

#[test]
fn doc_comments_are_comments_too() {
    assert_eq!(
        rules("src/lib.rs", "/// docs\n//! crate\n"),
        vec![(1, Rule::Comment), (2, Rule::Comment)]
    );
}

#[test]
fn tool_directives_are_allowed() {
    let text = "// biome-ignore lint/a: reason\n// @ts-expect-error reason\n";
    assert_eq!(rules("ui/a.ts", text), vec![]);
}

#[test]
fn comments_outside_code_files_are_not_checked() {
    assert_eq!(rules("Cargo.toml", "# xtask:modules:begin\n"), vec![]);
    assert_eq!(rules("README.md", "// not code\n"), vec![]);
}

#[test]
fn the_repository_scan_reads_tracked_and_new_files_and_skips_exempt_ones() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .status()
            .unwrap();
        assert!(status.success());
    };
    git(&["init", "-q"]);
    std::fs::write(root.join(".gitignore"), "ignored.rs\n").unwrap();
    std::fs::write(root.join("clean.rs"), "fn a() {}\n").unwrap();
    std::fs::write(root.join("dirty.rs"), "// note\n").unwrap();
    std::fs::write(root.join("ignored.rs"), "// note\n").unwrap();
    std::fs::write(root.join("LICENSE"), format!("{}\n", '\u{2014}')).unwrap();
    std::fs::write(root.join("font.woff2"), [0xff_u8, 0xfe, 0x00]).unwrap();
    let findings = xtask::text::scan_repository(root).unwrap();
    let paths: Vec<_> = findings
        .iter()
        .map(|f| f.path.display().to_string())
        .collect();
    assert_eq!(paths, vec!["dirty.rs"]);
}
