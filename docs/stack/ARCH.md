---
title: "Architecture"
created: 2026-05-13
updated: 2026-07-30
---

# Architecture

```text
MCP client / CLI
       |
       v
src/mcp/tools.rs or src/cli.rs
       |
       v
src/app.rs - TailscaleService
       |
       v
src/tailscale.rs - TailscaleClient
       |
       v
https://api.tailscale.com/api/v2
```

HTTP MCP is mounted with Axum under `/mcp`. The RMCP handler advertises tools,
resources, prompts, server info, icons, and `_meta`.

The service exposes 83 named tools with validated arguments, plus a legacy dispatcher. Response shaping happens at the
MCP result boundary so every tool call returns the same `{ ok, data, error }`
shape.

Write policy lives in `TailscaleService::operation`; legacy deletion retains its dedicated gate.
