---
title: "Connect an app to rtailscale"
created: 2026-05-13
updated: 2027-01-02
---

# Connect an app to rtailscale

| Way | Command | Good for |
|---|---|---|
| stdio | `rtailscale mcp` | An app on the same computer, which starts rtailscale itself |
| HTTP | `rtailscale serve` | Apps that share one server, Docker, or a reverse proxy |

## On the same computer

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

## Over HTTP, for this computer only

Start it:

```bash
TAILSCALE_MCP_HOST=127.0.0.1 rtailscale serve
```

Connect to it:

```json
{
  "mcpServers": {
    "tailscale": {
      "type": "http",
      "url": "http://127.0.0.1:40040/mcp"
    }
  }
}
```

## Over HTTP, with a password

Start it with a long random password, and with the name other computers use for it:

```bash
TAILSCALE_MCP_TOKEN=... TAILSCALE_MCP_ALLOWED_HOSTS=ts.example.com rtailscale serve
```

Put a reverse proxy with TLS in front of it, and connect to your own address:

```json
{
  "mcpServers": {
    "tailscale": {
      "type": "http",
      "url": "https://ts.example.com/mcp",
      "headers": {
        "Authorization": "Bearer ${TAILSCALE_MCP_TOKEN}"
      }
    }
  }
}
```

To let people sign in instead, see [Sign-in with Google](../OAUTH.md).

## Test it by hand

```bash
curl -s https://ts.example.com/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -H "Authorization: Bearer $TAILSCALE_MCP_TOKEN" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

You get the list of tools as JSON. The server keeps nothing between calls, so you don't
have to start a session first.

| Address | What it does |
|---|---|
| `POST /mcp` | Where apps connect |
| `GET /health` | Says that rtailscale runs. Never needs a password |
| `/mcp/.well-known/...` | Describes the sign-in, if it is on |
