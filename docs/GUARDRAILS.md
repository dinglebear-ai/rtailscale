---
title: "Guardrails"
created: 2026-05-13
updated: 2026-07-30
---

# Guardrails

## Credential boundaries

- `TAILSCALE_API_KEY` is loaded from config or env.
- MCP tool arguments never accept Tailscale credentials.
- OAuth and bearer secrets are HTTP transport credentials, not tool inputs.
- Do not log full API keys or bearer tokens.

## Destructive actions

All named writes require `TAILSCALE_ALLOW_DESTRUCTIVE=true` plus `confirm=true`
and, in scoped mode, `tailscale:admin`. Existing deployments should check
that flag before upgrading. Legacy action rules below remain unchanged.


`delete_device` requires two independent signals:

1. Server opt-in with `TAILSCALE_ALLOW_DESTRUCTIVE=true`.
2. Caller confirmation with `confirm=true` or CLI `--confirm`.

This gate lives in `src/app.rs::TailscaleService::delete_device`.

## HTTP auth

HTTP MCP refuses non-loopback startup unless one of these is configured:

- `TAILSCALE_MCP_TOKEN`
- `TAILSCALE_MCP_AUTH_MODE=oauth`
- `TAILSCALE_NOAUTH=true` behind an authenticated gateway

Stdio MCP is a trusted local process boundary and does not use HTTP auth.

## Result contract

Every successful MCP tool call returns:

```json
{
  "ok": true,
  "data": {},
  "error": null
}
```

Tool errors return:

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

Tailscale API errors preserve status, stable code, message and hint when known. Named tool errors and legacy reads omit raw upstream bodies. Read responses are bounded. Tailnet path parameters use server configuration; provider-scoped credentials determine access to resource-ID endpoints. Use one credential restricted to the intended tailnet; this server is not a tenant isolation boundary.

## MCP metadata

The server advertises:

- `serverInfo.name = tailscale-rmcp`
- `serverInfo.title = Tailscale RMCP`
- server icons
- [named MCP tools](api-coverage.md) with explicit schemas
- tool `outputSchema`
- tool `execution.taskSupport = forbidden`
- tool, resource, and prompt `_meta` under `ai.dinglebear/rtailscale`
- resource and prompt decorative icons

Metadata is descriptive. Authorization and destructive gates remain enforced in
the service layer.
