"""Check the container publication invariants without loading an image."""
import re
from pathlib import Path

root = Path(__file__).resolve().parent.parent
dockerfile = (root / "config/Dockerfile").read_text()
workflow = (root / ".github/workflows/release-container.yml").read_text()
compose = (root / "docker-compose.prod.yml").read_text()
smoke = (root / "scripts/docker-smoke.sh").read_text()

bases = re.findall(r"(?m)^FROM (\S+)", dockerfile)
assert re.search(r"(?m)^# syntax=docker/dockerfile:[^@]+@sha256:[0-9a-f]{64}$", dockerfile)
assert len(bases) == 2 and re.search(r"@sha256:[0-9a-f]{64}$", bases[0])
assert "alpine" in bases[0] and bases[1] == "scratch"
assert "USER 1000:1000" in dockerfile
assert 'ENTRYPOINT ["/usr/local/bin/rtailscale"]' in dockerfile
assert "--locked --target x86_64-unknown-linux-musl" in dockerfile
assert dockerfile.count("INTERP") == 2 and dockerfile.count("(NEEDED)") == 2
assert 'CMD ["/usr/local/bin/rtailscale-healthcheck"]' in dockerfile
assert "COPY --from=builder /build/Cargo.lock" in dockerfile
assert "gosu" not in dockerfile and "entrypoint.sh" not in dockerfile
assert "no-new-privileges:true" in compose and "cap_drop:" in compose
assert "--network none" in smoke and "--read-only" in smoke and "1000:1000" in smoke
assert "runs-on: ubuntu-24.04" in workflow
assert "5dbc6fd5b49f6cf997532fc45a8c398bfecb9b44" in workflow
assert "test \"$(git -C release-source rev-parse HEAD)\" = \"$sha\"" in workflow
assert "ignore-unfixed: false" in workflow and "exit-code: '1'" in workflow
assert "cargo audit --file release-source/Cargo.lock" in workflow
ordered = [
    "Build candidate locally",
    "Smoke exact candidate",
    "Fail on dependency advisories",
    "Scan local candidate",
    "Login only after smoke and scans",
    "Publish exact tested candidate",
    "Attest scanned image digest",
    "Promote attested digest",
]
positions = [workflow.index(marker) for marker in ordered]
assert positions == sorted(positions), "scan and smoke must precede registry login and push"
assert "Version tag already exists; refusing to replace it" in workflow
assert "continue-on-error:" not in workflow and "|| true" not in workflow
print("Container publication contract passed")
