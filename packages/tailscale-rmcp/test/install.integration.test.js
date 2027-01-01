"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const crypto = require("node:crypto");
const cp = require("node:child_process");

test("Apple Silicon installer uses release archive, verifies checksum, and never installs a bad archive", { skip: process.platform === "win32" }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "rtailscale-arm-fixture-"));
  try {
    const bin = path.join(dir, "bin");
    const payload = path.join(dir, "payload");
    fs.mkdirSync(bin);
    fs.mkdirSync(payload);
    const executable = path.join(payload, "rtailscale");
    fs.writeFileSync(executable, "#!/bin/sh\nprintf 'fixture\n'\n", { mode: 0o755 });
    const asset = path.join(dir, "rtailscale-macos-arm64.tar.gz");
    assert.equal(cp.spawnSync("tar", ["-C", payload, "-czf", asset, "rtailscale"]).status, 0);
    const checksum = crypto.createHash("sha256").update(fs.readFileSync(asset)).digest("hex");
    fs.writeFileSync(asset + ".sha256", checksum + "  rtailscale-macos-arm64.tar.gz\n");
    fs.writeFileSync(path.join(bin, "uname"), '#!/bin/sh\ncase "$1" in -s) echo Darwin;; -m) echo arm64;; esac\n', { mode: 0o755 });
    // Fake curl only copies these checked fixtures. No network or real installation.
    fs.writeFileSync(path.join(bin, "curl"), '#!/bin/sh\ncase "$2" in */rtailscale-macos-arm64.tar.gz|*/rtailscale-macos-arm64.tar.gz.sha256) cp "$FIXTURE_DIR/${2##*/}" "$4";; *) exit 1;; esac\n', { mode: 0o755 });
    const env = {...process.env, PATH: bin + path.delimiter + process.env.PATH,
      HOME: dir, FIXTURE_DIR: dir, INSTALL_DIR: path.join(dir,"install"),
      TAILSCALE_RMCP_VERSION: "v0.0.0-fixture", TAILSCALE_RMCP_RELEASE_BASE_URL: "https://fixture.invalid"};
    const installer = path.resolve(__dirname, "../../../scripts/install.sh");
    let result = cp.spawnSync("bash", [installer], { env, encoding: "utf8" });
    assert.equal(result.status, 0, result.stderr);
    const installed = path.join(env.INSTALL_DIR, "rtailscale");
    assert.equal(fs.readFileSync(installed, "utf8"), fs.readFileSync(executable,"utf8"));
    fs.writeFileSync(asset + ".sha256", "0".repeat(64) + "  rtailscale-macos-arm64.tar.gz\n");
    fs.rmSync(installed);
    result = cp.spawnSync("bash", [installer], { env, encoding: "utf8" });
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /checksum mismatch/);
    assert.equal(fs.existsSync(installed), false);
  } finally {
    fs.rmSync(dir, {recursive:true, force:true});
  }
});
