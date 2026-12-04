use std::collections::BTreeMap;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Result, anyhow, bail};

use crate::error::TimelyError;
use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};
use url::Url;

pub fn parse_pairs(values: Vec<String>) -> Result<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    for value in values {
        let (key, value) = value
            .split_once('=')
            .ok_or_else(|| anyhow!("expected key=value, got '{value}'"))?;
        map.insert(key.to_string(), value.to_string());
    }
    Ok(map)
}

pub fn read_body(body: Option<String>, body_file: Option<String>) -> Result<Option<Value>> {
    match (body, body_file) {
        (Some(_), Some(_)) => bail!("use --body or --body-file, not both"),
        (Some(body), None) => Ok(Some(serde_json::from_str(&body)?)),
        (None, Some(path)) => {
            let text = std::fs::read_to_string(path)?;
            Ok(Some(serde_json::from_str(&text)?))
        }
        (None, None) => Ok(None),
    }
}

pub fn fill_path_params(path: &str, params: &BTreeMap<String, String>) -> Result<String> {
    let mut out = path.to_string();
    for (key, value) in params {
        if value.bytes().any(|byte| {
            matches!(
                byte,
                b'/' | b'\\' | b'?' | b'#' | b'{' | b'}' | b'%' | 0..=0x1f
            )
        }) {
            bail!("path parameter '{key}' contains forbidden characters");
        }
        let placeholder = format!("{{{key}}}");
        if !out.contains(&placeholder) {
            continue;
        }
        out = out.replacen(&placeholder, value, 1);
    }
    if out.contains('{') {
        bail!("missing required path parameter for '{out}'");
    }
    Ok(out)
}

pub fn object_to_pairs(value: Option<&Value>) -> Vec<(String, String)> {
    value
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.clone(), scalar_to_string(value)))
        .collect()
}

pub fn value_to_string_map(value: Option<&Value>) -> BTreeMap<String, String> {
    value
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.clone(), scalar_to_string(value)))
        .collect()
}

pub fn join_url(base_url: &str, path: &str) -> Result<String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(TimelyError::Usage("API path must not be empty".to_string()).into());
    }
    if path
        .as_bytes()
        .iter()
        .any(|byte| *byte <= 0x1f || *byte == b'\\')
    {
        return Err(TimelyError::Usage(
            "API path must not contain control characters or backslashes".to_string(),
        )
        .into());
    }
    let lowered = path.to_ascii_lowercase();
    if lowered.starts_with("http://") || lowered.starts_with("https://") {
        return Err(TimelyError::Usage(
            "API path must be relative to the configured base URL".to_string(),
        )
        .into());
    }
    if !path.starts_with('/') {
        return Err(TimelyError::Usage("API path must start with '/'".to_string()).into());
    }
    if path.split('/').any(|segment| segment == "..") {
        return Err(
            TimelyError::Usage("API path must not contain '..' segments".to_string()).into(),
        );
    }

    let base = Url::parse(&format!("{}/", base_url.trim_end_matches('/')))?;
    let joined = base.join(path.trim_start_matches('/'))?;
    if joined.origin() != base.origin() {
        return Err(TimelyError::Usage(
            "API path must stay on the configured base URL origin".to_string(),
        )
        .into());
    }
    Ok(joined.to_string())
}

pub fn token_fingerprint(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest);
    format!("sha256:{}", &encoded[..12])
}

/// Read a secret from an inline value or a file path (`-` means stdin).
/// Trims a single trailing newline. Never includes the secret in error text.
pub fn read_secret_value(inline: Option<String>, file: Option<String>) -> Result<String> {
    match (inline, file) {
        (Some(_), Some(_)) => bail!("use an inline secret flag or a file flag, not both"),
        (None, None) => bail!("provide a secret value or a secret file"),
        (Some(value), None) => normalize_secret(&value),
        (None, Some(path)) => {
            let text = if path == "-" {
                let mut buffer = String::new();
                std::io::stdin().read_to_string(&mut buffer)?;
                buffer
            } else {
                std::fs::read_to_string(&path).map_err(|_| anyhow!("failed to read secret file"))?
            };
            normalize_secret(&text)
        }
    }
}

fn normalize_secret(value: &str) -> Result<String> {
    let trimmed = value.trim_end_matches(['\r', '\n']);
    if trimmed.is_empty() {
        bail!("secret value is empty");
    }
    Ok(trimmed.to_string())
}

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

/// UTC timestamp as `YYYY-MM-DDTHH:MM:SSZ` (second precision).
pub fn now_rfc3339() -> String {
    format_unix_secs_rfc3339(now_epoch().max(0) as u64)
}

fn format_unix_secs_rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let tod = (secs % 86_400) as u32;
    let (year, month, day) = civil_from_days(days);
    let hour = tod / 3_600;
    let minute = (tod % 3_600) / 60;
    let second = tod % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Days since 1970-01-01 → proleptic Gregorian Y-M-D (Howard Hinnant algorithm).
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

/// URL-safe base64 token from CSPRNG bytes (OAuth state / PKCE verifier).
pub fn random_url_safe_token(byte_count: usize) -> Result<String> {
    let mut bytes = vec![0u8; byte_count];
    getrandom::fill(&mut bytes)
        .map_err(|error| anyhow!("failed to generate random token: {error}"))?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

/// S256 PKCE code challenge for a verifier string.
pub fn pkce_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
}

pub const MAX_RESPONSE_BODY_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_ERROR_BODY_CHARS: usize = 500;

pub fn truncate_for_display(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    let end = text
        .char_indices()
        .nth(max_chars)
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    format!("{}…", &text[..end])
}

fn scalar_to_string(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}

#[cfg(test)]
#[path = "util_tests.rs"]
mod tests;
