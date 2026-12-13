#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use lib_authentication::{
    ClearCredentialGateway, ClearCredentialGatewayError, Credential, Email, FileCredentialStore,
    LoadCredentialGateway, Password, SaveCredentialGateway, SaveCredentialGatewayError,
};
use tempfile::TempDir;

const APP_DIRECTORY: &str = "sam_bridge";
const CREDENTIAL_FILE: &str = "session.enc";
const KEY_FILE: &str = "key.bin";
const PASSWORD: &str = "hunter2";

#[test]
fn a_new_store_remembers_nothing() {
    let directory = empty_directory();

    let store = FileCredentialStore::in_directory(directory.path());

    assert_eq!(store.load(), None);
}

#[test]
fn a_saved_credential_outlives_the_store_that_saved_it() {
    let directory = empty_directory();
    FileCredentialStore::in_directory(directory.path())
        .save(&credential())
        .unwrap();

    let reopened = FileCredentialStore::in_directory(directory.path());

    assert_eq!(reopened.load(), Some(credential()));
}

#[test]
fn saving_again_replaces_the_previous_credential() {
    let (store, _directory) = store_remembering(&credential());
    let another = Credential::new(
        Email::new("someone_else@example.com".to_owned()),
        Password::new("another password".to_owned()),
    );

    store.save(&another).unwrap();

    assert_eq!(store.load(), Some(another));
}

#[test]
fn clearing_forgets_the_credential_and_removes_its_file() {
    let (store, directory) = store_remembering(&credential());

    store.clear().unwrap();

    assert_eq!(store.load(), None);
    assert!(!directory.path().join(CREDENTIAL_FILE).exists());
}

#[test]
fn clearing_an_empty_store_is_not_an_error() {
    let directory = empty_directory();

    let result = FileCredentialStore::in_directory(directory.path()).clear();

    assert_eq!(result, Ok(()));
}

#[test]
fn no_stored_file_holds_the_password_in_plain_text() {
    let (_store, directory) = store_remembering(&credential());

    for file in files_in(directory.path()) {
        let content = fs::read(&file).unwrap();

        assert!(
            !String::from_utf8_lossy(&content).contains(PASSWORD),
            "{} reveals the password",
            file.display()
        );
    }
}

#[test]
fn a_tampered_credential_file_remembers_nothing() {
    let (store, directory) = store_remembering(&credential());

    tamper_with(&directory.path().join(CREDENTIAL_FILE));

    assert_eq!(store.load(), None);
}

#[test]
fn a_credential_encrypted_under_another_key_remembers_nothing() {
    let (store, directory) = store_remembering(&credential());
    let (_other_store, other_directory) = store_remembering(&credential());

    fs::copy(
        other_directory.path().join(CREDENTIAL_FILE),
        directory.path().join(CREDENTIAL_FILE),
    )
    .unwrap();

    assert_eq!(store.load(), None);
}

#[test]
fn a_key_file_of_the_wrong_size_remembers_nothing() {
    let (store, directory) = store_remembering(&credential());

    fs::write(directory.path().join(KEY_FILE), "too short").unwrap();

    assert_eq!(store.load(), None);
}

#[test]
fn a_missing_key_file_remembers_nothing() {
    let (store, directory) = store_remembering(&credential());

    fs::remove_file(directory.path().join(KEY_FILE)).unwrap();

    assert_eq!(store.load(), None);
}

#[test]
fn a_save_that_cannot_write_the_key_says_why_without_the_password() {
    let directory = empty_directory();
    occupy_with_a_directory(&directory.path().join(KEY_FILE));

    let result = FileCredentialStore::in_directory(directory.path()).save(&credential());

    let Err(SaveCredentialGatewayError::UnableToPerformOperation { details }) = result else {
        panic!("a credential that was not saved must not be reported as saved");
    };
    assert_explains(&details, "Unable to save the credential file: ");
    assert!(!details.contains(PASSWORD), "got: {details}");
}

#[test]
fn a_save_that_cannot_write_the_credential_fails() {
    let (store, directory) = store_remembering(&credential());
    occupy_with_a_directory(&directory.path().join(CREDENTIAL_FILE));

    let result = store.save(&credential());

    assert!(result.is_err());
}

#[test]
fn a_clear_that_cannot_remove_the_file_says_why() {
    let directory = empty_directory();
    occupy_with_a_directory(&directory.path().join(CREDENTIAL_FILE));

    let result = FileCredentialStore::in_directory(directory.path()).clear();

    let Err(ClearCredentialGatewayError::UnableToPerformOperation { details }) = result else {
        panic!("a credential that was not removed must not be reported as cleared");
    };
    assert_explains(&details, "Unable to remove the credential file: ");
}

#[test]
fn the_application_keeps_its_credentials_in_a_directory_of_its_own() {
    let base = empty_directory();
    let store = FileCredentialStore::under(base.path());

    store.save(&credential()).unwrap();

    assert!(
        base.path()
            .join(APP_DIRECTORY)
            .join(CREDENTIAL_FILE)
            .is_file()
    );
    assert_eq!(store.load(), Some(credential()));
}

#[cfg(unix)]
mod on_unix {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    const OWNER_MAY_READ_AND_WRITE: u32 = 0o600;
    const OWNER_MAY_DO_ANYTHING: u32 = 0o700;
    const OWNER_MAY_ONLY_READ: u32 = 0o500;
    const PERMISSION_BITS: u32 = 0o777;

    #[test]
    fn only_the_owner_may_enter_the_applications_directory() {
        let base = empty_directory();

        let _store = FileCredentialStore::under(base.path());

        assert_eq!(
            permissions_of(&base.path().join(APP_DIRECTORY)),
            OWNER_MAY_DO_ANYTHING
        );
    }

    #[test]
    fn only_the_owner_may_read_the_stored_files() {
        let (_store, directory) = store_remembering(&credential());

        for file in files_in(directory.path()) {
            assert_eq!(
                permissions_of(&file),
                OWNER_MAY_READ_AND_WRITE,
                "{}",
                file.display()
            );
        }
    }

    #[test]
    fn a_base_directory_whose_name_is_not_utf8_is_used_as_it_is() {
        let root = empty_directory();
        let base = root.path().join(OsStr::from_bytes(b"dados-\xff"));
        fs::create_dir(&base).unwrap();

        FileCredentialStore::under(&base)
            .save(&credential())
            .unwrap();

        assert!(base.join(APP_DIRECTORY).join(CREDENTIAL_FILE).is_file());
    }

    #[test]
    fn a_first_save_into_a_read_only_directory_fails() {
        let directory = empty_directory();
        let store = FileCredentialStore::in_directory(directory.path());

        let result = while_read_only(&directory, || store.save(&credential()));

        assert!(result.is_err());
    }

    #[test]
    fn a_later_save_into_a_read_only_directory_fails() {
        let (store, directory) = store_remembering(&credential());

        let result = while_read_only(&directory, || store.save(&credential()));

        assert!(result.is_err());
    }

    fn permissions_of(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & PERMISSION_BITS
    }

    fn while_read_only<T>(directory: &TempDir, act: impl FnOnce() -> T) -> T {
        allow(directory, OWNER_MAY_ONLY_READ);
        let outcome = act();
        allow(directory, OWNER_MAY_DO_ANYTHING);

        outcome
    }

    fn allow(directory: &TempDir, mode: u32) {
        fs::set_permissions(directory.path(), fs::Permissions::from_mode(mode)).unwrap();
    }
}

fn store_remembering(credential: &Credential) -> (FileCredentialStore, TempDir) {
    let directory = empty_directory();
    let store = FileCredentialStore::in_directory(directory.path());
    store.save(credential).unwrap();

    (store, directory)
}

fn empty_directory() -> TempDir {
    tempfile::tempdir().unwrap()
}

fn credential() -> Credential {
    Credential::new(
        Email::new("someone@example.com".to_owned()),
        Password::new(PASSWORD.to_owned()),
    )
}

fn files_in(directory: &Path) -> Vec<PathBuf> {
    let files: Vec<PathBuf> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert!(!files.is_empty(), "nothing was stored");

    files
}

fn tamper_with(file: &Path) {
    let mut content = fs::read(file).unwrap();
    for byte in &mut content {
        *byte = !*byte;
    }
    fs::write(file, content).unwrap();
}

fn occupy_with_a_directory(path: &Path) {
    let _ = fs::remove_file(path);
    fs::create_dir(path).unwrap();
}

fn assert_explains(details: &str, failure: &str) {
    let reason = details.strip_prefix(failure);

    assert!(
        reason.is_some_and(|reason| !reason.is_empty()),
        "expected {failure:?} followed by the reason, got: {details}"
    );
}
