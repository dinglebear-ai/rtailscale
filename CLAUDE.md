# tailscale-rmcp — Claude Code instructions

## What this project is

`tailscale-rmcp` is a Rust binary (`rtailscale`) that bridges Claude to the Tailscale REST API (`https://api.tailscale.com/api/v2`) via the Model Context Protocol. It advertises 83 named, schema-validated MCP tools, plus equivalent `rtailscale api` CLI calls. The old unlisted `tailscale` dispatcher remains for compatibility.

## Repo facts

| Fact | Value |
|---|---|
| Remote | `git@github.com:dinglebear-ai/rtailscale.git` |
| Default branch | `main` |
| Crate / package | `tailscale-rmcp` |
| Binary / CLI | `rtailscale` |
| MCP tools | 83 `tailscale_*` tools; legacy dispatcher unlisted |
| Cargo workspace | 2 members: `.` (root) and `xtask` |
| Edition / MSRV | 2024 / Rust 1.99.1 |
| Service port | `40040` (HTTP MCP, `TAILSCALE_MCP_PORT`) |
| Upstream API | Tailscale REST v2 — devices, users, keys, ACL policy, DNS, routes |
| Shared auth crate | `labby-auth` (dependency alias `lab-auth`), pinned by git rev from `dinglebear-ai/labby` |

`Cargo.toml` pins RMCP exactly at **3.17.1**. The current direct dependency versions are in the manifest; the lockfile is authoritative. Use Rust 1.99.1 and run the full locked checks after dependency updates.

**No Claude Code plugin hooks.** `plugins/tailscale/` ships native and portable manifests, stdio MCP wiring, and a skill — deliberately no `hooks/` directory and no `hooks` key in the manifest. `scripts/validate-plugin-layout.sh` enforces this. Setup is still reachable as an explicit CLI command (`rtailscale setup check|repair|plugin-hook`); it just no longer runs automatically at session start.

## Module map

| File | Role |
|------|------|
| `src/tailscale.rs` | `TailscaleClient` — raw HTTP client, `Authorization: Bearer` header, one method per REST endpoint. Base URL is hardcoded to `https://api.tailscale.com/api/v2`. |
| `src/catalog.rs` / `src/catalog.json` | Reviewed operation registry, validation and response shaping; generated from pinned upstream schema. |
| `src/app.rs` | `TailscaleService` — business layer, destructive gate lives here |
| `src/mcp/tools.rs` | Thin shim: parse args, call service, return `Value`. No logic. |
| `src/mcp/schemas.rs` | MCP definitions generated from the reviewed operation catalog |
| `src/mcp/rmcp_server.rs` | RMCP `ServerHandler`: tools, resources, prompts |
| `src/mcp/routes.rs` | Axum router: `/mcp`, `/health`, OAuth discovery routes |
| `src/mcp/prompts.rs` | MCP prompts — one prompt, `network_status` |
| `src/mcp/metadata.rs` | Tool icons and `_meta` under namespace `ai.dinglebear/rtailscale` |
| `src/mcp.rs` | `AppState`, `AuthPolicy`, `build_auth_layer`, and the feature-gated `testing` module |
| `src/config.rs` | `Config`, `TailscaleConfig`, `McpConfig`, `AuthConfig`; `config.toml` then env overrides |
| `src/cli.rs` | CLI arg parsing and dispatch (thin shim over `TailscaleService`), `load_dotenv`, `run_doctor` |
| `src/setup.rs` | `SetupCommand` (`check` / `repair` / `plugin-hook`), appdata dir resolution, `apply_plugin_options()` |
| `src/logging.rs` | Dual output: aurora-colored stderr + JSON file at `{data_dir}/logs/tailscale.log` (10 MB cap) |
| `src/logging/aurora.rs` | Aurora ANSI-256 palette constants for console logs |
| `src/observability.rs` | `Counters` — atomic request counters and uptime, `Arc`-shared on `AppState` |
| `src/token_limit.rs` | 40 KB (~10K token) response truncation for MCP tool results |
| `src/main.rs` | Mode dispatch: HTTP server / stdio / setup / doctor / CLI; `resolve_auth_policy` |
| `src/lib.rs` | Module re-exports only (`app`, `cli`, `config`, `logging`, `mcp`, `observability`, `setup`, `tailscale`, `token_limit`) |
| `xtask/` | Second workspace member — repo automation tasks |

## HARD RULE: thin shims

Neither `cli.rs` nor `mcp/tools.rs` may contain business logic. They parse their input format and delegate to `TailscaleService`. The service delegates to `TailscaleClient`. All policy (especially the destructive gate) lives in `app.rs`.

Violating this rule means the CLI and MCP tool can diverge in behavior. Do not add logic to shims.

## API catalog maintenance

Use the pinned [upstream API coverage](docs/api-coverage.md) and `scripts/tailscale-catalog.py`.
Review changes before regenerating the catalog and schema documentation. Keep credential
operations out of the catalog; unknown tools and arguments fail closed.
Named CLI and MCP calls both delegate to `TailscaleService::operation`.
Test with offline fixtures, not with live network mutations.

## Write gate

Every named write requires server opt-in (`TAILSCALE_ALLOW_DESTRUCTIVE=true`),
caller confirmation, and `tailscale:admin` for scoped HTTP callers.
Legacy callers retain their existing behavior; device deletion still requires the
server setting and caller confirmation. The service uses a configured Tailscale
credential and is not a tenant isolation boundary.

## Auth policies

`AuthPolicy` is an enum defined in `src/mcp.rs`:

- `LoopbackDev` — no auth; automatically selected when `mcp.host` starts with `127.` or `no_auth=true`
- `Mounted { auth_state: None }` — static bearer token only
- `Mounted { auth_state: Some(_) }` — full OAuth (Google + JWKS)

`resolve_auth_policy` in `main.rs` builds the policy at startup.

## Environment variables

All env vars use the `TAILSCALE_` prefix. `src/config.rs::Config::load()` is the authoritative list; `config.toml` is read first and env overrides it. Key vars:

- `TAILSCALE_API_KEY` — required
- `TAILSCALE_TAILNET` — default `-` (personal)
- `TAILSCALE_ALLOW_DESTRUCTIVE` — default `false`
- `TAILSCALE_MCP_HOST` / `TAILSCALE_MCP_PORT` — default `0.0.0.0` / `40040`
- `TAILSCALE_MCP_TOKEN` — static bearer token
- `TAILSCALE_MCP_NO_AUTH` — loopback-only dev escape hatch
- `TAILSCALE_NOAUTH` — read in `main.rs`, not `config.rs`; asserts an upstream gateway already enforced auth
- `TAILSCALE_MCP_AUTH_MODE` — `bearer` (default) or `oauth`
- `TAILSCALE_MCP_ALLOWED_HOSTS` / `TAILSCALE_MCP_ALLOWED_ORIGINS` — comma lists
- `TAILSCALE_MCP_HOME` — appdata dir override, read in `src/setup.rs`

There is no `TAILSCALE_API_URL`: the base URL is hardcoded in `src/tailscale.rs`. One error string in that file still names the variable — treat that message as stale, not as a supported knob.

## Build commands

```bash
cargo build --release        # produces target/release/rtailscale
cargo test                   # run all tests
cargo clippy -- -D warnings  # lint (must pass)
cargo fmt                    # format
just validate-plugin         # scripts/validate-plugin-layout.sh
```

## CLI ↔ legacy MCP parity table

All named operations use `rtailscale api <tool-name> <json-object>`. The table below documents legacy shortcuts. Both shims delegate to the same service.

| Service Method | MCP Action | CLI Command |
|---|---|---|
| `service.devices()` | `tailscale(action="devices")` | `rtailscale devices` |
| `service.device(id)` | `tailscale(action="device", id=...)` | `rtailscale device <id>` |
| `service.device_routes(id)` | `tailscale(action="device_routes", id=...)` | `rtailscale routes <device-id>` |
| `service.keys()` | `tailscale(action="keys")` | `rtailscale keys` |
| `service.acl()` | `tailscale(action="acl")` | `rtailscale acl` |
| `service.dns()` | `tailscale(action="dns")` | `rtailscale dns` |
| `service.users()` | `tailscale(action="users")` | `rtailscale users` |
| `service.authorize_device(id)` | `tailscale(action="authorize_device", id=...)` | `rtailscale authorize <device-id>` |
| `service.delete_device(id, confirm)` | `tailscale(action="delete_device", id=..., confirm=true)` | `rtailscale delete-device <device-id> --confirm` |
| *(meta — no service call)* | `tailscale(action="help")` | `rtailscale --help` |

All ten entries of `TAILSCALE_ACTIONS` are covered above. Every command accepts `--json`.

Parity is enforced by the thin-shim rule: both `cli.rs` and `mcp/tools.rs` call the same service methods with no logic of their own.

### CLI-only commands (no MCP action)

These are local operator surfaces, deliberately not exposed over MCP:

```bash
rtailscale serve            # HTTP MCP on TAILSCALE_MCP_HOST:PORT (also the no-arg default)
rtailscale mcp              # stdio MCP transport
rtailscale doctor [--json]  # startup diagnostics; runs before client construction
rtailscale setup check      # non-mutating environment checks
rtailscale setup repair     # apply fixes
rtailscale setup plugin-hook [--no-repair]  # plugin-option env mapping + setup
```

## Test files

| File | What it tests |
|------|---------------|
| `tests/cli_parse.rs` | CLI arg parsing — no network, no async |
| `tests/destructive_gate.rs` | Two-key interlock in `TailscaleService::delete_device` |
| `tests/tool_dispatch.rs` | MCP tool dispatch shim: help, unknown actions, missing args |
| `tests/setup_cli.rs` | `setup check` / `plugin-hook` behavior; asserts the plugin ships no hooks |
| `tests/mcporter/` | Optional live smoke script (`just test-mcporter`); needs a running server |

Rust tests use stub clients (fake API key, unreachable server). They do not require a live Tailscale account.


<!-- BEGIN BEADS INTEGRATION v:1 profile:minimal hash:ca08a54f -->
## Beads Issue Tracker

This project uses **bd (beads)** for issue tracking. Run `bd prime` to see full workflow context and commands.

### Quick Reference

```bash
bd ready              # Find available work
bd show <id>          # View issue details
bd update <id> --claim  # Claim work
bd close <id>         # Complete work
```

### Rules

- Use `bd` for ALL task tracking — do NOT use TodoWrite, TaskCreate, or markdown TODO lists
- Run `bd prime` for detailed command reference and session close protocol
- Use `bd remember` for persistent knowledge — do NOT use MEMORY.md files

## Session Completion

**When ending a work session**, you MUST complete ALL steps below. Work is NOT complete until `git push` succeeds.

**MANDATORY WORKFLOW:**

1. **File issues for remaining work** - Create issues for anything that needs follow-up
2. **Run quality gates** (if code changed) - Tests, linters, builds
3. **Update issue status** - Close finished work, update in-progress items
4. **PUSH TO REMOTE** - This is MANDATORY:
   ```bash
   git pull --rebase
   bd dolt push
   git push
   git status  # MUST show "up to date with origin"
   ```
5. **Clean up** - Clear stashes, prune remote branches
6. **Verify** - All changes committed AND pushed
7. **Hand off** - Provide context for next session

**CRITICAL RULES:**
- Work is NOT complete until `git push` succeeds
- NEVER stop before pushing - that leaves work stranded locally
- NEVER say "ready to push when you are" - YOU must push
- If push fails, resolve and retry until it succeeds
<!-- END BEADS INTEGRATION -->
