#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use cadence_host::{
    HostBackends, HostError, HttpError, LoopbackError, MemorySecrets, ModuleHost, Profile,
    RecordingOpener, SECRET_SERVICE, SecretError, SecretStore,
};
use cadence_manifest::{ModuleManifest, parse};

fn manifest(id: &str, network: &str) -> ModuleManifest {
    let text = format!(
        r#"
id = "{id}"
title = "T"
version = "0.1.0"
author = "A"
license = "MPL-2.0"
crate = "cadence-module-{id}"
route = "/{id}"
platforms = ["macos", "linux"]
network = [{network}]
"#
    );
    parse(Path::new("module.toml"), &text).unwrap()
}

struct Fixture {
    _dir: tempfile::TempDir,
    host: ModuleHost,
    secrets: Arc<MemorySecrets>,
    opener: Arc<RecordingOpener>,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let opener = Arc::new(RecordingOpener::default());
    let host = ModuleHost::new(
        Profile::new(dir.path()),
        vec![
            manifest("alpha", r#""accounts.example.com""#),
            manifest("beta", ""),
        ],
        HostBackends {
            secrets: secrets.clone(),
            opener: opener.clone(),
            ..HostBackends::fake()
        },
    );
    Fixture {
        _dir: dir,
        host,
        secrets,
        opener,
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn get(port: u16, target: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        stream,
        "GET {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

#[test]
fn a_module_reads_back_what_it_stored_under_its_own_account() {
    let fixture = fixture();
    let secrets = fixture.host.context("alpha").unwrap().secrets().clone();
    assert_eq!(secrets.get("token").unwrap(), None);
    secrets.set("token", "s3cret").unwrap();
    assert_eq!(secrets.get("token").unwrap().as_deref(), Some("s3cret"));
    assert_eq!(
        fixture.secrets.accounts(),
        vec![(SECRET_SERVICE.to_owned(), "alpha/token".to_owned())]
    );
    secrets.delete("token").unwrap();
    secrets.delete("token").unwrap();
    assert_eq!(secrets.get("token").unwrap(), None);
    assert_eq!(fixture.secrets.accounts().len(), 0);
}

#[test]
fn two_modules_cannot_read_each_others_secrets() {
    let fixture = fixture();
    let alpha = fixture.host.context("alpha").unwrap().secrets().clone();
    let beta = fixture.host.context("beta").unwrap().secrets().clone();
    alpha.set("token", "alpha only").unwrap();
    assert_eq!(beta.get("token").unwrap(), None);
    for key in ["../alpha/token", "alpha/token", "", "a b", ".."] {
        assert!(
            matches!(beta.get(key), Err(SecretError::InvalidKey(_))),
            "{key}"
        );
    }
    beta.delete("token").unwrap();
    assert_eq!(alpha.get("token").unwrap().as_deref(), Some("alpha only"));
}

#[test]
fn an_in_memory_store_keeps_secrets_for_tests() {
    let store = SecretStore::in_memory("alpha");
    store.set("refresh", "r").unwrap();
    assert_eq!(store.get("refresh").unwrap().as_deref(), Some("r"));
}

#[test]
fn open_external_only_opens_https_urls_on_declared_hosts() {
    let fixture = fixture();
    let alpha = fixture.host.context("alpha").unwrap();
    alpha
        .open_external("https://accounts.example.com/authorize?a=1")
        .unwrap();
    for url in [
        "http://accounts.example.com/",
        "https://evil.example.com/",
        "https://accounts.example.com.evil.com/",
        "file:///etc/passwd",
        "not a url",
    ] {
        assert!(
            matches!(alpha.open_external(url), Err(HostError::Http(_))),
            "{url}"
        );
    }
    assert!(matches!(
        fixture
            .host
            .context("beta")
            .unwrap()
            .open_external("https://accounts.example.com/"),
        Err(HostError::Http(HttpError::HostNotAllowed { .. }))
    ));
    assert_eq!(
        fixture.opener.opened(),
        vec!["https://accounts.example.com/authorize?a=1".to_owned()]
    );
}

#[tokio::test]
async fn the_loopback_returns_the_query_of_the_first_matching_request() {
    let fixture = fixture();
    let alpha = fixture.host.context("alpha").unwrap();
    let port = free_port();
    let redirect = alpha.oauth_loopback(port, "/callback").await.unwrap();
    let client = std::thread::spawn(move || {
        let missed = get(port, "/favicon.ico");
        let answered = get(port, "/callback?code=abc%20d&state=xyz");
        (missed, answered)
    });
    let params = redirect.wait().await.unwrap();
    let (missed, answered) = client.join().unwrap();
    assert_eq!(params.get("code").map(String::as_str), Some("abc d"));
    assert_eq!(params.get("state").map(String::as_str), Some("xyz"));
    assert!(missed.starts_with("HTTP/1.1 404"), "{missed}");
    assert!(answered.starts_with("HTTP/1.1 200"), "{answered}");
    assert!(answered.contains("You can close this tab"), "{answered}");
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
}

#[tokio::test]
async fn the_loopback_gives_up_after_its_timeout() {
    let fixture = fixture();
    let alpha = fixture.host.context("alpha").unwrap();
    let redirect = alpha
        .oauth_loopback(free_port(), "/callback")
        .await
        .unwrap()
        .within(Duration::from_millis(50));
    assert!(matches!(redirect.wait().await, Err(LoopbackError::Timeout)));
}

#[tokio::test]
async fn the_loopback_refuses_busy_and_privileged_ports_and_bad_paths() {
    let fixture = fixture();
    let alpha = fixture.host.context("alpha").unwrap();
    let busy = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = busy.local_addr().unwrap().port();
    assert!(matches!(
        alpha.oauth_loopback(port, "/callback").await,
        Err(HostError::Loopback(LoopbackError::Busy { .. }))
    ));
    assert!(matches!(
        alpha.oauth_loopback(80, "/callback").await,
        Err(HostError::Loopback(LoopbackError::Port(80)))
    ));
    assert!(matches!(
        alpha.oauth_loopback(free_port(), "callback").await,
        Err(HostError::Loopback(LoopbackError::Path(_)))
    ));
}
