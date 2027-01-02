---
title: "Build rtailscale with Rust"
created: 2026-05-15
updated: 2027-01-02
---

# Build rtailscale with Rust

You need Rust 1.99.1 or newer. For the npm package you also need Node.js 18 or newer, and
for the container Docker.

```bash
cargo fmt --check
cargo test --locked
cargo clippy -- -D warnings
cargo build --release
```

The program is then at `target/release/rtailscale`. Try it on this computer only:

```bash
TAILSCALE_MCP_HOST=127.0.0.1 ./target/release/rtailscale serve
```

RMCP, the MCP library, is fixed at 3.17.1.

The container uses a build for `x86_64-unknown-linux-musl`, which needs nothing from the
system it runs on. If such a build can't find the standard library because of `sccache`,
turn `sccache` off for it:

```bash
RUSTC_WRAPPER= cargo build --release --target x86_64-unknown-linux-musl
```

[Where things are](INVENTORY.md) says what belongs in which file.
