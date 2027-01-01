---
title: "Setup Guide"
created: 2026-05-13
updated: 2026-07-30
---

# Setup Guide

## 1. Get a Tailscale API key

Create an API key in the Tailscale admin console:

```text
https://login.tailscale.com/admin/settings/keys
```

Use the minimum capability needed for the actions exposed to clients.

## 2. Configure credentials

Host installs load `~/.tailscale-mcp/.env`; containers load `/data/.env`.
Process environment values win over files.

```bash
mkdir -p ~/.tailscale-mcp
chmod 700 ~/.tailscale-mcp
cat > ~/.tailscale-mcp/.env <<'EOF'
TAILSCALE_API_KEY=tskey-api-...
TAILSCALE_TAILNET=-
EOF
chmod 600 ~/.tailscale-mcp/.env
```

`TAILSCALE_TAILNET=-` targets the default personal tailnet. Organization
tailnets usually use the org domain.

## 3. Run the CLI

```bash
npx -y @dinglebear/rtailscale devices --json
npx -y @dinglebear/rtailscale users --json
```

The npm package launches the Rust binary `rtailscale`.

## Plugins for Claude Code and Codex

The checkout contains native Claude Code and Codex compatibility manifests and
portable Agent Plugins metadata under `plugins/tailscale/`. Both launch the local `rtailscale mcp` binary from PATH in stdio mode.
On macOS, build from source with Rust 1.99.1 and make the binary available on PATH;
the published npm launcher currently targets Linux x64 and Windows x64. Claude Code can supply the API key from its
plugin configuration; Codex and portable clients use the credential file above
or the user's process environment. The plugin does not deploy an HTTP service or
run install hooks. The read-only `setup plugin-hook --no-repair` does not install
or modify a runtime binary.

The plugin layout and local MCP handshake can be tested without using a real
Tailscale API key with `cargo test --locked --test plugin_contract`.

## 4. Run stdio MCP

Use stdio for local child-process MCP clients:

```bash
npx -y @dinglebear/rtailscale mcp
```

Claude Code example:

```json
{
  "mcpServers": {
    "tailscale": {
      "command": "npx",
      "args": ["-y", "@dinglebear/rtailscale", "mcp"],
      "env": {
        "TAILSCALE_API_KEY": "tskey-api-...",
        "TAILSCALE_TAILNET": "-"
      }
    }
  }
}
```

## 5. Run HTTP MCP

Loopback development:

```bash
TAILSCALE_MCP_HOST=127.0.0.1 npx -y @dinglebear/rtailscale serve
curl -sf http://127.0.0.1:40040/health
```

Shared deployments must configure one of:

- `TAILSCALE_MCP_TOKEN`
- `TAILSCALE_MCP_AUTH_MODE=oauth`
- `TAILSCALE_NOAUTH=true` when an upstream gateway already enforces auth

## 6. Docker

```bash
cp .env.example .env
docker compose up -d
docker compose logs -f
```

The container exposes MCP on port `40040` by default and uses `/data/.env`.

## 7. Plugin setup

From this checkout:

```bash
claude plugin install plugins/tailscale
```

The plugin hook calls:

```bash
${CLAUDE_PLUGIN_ROOT}/bin/rtailscale setup plugin-hook
```

## Troubleshooting

| Symptom | Check |
|---|---|
| Missing API key | Set `TAILSCALE_API_KEY` in env or `~/.tailscale-mcp/.env`. |
| HTTP startup refused | Non-loopback binds need bearer auth, OAuth, or `TAILSCALE_NOAUTH=true`. |
| Stdio client logs JSON errors | Ensure the client command includes `mcp`. |
| Delete rejected | Set `TAILSCALE_ALLOW_DESTRUCTIVE=true` and pass `confirm=true`. |
