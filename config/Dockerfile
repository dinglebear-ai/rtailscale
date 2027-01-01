# syntax=docker/dockerfile:1.7@sha256:a57df69d0ea827fb7266491f2813635de6f17269be881f696fbfdf2d83dda33e
FROM rust:1.99.1-alpine@sha256:44819b27be4c97b0e4d7203bd2e02c4820f97700211b6a37fb4c246a2de59383 AS builder
ARG BUILD_JOBS=2
WORKDIR /build
RUN apk add --no-cache build-base cmake pkgconf perl linux-headers git ca-certificates binutils
COPY Cargo.toml Cargo.lock README.md ./
COPY src/ src/
COPY xtask/ xtask/
RUN --mount=type=cache,id=rtailscale-musl-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=rtailscale-musl-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=rtailscale-musl-target,target=/build/target,sharing=locked \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C target-feature=+crt-static" CARGO_INCREMENTAL=0 \
      cargo build --release --locked --target x86_64-unknown-linux-musl --bin rtailscale --jobs "$BUILD_JOBS" \
    && readelf -l target/x86_64-unknown-linux-musl/release/rtailscale > /tmp/rtailscale-program-headers \
    && ! grep -q INTERP /tmp/rtailscale-program-headers \
    && readelf -d target/x86_64-unknown-linux-musl/release/rtailscale > /tmp/rtailscale-dynamic-headers \
    && ! grep -q '(NEEDED)' /tmp/rtailscale-dynamic-headers \
    && install -m 755 target/x86_64-unknown-linux-musl/release/rtailscale /usr/local/bin/rtailscale

# The dependency-free probe makes the final image shell- and libc-free.
RUN <<'HEALTH_BUILD'
set -eu
cat >/tmp/rtailscale-healthcheck.rs <<'RS'
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("--uid") {
        let status = std::fs::read_to_string("/proc/self/status")?;
        let uid = status.lines().find_map(|line| {
            line.strip_prefix("Uid:")?.split_ascii_whitespace().next()
        }).ok_or("UID unavailable")?;
        println!("{uid}");
        return Ok(());
    }
    let port = std::env::var("TAILSCALE_MCP_PORT")
        .unwrap_or_else(|_| "40040".into()).parse::<u16>()?;
    if port == 0 { return Err("invalid health port".into()); }
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let timeout = Duration::from_secs(2);
    let mut stream = TcpStream::connect_timeout(&address, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    stream.write_all(b"GET /health HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut bytes = Vec::new();
    stream.take(4096).read_to_end(&mut bytes)?;
    let response = std::str::from_utf8(&bytes)?;
    let (headers, body) = response.split_once("\r\n\r\n").ok_or("invalid health response")?;
    let mut status = headers.lines().next().ok_or("missing health status")?.split_ascii_whitespace();
    if status.next().is_some_and(|value| value.starts_with("HTTP/"))
        && status.next() == Some("200")
        && body.contains("\"status\":\"ok\"")
    {
        return Ok(());
    }
    Err("health endpoint not ready".into())
}
RS
rustc --edition 2024 --target x86_64-unknown-linux-musl -C target-feature=+crt-static -C opt-level=s -C strip=symbols /tmp/rtailscale-healthcheck.rs -o /usr/local/bin/rtailscale-healthcheck
readelf -l /usr/local/bin/rtailscale-healthcheck > /tmp/probe-program-headers
! grep -q INTERP /tmp/probe-program-headers
readelf -d /usr/local/bin/rtailscale-healthcheck > /tmp/probe-dynamic-headers
! grep -q '(NEEDED)' /tmp/probe-dynamic-headers
install -d -m 700 -o 1000 -g 1000 /data /data/logs
HEALTH_BUILD

FROM scratch
COPY --from=builder /usr/local/bin/rtailscale /usr/local/bin/rtailscale
COPY --from=builder /usr/local/bin/rtailscale-healthcheck /usr/local/bin/rtailscale-healthcheck
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=builder /build/Cargo.lock /usr/share/rtailscale/Cargo.lock
COPY --from=builder --chown=1000:1000 /data/ /data/
ENV HOME=/data RUNNING_IN_CONTAINER=1 RUST_LOG=info SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt
WORKDIR /data
USER 1000:1000
EXPOSE 40040/tcp
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/rtailscale-healthcheck"]
LABEL org.opencontainers.image.source="https://github.com/dinglebear-ai/rtailscale" \
      io.modelcontextprotocol.server.name="tv.tootie/tailscale-rmcp"
ENTRYPOINT ["/usr/local/bin/rtailscale"]
CMD ["serve", "mcp"]
