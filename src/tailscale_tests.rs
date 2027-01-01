use super::*;
use crate::app::TailscaleService;
use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    routing::get,
};
use serde_json::json;

async fn fixture() -> TailscaleService {
    let router = Router::new()
        .route(
            "/api/v2/tailnet/-/acl",
            get(|| async { ([("etag", "\"123abc\"")], Json(json!({"acls":[]}))) }).post(
                |headers: HeaderMap, Json(body): Json<Value>| async move {
                    assert_eq!(headers["if-match"], "\"123abc\"");
                    assert_eq!(body, json!({"acls":[]}));
                    StatusCode::NO_CONTENT
                },
            ),
        )
        .route(
            "/api/v2/tailnet/-/webhooks",
            get(|| async {
                Json(json!({"webhooks":[{"id":"1","secret":"hidden","endpointUrl":"private"}]}))
            }),
        )
        .route(
            "/api/v2/users/missing",
            get(|| async { (StatusCode::NOT_FOUND, "private content") }),
        );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut client = TailscaleClient::new(&TailscaleConfig::default()).unwrap();
    client.base_url = format!("http://{}/api/v2", socket.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(socket, router).await.unwrap() });
    TailscaleService::new(client, true)
}

#[tokio::test]
async fn policy_round_trip_uses_etag_and_supports_empty_response() {
    let service = fixture().await;
    let got = service
        .operation("tailscale_get_policy_file", json!({}))
        .await
        .unwrap();
    let result = service
        .operation(
            "tailscale_set_policy_file",
            json!({"body":got["policy"],"ifMatch":got["etag"],"confirm":true}),
        )
        .await
        .unwrap();
    assert_eq!(result, json!({"status":204}));
}

#[tokio::test]
async fn api_response_and_error_do_not_forward_sensitive_fields() {
    let service = fixture().await;
    let result = service
        .operation("tailscale_list_webhooks", json!({}))
        .await
        .unwrap();
    assert_eq!(result, json!({"webhooks":[{"id":"1"}]}));
    let err = service
        .operation("tailscale_get_user", json!({"userId":"missing"}))
        .await
        .unwrap_err();
    assert!(!err.to_string().contains("private"));
    assert_eq!(err.downcast_ref::<TailscaleApiError>().unwrap().status, 404);
}

#[tokio::test]
async fn legacy_read_errors_omit_upstream_bodies_and_key_fields() {
    let router = Router::new()
        .route(
            "/api/v2/tailnet/-/keys",
            get(|| async { Json(json!({"keys":[{"id":"123","key":"test-secret"}]})) }),
        )
        .route(
            "/api/v2/device/missing",
            get(|| async { (StatusCode::NOT_FOUND, "private-error") }),
        );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut client = TailscaleClient::new(&TailscaleConfig::default()).unwrap();
    client.base_url = format!("http://{}/api/v2", socket.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(socket, router).await.unwrap() });
    assert_eq!(client.keys().await.unwrap(), json!({"keys":[{"id":"123"}]}));
    assert!(
        !client
            .device("missing")
            .await
            .unwrap_err()
            .to_string()
            .contains("private-error")
    );
}
