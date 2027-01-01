#!/usr/bin/env bash
# Local-only image verification. No real credentials, upstream calls or published ports.
set -euo pipefail
image="${1:?image reference required}"
expected="${2:?expected version required}"

test "$(docker image inspect --format '{{.Config.User}}' "$image")" = "1000:1000"
test "$(docker run --rm --network none "$image" --version)" = "tailscale $expected"
test "$(docker run --rm --network none --entrypoint /usr/local/bin/rtailscale-healthcheck "$image" --uid)" = 1000

cid=""
cleanup() {
  if [[ -n "$cid" ]]; then docker rm -f "$cid" >/dev/null 2>&1 || true; fi
}
trap cleanup EXIT
# Explicit isolated loopback transport, synthetic credentials, no real network.
cid="$(docker run -d --rm --network none --read-only --cap-drop ALL \
  --security-opt no-new-privileges --tmpfs /tmp:uid=1000,gid=1000,mode=0700 \
  --tmpfs /data:uid=1000,gid=1000,mode=0700 \
  -e TAILSCALE_API_KEY=smoke-placeholder -e TAILSCALE_MCP_TOKEN=smoke-placeholder \
  -e TAILSCALE_MCP_HOST=127.0.0.1 "$image")"
for ((i=0; i<30; i++)); do
  if docker exec "$cid" /usr/local/bin/rtailscale-healthcheck; then
    echo "Container smoke passed: non-root, version $expected, isolated liveness."
    exit 0
  fi
  if ! docker inspect --format '{{.State.Running}}' "$cid" >/dev/null 2>&1; then break; fi
  sleep 1
done
docker logs "$cid" >&2 || true
echo 'Container health smoke failed' >&2
exit 1
