use super::*;

#[test]
fn named_scopes_are_independent_of_caller_action() {
    let tools = rmcp_tool_definitions().unwrap();
    assert_eq!(tools.len(), crate::catalog::operations().len());
    for tool in tools {
        let op = crate::catalog::find(&tool.name).unwrap();
        assert_eq!(
            tool_scope(&tool.name, "help"),
            Some(if op.write {
                "tailscale:admin"
            } else {
                READ_SCOPE
            })
        );
        let annotations = tool.annotations.as_ref().unwrap();
        assert_eq!(annotations.read_only_hint, Some(!op.write));
        assert_eq!(annotations.destructive_hint, Some(op.write));
        assert!(
            tool.description
                .as_ref()
                .is_some_and(|d| !d.trim().is_empty())
        );
        assert_property_descriptions(&Value::Object((*tool.input_schema).clone()));
        assert_eq!(Value::Object((*tool.input_schema).clone()), op.schema);
    }
    assert_eq!(tool_scope("unknown", "help"), Some(DENY_SCOPE));
}

fn assert_property_descriptions(value: &Value) {
    match value {
        Value::Object(map) => {
            if let Some(properties) = map.get("properties").and_then(Value::as_object) {
                for (name, property) in properties {
                    assert!(
                        property
                            .get("description")
                            .and_then(Value::as_str)
                            .is_some_and(|d| !d.trim().is_empty()),
                        "Missing parameter description: {name}"
                    );
                }
            }
            for child in map.values() {
                assert_property_descriptions(child);
            }
        }
        Value::Array(items) => {
            for item in items {
                assert_property_descriptions(item);
            }
        }
        _ => {}
    }
}

#[test]
fn all_output_schemas_validate_runtime_envelopes_and_policy_etag() {
    for tool in rmcp_tool_definitions().unwrap() {
        let schema = Value::Object((*tool.output_schema.as_ref().unwrap()).as_ref().clone());
        let validator = jsonschema::validator_for(&schema).unwrap();
        let fixture = json!({"ok":true,"data":{"status":200},"error":null});
        assert!(validator.is_valid(&fixture), "{}", tool.name);
        let failure = json!({"ok":false,"data":null,"error":{
            "code":"not_found","message":"fixture","status":404,
            "action":tool.name,"upstream":"tailscale"
        }});
        assert!(validator.is_valid(&failure), "{}", tool.name);
        assert!(!validator.is_valid(&json!({"ok":true,"data":null,"error":{"code":"bad"}})));
        if tool.name == "tailscale_get_policy_file" {
            assert!(
                validator
                    .is_valid(&json!({"ok":true,"data":{"policy":{},"etag":null},"error":null}))
            );
            assert!(
                validator.is_valid(
                    &json!({"ok":true,"data":{"policy":{},"etag":"fixture"},"error":null})
                )
            );
            assert!(
                !validator.is_valid(&json!({"ok":true,"data":{"policy":{},"etag":4},"error":null}))
            );
        }
        if tool.name == "tailscale_list_tailnet_devices" {
            assert!(
                validator.is_valid(
                    &json!({"ok":true,"data":{"devices":[{"id":"fixture"}]},"error":null})
                )
            );
            assert!(
                !validator
                    .is_valid(&json!({"ok":true,"data":{"devices":"not an array"},"error":null}))
            );
        }
    }
}
