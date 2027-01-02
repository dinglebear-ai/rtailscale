use std::collections::HashMap;

use super::*;

fn resolve(
    auth: &AuthConfig,
    data_dir: &Path,
    old_dir: &Path,
    env: &[(&str, &str)],
) -> HashMap<String, String> {
    let env = env
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()));
    auth_source_vars(auth, data_dir, Some(old_dir), env)
        .into_iter()
        .collect()
}

#[test]
fn config_file_values_are_used_and_the_environment_wins() {
    let dir = tempfile::tempdir().unwrap();
    let config: crate::config::Config = toml::from_str(
        r#"
        [mcp.auth]
        mode = "oauth"
        public_url = "https://from-file.example"
        google_client_id = "file-id"
        google_client_secret = "file-secret"
        admin_email = "file@example.com"
        refresh_token_ttl_secs = 60
        allowed_client_redirect_uris = ["https://a.example/cb", "https://b.example/cb"]
        "#,
    )
    .unwrap();
    let vars = resolve(
        &config.mcp.auth,
        dir.path(),
        dir.path(),
        &[
            ("TAILSCALE_MCP_GOOGLE_CLIENT_ID", "env-id"),
            ("TAILSCALE_MCP_PUBLIC_URL", ""),
            (
                "TAILSCALE_MCP_TOKEN_ENCRYPTION_KEY",
                "0101010101010101010101010101010101010101010101010101010101010101",
            ),
        ],
    );
    assert_eq!(vars["TAILSCALE_MCP_GOOGLE_CLIENT_ID"], "env-id");
    assert_eq!(
        vars["TAILSCALE_MCP_PUBLIC_URL"],
        "https://from-file.example"
    );

    let built = lab_auth::config::AuthConfigBuilder::new()
        .env_prefix("TAILSCALE_MCP")
        .build_from_sources(vars)
        .unwrap();
    assert_eq!(built.google.client_id, "env-id");
    assert_eq!(built.google.client_secret, "file-secret");
    assert_eq!(built.admin_emails, ["file@example.com"]);
    assert_eq!(built.refresh_token_ttl.as_secs(), 60);
    assert_eq!(built.allowed_client_redirect_uris.len(), 2);
    assert_eq!(built.sqlite_path, dir.path().join("auth.db"));
    assert_eq!(built.key_path, dir.path().join("auth-jwt.pem"));
}

#[test]
fn existing_sign_ins_stay_where_they_are() {
    let data = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();
    std::fs::write(old.path().join("auth.db"), "").unwrap();
    std::fs::write(old.path().join("auth-jwt.pem"), "").unwrap();
    let paths = |auth: &AuthConfig, env: &[(&str, &str)]| {
        let vars = resolve(auth, data.path(), old.path(), env);
        (
            PathBuf::from(&vars["TAILSCALE_MCP_AUTH_SQLITE_PATH"]),
            PathBuf::from(&vars["TAILSCALE_MCP_AUTH_KEY_PATH"]),
        )
    };

    // Also when config.toml names a path that older versions never looked at.
    let configured = AuthConfig {
        sqlite_path: data.path().join("other.db").display().to_string(),
        ..AuthConfig::default()
    };
    for auth in [&AuthConfig::default(), &configured] {
        assert_eq!(
            paths(auth, &[]),
            (old.path().join("auth.db"), old.path().join("auth-jwt.pem"))
        );
    }
    assert_eq!(
        paths(
            &AuthConfig::default(),
            &[("TAILSCALE_MCP_AUTH_SQLITE_PATH", "/set/by/you.db")]
        ),
        (
            PathBuf::from("/set/by/you.db"),
            old.path().join("auth-jwt.pem")
        )
    );

    std::fs::write(data.path().join("auth.db"), "").unwrap();
    std::fs::write(data.path().join("auth-jwt.pem"), "").unwrap();
    assert_eq!(
        paths(&AuthConfig::default(), &[]),
        (
            data.path().join("auth.db"),
            data.path().join("auth-jwt.pem")
        )
    );
}

#[test]
fn a_new_server_gets_its_own_folder() {
    let data = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();
    let vars = resolve(&AuthConfig::default(), data.path(), old.path(), &[]);
    assert_eq!(
        PathBuf::from(&vars["TAILSCALE_MCP_AUTH_SQLITE_PATH"]),
        data.path().join("auth.db")
    );
    assert_eq!(
        PathBuf::from(&vars["TAILSCALE_MCP_AUTH_KEY_PATH"]),
        data.path().join("auth-jwt.pem")
    );
}

#[test]
fn settings_that_do_nothing_are_reported_only_when_set() {
    assert!(unused_settings(&AuthConfig::default()).is_empty());
    let auth = AuthConfig {
        allowed_emails: vec!["a@example.com".into()],
        ..AuthConfig::default()
    };
    assert_eq!(unused_settings(&auth).len(), 1);
}

#[test]
fn old_files_in_use_are_named_unless_they_were_chosen() {
    let data = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();
    let auth = AuthConfig::default();
    let notice = |env: &[(&str, String)]| {
        let env = env
            .iter()
            .map(|(key, value)| (key.to_string(), value.clone()));
        let vars = auth_source_vars(&auth, data.path(), Some(old.path()), env);
        old_files_notice(&auth, data.path(), Some(old.path()), &vars)
    };
    assert_eq!(notice(&[]), None);

    let old_db = old.path().join("auth.db").display().to_string();
    std::fs::write(&old_db, "").unwrap();
    let text = notice(&[]).unwrap();
    assert!(text.contains(&old_db), "{text}");
    assert!(text.contains("TAILSCALE_MCP_AUTH_SQLITE_PATH"), "{text}");
    assert!(!text.contains("auth-jwt.pem"), "{text}");
    assert_eq!(notice(&[("TAILSCALE_MCP_AUTH_SQLITE_PATH", old_db)]), None);
}
