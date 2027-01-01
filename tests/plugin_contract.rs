//! Validate plugin discovery and local stdio wiring without installing a plugin or contacting Tailscale.
use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Command,
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("plugins/tailscale")
}

fn read(name: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(root().join(name)).unwrap()).unwrap()
}

#[test]
fn manifests_have_real_mcp_targets_and_valid_skill_paths() {
    for (manifest, config) in [
        (".claude-plugin/plugin.json", "./.mcp.json"),
        (".codex-plugin/plugin.json", "./mcp.json"),
    ] {
        let m = read(manifest);
        assert_eq!(m["name"], "tailscale");
        assert_eq!(m["license"], "AGPL-3.0-only");
        assert_eq!(m["mcpServers"], config);
        assert!(m.get("version").is_none());
        assert!(m.get("hooks").is_none());
        assert!(
            root()
                .join(m["skills"].as_str().unwrap())
                .join("tailscale/SKILL.md")
                .exists()
        );
        let server = &read(config)["mcpServers"]["tailscale"];
        assert_eq!(server["type"], "stdio");
        assert_eq!(server["command"], "rtailscale");
        assert_eq!(server["args"], json!(["mcp"]));
    }
    let claude = read(".claude-plugin/plugin.json");
    let config = read(".mcp.json");
    for (_, v) in config["mcpServers"]["tailscale"]["env"]
        .as_object()
        .unwrap()
    {
        let key = v
            .as_str()
            .unwrap()
            .strip_prefix("${user_config.")
            .unwrap()
            .strip_suffix('}')
            .unwrap();
        assert!(claude["userConfig"].get(key).is_some());
    }
    let portable = read("plugin.json");
    assert_eq!(portable["name"], "tailscale");
    assert!(portable.get("version").is_none());
    let portable_mcp = read("mcp.json");
    assert!(portable_mcp["mcpServers"]["tailscale"].get("env").is_none());
}

#[tokio::test]
async fn plugin_stdio_serves_catalog_with_fixture_credentials() {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rtailscale"))
        .arg("mcp")
        .env_clear()
        .env("HOME", home.path())
        .env("TAILSCALE_API_KEY", "fixture-not-a-real-key")
        .env("TAILSCALE_TAILNET", "-")
        .env("TAILSCALE_ALLOW_DESTRUCTIVE", "false")
        .current_dir(home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"plugin-fixture","version":"1"}}});
    stdin
        .write_all(format!("{init}\n").as_bytes())
        .await
        .unwrap();
    let result = tokio::time::timeout(Duration::from_secs(10), stdout.next_line())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let result: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(result["id"], 1);
    assert!(result["result"]["capabilities"]["tools"].is_object());
    let registry: Value = serde_json::from_str(include_str!("../server.json")).unwrap();
    let info = &result["result"]["serverInfo"];
    assert_eq!(info["title"], registry["title"]);
    assert_eq!(info["description"], registry["description"]);
    let instructions = result["result"]["instructions"].as_str().unwrap();
    for expected in [
        "tailscale_list_tailnet_devices",
        "tailscale:read",
        "tailscale:admin",
        "confirm=true",
        "TAILSCALE_ALLOW_DESTRUCTIVE",
        "ifMatch",
        "API credentials",
    ] {
        assert!(
            instructions.contains(expected),
            "Missing guidance: {expected}"
        );
    }
    stdin.write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n").await.unwrap();
    let result = tokio::time::timeout(Duration::from_secs(10), stdout.next_line())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let result: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(result["id"], 2);
    let tools = result["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 81);
    assert!(
        tools
            .iter()
            .any(|t| t["name"] == "tailscale_list_tailnet_devices")
    );
    child.kill().await.unwrap();
}
