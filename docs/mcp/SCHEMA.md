---
title: "Tool Schema"
created: 2026-05-13
updated: 2026-07-30
---

# Tool Schema

Each [named tool](../api-coverage.md) has its own closed input schema.
`tailscale_get_device` takes `deviceId` and optional `fields`; for example,
`{"deviceId":"n1234abc","fields":"all"}`. `tailscale_set_device_name`
requires `deviceId`, `body` with a string `name`, and `confirm: true`.

The unlisted, legacy `tailscale` tool has one required input field:

```json
{
  "type": "object",
  "required": ["action"],
  "properties": {
    "action": {
      "type": "string",
      "enum": ["devices", "device", "device_routes", "keys", "acl", "dns", "users", "authorize_device", "delete_device", "help"]
    },
    "id": {
      "type": "string"
    },
    "confirm": {
      "type": "boolean"
    }
  }
}
```

Every MCP tool result uses:

```json
{
  "ok": true,
  "data": {},
  "error": null
}
```

or:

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

Advertised metadata includes:

- title and annotations
- output schema for `{ ok, data, error }`
- `execution.taskSupport = forbidden`
- decorative icons
- `_meta.ai.dinglebear/rtailscale`

The live schema is available as the MCP resource
`tailscale://schema/mcp-tool`.
