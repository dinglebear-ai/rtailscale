use serde_json::{Value, json};

use super::{icons, metadata};

pub(super) fn tool_definitions() -> Vec<Value> {
    crate::catalog::operations().iter().map(|op| {
        let note = if op.write { " Requires admin scope, TAILSCALE_ALLOW_DESTRUCTIVE and confirm=true." } else { "" };
        json!({
        "name": op.name, "title": op.summary,
        "description": format!("{}.{}", op.summary.trim_end_matches('.'), note),
        "icons": icons::tool_icons(&op.name),
        "inputSchema": op.schema,
        "outputSchema": {
            "type": "object",
            "properties": {
                "ok": {
                    "type": "boolean",
                    "description": "True when the action completed successfully."
                },
                "data": {
                    "description": "Action result payload. Null when ok is false."
                },
                "error": {
                    "description": "Structured error details. Null when ok is true.",
                    "anyOf": [
                        { "type": "null" },
                        {
                            "type": "object",
                            "properties": {
                                "code": {
                                    "type": "string",
                                    "description": "Stable machine-readable error code."
                                },
                                "message": {
                                    "type": "string",
                                    "description": "Human-readable error message."
                                },
                                "status": {
                                    "type": "integer",
                                    "description": "HTTP-style status code."
                                },
                                "action": {
                                    "type": "string",
                                    "description": "Requested Tailscale action."
                                },
                                "upstream": {
                                    "type": "string",
                                    "description": "Upstream service that produced the error."
                                },
                                "hint": {
                                    "type": "string",
                                    "description": "Optional recovery hint."
                                },
                                "body": {
                                    "type": "string",
                                    "description": "Optional upstream response body for diagnostics."
                                }
                            },
                            "required": ["code", "message", "status", "action", "upstream"]
                        }
                    ]
                }
            },
            "required": ["ok", "data", "error"]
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
