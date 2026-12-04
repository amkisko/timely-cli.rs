use super::*;
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn formats_known_unix_epoch_as_rfc3339() {
    assert_eq!(format_unix_secs_rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(
        format_unix_secs_rfc3339(1_704_067_200),
        "2024-01-01T00:00:00Z"
    );
}

#[test]
fn fills_path_params() {
    let params = BTreeMap::from([("account_id".to_string(), "123".to_string())]);
    assert_eq!(
        fill_path_params("/1.1/{account_id}/projects", &params).unwrap(),
        "/1.1/123/projects"
    );
}

#[test]
fn rejects_missing_path_params() {
    let err = fill_path_params("/1.1/{account_id}/projects", &BTreeMap::new()).unwrap_err();
    assert!(err.to_string().contains("missing required path parameter"));
}

#[test]
fn converts_object_to_query_pairs() {
    let value = json!({"page": 1, "search": "client"});
    assert_eq!(
        object_to_pairs(Some(&value)),
        vec![
            ("page".to_string(), "1".to_string()),
            ("search".to_string(), "client".to_string())
        ]
    );
}

#[test]
fn join_url_builds_relative_paths_against_base() {
    assert_eq!(
        join_url("https://api.timelyapp.com", "/1.1/accounts").unwrap(),
        "https://api.timelyapp.com/1.1/accounts"
    );
}

#[test]
fn join_url_rejects_absolute_http_paths() {
    let error = join_url(
        "https://api.timelyapp.com",
        "https://evil.example/exfiltrate",
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("relative"));
}

#[test]
fn join_url_rejects_absolute_https_paths() {
    let error = join_url(
        "https://api.timelyapp.com",
        "http://evil.example/exfiltrate",
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("relative"));
}

#[test]
fn join_url_rejects_case_folded_absolute_paths() {
    let error = join_url(
        "https://api.timelyapp.com",
        "HTTPS://evil.example/exfiltrate",
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("relative"));
}

#[test]
fn join_url_rejects_backslashes_and_dotdot() {
    let slash = join_url("https://api.timelyapp.com", "\\\\evil.example/x")
        .unwrap_err()
        .to_string();
    assert!(slash.contains("backslash") || slash.contains("control"));
    let traversal = join_url("https://api.timelyapp.com", "/1.1/../other")
        .unwrap_err()
        .to_string();
    assert!(traversal.contains(".."));
}

#[test]
fn fill_path_params_rejects_path_injection() {
    let params = BTreeMap::from([("id".to_string(), "../teams/5".to_string())]);
    let error = fill_path_params("/1.1/{id}", &params)
        .unwrap_err()
        .to_string();
    assert!(error.contains("forbidden"));
}

#[test]
fn read_secret_value_from_inline() {
    assert_eq!(
        read_secret_value(Some("secret\n".to_string()), None).unwrap(),
        "secret"
    );
}

#[test]
fn read_secret_value_rejects_empty() {
    let error = read_secret_value(Some("\n".to_string()), None)
        .unwrap_err()
        .to_string();
    assert!(error.contains("empty"));
}

#[test]
fn read_secret_value_rejects_both_sources() {
    let error = read_secret_value(Some("a".to_string()), Some("b".to_string()))
        .unwrap_err()
        .to_string();
    assert!(error.contains("not both"));
}

#[test]
fn read_secret_value_from_file() {
    let path = std::env::temp_dir().join(format!("timely-secret-test-{}", std::process::id()));
    std::fs::write(&path, "file-secret\n").unwrap();
    let value = read_secret_value(None, Some(path.to_string_lossy().into_owned())).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(value, "file-secret");
}

#[test]
fn truncate_for_display_keeps_short_text() {
    assert_eq!(truncate_for_display("short", 10), "short");
}

#[test]
fn truncate_for_display_limits_long_text() {
    assert_eq!(truncate_for_display("abcdefghij", 4), "abcd…");
}
