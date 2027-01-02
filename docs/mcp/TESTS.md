---
title: "Test rtailscale"
created: 2026-05-13
updated: 2027-01-02
---

# Test rtailscale

## On your computer

None of these need a Tailscale account:

```bash
cargo fmt --check
cargo test --locked
cargo clippy -- -D warnings
npm --prefix packages/tailscale-rmcp run check
mcp-publisher validate server.json
git diff --check
```

To run only some of the tests:

```bash
cargo test --locked --test tool_dispatch
cargo test --locked --test destructive_gate
cargo test --locked --test plugin_contract
```

## Against a real server

You need [mcporter](https://github.com/steipete/mcporter), a running rtailscale with a real
API key, and its password in `TAILSCALE_MCP_TOKEN`. `config/mcporter.json` says which
server to use. Change its `baseUrl` to yours first.

```bash
mcporter list --config config/mcporter.json tailscale-rmcp
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_tailnet_devices
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_tailnet_keys all=true
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_get_policy_file
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_get_dns_configuration
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_users
```

These need the ID of a real device:

```bash
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_get_device deviceId="$TAILSCALE_TEST_DEVICE_ID"
mcporter call --config config/mcporter.json tailscale-rmcp.tailscale_list_device_routes deviceId="$TAILSCALE_TEST_DEVICE_ID"
```

`just test-mcporter` tries the older `tailscale` tool on a server on this computer.

All of these only read. Don't add anything that approves, changes or removes a device.
