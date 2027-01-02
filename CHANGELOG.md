# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0](https://github.com/dinglebear-ai/rtailscale/compare/v0.2.0...v0.3.0) (2027-01-02)


### Added

* add a logo, tool icons and store pictures ([#38](https://github.com/dinglebear-ai/rtailscale/issues/38)) ([86d480f](https://github.com/dinglebear-ai/rtailscale/commit/86d480f0e5e7eae1a09ea3b16d7342d5ed6b4bc7))
* publish scanned non-root scratch containers to GHCR ([#37](https://github.com/dinglebear-ai/rtailscale/issues/37)) ([d0e0ebf](https://github.com/dinglebear-ai/rtailscale/commit/d0e0ebf46dd92c24035276eb3999b726bb9bd051))


### Fixed

* recover hosted releases without moving existing tags ([#35](https://github.com/dinglebear-ai/rtailscale/issues/35)) ([c845ecf](https://github.com/dinglebear-ai/rtailscale/commit/c845ecf5c18e0c353eb961aab73772288fe85847))
* **release:** let release-please raise the workspace version ([#41](https://github.com/dinglebear-ai/rtailscale/issues/41)) ([dd881f7](https://github.com/dinglebear-ai/rtailscale/commit/dd881f70444f0a71caef71cd129e2ddaba19fe57))
* start anywhere without editing the Docker file or the sign-in paths ([#42](https://github.com/dinglebear-ai/rtailscale/issues/42)) ([1cb92b0](https://github.com/dinglebear-ai/rtailscale/commit/1cb92b05f9eb11b7517c46c6223410f0e3e2cdf3))
* verify native macOS archive architecture with Apple lipo syntax ([#36](https://github.com/dinglebear-ai/rtailscale/issues/36)) ([64a5664](https://github.com/dinglebear-ai/rtailscale/commit/64a56644673caa3e7dae3f3d2729e3b7644faf9f))

## [Unreleased]

### Added

- Add a logo, a README banner and an icon for every kind of tool. MCP apps now show them for the server and its tools.

### Fixed

- `docker-compose.prod.yml` no longer opens its port on two addresses of one particular computer. It opens the port for this computer only; set `TAILSCALE_MCP_BIND_ADDRESS` to open it at another address. Another `TAILSCALE_MCP_PORT` in `.env` now works too.
- Sign-in with Google starts without extra settings outside Docker: sign-ins are stored in `~/.tailscale-mcp`. Files that are already in `/data` stay in use.
- `rtailscale doctor` no longer reports a missing `config.toml`, a missing program or Tailscale's own `tailscale` program as problems.
- `just install` installs `rtailscale` under its own name, not as `tailscale`, which could hide Tailscale's own program.
- rtailscale says at startup that `allowed_emails` in `config.toml` does nothing.

## [0.2.0](https://github.com/dinglebear-ai/rtailscale/compare/v0.1.4...v0.2.0) (2027-01-01)

### Added

- Native Claude Code/Codex and portable plugin manifests with tested local stdio discovery.
- Native Apple Silicon archive and npm/shell installer support, including checksum validation.
- 81 named MCP and CLI API operations from the reviewed Tailscale REST v2 catalog, with validated arguments and explicit write confirmation; 12 console-only exclusions.

### Fixed

- Upgrade RMCP to 3.17.1, JSON Schema to 0.68, TOML to 1.2 and tower-http to 0.7; refresh the lockfile and align Rust/Kache workflows.
- Keep setup plugin-hook --no-repair read-only and run setup tests in isolated homes.
- Bound read response size and omit private upstream error bodies on legacy reads.

### Changed


- Relicense Dinglebear-owned original work under AGPL-3.0-only and document separate commercial licensing; third-party material retains its original terms.
* **ci:** pin the shared Rust cache action to upstream Kache 0.13.0 so hosted and self-hosted jobs use the same daemon protocol and S3 cache epoch
- Bind the production MCP port only to DOOKIE's Tailscale and LAN addresses instead of every host interface.
## [0.1.4](https://github.com/dinglebear-ai/rtailscale/compare/v0.1.3...v0.1.4) (2026-07-28)


### Fixed

* run canonical rtailscale container binary ([#8](https://github.com/dinglebear-ai/rtailscale/issues/8)) ([46a07d8](https://github.com/dinglebear-ai/rtailscale/commit/46a07d8f38c2f9c47a9fc3f694bc69cb9c948dea))

## [0.1.3](https://github.com/jmagar/rtailscale/compare/v0.1.2...v0.1.3) (2026-07-13)


### Fixed

* **npm:** harden package release checks ([68cba6c](https://github.com/jmagar/rtailscale/commit/68cba6c3842fe89a15021d1bb4ee7a10ec8edba7))
* route rust builds through sccache wrapper ([738cb29](https://github.com/jmagar/rtailscale/commit/738cb2964ad15d8ebbdcf5c3075195f029575994))

## [0.1.2](https://github.com/jmagar/rtailscale/compare/v0.1.1...v0.1.2) (2026-07-09)


### Fixed

* **ci:** switch OpenWiki to local openai-compatible proxy ([e44a480](https://github.com/jmagar/rtailscale/commit/e44a48086965d7ef825d74ada9f69139dd1a98bb))

## [0.1.1] - 2026-06-01

### Changed

- Plugin `SessionStart`/`ConfigChange` hooks now call `${CLAUDE_PLUGIN_ROOT}/bin/rtailscale setup plugin-hook` directly instead of going through the `plugin-setup.sh` shell wrapper. The env-var mapping the script performed (`CLAUDE_PLUGIN_OPTION_*` → `TAILSCALE_*`, plus `CLAUDE_PLUGIN_DATA` → `TAILSCALE_MCP_HOME`) now lives in `apply_plugin_options()` in `src/setup.rs`, applied at the top of the plugin-hook path. The script's `.env`-fallback was dropped (immaterial: the binary never persists option values to `.env` and the setup checks read live process env).

### Removed

- `plugins/tailscale/hooks/plugin-setup.sh` — the wrapper was a pure env-mapping middleman now handled by the binary's `setup plugin-hook` command.

## [0.1.0] - 2026-05-13

### Added

- `TailscaleClient` — raw HTTP client for the Tailscale REST API (`api.tailscale.com/api/v2`) using `Authorization: Bearer` header
- `TailscaleService` — business service layer with destructive gate (`allow_destructive` + `confirm=true` two-key interlock)
- Single MCP tool `tailscale` with action dispatch:
  - Read: `devices`, `device`, `device_routes`, `keys`, `acl`, `dns`, `users`
  - Write: `authorize_device`
  - Destructive: `delete_device`
  - Meta: `help`
- `dns` action aggregates nameservers, search paths, and MagicDNS preferences in one call using `tokio::try_join!`
- Streamable HTTP transport via Axum on port 7575
- stdio transport via RMCP for Claude Desktop / claude_desktop_config.json
- Auth modes: bearer token (default) and OAuth (Google PKCE flow with JWT issuance)
- Loopback / no-auth mode for local development
- CLI subcommands mirroring all MCP actions: `devices`, `device`, `routes`, `keys`, `acl`, `dns`, `users`, `authorize`, `delete-device --confirm`
- Config loading from `config.toml` with `TAILSCALE_*` env var overrides
- Test suite: CLI parsing, destructive gate, MCP tool dispatch (all in-process, no live Tailscale account required)
