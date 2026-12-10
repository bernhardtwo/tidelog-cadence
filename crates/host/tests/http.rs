#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use cadence_host::{HttpError, HttpRequest, ScopedHttp};

fn hosts(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn serve_once(response: &'static [u8]) -> (u16, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buffer = [0_u8; 4096];
        let read = stream.read(&mut buffer).unwrap();
        stream.write_all(response).unwrap();
        String::from_utf8_lossy(&buffer[..read]).into_owned()
    });
    (port, handle)
}

#[test]
fn only_declared_hosts_over_https_pass() {
    let http = ScopedHttp::new("beta", &hosts(&["example.com"])).unwrap();
    assert!(http.check("https://example.com/x").is_ok());
    assert!(http.check("https://EXAMPLE.com/").is_ok());
    for (url, scheme) in [
        ("https://evil.com/", false),
        ("https://sub.example.com/", false),
        ("https://example.com.evil.com/", false),
        ("https://example.com@evil.com/", false),
        ("http://example.com/", true),
        ("file:///etc/passwd", true),
    ] {
        let result = http.check(url);
        if scheme {
            assert!(
                matches!(result, Err(HttpError::SchemeNotAllowed { .. })),
                "{url}"
            );
        } else {
            assert!(
                matches!(result, Err(HttpError::HostNotAllowed { .. })),
                "{url}"
            );
        }
    }
    assert!(matches!(
        http.check("not a url"),
        Err(HttpError::InvalidUrl(_))
    ));
}

#[test]
fn a_module_without_network_reaches_nothing() {
    let http = ScopedHttp::new("alpha", &[]).unwrap();
    assert!(matches!(
        http.check("https://example.com/"),
        Err(HttpError::HostNotAllowed { .. })
    ));
}

#[tokio::test]
async fn a_redirect_to_an_undeclared_host_is_blocked() {
    let (port, server) = serve_once(
        b"HTTP/1.1 302 Found\r\nLocation: http://localhost.evil:1/\r\nContent-Length: 0\r\n\r\n",
    );
    let http = ScopedHttp::allowing_plain_http("beta", &hosts(&["127.0.0.1"])).unwrap();
    let result = http.get_text(&format!("http://127.0.0.1:{port}/")).await;
    assert!(
        matches!(result, Err(HttpError::RedirectBlocked { .. })),
        "{result:?}"
    );
    server.join().unwrap();
}

#[tokio::test]
async fn a_form_post_sends_headers_and_body() {
    let (port, server) = serve_once(
        b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\n\r\n{\"ok\":true}",
    );
    let http = ScopedHttp::allowing_plain_http("beta", &hosts(&["127.0.0.1"])).unwrap();
    let request = HttpRequest::post(&format!("http://127.0.0.1:{port}/token"))
        .bearer("abc")
        .form(&[("grant_type", "authorization_code"), ("code", "x y")]);
    let response = http.send(request).await.unwrap();
    assert_eq!(response.status, 200);
    let body: serde_json::Value = response.json().unwrap();
    assert_eq!(body["ok"], true);
    let seen = server.join().unwrap();
    assert!(seen.starts_with("POST /token "), "{seen}");
    assert!(
        seen.to_ascii_lowercase()
            .contains("authorization: bearer abc"),
        "{seen}"
    );
    assert!(
        seen.contains("grant_type=authorization_code&code=x+y"),
        "{seen}"
    );
}
