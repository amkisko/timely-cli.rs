use super::*;
use crate::auth::StoredCredential;
use crate::config::test_env_lock;

#[allow(unsafe_code)]
fn set_env(key: &str, value: &str) {
    unsafe { std::env::set_var(key, value) };
}

#[allow(unsafe_code)]
fn remove_env(key: &str) {
    unsafe { std::env::remove_var(key) };
}

#[test]
fn credential_file_path_is_under_timely_home() {
    let path = credential_file_path("work").unwrap();
    assert!(path.ends_with("credentials/work.json"));
}

#[test]
fn storage_backend_selects_file_only_when_opted_in() {
    assert_eq!(storage_backend(false), StorageBackend::Keyring);
    assert_eq!(storage_backend(true), StorageBackend::File);
}

#[cfg(unix)]
#[test]
fn plain_credential_modes_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("credentials");
    std::fs::create_dir_all(&dir).unwrap();
    restrict_dir_mode(&dir).unwrap();
    let path = dir.join("work.json");
    std::fs::write(&path, b"{}").unwrap();
    restrict_file_mode(&path).unwrap();
    let file_mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    let dir_mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
    assert_eq!(file_mode, 0o600);
    assert_eq!(dir_mode, 0o700);
}

#[test]
fn file_backend_rejects_without_allow_env() {
    let _guard = test_env_lock();
    let home = tempfile::tempdir().unwrap();
    let original_home = std::env::var("TIMELY_HOME").ok();
    let original_allow = std::env::var("TIMELY_ALLOW_FILE_CREDENTIALS").ok();
    set_env("TIMELY_HOME", home.path().to_string_lossy().as_ref());
    remove_env("TIMELY_ALLOW_FILE_CREDENTIALS");

    let err = store_profile_credential(
        "test-reject",
        &StoredCredential::bearer("token".to_string()),
        StorageBackend::File,
    )
    .expect_err("file backend must require TIMELY_ALLOW_FILE_CREDENTIALS");
    let message = format!("{err:#}");
    assert!(
        message.contains("TIMELY_ALLOW_FILE_CREDENTIALS"),
        "unexpected error: {message}"
    );
    assert!(!credential_file_path("test-reject").unwrap().exists());
    let settings_path = home.path().join("settings.json");
    assert!(
        !settings_path.exists(),
        "rejected --use-file must not poison settings.json"
    );
    assert_eq!(
        credential_backend().unwrap(),
        StorageBackend::Keyring,
        "backend must stay keyring after rejected file store"
    );

    restore_env("TIMELY_HOME", original_home);
    restore_env("TIMELY_ALLOW_FILE_CREDENTIALS", original_allow);
}

#[test]
fn file_backend_stores_when_allow_env_set() {
    let _guard = test_env_lock();
    let home = tempfile::tempdir().unwrap();
    let original_home = std::env::var("TIMELY_HOME").ok();
    let original_allow = std::env::var("TIMELY_ALLOW_FILE_CREDENTIALS").ok();
    set_env("TIMELY_HOME", home.path().to_string_lossy().as_ref());
    set_env("TIMELY_ALLOW_FILE_CREDENTIALS", "1");

    store_profile_credential(
        "test-allow",
        &StoredCredential::bearer("token".to_string()),
        StorageBackend::File,
    )
    .expect("file backend with allow env");
    let path = credential_file_path("test-allow").unwrap();
    assert!(path.exists());
    let loaded = load_credential_file("test-allow").unwrap().unwrap();
    assert_eq!(loaded.access_token, "token");

    restore_env("TIMELY_HOME", original_home);
    restore_env("TIMELY_ALLOW_FILE_CREDENTIALS", original_allow);
}

fn restore_env(key: &str, original: Option<String>) {
    remove_env(key);
    if let Some(value) = original {
        set_env(key, &value);
    }
}
