"""Project the reviewed Tailscale OpenAPI response fields into MCP schemas.

Usage: python3 scripts/tailscale-output-catalog.py spec.yaml
Only success response schemas are used; no example payloads or credentials.
"""
import hashlib
import json
import sys
from pathlib import Path

import yaml

raw = Path(sys.argv[1]).read_bytes()
if hashlib.sha256(raw).hexdigest() != "406cf38b97f5d251409c8dea9924affb83b13db52536063274318eda2d005ce8":
    raise SystemExit("Unreviewed Tailscale API revision")
api = yaml.safe_load(raw)
catalog = json.loads(Path("src/catalog.json").read_text())
json_value = {"type": ["object", "array", "string", "number", "boolean", "null"]}
stripped = {
    "secret", "externalid", "lasterror", "token", "key", "clientsecret",
    "inviteurl", "endpointurl", "s3secretaccesskey", "s3accesskeyid",
    "s3externalid", "gcscredentials", "url",
}


def response_schema(node, seen=()):
    if "$ref" in node:
        ref = node["$ref"]
        if ref in seen:
            return json_value
        target = api
        for part in ref.split("/")[1:]:
            target = target[part]
        return response_schema(target, (*seen, ref))
    result = {}
    if "type" in node:
        result["type"] = node["type"]
    if "properties" in node:
        result["type"] = "object"
        result["properties"] = {
            key: response_schema(value, seen)
            for key, value in node["properties"].items()
            if key.lower() not in stripped
        }
        # Upstream fields can be optional, omitted, or filtered. Keep documented
        # types, but permit additional fields for compatibility with newer APIs.
        result["additionalProperties"] = True
    if "items" in node:
        result["items"] = response_schema(node["items"], seen)
    for key in ("anyOf", "oneOf", "allOf"):
        if key in node:
            # Projection of a response union can overlap after filtering fields.
            result["anyOf" if key == "oneOf" else key] = [
                response_schema(value, seen) for value in node[key]
            ]
    if node.get("nullable") and isinstance(result.get("type"), str):
        result["type"] = [result["type"], "null"]
    return result or json_value


status = {
    "type": "object",
    "properties": {"status": {"type": "integer", "minimum": 200, "maximum": 299}},
    "required": ["status"],
    "additionalProperties": False,
}
outputs = {}
for tool in catalog:
    op = api["paths"][tool["path"]][tool["method"].lower()]
    variants = [status]
    documented_json = [
        r["content"]["application/json"]["schema"]
        for code, r in op["responses"].items()
        if str(code).startswith("2") and r.get("content", {}).get("application/json", {}).get("schema")
    ]
    for node in documented_json:
        payload = response_schema(node)
        if tool["name"] == "tailscale_get_policy_file":
            payload = {
                "type": "object",
                "properties": {"policy": payload, "etag": {"type": ["string", "null"]}},
                "required": ["policy", "etag"],
                "additionalProperties": False,
            }
        variants.append(payload)
    if not documented_json:
        # The bridge supports a JSON reply even when the OpenAPI documents no
        # content. Preserve that compatibility; the known empty reply is status.
        variants.append(json_value)
    outputs[tool["name"]] = {
        "description": f"Successful result for: {tool['summary'].rstrip('.')}.",
        "anyOf": variants,
    }

Path("src/output_catalog.json").write_text(json.dumps(outputs, indent=2) + "\n")
