#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

#[test]
fn the_binary_speaks_mcp_over_stdio_against_the_profile_it_is_given() {
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cadence-mcp"))
        .arg("--profile")
        .arg(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut send = |message: Value| {
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
    };
    let mut receive = || -> Value {
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    };

    send(
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"}
        }}),
    );
    let initialized = receive();
    assert_eq!(
        initialized["result"]["serverInfo"]["name"],
        json!("cadence-mcp")
    );
    send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));

    send(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    let listed = receive();
    let mut names: Vec<String> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "create_routine",
            "export_routine",
            "import_routine",
            "list_routines"
        ]
    );

    send(
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {
            "name": "create_routine",
            "arguments": {"routine": {
                "id": "sunday", "name": "Slow Sunday", "days": ["sun"],
                "blocks": [{"name": "Read", "category": "work", "placement": "flexible", "minutes": 45}]
            }}
        }}),
    );
    let created = receive();
    assert_ne!(created["result"]["isError"], json!(true));
    assert_eq!(
        created["result"]["content"][0]["text"],
        json!("Saved routine \"Slow Sunday\" for sun.")
    );
    assert!(dir.path().join("core/template.json").is_file());

    send(
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {
            "name": "create_routine",
            "arguments": {"routine": {"id": "bad", "name": "Bad", "days": ["mon"], "blocks": [
                {"name": "Desk", "category": "work", "placement": "fixed", "minutes": 30}
            ]}}
        }}),
    );
    let refused = receive();
    assert_eq!(refused["result"]["isError"], json!(true));

    drop(stdin);
    assert!(child.wait().unwrap().success());
}
