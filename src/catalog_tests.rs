use std::collections::HashSet;

use super::*;
use serde_json::json;

const BASE: &str = "https://api.tailscale.com/api/v2";

#[test]
fn reviewed_operations_have_closed_schemas_and_unique_routes() {
    let mut names = HashSet::new();
    let mut routes = HashSet::new();
    assert_eq!(operations().len(), 81);
    assert!(find("tailscale_get_aws_external_id").is_none());
    assert!(find("tailscale_validate_aws_external_id").is_none());
    for op in operations() {
        assert!(names.insert(&op.name));
        assert!(routes.insert((&op.method, &op.path)));
        assert!(op.name.len() <= 64);
        assert!(op.name.starts_with("tailscale_"));
        assert_eq!(op.schema["additionalProperties"], false);
        jsonschema::validator_for(&op.schema).unwrap();
        assert!(op.validate(&json!({"action":"help"})).is_err());
        assert_eq!(
            op.write,
            op.schema["required"]
                .as_array()
                .unwrap()
                .contains(&json!("confirm"))
        );
        for part in op
            .path
            .split('/')
            .filter(|p| p.starts_with('{') && *p != "{tailnet}")
        {
            let key = &part[1..part.len() - 1];
            assert!(
                op.schema["required"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(key))
            );
        }
    }
}

#[test]
fn path_and_query_are_bound_to_the_operation() {
    let args = json!({"deviceId":"abc","serviceName":"svc:media"});
    let op = find("tailscale_get_service_device_approval").unwrap();
    op.validate(&args).unwrap();
    assert_eq!(
        op.url(BASE, "-", &args).unwrap().as_str(),
        format!("{BASE}/tailnet/-/services/svc:media/device/abc/approved")
    );
    assert!(op.validate(&json!({"deviceId":"abc"})).is_err());
    let query = json!({"filters":{"tags":["tag:one","tag:two"],"hostname":"x&y"},"fields":"all"});
    let op = find("tailscale_list_tailnet_devices").unwrap();
    op.validate(&query).unwrap();
    let url = op.url(BASE, "org.example", &query).unwrap();
    assert_eq!(url.query_pairs().filter(|(k, _)| k == "tags").count(), 2);
    assert!(url.as_str().contains("hostname=x%26y"));
    assert!(op.validate(&json!({"tailnet":"elsewhere"})).is_err());
    assert!(op.validate(&json!({"filters":{"unknown":true}})).is_err());
}

#[test]
fn exact_mutation_body_and_etag_are_required() {
    let op = find("tailscale_set_device_routes").unwrap();
    for args in [
        json!({"deviceId":"a","body":{"routes":[true]},"confirm":true}),
        json!({"deviceId":"a","body":{},"confirm":true}),
        json!({"deviceId":"a","body":{"routes":[]},"confirm":"true"}),
        json!({"deviceId":"a","body":{"routes":[]},"confirm":false}),
    ] {
        assert!(op.validate(&args).is_err());
    }
    op.validate(&json!({"deviceId":"a","body":{"routes":[]},"confirm":true}))
        .unwrap();
    let policy = find("tailscale_set_policy_file").unwrap();
    assert!(
        policy
            .validate(&json!({"body":{},"ifMatch":"*","confirm":true}))
            .is_err()
    );
    policy
        .validate(&json!({"body":{"acls":[]},"ifMatch":"\"abc123\"","confirm":true}))
        .unwrap();
}

#[test]
fn secrets_and_invite_links_do_not_reach_the_result() {
    let mut payload = json!({"items":[{"id":"k1","secret":"test","inviteUrl":"test","key":"test","clientSecret":"test","endpointUrl":"test","token":"test"}]});
    sanitize("tailscale_get_webhook", &mut payload);
    assert_eq!(payload, json!({"items":[{"id":"k1"}]}));
}

#[tokio::test]
async fn every_write_checks_both_interlocks_before_io() {
    let mut state = crate::mcp::testing::loopback_state();
    for op in operations().iter().filter(|op| op.write) {
        state.service.allow_destructive = false;
        let err = crate::mcp::testing::call_tool(&state, &op.name, json!({"confirm":true}))
            .await
            .unwrap_err();
        assert!(err.to_string().contains("disabled"));
        state.service.allow_destructive = true;
        let err = crate::mcp::testing::call_tool(&state, &op.name, json!({}))
            .await
            .unwrap_err();
        assert!(err.to_string().contains("confirm=true"));
    }
}

#[test]
fn named_cli_accepts_the_same_arguments() {
    use crate::cli::CliCommand;
    let args = ["api", "tailscale_get_device", r#"{"deviceId":"n1"}"#].map(String::from);
    let (CliCommand::Api { name, args }, _) = CliCommand::parse(&args).unwrap() else {
        panic!()
    };
    find(&name).unwrap().validate(&args).unwrap();
}
