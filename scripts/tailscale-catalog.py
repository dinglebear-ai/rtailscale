"""Compile reviewed Tailscale OpenAPI 3.1 YAML to an offline MCP catalog.

Requires PyYAML. Download via curl -fsSL https://api.tailscale.com/api/v2 -o spec.yaml
then run python3 scripts/tailscale-catalog.py spec.yaml from the project root.
Review new operations, scopes and secret fields before changing the digest.
"""
import hashlib
import json
from pathlib import Path
import re
import sys

import yaml

raw = Path(sys.argv[1]).read_bytes()
digest = hashlib.sha256(raw).hexdigest()
if digest != "406cf38b97f5d251409c8dea9924affb83b13db52536063274318eda2d005ce8":
    sys.exit(f"Unreviewed API revision: {digest}")
api = yaml.safe_load(raw)
excluded = {
    "deleteTailnet": "Deletes the whole network for good",
    "createKey": "Would give your AI app a new secret",
    "createOAuthApp": "Would give your AI app a new secret",
    "createWebhook": "Would give your AI app the secret that signs its messages",
    "rotateWebhookSecret": "Would give your AI app the secret that signs its messages",
    "acceptDeviceInvite": "Needs the secret code of an invite",
    "createPostureIntegration": "Needs the keys of another service",
    "updatePostureIntegration": "Can need the keys of another service",
    "setLogStreamingConfiguration": "Can need the password of the place that gets the logs",
    "createOrganizationTailnet": "Would give your AI app the first keys of the new network",
    "getAwsExternalId": "Shows an ID that links your network to AWS, which an AI app doesn't need",
    "validateAwsExternalId": "Is part of linking your network to AWS",
}
required_fields = {
    "batchUpdateCustomDevicePostureAttributes": "nodes",
    "setDeviceRoutes": "routes",
    "setDeviceTags": "tags",
    "setCustomDevicePostureAttributes": "value",
    "setDnsNameservers": "dns",
    "setDnsSearchPaths": "searchPaths",
    "updateUserRole": "role",
    "updateWebhook": "subscriptions",
    "updateServiceDeviceApproval": "approved",
}


def resolve(obj):
    if "$ref" not in obj:
        return obj
    target = api
    for part in obj["$ref"].split("/")[1:]:
        target = target[part]
    return target


def schema(item):
    item = resolve(item)
    if "allOf" in item:
        fields = {}
        for sub in item["allOf"]:
            fields.update(schema(sub)["properties"])
        return {"type": "object", "properties": fields, "additionalProperties": False}
    result = {k: v for k, v in item.items() if k in (
        "enum", "type", "minimum", "maximum", "minItems", "maxItems",
        "minLength", "maxLength", "required", "pattern", "format")}
    for k in ("items", "additionalProperties"):
        if k in item:
            result[k] = schema(item[k]) if isinstance(item[k], dict) else item[k]
    for k in ("oneOf", "anyOf"):
        if k in item:
            result[k] = [schema(sub) for sub in item[k]]
    if "properties" in item:
        result["properties"] = {k: schema(v) for k, v in item["properties"].items()
                                if not resolve(v).get("readOnly")}
        result.setdefault("additionalProperties", False)
    return result


def operation(path, method, spec, params):
    op = spec["operationId"]
    # Distinguish initialisms in generated names, e.g. get_oauth_app.
    name = re.sub(r"(?<!^)(?=[A-Z])", "_", op.replace("OAuth", "Oauth")).lower()
    props, required, query = {}, [], []
    write = method != "get" and op not in {"previewRuleMatches", "validateAndTestPolicyFile"}
    for ref in params + spec.get("parameters", []):
        p = resolve(ref)
        key = p["name"]
        if key in {"tailnet", "Accept"}:
            continue
        if key.startswith("<field>"):
            props["filters"] = {
                "type": "object", "description": "Device properties to match exactly; arrays repeat the parameter.",
                "propertyNames": {"enum": list(api["components"]["schemas"]["Device"]["properties"])},
                "additionalProperties": {"anyOf": [
                    {"type": ["string", "boolean", "number"]},
                    {"type": "array", "items": {"type": ["string", "boolean", "number"]}, "minItems": 1}]}}
            continue
        if key == "If-Match":
            props["ifMatch"] = {"type": "string", "description": "Quoted ETag from get_policy_file or ts-default.",
                                "pattern": '^("[-a-zA-Z0-9]+"|ts-default)$'}
            required.append("ifMatch")
            continue
        props[key] = schema(p["schema"])
        if p["in"] == "path":
            props[key]["minLength"] = 1
        else:
            query.append(key)
        if p.get("required"):
            required.append(key)
    if "requestBody" in spec:
        body = schema(spec["requestBody"]["content"]["application/json"]["schema"])
        if op == "validateAndTestPolicyFile":
            body["oneOf"][1] = {"type": "object", "description": "Candidate policy file"}
        if op in required_fields:
            body["required"] = [required_fields[op]]
        if op in ("createDeviceInvites", "createUserInvites"):
            body["minItems"] = 1
            body["items"]["required"] = ["email"]
            body["items"]["properties"]["email"]["minLength"] = 1
        if body.get("properties"):
            body["minProperties"] = 1
        props["body"] = body
        required.append("body")
    if write:
        props["confirm"] = {"type": "boolean", "const": True,
                            "description": "Explicit operator confirmation required."}
        required.append("confirm")
    return dict(name="tailscale_" + name, summary=spec["summary"].strip(),
                method=method.upper(), path=path, write=write, query=query,
                schema=dict(type="object", properties=props, required=required,
                            additionalProperties=False))


catalog = []
docs = ["---", 'title: "Tailscale API coverage"', "created: 2027-01-01", "updated: 2027-01-02", "---", "", "# Tailscale API coverage", "",
        "Every tool, the address it uses in [Tailscale's web API](https://api.tailscale.com/api/v2), "
        "and what it needs. A tool that needs `confirm` changes something.", "",
        "This page is made by `scripts/tailscale-catalog.py`. Don't edit it by hand.", "",
        "| Tool | Address | What it needs |", "|---|---|---|"]
for path, methods in api["paths"].items():
    for verb, spec in methods.items():
        if "operationId" not in spec or spec["operationId"] in excluded:
            continue
        record = operation(path, verb, spec, methods.get("parameters", []))
        catalog.append(record)
        inputs = ", ".join(record["schema"]["required"])
        docs.append(f"| `{record['name']}` | `{verb.upper()} {path}` | {inputs} |")
docs.extend(["", "## Console-only operations", "",
             "You can only do these in Tailscale's admin console:", ""])
docs.extend(f"- `{op}`: {why}." for op, why in excluded.items())
Path("docs/api-coverage.md").write_text("\n".join(docs) + "\n")
Path("src/catalog.json").write_text(json.dumps(catalog, indent=2) + "\n")
print(len(catalog), "tools;", sum(r["write"] for r in catalog), "writes")
