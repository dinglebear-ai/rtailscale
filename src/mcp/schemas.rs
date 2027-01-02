use serde_json::{Value, json};
use std::sync::LazyLock;

static OUTPUT_SCHEMAS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../output_catalog.json"))
        .expect("reviewed Tailscale output catalog")
});

use super::metadata;

pub(super) fn tool_definitions() -> Vec<Value> {
    crate::catalog::operations().iter().map(|op| {
        let note = if op.write { " Requires admin scope, TAILSCALE_ALLOW_DESTRUCTIVE and confirm=true." } else { "" };
        json!({
        "name": op.name, "title": op.summary,
        "description": format!("{}.{}", op.summary.trim_end_matches('.'), note),
        "icons": metadata::icons_json(),
        "inputSchema": op.schema,
        "outputSchema": {
            "type": "object",
            "required": ["ok", "data", "error"],
            "additionalProperties": false,
            "properties": {
                "ok": {"type":"boolean"},
                "data": {"description":"Operation-specific result."},
                "error": {"description":"Structured failure details."}
            },
            "oneOf": [
                {"properties": {"ok":{"const":true},"data":OUTPUT_SCHEMAS.get(&op.name).expect("every named operation has a reviewed response schema"),"error":{"type":"null"}}},
                {"properties": {
                    "ok":{"const":false},"data":{"type":"null"},
                    "error":{
                        "type":"object",
                        "required":["code","message","status","action","upstream"],
                        "additionalProperties":false,
                        "properties":{
                            "code":{"type":"string"},"message":{"type":"string"},
                            "status":{"type":"integer"},"action":{"const":op.name},
                            "upstream":{"const":"tailscale"},
                            "hint":{"type":"string"},"body":{"type":"string"}
                        }
                    }
                }}
            ]
        },
        "execution": {
            "taskSupport": "forbidden"
        },
        "annotations": {
            "title": op.summary,
            "readOnlyHint": !op.write,
            "destructiveHint": op.write,
            "idempotentHint": !op.write,
            "openWorldHint": true
        },
        "_meta": metadata::meta_json("tool", json!({
            "tool": op.name,
            "requiresConfirmation": op.write,
            "upstream": "https://api.tailscale.com/api/v2",
            "credentialEnv": "TAILSCALE_API_KEY"
        }))
        })
    }).collect()
}
