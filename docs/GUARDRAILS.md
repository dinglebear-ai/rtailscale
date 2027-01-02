---
title: "Keep rtailscale safe"
created: 2026-05-13
updated: 2027-01-02
---

# Keep rtailscale safe

rtailscale talks to Tailscale with your API key. Whoever can use rtailscale can see your
network, and can change it if you turned that on.

## Keys and passwords

- rtailscale only reads your API key from its settings. No tool accepts it, so never pass
  a key or password as input to a tool.
- It takes webhook secrets, invite links and similar out of Tailscale's answers before
  your app sees them.
- Never print whole keys or passwords in logs.

## Changes

44 of the 81 tools change something. Each of them needs all of this:

1. `TAILSCALE_ALLOW_DESTRUCTIVE=true` on the server.
2. `confirm: true` in the call.
3. The permission `tailscale:admin`, if the server uses a password or sign-in.

Before you update from an older version, check where you set
`TAILSCALE_ALLOW_DESTRUCTIVE`. It used to allow only removing a device.

There is no undo. A wrong change to access rules, DNS or routes can lock you out.

The older `tailscale` tool and the short commands have their own rules:

| What | What it needs |
|---|---|
| Remove a device: `delete_device` or `rtailscale delete-device` | `TAILSCALE_ALLOW_DESTRUCTIVE=true`, and `confirm=true` or `--confirm` |
| Approve a device: `authorize_device` or `rtailscale authorize` | Nothing more. With a password or sign-in, `tailscale:write` or `tailscale:admin` |

So leaving changes off doesn't stop someone who can use rtailscale from approving a
device.

## Who gets in

| How you run it | Who gets in |
|---|---|
| `rtailscale mcp` | The app that started it. It runs as you |
| `TAILSCALE_MCP_HOST` starts with `127.` | Any program on this computer, without a password, even if `TAILSCALE_MCP_TOKEN` is set |
| `TAILSCALE_MCP_TOKEN` is set | Apps that send it |
| `TAILSCALE_MCP_AUTH_MODE=oauth` | People who [sign in with Google](OAUTH.md) |
| `TAILSCALE_NOAUTH=true` and `TAILSCALE_MCP_NO_AUTH=true` | Everyone who can reach it |

- rtailscale won't start on a network without a password, sign-in or
  `TAILSCALE_NOAUTH=true`. That last one alone lets it start, but every call is refused.
- Only use the last row behind a proxy that asks for a password itself.
- Never put a proxy in front of an rtailscale that listens on `127.0.0.1`.
- rtailscale refuses names and addresses it doesn't know. Add yours to
  `TAILSCALE_MCP_ALLOWED_HOSTS`.
- `/health` never needs a password. It only says that rtailscale runs.

| Permission | What it allows |
|---|---|
| `tailscale:read` | Look, and preview changes to your access rules |
| `tailscale:write` | Also approve a device with the older tool |
| `tailscale:admin` | Everything. `TAILSCALE_MCP_TOKEN` gives this |

## One network for each server

The network is fixed in the settings, and a call can't choose another one. But some tools
take an ID, and there your API key decides what they can reach. Use a key that only
belongs to the network you mean. rtailscale doesn't keep several people's networks apart.
