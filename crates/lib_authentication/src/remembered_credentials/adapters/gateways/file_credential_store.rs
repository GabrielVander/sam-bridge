use std::path::{Path, PathBuf};

use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::credential::{Credential, Email, Password};
use crate::remembered_credentials::{
    ClearCredentialGateway, ClearCredentialGatewayError, LoadCredentialGateway,
    SaveCredentialGateway, SaveCredentialGatewayError,
};

const APP_DIRECTORY: &str = "sam_bridge";
const CREDENTIAL_FILE: &str = "session.enc";
const CREDENTIAL_TEMPORARY_FILE: &str = ".session.enc.temporary_path";
const KEY_FILE: &str = "key.bin";
const KEY_TEMPORARY_FILE: &str = ".key.bin.temporary_path";
const OWNER_ONLY_DIRECTORY_MODE: u32 = 0o700;
const OWNER_ONLY_FILE_MODE: u32 = 0o600;
const KEY_LENGTH_IN_BYTES: usize = 32;

type EncryptionKey = [u8; KEY_LENGTH_IN_BYTES];

pub struct FileCredentialStore {
    directory: PathBuf,
    credential_path: PathBuf,
    key_path: PathBuf,
}

impl FileCredentialStore {
    #[must_use]
    pub fn under(base_directory: &Path) -> Self {
        let data_directory: PathBuf = base_directory.join(APP_DIRECTORY);

        // Best effort: a save reports it if the directory is still missing by then.
        let _ = std::fs::create_dir_all(&data_directory)
            .and_then(|()| restrict_permissions(&data_directory, OWNER_ONLY_DIRECTORY_MODE));

        Self::in_directory(&data_directory)
    }

    #[must_use]
    pub fn in_directory(directory: &Path) -> Self {
        let directory: PathBuf = directory.to_path_buf();

        Self {
            credential_path: directory.join(CREDENTIAL_FILE),
            key_path: directory.join(KEY_FILE),
            directory,
        }
    }
}

impl SaveCredentialGateway for FileCredentialStore {
    fn save(&self, credential: &Credential) -> Result<(), SaveCredentialGatewayError> {
        let stored: StoredCredential = StoredCredential {
            email: credential.email().as_str().to_owned(),
            password: credential.password().as_str().to_owned(),
        };

        self.encrypt_to_file(&stored).map_err(|error| {
            SaveCredentialGatewayError::UnableToPerformOperation {
                details: format!("Unable to save the credential file: {error}"),
            }
        })
    }
}

impl LoadCredentialGateway for FileCredentialStore {
    fn load(&self) -> Option<Credential> {
        self.decrypt_from_file().map(|stored| {
            Credential::new(
                Email::new(stored.email.clone()),
                Password::new(stored.password.clone()),
            )
        })
    }
}

impl ClearCredentialGateway for FileCredentialStore {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        self.remove_credential_file().map_err(|error| {
            ClearCredentialGatewayError::UnableToPerformOperation {
                details: format!("Unable to remove the credential file: {error}"),
            }
        })
    }
}

impl FileCredentialStore {
    fn encrypt_to_file(&self, credential: &StoredCredential) -> Result<(), CredentialFileError> {
        let json: Zeroizing<Vec<u8>> = Zeroizing::new(serde_json::to_vec(credential)?);
        let ciphertext: Vec<u8> = self.encrypt(&json)?;

        self.write_private_file(
            &self.credential_path,
            CREDENTIAL_TEMPORARY_FILE,
            &ciphertext,
        )
    }

    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CredentialFileError> {
        let key: EncryptionKey = self.load_or_create_key()?;

        let mut cocoon = cocoon::Cocoon::new(&key);
        cocoon.wrap(plaintext).map_err(encryption_failed)
    }

    fn load_or_create_key(&self) -> Result<EncryptionKey, CredentialFileError> {
        if let Some(key) = self.read_key() {
            return Ok(key);
        }

        let mut key: EncryptionKey = [0u8; KEY_LENGTH_IN_BYTES];
        getrandom::fill(&mut key).map_err(key_generation_failed)?;

        self.write_private_file(&self.key_path, KEY_TEMPORARY_FILE, &key)?;

        Ok(key)
    }

    fn read_key(&self) -> Option<EncryptionKey> {
        std::fs::read(&self.key_path).ok()?.try_into().ok()
    }

    fn write_private_file(
        &self,
        path: &Path,
        temporary_name: &str,
        data: &[u8],
    ) -> Result<(), CredentialFileError> {
        std::fs::create_dir_all(&self.directory)?;

        let temporary_path: PathBuf = self.directory.join(temporary_name);

        std::fs::write(&temporary_path, data)?;
        restrict_permissions(&temporary_path, OWNER_ONLY_FILE_MODE)?;

        std::fs::rename(&temporary_path, path)?;
        restrict_permissions(path, OWNER_ONLY_FILE_MODE)?;

        Ok(())
    }

    fn decrypt_from_file(&self) -> Option<StoredCredential> {
        let ciphertext: Vec<u8> = std::fs::read(&self.credential_path).ok()?;
        let plaintext: Zeroizing<Vec<u8>> = Zeroizing::new(self.decrypt(&ciphertext)?);

        serde_json::from_slice::<StoredCredential>(&plaintext).ok()
    }

    fn decrypt(&self, ciphertext: &[u8]) -> Option<Vec<u8>> {
        let key: EncryptionKey = self.read_key()?;

        let cocoon = cocoon::Cocoon::new(&key);
        cocoon.unwrap(ciphertext).ok()
    }

    fn remove_credential_file(&self) -> std::io::Result<()> {
        match std::fs::remove_file(&self.credential_path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize, Zeroize, ZeroizeOnDrop)]
struct StoredCredential {
    email: String,
    password: String,
}

#[cfg(unix)]
fn restrict_permissions(path: &Path, mode: u32) -> std::io::Result<()> {
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(mode))
}

#[cfg(not(unix))]
const fn restrict_permissions(_path: &Path, _mode: u32) -> std::io::Result<()> {
    Ok(())
}

// The OS random source and AEAD over a few bytes are not expected to fail.
#[coverage(off)]
fn key_generation_failed(error: getrandom::Error) -> CredentialFileError {
    CredentialFileError::Cryptography(format!("Failed to generate encryption key: {error}"))
}

#[coverage(off)]
#[allow(clippy::needless_pass_by_value)] // `map_err` hands the error over by value
fn encryption_failed(error: cocoon::Error) -> CredentialFileError {
    CredentialFileError::Cryptography(format!("Failed to encrypt credential file: {error:?}"))
}

#[derive(Error, Debug)]
enum CredentialFileError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Serialization(#[from] serde_json::Error),
    #[error("{0}")]
    Cryptography(String),
}
