---
title: "Rtailscale settings"
created: 2026-05-13
updated: 2027-01-02
---

# Rtailscale settings

rtailscale looks in these places. What comes later wins:

1. The defaults below.
2. `config.toml` in the folder you start rtailscale from.
3. `~/.tailscale-mcp/.env`, or `/data/.env` in a container.
4. Environment variables.

rtailscale won't start if the `.env` file is a symlink.

## Tailscale

| Environment variable | In `config.toml` under `[tailscale]` | Default |
|---|---|---|
| `TAILSCALE_API_KEY` | `api_key` | empty: set your API key, and keep it secret |
| `TAILSCALE_TAILNET` | `tailnet` | `-`, the network your key belongs to |
| `TAILSCALE_ALLOW_DESTRUCTIVE` | `allow_destructive` | `false`. `true` turns on every tool that changes your network |

The address of Tailscale's web API can't be changed.

## The server

| Environment variable | In `config.toml` under `[mcp]` | Default |
|---|---|---|
| `TAILSCALE_MCP_HOST` | `host` | `0.0.0.0`, every network. Use `127.0.0.1` for this computer only |
| `TAILSCALE_MCP_PORT` | `port` | `40040` |
| `TAILSCALE_MCP_SERVER_NAME` | `server_name` | `tailscale-rmcp` |
| `TAILSCALE_MCP_TOKEN` | `api_token` | empty. Whoever has this password can use every tool you turned on |
| `TAILSCALE_MCP_ALLOWED_HOSTS` | `allowed_hosts` | empty. Names or addresses other computers use to reach rtailscale. It refuses others |
| `TAILSCALE_MCP_ALLOWED_ORIGINS` | `allowed_origins` | empty. More websites that may call rtailscale |
| `TAILSCALE_MCP_NO_AUTH` | `no_auth` | `false`. Never turn this on for a server that others can reach |
| `TAILSCALE_NOAUTH` | none | `false`. `true` lets rtailscale start on a network without a password |
| `TAILSCALE_MCP_HOME` | none | `~/.tailscale-mcp`. Another settings folder, only for `rtailscale setup` |
| `RUST_LOG` | none | `info` for the server, `warn` otherwise |

Separate several hosts or websites with commas. On a network, rtailscale only starts with
a password, with sign-in, or with `TAILSCALE_NOAUTH=true`. [Keep it safe](GUARDRAILS.md)
explains who gets in with which settings.

## Sign-in with Google

| Environment variable | In `config.toml` under `[mcp.auth]` | Default |
|---|---|---|
| `TAILSCALE_MCP_AUTH_MODE` | `mode` | `bearer`. `oauth` turns on sign-in |
| `TAILSCALE_MCP_PUBLIC_URL` | `public_url` | empty |
| `TAILSCALE_MCP_GOOGLE_CLIENT_ID` | `google_client_id` | empty |
| `TAILSCALE_MCP_GOOGLE_CLIENT_SECRET` | `google_client_secret` | empty |
| `TAILSCALE_MCP_AUTH_ADMIN_EMAIL` | `admin_email` | empty |
| `TAILSCALE_MCP_TOKEN_ENCRYPTION_KEY` | none | empty. Sign-in doesn't start without it |
| `TAILSCALE_MCP_AUTH_SQLITE_PATH` | `sqlite_path` | `auth.db` in `~/.tailscale-mcp`, or `/data` in Docker |
| `TAILSCALE_MCP_AUTH_KEY_PATH` | `key_path` | `auth-jwt.pem` in the same folder |
| `TAILSCALE_MCP_AUTH_ALLOWED_REDIRECT_URIS` | `allowed_client_redirect_uris` | empty |
| `TAILSCALE_MCP_AUTH_ACCESS_TOKEN_TTL_SECS` | `access_token_ttl_secs` | `3600`, or 1 hour |
| `TAILSCALE_MCP_AUTH_REFRESH_TOKEN_TTL_SECS` | `refresh_token_ttl_secs` | `2592000`, or 30 days |
| `TAILSCALE_MCP_AUTH_CODE_TTL_SECS` | `auth_code_ttl_secs` | `300`, or 5 minutes |
| `TAILSCALE_MCP_AUTH_REGISTER_REQUESTS_PER_MINUTE` | `register_rpm` | `10` |
| `TAILSCALE_MCP_AUTH_AUTHORIZE_REQUESTS_PER_MINUTE` | `authorize_rpm` | `60` |
| none | `disable_static_token_with_oauth` | `true`: `TAILSCALE_MCP_TOKEN` doesn't work next to sign-in |

Older versions always used `/data`. Files that are already there stay in use, and
rtailscale names them when it starts. They can belong to another program that uses `/data`,
such as Labby. To give rtailscale its own, set `TAILSCALE_MCP_AUTH_SQLITE_PATH` and
`TAILSCALE_MCP_AUTH_KEY_PATH`, for example to `/home/you/.tailscale-mcp/auth.db` and
`/home/you/.tailscale-mcp/auth-jwt.pem`.

`allowed_emails` in `config.toml` does nothing, and rtailscale says so when it starts.
[Sign-in with Google](OAUTH.md) explains the rest.

## A whole file

Every value here is the default, except the keys. Leave out what you don't change.

```toml
[tailscale]
api_key = "tskey-api-..."
tailnet = "-"
allow_destructive = false

[mcp]
host = "0.0.0.0"
port = 40040
server_name = "tailscale-rmcp"
api_token = "a long random password"
no_auth = false
allowed_hosts = []
allowed_origins = []

[mcp.auth]
mode = "bearer"
admin_email = ""
allowed_client_redirect_uris = []
sqlite_path = ""   # empty is auth.db in the data folder
key_path = ""      # empty is auth-jwt.pem in the data folder
access_token_ttl_secs = 3600
refresh_token_ttl_secs = 2592000
auth_code_ttl_secs = 300
register_rpm = 10
authorize_rpm = 60
disable_static_token_with_oauth = true
```

Don't commit a file with real keys in it.

## npm package

You only need these to test the package itself.

| Environment variable | What it does |
|---|---|
| `TAILSCALE_RMCP_SKIP_DOWNLOAD=1` | Skips the download during install |
| `TAILSCALE_RMCP_VERSION` or `TAILSCALE_RMCP_BINARY_VERSION` | Picks the release to download |
| `TAILSCALE_RMCP_REPO` | Downloads from another GitHub repo |
| `TAILSCALE_RMCP_RELEASE_BASE_URL` | Downloads from another address |
