#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_terminal_host::environment::{
    EnvironmentOptions, LoginAccount, child_environment, is_secret_variable,
    is_terminal_identity_variable, is_utf8_locale, login_defaults,
};

fn vars(entries: &[&str]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|entry| {
            let (name, value) = entry.split_once('=').unwrap();
            (name.to_owned(), value.to_owned())
        })
        .collect()
}

fn value(environment: &[(String, String)], name: &str) -> Option<String> {
    environment
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
}

const INHERITED: &[&str] = &[
    "PATH=/usr/bin:/bin",
    "CLOCKIFY_API_KEY=fake-clockify",
    "jira_api_token=fake-jira",
    "SPOTIFY_CLIENT_ID=0123456789abcdef",
    "CADENCE_PROFILE=/tmp/scratch",
    "TIDELOG_DEBUG=1",
    "MY_GITHUB_TOKEN=fake-github",
    "DB_PASSWORD=hunter2",
    "AWS_SECRET_ACCESS_KEY=fake-aws",
    "ANTHROPIC_API_KEY=sk-ant-keep",
    "TERM=dumb",
    "TERM_PROGRAM=WezTerm",
    "WT_SESSION=abc",
    "KITTY_WINDOW_ID=3",
    "WEZTERM_PANE=1",
    "TMUX=/tmp/tmux",
    "CLAUDECODE=1",
    "CLAUDE_CODE_CHILD_SESSION=1",
    "CLAUDE_CODE_USE_BEDROCK=1",
    "LANG=es_ES.UTF-8",
];

fn options() -> EnvironmentOptions {
    EnvironmentOptions {
        term_program_version: "0.1.0".to_owned(),
        overrides: Vec::new(),
    }
}

#[test]
fn secrets_and_the_apps_own_variables_are_never_inherited() {
    let child = child_environment(&vars(INHERITED), &options());
    for name in [
        "CLOCKIFY_API_KEY",
        "jira_api_token",
        "SPOTIFY_CLIENT_ID",
        "CADENCE_PROFILE",
        "TIDELOG_DEBUG",
        "MY_GITHUB_TOKEN",
        "DB_PASSWORD",
        "AWS_SECRET_ACCESS_KEY",
    ] {
        assert_eq!(value(&child, name), None, "{name}");
        assert!(is_secret_variable(name), "{name}");
    }
    assert!(
        child
            .iter()
            .all(|(_, value)| !value.contains("fake-") && !value.contains("hunter2"))
    );
}

#[test]
fn claude_code_keeps_its_own_key_and_settings() {
    let child = child_environment(&vars(INHERITED), &options());
    assert_eq!(
        value(&child, "ANTHROPIC_API_KEY").as_deref(),
        Some("sk-ant-keep")
    );
    assert_eq!(
        value(&child, "CLAUDE_CODE_USE_BEDROCK").as_deref(),
        Some("1")
    );
    assert_eq!(value(&child, "LANG").as_deref(), Some("es_ES.UTF-8"));
    assert_eq!(value(&child, "PATH").as_deref(), Some("/usr/bin:/bin"));
    assert!(!is_secret_variable("ANTHROPIC_AUTH_TOKEN"));
}

#[test]
fn another_terminals_identity_is_replaced_by_ours() {
    let child = child_environment(&vars(INHERITED), &options());
    assert_eq!(value(&child, "TERM").as_deref(), Some("xterm-256color"));
    assert_eq!(value(&child, "COLORTERM").as_deref(), Some("truecolor"));
    assert_eq!(
        value(&child, "TERM_PROGRAM").as_deref(),
        Some("tidelog-cadence")
    );
    assert_eq!(
        value(&child, "TERM_PROGRAM_VERSION").as_deref(),
        Some("0.1.0")
    );
    for name in [
        "WT_SESSION",
        "KITTY_WINDOW_ID",
        "WEZTERM_PANE",
        "TMUX",
        "CLAUDECODE",
        "CLAUDE_CODE_CHILD_SESSION",
    ] {
        assert_eq!(value(&child, name), None, "{name}");
        assert!(is_terminal_identity_variable(name), "{name}");
    }
}

#[test]
fn the_result_is_sorted_and_overrides_win() {
    let child = child_environment(
        &vars(&["b=1", "A=2", "c=3"]),
        &EnvironmentOptions {
            term_program_version: "1".to_owned(),
            overrides: vars(&["c=9", "FORCE_HYPERLINK=1", "c=10"]),
        },
    );
    let names: Vec<&str> = child.iter().map(|(name, _)| name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
    assert_eq!(value(&child, "c").as_deref(), Some("10"));
    assert_eq!(child.iter().filter(|(name, _)| name == "c").count(), 1);
    assert_eq!(value(&child, "FORCE_HYPERLINK").as_deref(), Some("1"));
}

const LAUNCHD: &[&str] = &[
    "PATH=/usr/bin:/bin:/usr/sbin:/sbin",
    "HOME=/Users/me",
    "TMPDIR=/var/folders/xy/T/",
    "__CFBundleIdentifier=app.tidelog.cadence",
    "XPC_SERVICE_NAME=application.app.tidelog.cadence.123",
    "XPC_FLAGS=0x0",
    "__CF_USER_TEXT_ENCODING=0x1F5:0x0:0x8",
    "CLOCKIFY_API_KEY=fake-clockify",
];

fn account() -> LoginAccount {
    LoginAccount {
        name: "me".to_owned(),
        home: "/Users/me".to_owned(),
        shell: "/bin/zsh".to_owned(),
    }
}

fn login_child(extra: &[&str]) -> Vec<(String, String)> {
    let mut from = vars(LAUNCHD);
    from.extend(vars(extra));
    let overrides = login_defaults(&from, &account(), "es_ES.UTF-8");
    child_environment(
        &from,
        &EnvironmentOptions {
            term_program_version: "1.2.3".to_owned(),
            overrides,
        },
    )
}

#[test]
fn a_session_started_from_finder_gets_a_login_shells_environment() {
    let child = login_child(&[]);
    for (name, expected) in [
        ("SHELL", Some("/bin/zsh")),
        ("USER", Some("me")),
        ("LOGNAME", Some("me")),
        ("HOME", Some("/Users/me")),
        ("LANG", Some("es_ES.UTF-8")),
        ("LC_CTYPE", None),
        ("PATH", Some("/usr/bin:/bin:/usr/sbin:/sbin")),
        ("__CF_USER_TEXT_ENCODING", Some("0x1F5:0x0:0x8")),
        ("__CFBundleIdentifier", None),
        ("XPC_SERVICE_NAME", None),
        ("XPC_FLAGS", None),
        ("CLOCKIFY_API_KEY", None),
    ] {
        assert_eq!(value(&child, name).as_deref(), expected, "{name}");
    }
}

#[test]
fn the_shell_the_app_was_started_from_leaves_nothing_behind() {
    let child = login_child(&[
        "PWD=/Users/me/projects",
        "OLDPWD=/Users/me",
        "SHLVL=2",
        "_=/usr/bin/cargo",
        "SHELL=/bin/bash",
        "USER=someone",
        "TERM_PROGRAM=iTerm.app",
        "ITERM_SESSION_ID=w0",
    ]);
    for name in ["PWD", "OLDPWD", "SHLVL", "_", "ITERM_SESSION_ID"] {
        assert_eq!(value(&child, name), None, "{name}");
    }
    assert_eq!(value(&child, "SHELL").as_deref(), Some("/bin/zsh"));
    assert_eq!(value(&child, "USER").as_deref(), Some("someone"));
    assert_eq!(
        value(&child, "TERM_PROGRAM").as_deref(),
        Some("tidelog-cadence")
    );
}

#[test]
fn a_session_never_starts_without_a_utf8_character_type() {
    let kept = login_child(&["LANG=fr_FR.UTF-8"]);
    assert_eq!(value(&kept, "LANG").as_deref(), Some("fr_FR.UTF-8"));
    assert_eq!(value(&kept, "LC_CTYPE"), None);

    let ctype = login_child(&["LC_CTYPE=UTF-8"]);
    assert_eq!(value(&ctype, "LANG"), None);
    assert_eq!(value(&ctype, "LC_CTYPE").as_deref(), Some("UTF-8"));

    let plain = login_child(&["LANG=C"]);
    assert_eq!(value(&plain, "LANG").as_deref(), Some("C"));
    assert_eq!(value(&plain, "LC_CTYPE").as_deref(), Some("es_ES.UTF-8"));

    let chosen = login_child(&["LC_ALL=C"]);
    assert_eq!(value(&chosen, "LC_ALL").as_deref(), Some("C"));
    assert_eq!(value(&chosen, "LANG"), None);

    assert!(is_utf8_locale("en_US.UTF-8"));
    assert!(is_utf8_locale("C.utf8"));
    assert!(!is_utf8_locale("C"));
    assert!(!is_utf8_locale("es_ES.ISO8859-1"));
}

#[test]
fn an_empty_locale_or_account_adds_nothing() {
    let empty = LoginAccount {
        name: String::new(),
        home: String::new(),
        shell: String::new(),
    };
    assert_eq!(login_defaults(&vars(&["LANG=C"]), &empty, "").len(), 0);
}
