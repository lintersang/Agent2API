use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::types::{AdCopy, Advertisement};

fn copy(title: &str, description: &str, link_label: &str, tags: &[&str]) -> AdCopy {
    AdCopy {
        title: title.to_string(),
        description: description.to_string(),
        link_label: link_label.to_string(),
        tags: tags.iter().map(|tag| (*tag).to_string()).collect(),
        note: String::new(),
    }
}

fn translations(entries: [(&str, AdCopy); 6]) -> BTreeMap<String, AdCopy> {
    entries
        .into_iter()
        .map(|(locale, item)| (locale.to_string(), item))
        .collect()
}

fn default_items() -> Vec<Advertisement> {
    // own-version: no bundled sponsor cards
    Vec::new()
}

/// 尚未连上官网或分发源时的内置默认快照：默认展示，待远端明确返回新状态后再切换。
pub(super) fn snapshot(server_time: i64, expires_in_seconds: u64) -> Value {
    let items: Vec<Value> = default_items()
        .into_iter()
        .map(|ad| serde_json::to_value(ad).unwrap_or(Value::Null))
        .collect();
    json!({
        "schemaVersion": 1,
        "revision": 0,
        "enabled": true,
        "isDefault": true,
        "serverTime": server_time,
        "expiresInSeconds": expires_in_seconds,
        "items": items
    })
}
