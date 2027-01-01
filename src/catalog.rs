//! Reviewed, offline operation registry. Callers never supply an HTTP method,
//! URL, arbitrary headers or a credential.
use std::sync::LazyLock;

use anyhow::{Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use url::Url;

#[derive(Deserialize)]
pub(crate) struct Operation {
    pub name: String,
    pub summary: String,
    pub method: String,
    path: String,
    pub write: bool,
    query: Vec<String>,
    pub schema: Value,
}

static OPERATIONS: LazyLock<Vec<Operation>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("catalog.json")).expect("checked Tailscale API catalog")
});

pub(crate) fn operations() -> &'static [Operation] {
    &OPERATIONS
}

pub(crate) fn find(name: &str) -> Option<&'static Operation> {
    operations().iter().find(|op| op.name == name)
}

impl Operation {
    pub fn validate(&self, args: &Value) -> Result<()> {
        let validator = jsonschema::validator_for(&self.schema)?;
        if let Err(error) = validator.validate(args) {
            anyhow::bail!(
                "invalid arguments for {} at {} (check required fields and types)",
                self.name,
                error.instance_path()
            );
        }
        Ok(())
    }

    pub fn url(&self, base: &str, tailnet: &str, args: &Value) -> Result<Url> {
        let mut url = Url::parse(base)?;
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| anyhow::anyhow!("invalid base"))?;
            for part in self.path.trim_start_matches('/').split('/') {
                let segment = match part {
                    "{tailnet}" => tailnet,
                    p if p.starts_with('{') => {
                        args[&p[1..p.len() - 1]].as_str().unwrap_or_default()
                    }
                    literal => literal,
                };
                check_segment(segment)?;
                path.push(segment);
            }
        }
        for key in &self.query {
            if let Some(value) = args.get(key) {
                append(&mut url, key, value);
            }
        }
        if let Some(filters) = args["filters"].as_object() {
            for (key, value) in filters {
                append(&mut url, key, value);
            }
        }
        Ok(url)
    }
}

pub(crate) fn check_segment(s: &str) -> Result<()> {
    ensure!(
        !s.is_empty()
            && !matches!(s, "." | "..")
            && !s.contains(['/', '\\', '?', '#', '%'])
            && !s.chars().any(|c| c.is_control() || c.is_whitespace()),
        "invalid resource identifier"
    );
    Ok(())
}

fn append(url: &mut Url, key: &str, value: &Value) {
    if let Some(values) = value.as_array() {
        for item in values {
            append(url, key, item);
        }
    } else if let Some(s) = value.as_str() {
        url.query_pairs_mut().append_pair(key, s);
    } else {
        url.query_pairs_mut().append_pair(key, &value.to_string());
    }
}

/// Remove sensitive fields from provider responses, including nested lists.
/// Preserve policy, DNS and posture dictionary keys that happen to use these names.
pub(crate) fn sanitize(op: &str, value: &mut Value) {
    if op.contains("policy_file") || op.contains("dns") || op.contains("posture_attributes") {
        return;
    }
    match value {
        Value::Object(fields) => {
            fields.retain(|key, _| {
                !matches!(
                    key.to_ascii_lowercase().as_str(),
                    "secret"
                        | "externalid"
                        | "lasterror"
                        | "token"
                        | "key"
                        | "clientsecret"
                        | "inviteurl"
                        | "endpointurl"
                        | "s3secretaccesskey"
                        | "s3accesskeyid"
                        | "s3externalid"
                        | "gcscredentials"
                        | "url"
                )
            });
            fields.values_mut().for_each(|v| sanitize(op, v));
        }
        Value::Array(items) => items.iter_mut().for_each(|v| sanitize(op, v)),
        _ => {}
    }
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
