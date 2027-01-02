---
title: "Set up rtailscale"
created: 2026-05-13
updated: 2027-01-02
---

# Set up rtailscale

You need a Tailscale account and Node.js.

## 1. Create an API key

Open [Keys](https://login.tailscale.com/admin/settings/keys) in Tailscale's admin console
and create an API access token. Whoever has it can do what you can do in Tailscale.

Put it in `~/.tailscale-mcp/.env`. That keeps it out of your command history:

```bash
mkdir -p ~/.tailscale-mcp
chmod 700 ~/.tailscale-mcp
touch ~/.tailscale-mcp/.env
chmod 600 ~/.tailscale-mcp/.env
```

Open that file in an editor and add:

```bash
TAILSCALE_API_KEY=tskey-api-...
TAILSCALE_TAILNET=-
```

`-` is the network your key belongs to. You can also use its name, such as `example.com`.

## 2. Check that it works

```bash
npx -y @dinglebear/rtailscale devices
npx -y @dinglebear/rtailscale users
```

Both only read.

## 3. Connect your AI app

**On the same computer.** In Claude Code:

```bash
claude mcp add tailscale -- npx -y @dinglebear/rtailscale mcp
```

In Codex:

```bash
codex mcp add tailscale -- npx -y @dinglebear/rtailscale mcp
```

**Over the network.** Start rtailscale, here for this computer only:

```bash
TAILSCALE_MCP_HOST=127.0.0.1 npx -y @dinglebear/rtailscale serve
curl -sf http://127.0.0.1:40040/health
```

Run the second command in another window. Then connect your app to
`http://127.0.0.1:40040/mcp`. [Connect an app](mcp/CONNECT.md) has more examples.

This way, any program on your computer gets in without a password. Never put a proxy in
front of it. To let other computers in, read [Keep it safe](GUARDRAILS.md) first.

To run it in a container, see [Run it with Docker](../README.md#run-it-with-docker). For
the plugin, see [its README](../plugins/tailscale/README.md).

## 4. When something is wrong

```bash
rtailscale setup check
rtailscale doctor
rtailscale devices
```

- `setup check` looks at what is installed on this computer. It wants `rtailscale` on your
  `PATH`, which npx doesn't do. `rtailscale setup install` does.
- `doctor` checks your settings and asks Tailscale whether your key works.
- `devices` gets your devices. The `/health` address only says that rtailscale runs.

The README lists [the messages you may see](../README.md#when-something-goes-wrong).
