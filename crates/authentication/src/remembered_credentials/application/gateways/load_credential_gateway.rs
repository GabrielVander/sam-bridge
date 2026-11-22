use crate::credential::Credential;

pub trait LoadCredentialGateway: Send + Sync {
    fn load(&self) -> Option<Credential>;
}
