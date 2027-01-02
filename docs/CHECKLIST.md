---
title: "Rtailscale release checklist"
created: 2026-05-13
updated: 2027-01-02
---

# Rtailscale release checklist

Run these before a release:

```bash
cargo fmt --check
cargo test --locked
cargo clippy -- -D warnings
npm --prefix packages/tailscale-rmcp run check
npm pack ./packages/tailscale-rmcp --dry-run --json
bash scripts/check-version-sync.sh
bash scripts/validate-plugin-layout.sh
mcp-publisher validate server.json
git diff --check
```

The version must be the same in:

- `Cargo.toml` and `Cargo.lock`
- `.release-please-manifest.json`
- `packages/tailscale-rmcp/package.json`, both `version` and `binaryVersion`
- `server.json`

These names must stay the same:

| Where | Name |
|---|---|
| `name` in `server.json`, `mcpName` in the npm package | `ai.dinglebear/rtailscale` |
| npm package | `@dinglebear/rtailscale`, with the commands `rtailscale` and `tailscale-rmcp` |
| What the server calls itself | `tailscale-rmcp`, shown as `Tailscale RMCP` |
| Public server in `server.json` | `https://ts.dinglebear.ai/mcp` |

Also check that:

- The release has a file for Linux, Windows and macOS, each with its checksum. The npm
  package downloads them.
- Tools, the resource and the prompt still have their icons and `_meta`.
- Every answer still has the form `{ ok, data, error }`.

After you updated a real server, try a few [reading tools](mcp/TESTS.md#against-a-real-server)
on it. Never change a real network to test a release.
