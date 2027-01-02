---
title: "Rtailscale docs"
created: 2026-05-13
updated: 2027-01-02
---

# Rtailscale docs

rtailscale lets your AI app look after your Tailscale network. New here? Read the
[main README](../README.md) first, then [Setup](SETUP.md).

| Page | What it helps you with |
|---|---|
| [Setup](SETUP.md) | Get rtailscale running, step by step |
| [Connect an app](mcp/CONNECT.md) | Every way to connect, and how to test it by hand |
| [Tools](mcp/TOOLS.md) | How to call a tool, what it answers, and the older `tailscale` tool |
| [Every tool](api-coverage.md) | The full list, and what is left out |
| [Command line](CLI.md) | Use rtailscale without an app |
| [Settings](CONFIG.md) | Every setting and its default |
| [Sign-in with Google](OAUTH.md) | Let people sign in instead of sharing a password |
| [Keep it safe](GUARDRAILS.md) | Who gets in, and what to watch out for |

For people who work on the code:

| Page | What it helps you with |
|---|---|
| [Where things are](INVENTORY.md) | Which file holds what, and the rules for changing it |
| [Rust](RUST.md) | Build and check the code |
| [Tests](mcp/TESTS.md) | Run the tests, and try the tools against a real server |
| [Release checklist](CHECKLIST.md) | What to check before a release |

If a page and the code disagree, the code is right.

`sessions/` holds old notes. `references/`, if you have it, holds copies of other projects'
docs, which `scripts/refresh-docs.sh` downloads. Don't use either as instructions.
