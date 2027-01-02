---
title: "Rtailscale command line"
created: 2026-05-13
updated: 2027-01-02
---

# Rtailscale command line

The command is called `rtailscale`, so that it doesn't clash with Tailscale's own
`tailscale`. The npm package also offers it as `tailscale-rmcp`.

It follows the same rules as the tools your AI app gets, except that it runs as you and
doesn't check permissions. Answers are always JSON. `--json` and `-j` are accepted, but
only `doctor` and `setup` look different with them.

## Look things up

| Command | What you get |
|---|---|
| `rtailscale devices` | All devices |
| `rtailscale device <id>` | One device |
| `rtailscale routes <device-id>` | The routes a device offers to others |
| `rtailscale users` | The people in your network |
| `rtailscale keys` | The keys in your network |
| `rtailscale acl` | Your access rules |
| `rtailscale dns` | Name servers, search domains and MagicDNS |

## Change something

| Command | What it does |
|---|---|
| `rtailscale authorize <device-id>` | Approves a device. It does so at once, without any setting or question |
| `rtailscale delete-device <device-id> --confirm` | Removes a device for good. Also needs `TAILSCALE_ALLOW_DESTRUCTIVE=true` |

## Every other tool

`rtailscale api <tool-name> <json>` runs any of the 81 tools. [Every tool](api-coverage.md)
lists their names and what they need:

```bash
rtailscale api tailscale_list_tailnet_devices '{}'
rtailscale api tailscale_get_device '{"deviceId":"n1234abc"}'
```

A tool that changes something needs `TAILSCALE_ALLOW_DESTRUCTIVE=true` and
`"confirm":true`.

## Run and check it

| Command | What it does |
|---|---|
| `rtailscale serve` or `rtailscale serve mcp` | Starts the server for apps that connect to an address (HTTP). `rtailscale` alone does too |
| `rtailscale mcp` | Starts the server for an app that starts rtailscale itself (stdio) |
| `rtailscale doctor [--json]` | Checks your settings and the connection |
| `rtailscale setup check [--json]` | Checks what is installed on this computer |
| `rtailscale setup repair [--json]` | Creates the settings folder and an empty `.env` file |
| `rtailscale setup install` | Copies rtailscale into `~/.local/bin` |
| `rtailscale setup plugin-hook [--no-repair] [--json]` | Left from an older plugin: installs, checks and repairs. With `--no-repair` it only looks |
| `rtailscale --help` or `rtailscale --version` | Help, or the version |

## The same in an app

| Command | Tool |
|---|---|
| `rtailscale devices` | `tailscale_list_tailnet_devices` |
| `rtailscale device <id>` | `tailscale_get_device` |
| `rtailscale routes <id>` | `tailscale_list_device_routes` |
| `rtailscale keys` | `tailscale_list_tailnet_keys` |
| `rtailscale acl` | `tailscale_get_policy_file` |
| `rtailscale dns` | `tailscale_get_dns_configuration` |
| `rtailscale users` | `tailscale_list_users` |
| `rtailscale authorize <id>` | `tailscale_authorize_device` |
| `rtailscale delete-device <id> --confirm` | `tailscale_delete_device` |
