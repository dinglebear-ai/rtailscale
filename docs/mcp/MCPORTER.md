---
title: "mcporter Smoke Tests"
created: 2026-05-13
updated: 2026-07-30
---

# mcporter Smoke Tests

The repo mcporter config points at:

```text
https://ts.tootie.tv/mcp
```

List tools:

```bash
mcporter tools --config config/mcporter.json tailscale-rmcp
```

Read-only smoke:

```bash
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_tailnet_devices
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_tailnet_keys
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_get_policy_file
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_get_dns_configuration
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_users
```

Parameterized read-only actions need a real device ID:

```bash
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_get_device deviceId="$TAILSCALE_TEST_DEVICE_ID"
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_device_routes deviceId="$TAILSCALE_TEST_DEVICE_ID"
```

Do not include `authorize_device` or `delete_device` in default read-only smoke.
