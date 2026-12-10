#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use cadence_host::{HttpError, HttpRequest, MockResponse, MockServer, ScopedHttp};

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

#[tokio::test]
async fn response_headers_are_readable_without_regard_to_case() {
    let (port, server) = serve_once(
        b"HTTP/1.1 429 Too Many Requests\r\nRetry-After: 7\r\nContent-Length: 0\r\n\r\n",
    );
    let http = ScopedHttp::allowing_plain_http("beta", &hosts(&["127.0.0.1"])).unwrap();
    let response = http
        .send(HttpRequest::get(&format!("http://127.0.0.1:{port}/")))
        .await
        .unwrap();
    assert_eq!(response.status, 429);
    assert_eq!(response.header("retry-after"), Some("7"));
    assert_eq!(response.header("RETRY-AFTER"), Some("7"));
    assert_eq!(response.header("x-missing"), None);
    server.join().unwrap();
}

#[tokio::test]
async fn the_mock_server_answers_scripted_routes_and_records_requests() {
    let server = MockServer::start().unwrap();
    server.on(
        "PUT",
        "/v1/me/player/play",
        MockResponse::new(204, "").header("X-Seen", "yes"),
    );
    server.on("GET", "/v1/me", MockResponse::new(200, r#"{"id":"first"}"#));
    server.on(
        "GET",
        "/v1/me",
        MockResponse::new(200, r#"{"id":"second"}"#),
    );
    let http = ScopedHttp::allowing_plain_http("beta", &hosts(&["127.0.0.1"])).unwrap();
    let play = http
        .send(
            HttpRequest::put(&format!("{}/v1/me/player/play?device_id=d1", server.url()))
                .bearer("t")
                .json(&serde_json::json!({ "context_uri": "spotify:playlist:p" }))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!((play.status, play.header("x-seen")), (204, Some("yes")));
    let mut ids = Vec::new();
    for _ in 0..3 {
        let (_, text) = http
            .get_text(&format!("{}/v1/me", server.url()))
            .await
            .unwrap();
        ids.push(text);
    }
    assert_eq!(
        ids,
        vec![
            r#"{"id":"first"}"#,
            r#"{"id":"second"}"#,
            r#"{"id":"second"}"#
        ]
    );
    let (status, _) = http
        .get_text(&format!("{}/unknown", server.url()))
        .await
        .unwrap();
    assert_eq!(status, 404);
    let requests = server.requests();
    assert_eq!(requests.len(), 5);
    assert_eq!(requests[0].method, "PUT");
    assert_eq!(requests[0].path, "/v1/me/player/play");
    assert_eq!(requests[0].query, "device_id=d1");
    assert_eq!(requests[0].header("authorization"), Some("Bearer t"));
    assert_eq!(requests[0].body, r#"{"context_uri":"spotify:playlist:p"}"#);
}
