//! Settings for sign-in with Google, from `config.toml` and the environment.

use std::path::{Path, PathBuf};

use crate::config::{AuthConfig, AuthMode};

const DB_FILE: &str = "auth.db";
const KEY_FILE: &str = "auth-jwt.pem";

/// The sign-in settings as the sign-in library reads them. `config.toml` comes first and
/// `env` last, because the last value for a name wins.
///
/// `data_dir` is where new sign-ins are stored. Older versions always stored them in
/// `old_dir`, so files that are already there stay in use.
pub fn auth_source_vars(
    auth: &AuthConfig,
    data_dir: &Path,
    old_dir: Option<&Path>,
    env: impl IntoIterator<Item = (String, String)>,
) -> Vec<(String, String)> {
    let database = stored_file(&auth.sqlite_path, DB_FILE, data_dir, old_dir);
    let key = stored_file(&auth.key_path, KEY_FILE, data_dir, old_dir);
    let mode = match auth.mode {
        AuthMode::Bearer => "bearer",
        AuthMode::OAuth => "oauth",
    };
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let mut vars: Vec<(String, String)> = [
        ("PUBLIC_URL", text(&auth.public_url)),
        ("GOOGLE_CLIENT_ID", text(&auth.google_client_id)),
        ("GOOGLE_CLIENT_SECRET", text(&auth.google_client_secret)),
        ("AUTH_ADMIN_EMAIL", auth.admin_email.clone()),
        ("AUTH_SQLITE_PATH", database.display().to_string()),
        ("AUTH_KEY_PATH", key.display().to_string()),
        (
            "AUTH_ACCESS_TOKEN_TTL_SECS",
            auth.access_token_ttl_secs.to_string(),
        ),
        (
            "AUTH_REFRESH_TOKEN_TTL_SECS",
            auth.refresh_token_ttl_secs.to_string(),
        ),
        ("AUTH_CODE_TTL_SECS", auth.auth_code_ttl_secs.to_string()),
        (
            "AUTH_REGISTER_REQUESTS_PER_MINUTE",
            auth.register_rpm.to_string(),
        ),
        (
            "AUTH_AUTHORIZE_REQUESTS_PER_MINUTE",
            auth.authorize_rpm.to_string(),
        ),
        (
            "AUTH_ALLOWED_REDIRECT_URIS",
            auth.allowed_client_redirect_uris.join(","),
        ),
    ]
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .map(|(name, value)| (format!("TAILSCALE_MCP_{name}"), value))
    .collect();
    // An empty environment variable counts as not set, like everywhere else.
    vars.extend(env.into_iter().filter(|(_, value)| !value.is_empty()));
    // Worked out by `Config::load` from both sources, so it goes last.
    vars.push(("TAILSCALE_MCP_AUTH_MODE".into(), mode.into()));
    vars
}

/// What to tell someone whose `config.toml` has sign-in settings that do nothing.
pub fn unused_settings(auth: &AuthConfig) -> Vec<&'static str> {
    if auth.allowed_emails.is_empty() {
        return Vec::new();
    }
    vec!["allowed_emails in config.toml isn't used: it doesn't let anyone in"]
}

/// The folder older versions used when no path was set, also outside Docker.
pub fn old_sign_in_dir() -> Option<PathBuf> {
    Some(PathBuf::from("/data"))
}

/// Says which files from an older version are in use, and how to choose others.
/// `vars` is the result of [`auth_source_vars`] for the same folders.
pub fn old_files_notice(
    auth: &AuthConfig,
    data_dir: &Path,
    old_dir: Option<&Path>,
    vars: &[(String, String)],
) -> Option<String> {
    let old_dir = old_dir?;
    let in_use: Vec<String> = [
        ("TAILSCALE_MCP_AUTH_SQLITE_PATH", &auth.sqlite_path, DB_FILE),
        ("TAILSCALE_MCP_AUTH_KEY_PATH", &auth.key_path, KEY_FILE),
    ]
    .into_iter()
    .filter_map(|(name, configured, file)| {
        let old = old_dir.join(file);
        let mut values = vars.iter().filter(|(key, _)| key == name);
        let (_, chosen) = values.next()?;
        // A second value comes from the environment: the person chose that path.
        let fell_back = values.next().is_none()
            && Path::new(chosen) == old
            && wanted_file(configured, file, data_dir) != old;
        fell_back.then(|| chosen.clone())
    })
    .collect();
    if in_use.is_empty() {
        return None;
    }
    Some(format!(
        "using sign-in files from an older version or another program: {}. \
         Set TAILSCALE_MCP_AUTH_SQLITE_PATH and TAILSCALE_MCP_AUTH_KEY_PATH to choose others",
        in_use.join(", ")
    ))
}

fn wanted_file(configured: &str, name: &str, data_dir: &Path) -> PathBuf {
    if configured.is_empty() {
        data_dir.join(name)
    } else {
        PathBuf::from(configured)
    }
}

fn stored_file(configured: &str, name: &str, data_dir: &Path, old_dir: Option<&Path>) -> PathBuf {
    let wanted = wanted_file(configured, name, data_dir);
    match old_dir.map(|dir| dir.join(name)) {
        Some(old) if !wanted.exists() && old.exists() => old,
        _ => wanted,
    }
}

#[cfg(test)]
#[path = "oauth_tests.rs"]
mod tests;
