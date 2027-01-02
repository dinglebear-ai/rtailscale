---
title: "Rtailscale tools"
created: 2026-05-13
updated: 2027-01-02
---

# Rtailscale tools

rtailscale has 81 tools. [Every tool](../api-coverage.md) lists them and what they need.
Your app gets the same list, with the exact form of the input, from `tools/list` or from
the resource `tailscale://schema/mcp-tool`.

## Call a tool

```json
{
  "name": "tailscale_get_device",
  "arguments": {"deviceId": "n1234abc", "fields": "all"}
}
```

IDs and filters go next to each other at the top. What you want to change goes in `body`.
A tool that changes something also needs `confirm: true`, and a server that
[allows changes](../GUARDRAILS.md#changes):

```json
{
  "name": "tailscale_set_device_name",
  "arguments": {"deviceId": "n1234abc", "body": {"name": "media-server"}, "confirm": true}
}
```

rtailscale refuses input that a tool doesn't know, before it asks Tailscale. Names of IDs
must match exactly: `deviceId`, not `id`.

## What comes back

Every answer has the same form. When it worked:

```json
{
  "ok": true,
  "data": {},
  "error": null
}
```

When it didn't:

```json
{
  "ok": false,
  "data": null,
  "error": {
    "code": "not_found",
    "message": "Device not found",
    "status": 404,
    "action": "device",
    "upstream": "tailscale"
  }
}
```

`message` says what went wrong, and sometimes there is a hint too. If it only
says `Tool execution failed`, look in the server's log. The raw error from
Tailscale is left out, because it can contain your settings. Very long answers are cut
off.

Each tool also tells apps its title, whether it only reads, the form of its answer, an
icon, and more details in `_meta` under `ai.dinglebear/rtailscale`. None of them supports
running as an MCP task. These details only describe the tool. The server itself checks what
is allowed.

## The older `tailscale` tool

Before there was a tool for each thing, there was one tool, `tailscale`, that took the
name of an action. It still works for apps that were set up with it, but it is no longer
listed. Use the separate tools for anything new.

| Action | What it does | What it needs |
|---|---|---|
| `devices` | All devices | |
| `device` | One device | `id` |
| `device_routes` | The routes a device offers | `id` |
| `keys` | Keys in the network | |
| `acl` | Your access rules | |
| `dns` | Name servers, search domains and MagicDNS | |
| `users` | People in the network | |
| `help` | A description of these actions | |
| `authorize_device` | Approves a device, even when changes are off | `id` |
| `delete_device` | Removes a device for good, if the server allows changes | `id`, `confirm: true` |

```json
{
  "name": "tailscale",
  "arguments": {"action": "device", "id": "n1234abc"}
}
```
