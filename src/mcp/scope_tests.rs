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
        assert_eq!(tool.annotations.unwrap().read_only_hint, Some(!op.write));
        assert_eq!(Value::Object((*tool.input_schema).clone()), op.schema);
    }
    assert_eq!(tool_scope("unknown", "help"), Some(DENY_SCOPE));
}
