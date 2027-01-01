use rmcp::model::MetaObject;
use serde_json::{Map, Value, json};

pub(super) const META_NAMESPACE: &str = "ai.dinglebear/rtailscale";

pub(super) fn meta(surface: &str, detail: Value) -> MetaObject {
    MetaObject(meta_object(surface, detail))
}

pub(super) fn meta_json(surface: &str, detail: Value) -> Value {
    Value::Object(meta_object(surface, detail))
}

fn meta_object(surface: &str, detail: Value) -> Map<String, Value> {
    let mut object = Map::new();
    object.insert(
        META_NAMESPACE.to_string(),
        json!({
            "name": META_NAMESPACE,
            "surface": surface,
            "version": env!("CARGO_PKG_VERSION"),
            "repository": env!("CARGO_PKG_REPOSITORY"),
            "detail": detail
        }),
    );
    object
}
