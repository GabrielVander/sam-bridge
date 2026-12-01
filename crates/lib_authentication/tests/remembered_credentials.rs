use lib_authentication::credential::{Credential, Email, Password};
use lib_authentication::remembered_credentials::FileCredentialStore;
use lib_authentication::remembered_credentials::{
    ClearCredentialGateway, ClearCredentialGatewayError, LoadCredentialGateway,
    SaveCredentialGateway, SaveCredentialGatewayError,
};

const APP_DIRECTORY: &str = "sam_bridge";
const CREDENTIAL_FILE: &str = "session.enc";
const KEY_FILE: &str = "key.bin";
const EMAIL: &str = "test_user@example.com";
const PASSWORD: &str = "test_pass";
const OWNER_ONLY_FILE_MODE: u32 = 0o600;
const OWNER_ONLY_DIRECTORY_MODE: u32 = 0o700;
const READ_ONLY_DIRECTORY_MODE: u32 = 0o500;
const PERMISSION_BITS: u32 = 0o777;

#[test]
fn a_new_store_holds_no_credential() {
    let (store, _dir) = temp_store().expect("tempdir");

    assert!(store.load().is_none());
}

#[test]
fn saving_again_replaces_the_previous_credential() {
    let (store, _dir) = temp_store().expect("tempdir");

    store.save(&credential()).expect("first save");

    let second: Credential = Credential::new(
        Email::new("someone_else@example.com".to_owned()),
        Password::new("different_pass".to_owned()),
    );

    store.save(&second).expect("second save");

    assert_eq!(store.load(), Some(second));
}

#[test]
fn clearing_an_empty_store_is_not_an_error() {
    let (store, _dir) = temp_store().expect("tempdir");

    store
        .clear()
        .expect("clearing an empty store should succeed");

    assert!(store.load().is_none());
}

#[test]
fn the_saved_file_never_holds_the_plaintext_password() {
    let (store, dir) = temp_store().expect("tempdir");

    store.save(&credential()).expect("save");

    let raw: Vec<u8> = std::fs::read(dir.path().join(CREDENTIAL_FILE)).expect("read enc file");
    let raw_str: std::borrow::Cow<str> = String::from_utf8_lossy(&raw);

    assert!(
        !raw_str.contains(PASSWORD),
        "encrypted file must not contain the plaintext password"
    );
}

#[test]
fn clearing_forgets_the_credential_and_its_file() {
    let (store, dir) = temp_store().expect("tempdir");

    store.save(&credential()).expect("save");

    store.clear().expect("clear should succeed");

    assert!(store.load().is_none());
    assert!(!dir.path().join(CREDENTIAL_FILE).exists());
}

#[test]
fn a_tampered_credential_file_loads_nothing() {
    let (store, dir) = temp_store().expect("tempdir");
    let credential_path = dir.path().join(CREDENTIAL_FILE);

    store.save(&credential()).expect("save");

    let mut data: Vec<u8> = std::fs::read(&credential_path).expect("read");
    data[0] ^= 0xFF;
    std::fs::write(&credential_path, &data).expect("tamper");

    assert!(store.load().is_none());
}

#[test]
fn a_second_store_pointed_at_the_same_dir_reads_what_the_first_wrote() {
    let dir: tempfile::TempDir = tempfile::tempdir().expect("tempdir");
    let store1: FileCredentialStore = FileCredentialStore::in_directory(dir.path());
    let store2: FileCredentialStore = FileCredentialStore::in_directory(dir.path());

    store1.save(&credential()).expect("save via store1");

    assert_eq!(store2.load(), Some(credential()));
}

#[test]
fn a_credential_encrypted_under_another_key_loads_nothing() {
    let dir1: tempfile::TempDir = tempfile::tempdir().expect("dir1");
    let store1: FileCredentialStore = FileCredentialStore::in_directory(dir1.path());
    let dir2: tempfile::TempDir = tempfile::tempdir().expect("dir2");
    let store2: FileCredentialStore = FileCredentialStore::in_directory(dir2.path());

    store1.save(&credential()).expect("save1");
    store2
        .save(&credential())
        .expect("save2 to create a different key");

    let data: Vec<u8> = std::fs::read(dir1.path().join(CREDENTIAL_FILE)).expect("data");

    std::fs::write(dir2.path().join(CREDENTIAL_FILE), &data).expect("copy data with wrong key");

    assert!(store2.load().is_none());
}

#[test]
fn saving_twice_reuses_the_existing_encryption_key() {
    let (store, dir) = temp_store().expect("tempdir");

    store.save(&credential()).expect("first save");
    let key_after_first_save: Vec<u8> =
        std::fs::read(dir.path().join(KEY_FILE)).expect("key after first save");

    store.save(&credential()).expect("second save");
    let key_after_second_save: Vec<u8> =
        std::fs::read(dir.path().join(KEY_FILE)).expect("key after second save");

    assert_eq!(
        key_after_first_save, key_after_second_save,
        "the encryption key must be reused across saves, not regenerated"
    );
}

#[test]
fn a_corrupted_key_file_loads_nothing() {
    let (store, dir) = temp_store().expect("tempdir");

    store.save(&credential()).expect("save");

    std::fs::write(dir.path().join(KEY_FILE), [0u8; 10]).expect("corrupt the key file");

    assert!(store.load().is_none());
}

#[test]
fn a_missing_key_file_loads_nothing() {
    let (store, dir) = temp_store().expect("tempdir");

    store.save(&credential()).expect("save");

    std::fs::remove_file(dir.path().join(KEY_FILE)).expect("remove the key file");

    assert!(store.load().is_none());
}

#[cfg(unix)]
#[test]
fn save_fails_when_the_key_file_path_is_a_directory() {
    let (store, dir) = temp_store().expect("tempdir");

    std::fs::create_dir(dir.path().join(KEY_FILE)).expect("occupy the key path with a directory");

    let result = store.save(&credential());

    assert!(
        result.is_err(),
        "a key file path occupied by a directory must fail rather than silently succeed"
    );
}

#[cfg(unix)]
#[test]
fn save_fails_when_the_credential_file_path_is_a_directory() {
    let (store, dir) = temp_store().expect("tempdir");

    store
        .save(&credential())
        .expect("first save creates the key");

    std::fs::remove_file(dir.path().join(CREDENTIAL_FILE)).expect("remove the credential file");
    std::fs::create_dir(dir.path().join(CREDENTIAL_FILE))
        .expect("occupy the credential path with a directory");

    let result: Result<(), SaveCredentialGatewayError> = store.save(&credential());

    assert!(
        result.is_err(),
        "a credential file path occupied by a directory must fail rather than silently succeed"
    );
}

#[test]
fn a_failed_save_explains_why() {
    let (store, dir) = temp_store().expect("tempdir");

    std::fs::create_dir(dir.path().join(KEY_FILE)).expect("occupy the key path with a directory");

    let result: Result<(), SaveCredentialGatewayError> = store.save(&credential());

    let Err(SaveCredentialGatewayError::UnableToPerformOperation { details }) = result else {
        panic!("a credential that could not be saved must not be reported as saved");
    };

    let stray_file: std::path::PathBuf = dir.path().join("stray");
    std::fs::write(&stray_file, b"").expect("write a stray file");
    let os_reason: String = std::fs::rename(&stray_file, dir.path().join(KEY_FILE))
        .expect_err("the directory still occupies the key path")
        .to_string();

    assert!(
        details.contains(&os_reason),
        "details should say why the credential could not be saved, got: {details}"
    );
    assert!(
        !details.contains(PASSWORD),
        "details must never reveal the password"
    );
}

#[test]
fn clear_fails_when_the_credential_file_cannot_be_removed() {
    let (store, dir) = temp_store().expect("tempdir");

    std::fs::create_dir(dir.path().join(CREDENTIAL_FILE))
        .expect("occupy the credential path with a directory");

    let result: Result<(), ClearCredentialGatewayError> = store.clear();

    let Err(ClearCredentialGatewayError::UnableToPerformOperation { details }) = result else {
        panic!("a credential that could not be removed must not be reported as cleared");
    };

    let os_reason: String = std::fs::remove_file(dir.path().join(CREDENTIAL_FILE))
        .expect_err("the directory still occupies the credential path")
        .to_string();

    assert!(
        details.contains(&os_reason),
        "details should say why the credential file could not be removed, got: {details}"
    );
}

#[cfg(unix)]
#[test]
fn save_fails_when_the_directory_is_not_writable_during_key_creation() {
    let (store, dir) = temp_store().expect("tempdir");

    let result: Result<(), SaveCredentialGatewayError> =
        while_read_only(&dir, || store.save(&credential())).expect("permissions");

    assert!(
        result.is_err(),
        "creating the encryption key in a read-only directory must fail rather than silently succeed"
    );
}

#[cfg(unix)]
#[test]
fn save_fails_when_the_directory_is_not_writable_for_the_credential_file() {
    let (store, dir) = temp_store().expect("tempdir");

    store
        .save(&credential())
        .expect("first save creates the key while the directory is still writable");

    let result: Result<(), SaveCredentialGatewayError> =
        while_read_only(&dir, || store.save(&credential())).expect("permissions");

    assert!(
        result.is_err(),
        "writing the credential file into a read-only directory must fail rather than silently succeed"
    );
}

#[cfg(unix)]
#[test]
fn under_creates_the_data_directory_with_restricted_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let base: tempfile::TempDir = tempfile::tempdir().expect("tempdir");

    let _store: FileCredentialStore = FileCredentialStore::under(base.path());

    let created_dir: std::path::PathBuf = base.path().join(APP_DIRECTORY);
    assert!(created_dir.is_dir(), "the data directory should be created");

    let mode: u32 = std::fs::metadata(&created_dir)
        .expect("metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS;
    assert_eq!(mode, OWNER_ONLY_DIRECTORY_MODE);
}

#[test]
fn a_store_under_a_base_directory_keeps_its_credentials_there() {
    let base: tempfile::TempDir = tempfile::tempdir().expect("tempdir");
    let store: FileCredentialStore = FileCredentialStore::under(base.path());

    store.save(&credential()).expect("save");

    assert!(
        base.path()
            .join(APP_DIRECTORY)
            .join(CREDENTIAL_FILE)
            .is_file()
    );
    assert_eq!(store.load(), Some(credential()));
}

#[cfg(unix)]
#[test]
fn a_base_directory_whose_name_is_not_utf8_keeps_the_credentials_inside_it() {
    use std::os::unix::ffi::OsStrExt;

    let root: tempfile::TempDir = tempfile::tempdir().expect("tempdir");
    let base: std::path::PathBuf = root.path().join(std::ffi::OsStr::from_bytes(b"dados-\xff"));
    std::fs::create_dir(&base).expect("create a non-UTF-8 directory");
    let store: FileCredentialStore = FileCredentialStore::under(&base);

    store.save(&credential()).expect("save");

    assert!(base.join(APP_DIRECTORY).join(CREDENTIAL_FILE).is_file());
}

#[cfg(unix)]
#[test]
fn saved_files_are_readable_by_their_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let (store, dir) = temp_store().expect("tempdir");

    store.save(&credential()).expect("save");

    let meta: std::fs::Metadata =
        std::fs::metadata(dir.path().join(CREDENTIAL_FILE)).expect("meta");
    assert_eq!(
        meta.permissions().mode() & PERMISSION_BITS,
        OWNER_ONLY_FILE_MODE
    );

    let key_meta: std::fs::Metadata =
        std::fs::metadata(dir.path().join(KEY_FILE)).expect("key meta");
    assert_eq!(
        key_meta.permissions().mode() & PERMISSION_BITS,
        OWNER_ONLY_FILE_MODE
    );
}

fn temp_store() -> std::io::Result<(FileCredentialStore, tempfile::TempDir)> {
    let dir: tempfile::TempDir = tempfile::tempdir()?;
    let store: FileCredentialStore = FileCredentialStore::in_directory(dir.path());

    Ok((store, dir))
}

#[cfg(unix)]
fn while_read_only<T>(dir: &tempfile::TempDir, act: impl FnOnce() -> T) -> std::io::Result<T> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(
        dir.path(),
        std::fs::Permissions::from_mode(READ_ONLY_DIRECTORY_MODE),
    )?;
    let outcome: T = act();
    std::fs::set_permissions(
        dir.path(),
        std::fs::Permissions::from_mode(OWNER_ONLY_DIRECTORY_MODE),
    )?;

    Ok(outcome)
}

fn credential() -> Credential {
    Credential::new(
        Email::new(EMAIL.to_owned()),
        Password::new(PASSWORD.to_owned()),
    )
}
