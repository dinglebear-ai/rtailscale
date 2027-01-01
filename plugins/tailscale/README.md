# Tailscale plugin

This local plugin ships the Tailscale MCP skill and stdio connection metadata
for Claude Code and Codex. Both use `rtailscale mcp` from PATH. Install the published CLI on supported platforms or build from source on macOS; the plugin does not install a binary.
Configure a scoped API key using Claude Code plugin settings, or set it in
`~/.tailscale-mcp/.env` with mode 600 for Codex and portable clients.
The plugin never includes credentials or automatically installs an HTTP server.
The server exposes 83 named tools; named writes are opt-in and require confirmation.
See the repository setup guide and API coverage for the full contract.
