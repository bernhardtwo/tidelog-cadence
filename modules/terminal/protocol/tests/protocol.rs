#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_terminal_protocol::{
    Encoding, Event, ProtocolError, Request, decode_event, decode_request, encode,
};

#[test]
fn requests_travel_as_one_json_line_each() {
    let cases = [
        (
            Request::Open { cols: 80, rows: 24 },
            r#"{"type":"open","cols":80,"rows":24}"#,
        ),
        (
            Request::Input {
                data: "ls\r".to_owned(),
                encoding: Encoding::Utf8,
            },
            r#"{"type":"input","data":"ls\r","encoding":"utf8"}"#,
        ),
        (
            Request::Resize {
                cols: 120,
                rows: 40,
            },
            r#"{"type":"resize","cols":120,"rows":40}"#,
        ),
        (Request::Close, r#"{"type":"close"}"#),
    ];
    for (request, json) in cases {
        let line = encode(&request).unwrap();
        assert_eq!(line, format!("{json}\n"));
        assert_eq!(decode_request(&line).unwrap(), request);
    }
}

#[test]
fn input_defaults_to_utf8_and_accepts_base64() {
    let text = decode_request(r#"{"type":"input","data":"é\u0003"}"#).unwrap();
    assert_eq!(text.input_bytes().unwrap(), "é\u{3}".as_bytes());
    let binary = decode_request(r#"{"type":"input","data":"AP8b","encoding":"base64"}"#).unwrap();
    assert_eq!(binary.input_bytes().unwrap(), vec![0x00, 0xff, 0x1b]);
    assert!(matches!(
        decode_request(r#"{"type":"input","data":"%%%","encoding":"base64"}"#)
            .unwrap()
            .input_bytes(),
        Err(ProtocolError::Base64(_))
    ));
    assert_eq!(Request::Close.input_bytes().unwrap().len(), 0);
}

#[test]
fn output_carries_raw_bytes_as_base64() {
    let bytes = [0x1b, b'[', b'3', b'1', b'm', 0xe2, 0x9c];
    let event = Event::output(&bytes);
    let line = encode(&event).unwrap();
    assert_eq!(line, "{\"type\":\"output\",\"data\":\"G1szMW3inA==\"}\n");
    let decoded = decode_event(&line).unwrap();
    assert_eq!(decoded, event);
    assert_eq!(decoded.output_bytes().unwrap(), bytes);
}

#[test]
fn exit_and_error_events_round_trip() {
    for (event, json) in [
        (Event::Exit { code: Some(0) }, r#"{"type":"exit","code":0}"#),
        (Event::Exit { code: None }, r#"{"type":"exit","code":null}"#),
        (
            Event::Error {
                message: "no shell".to_owned(),
            },
            r#"{"type":"error","message":"no shell"}"#,
        ),
    ] {
        assert_eq!(encode(&event).unwrap(), format!("{json}\n"));
        assert_eq!(decode_event(json).unwrap(), event);
    }
}

#[test]
fn unknown_types_fields_and_garbage_are_refused() {
    for line in [
        r#"{"type":"spawn","program":"/bin/rm"}"#,
        r#"{"type":"open","cols":80,"rows":24,"program":"/bin/rm"}"#,
        r#"{"type":"open","cols":-1,"rows":24}"#,
        r#"{"type":"input","data":"x","encoding":"latin1"}"#,
        "not json",
        "",
    ] {
        assert!(
            matches!(decode_request(line), Err(ProtocolError::Json(_))),
            "{line}"
        );
    }
    assert!(matches!(
        decode_event(r#"{"type":"output"}"#),
        Err(ProtocolError::Json(_))
    ));
}
