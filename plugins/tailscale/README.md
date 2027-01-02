# Tailscale plugin

This plugin gives your AI app the rtailscale tools, and a skill that teaches it to use them
well. It works in Claude Code and Codex.

It needs the `rtailscale` command on your `PATH`, which it starts with `rtailscale mcp`.
Get it from a [release](https://github.com/dinglebear-ai/rtailscale/releases) or the npm
package `@dinglebear/rtailscale`, for Macs with Apple Silicon, Linux (x64) and Windows
(x64), or [build it](https://github.com/dinglebear-ai/rtailscale#build-it-from-source).

- **Claude Code, from a copy of this repo:** `claude --plugin-dir ./plugins/tailscale`.
  Give it your API key in the plugin's settings.
- **Codex, by hand:** `codex mcp add tailscale -- rtailscale mcp`. Put your API key in
  `~/.tailscale-mcp/.env`, in a file that only you can read (`chmod 600`).

Use the plugin or add the server by hand, not both, or you get every tool twice. To use an
rtailscale on another computer, don't use this plugin: connect your app to its address
instead.

There are 81 tools. Those that change your network are off until you turn them on, and
then ask for a confirmation each time. See
[Keep it safe](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/GUARDRAILS.md)
and [every tool](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/api-coverage.md).

The plugin installs nothing, starts no server in the background, has no hooks and holds no
keys.
