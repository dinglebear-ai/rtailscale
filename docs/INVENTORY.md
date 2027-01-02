---
title: "Where things are in rtailscale"
created: 2026-05-13
updated: 2027-01-02
---

# Where things are in rtailscale

| Path | What is in it |
|---|---|
| `src/main.rs` | Starts the command line and the server, and decides who gets in (`resolve_auth_policy`) |
| `src/config.rs` | Settings, defaults and environment variables |
| `src/cli.rs` | The commands, the `.env` file and `doctor` |
| `src/setup.rs` | `rtailscale setup` |
| `src/catalog.json`, `src/catalog.rs` | Every tool, its input and whether it changes something. Made by `scripts/tailscale-catalog.py` |
| `src/app.rs` | `TailscaleService`: what each call does, and the checks before a change |
| `src/tailscale.rs` | The calls to Tailscale's web API, and its errors |
| `src/mcp/tools.rs` | Reads a tool's input and calls `TailscaleService` |
| `src/mcp/rmcp_server.rs` | The MCP server: permissions, answers, resources and prompts |
| `src/mcp/schemas.rs`, `metadata.rs`, `icons.rs` | What apps learn about each tool |
| `src/mcp/prompts.rs` | The `network_status` prompt |
| `src/mcp/routes.rs` | The addresses `/mcp`, `/health` and the sign-in pages |
| `xtask/` | Helper commands for maintainers |
| `tests/` | Tests. `tests/mcporter/` tries a real server |
| `packages/tailscale-rmcp/` | The npm package, which downloads the right program |
| `plugins/tailscale/` | The plugin: its description, MCP settings and skill |
| `config/` | The `Dockerfile`, and settings for `mcporter` |
| `server.json` | The entry in the MCP registry |

## How a call travels

```text
MCP client or command line
      |
src/mcp/tools.rs or src/cli.rs
      |
TailscaleService in src/app.rs
      |
TailscaleClient in src/tailscale.rs
      |
https://api.tailscale.com/api/v2
```

Axum serves HTTP, with the MCP server under `/mcp`. The check for a password or sign-in
runs before the MCP server sees a request. rtailscale has no database of its own, except
the one for sign-ins, and doesn't talk to the Tailscale program on your computer.

## Rules for changes

- Keep `src/cli.rs` and `src/mcp/tools.rs` thin. What a call does, and what it may do,
  belongs in `src/app.rs`. HTTP details belong in `src/tailscale.rs`.
- Every tool answer must have the form `{ ok, data, error }`.
- Keep changes behind the server setting and `confirm`.
- Keep the names in `server.json`, in the npm package and in what the server tells apps
  the same.
- `docs/api-coverage.md` and `src/catalog.json` are generated. Change
  `scripts/tailscale-catalog.py` and run it again.
- `AGENTS.md` and `GEMINI.md` are links to `CLAUDE.md`. Edit `CLAUDE.md`.

## Scripts

| Script | What it does |
|---|---|
| `scripts/install.sh` | Installs `rtailscale` from a GitHub release |
| `scripts/tailscale-catalog.py` | Makes the list of tools from Tailscale's API description |
| `scripts/bump-version.sh` | Changes the version everywhere |
| `scripts/check-version-sync.sh` | Checks that the version is the same everywhere |
| `scripts/check-runtime-current.sh` | Checks that a running server uses the program you built |
| `scripts/check-container-contract.py`, `docker-smoke.sh` | Check the Docker files and the image |
| `scripts/validate-plugin-layout.sh` | Checks the plugin |
| `scripts/block-env-commits.sh` | Stops you from committing `.env` files |
| `scripts/refresh-docs.sh` | Downloads other projects' docs into `docs/references/` |
| `scripts/sync-cargo.sh` | Copies `Cargo.lock` to the plugin's data folder |
| `packages/tailscale-rmcp/scripts/` | Scripts for the npm package |
