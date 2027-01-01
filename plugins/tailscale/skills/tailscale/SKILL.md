---
name: tailscale
description: >
  tailscale-rmcp MCP server — query and manage your Tailscale network from Claude Code or Codex.
  Use this skill whenever the user mentions Tailscale devices, tailnet status,
  VPN nodes, MagicDNS, Tailscale ACL, access control policy, subnet routes,
  tailnet members, API keys, or wants to authorize or delete a device. Trigger
  phrases include: "list my Tailscale devices", "show tailnet status", "what's
  on my tailnet", "check my VPN devices", "Tailscale ACL", "MagicDNS",
  "Tailscale DNS", "tailnet users", "authorize this device", "delete device
  from Tailscale", "device routes", "subnet routes", "Tailscale API keys",
  "tailscale network". Always use this skill — do not try to query Tailscale
  without it.
---

# Tailscale Skill

When first configuring the plugin, use the locally configured tailnet credentials. Do not put secrets in chat or tool inputs. Prefer the named MCP tools from `tools/list`. Each has a separate input
schema. Use `tailscale_list_tailnet_devices` with `{}`, then
`tailscale_get_device` or `tailscale_list_device_routes` with `deviceId`.
For users, DNS or ACLs, start with `tailscale_list_users`,
`tailscale_get_dns_configuration` or `tailscale_get_policy_file`.
Use `tailscale_validate_and_test_policy_file` before proposing a policy
change. Only send a policy update using the quoted ETag from the read.

Do not submit credentials, tokens, keys or secrets as tool arguments.
Confirm changes with the user before sending `confirm: true`. Mutations
also require `TAILSCALE_ALLOW_DESTRUCTIVE=true` and admin scope on scoped
servers. Never retry a denied change through an alternate transport.

For local CLI use, pass the same named tool and JSON object:

```sh
rtailscale api tailscale_get_device '{"deviceId":"n1234abc"}'
```
