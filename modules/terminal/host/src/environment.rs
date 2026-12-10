pub type Variables = Vec<(String, String)>;

pub const TERM_PROGRAM: &str = "tidelog-cadence";

const ALLOWED_SECRETS: [&str; 2] = ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN"];

const SECRET_PREFIXES: [&str; 5] = ["JIRA_", "CLOCKIFY_", "SPOTIFY_", "CADENCE_", "TIDELOG_"];

const SECRET_PARTS: [&str; 6] = ["TOKEN", "SECRET", "API_KEY", "APIKEY", "PASSWORD", "PASSWD"];

const IDENTITY_NAMES: [&str; 17] = [
    "TERM",
    "COLORTERM",
    "TERM_PROGRAM",
    "TERM_PROGRAM_VERSION",
    "TERM_SESSION_ID",
    "WT_SESSION",
    "WT_PROFILE_ID",
    "TMUX",
    "TMUX_PANE",
    "VTE_VERSION",
    "CLAUDECODE",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SSE_PORT",
    "__CFBUNDLEIDENTIFIER",
    "XPC_SERVICE_NAME",
    "XPC_FLAGS",
];

const IDENTITY_PREFIXES: [&str; 6] = [
    "KITTY_",
    "ITERM_",
    "WEZTERM_",
    "ALACRITTY_",
    "GHOSTTY_",
    "KONSOLE_",
];

const SHELL_STATE: [&str; 4] = ["PWD", "OLDPWD", "SHLVL", "_"];

#[derive(Debug, Clone, Default)]
pub struct EnvironmentOptions {
    pub term_program_version: String,
    pub overrides: Variables,
}

#[derive(Debug, Clone, Default)]
pub struct LoginAccount {
    pub name: String,
    pub home: String,
    pub shell: String,
}

#[must_use]
pub fn is_secret_variable(name: &str) -> bool {
    let key = name.to_ascii_uppercase();
    if ALLOWED_SECRETS.contains(&key.as_str()) {
        return false;
    }
    SECRET_PREFIXES.iter().any(|prefix| key.starts_with(prefix))
        || SECRET_PARTS.iter().any(|part| key.contains(part))
}

#[must_use]
pub fn is_terminal_identity_variable(name: &str) -> bool {
    let key = name.to_ascii_uppercase();
    IDENTITY_NAMES.contains(&key.as_str())
        || IDENTITY_PREFIXES
            .iter()
            .any(|prefix| key.starts_with(prefix))
}

#[must_use]
pub fn is_utf8_locale(locale: &str) -> bool {
    let key = locale.to_ascii_uppercase();
    key.contains("UTF-8") || key.contains("UTF8")
}

#[must_use]
pub fn child_environment(
    inherited: &[(String, String)],
    options: &EnvironmentOptions,
) -> Variables {
    let mut set: Variables = vec![
        ("TERM".to_owned(), "xterm-256color".to_owned()),
        ("COLORTERM".to_owned(), "truecolor".to_owned()),
        ("TERM_PROGRAM".to_owned(), TERM_PROGRAM.to_owned()),
        (
            "TERM_PROGRAM_VERSION".to_owned(),
            options.term_program_version.clone(),
        ),
    ];
    set.extend(options.overrides.iter().cloned());
    let mut result: Variables = inherited
        .iter()
        .filter(|(name, _)| {
            !name.is_empty()
                && !is_secret_variable(name)
                && !is_terminal_identity_variable(name)
                && !SHELL_STATE.contains(&name.as_str())
                && !set.iter().any(|(key, _)| key == name)
        })
        .cloned()
        .collect();
    for (name, value) in set {
        match result.iter_mut().find(|(key, _)| *key == name) {
            Some(entry) => entry.1 = value,
            None => result.push((name, value)),
        }
    }
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}

fn lookup<'a>(inherited: &'a [(String, String)], name: &str) -> Option<&'a str> {
    inherited
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
        .filter(|value| !value.is_empty())
}

#[must_use]
pub fn login_defaults(
    inherited: &[(String, String)],
    account: &LoginAccount,
    locale: &str,
) -> Variables {
    let mut result = Variables::new();
    let mut push = |name: &str, value: &str| result.push((name.to_owned(), value.to_owned()));
    if !account.shell.is_empty() {
        push("SHELL", &account.shell);
    }
    if lookup(inherited, "HOME").is_none() && !account.home.is_empty() {
        push("HOME", &account.home);
    }
    if !account.name.is_empty() {
        for name in ["USER", "LOGNAME"] {
            if lookup(inherited, name).is_none() {
                push(name, &account.name);
            }
        }
    }
    if !locale.is_empty() && lookup(inherited, "LC_ALL").is_none() {
        let ctype = lookup(inherited, "LC_CTYPE");
        let lang = lookup(inherited, "LANG");
        if !is_utf8_locale(ctype.or(lang).unwrap_or_default()) {
            if lang.is_none() {
                push("LANG", locale);
            }
            if ctype.is_some() || lang.is_some() {
                push("LC_CTYPE", locale);
            }
        }
    }
    result
}
