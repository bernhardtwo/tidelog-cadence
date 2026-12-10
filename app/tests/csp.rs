#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeMap;

const CONFIG: &str = include_str!("../tauri.conf.json");

fn directives() -> BTreeMap<String, Vec<String>> {
    let config: serde_json::Value = serde_json::from_str(CONFIG).unwrap();
    config["app"]["security"]["csp"]
        .as_str()
        .unwrap()
        .split(';')
        .filter_map(|directive| {
            let mut parts = directive.split_whitespace().map(str::to_owned);
            parts.next().map(|name| (name, parts.collect()))
        })
        .collect()
}

#[test]
fn images_may_come_from_the_app_data_urls_and_spotify_covers_only() {
    assert_eq!(
        directives()["img-src"],
        ["'self'", "data:", "https://i.scdn.co"]
    );
}

#[test]
fn no_other_directive_reaches_an_external_origin() {
    for (name, sources) in directives() {
        for source in sources {
            let external = source.starts_with("https:")
                || source.starts_with("http:") && source != "http://ipc.localhost"
                || source == "*";
            assert!(
                !external || (name == "img-src" && source == "https://i.scdn.co"),
                "{name} allows {source}"
            );
        }
    }
}
