---
title: "MCP Tool Reference"
created: 2026-05-13
updated: 2026-07-30
---

# MCP Tool Reference

See [named API tools](../api-coverage.md) for all 81 operations. Use
`tools/list` to discover argument types and required fields. Write tools
require `confirm=true` and the server mutation gate; scoped HTTP callers
must have `tailscale:admin`.

## Example read

```json
{
  "name": "tailscale_get_device",
  "arguments": {"deviceId": "n1234567890"}
}
```

## Legacy compatibility

The following actions apply only to the old, unlisted `tailscale` dispatcher.

## Read actions

| Action | Required params | Description |
|---|---|---|
| `devices` | none | List devices in the tailnet. |
| `device` | `id` | Return one device. |
| `device_routes` | `id` | Return routes for one device. |
| `keys` | none | List API keys. |
| `acl` | none | Return ACL policy JSON. |
| `dns` | none | Return DNS settings. |
| `users` | none | List users. |
| `help` | none | Return action help. |

## Write actions

| Action | Required params | Description |
|---|---|---|
| `authorize_device` | `id` | Authorize a device. |

## Destructive actions

| Action | Required params | Description |
|---|---|---|
| `delete_device` | `id`, `confirm=true` | Delete a device when server destructive mode is enabled. |

## Legacy example

```json
{
  "name": "tailscale",
  "arguments": {
    "action": "device",
    "id": "n1234567890"
  }
}
```
