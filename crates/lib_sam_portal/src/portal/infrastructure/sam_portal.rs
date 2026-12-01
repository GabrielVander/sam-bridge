use std::sync::Arc;

use lib_authentication::login::AuthorizeCredentialGateway;
use lib_student::lessons::{MusicianProfileGateway, StudentLessonsGateway};
use lib_student::roster::StudentGateway;

use crate::authentication::adapters::gateways::AuthorizationGatewaySamImpl;
use crate::lessons::adapters::gateways::{
    MusicianProfileGatewaySamImpl, StudentLessonsGatewaySamImpl,
};
use crate::portal::adapters::sam_client::SamClient;
use crate::portal::infrastructure::sam_client_cache_decorator::{
    CacheTtl, Clock, SamClientCacheDecorator,
};
use crate::portal::infrastructure::sam_client_impl::SamClientImpl;
use crate::portal::infrastructure::sam_operations::{SamEndpoints, SamOperations};
use crate::roster::adapters::gateways::StudentGatewaySamImpl;

/// The SAM gateways of every context, sharing one session and one cache.
pub struct SamPortal {
    client: Arc<dyn SamClient>,
}

impl SamPortal {
    #[must_use]
    pub fn new(site: &SamSite, http_client: reqwest::blocking::Client, cache: CachePolicy) -> Self {
        let operations: SamOperations =
            SamOperations::new(http_client, &site.base_url, &site.endpoints);

        Self {
            client: Arc::new(SamClientCacheDecorator::new(
                Arc::new(SamClientImpl::new(operations)),
                cache.clock,
                cache.ttl,
            )),
        }
    }

    #[must_use]
    pub fn authorization_gateway(&self) -> Arc<dyn AuthorizeCredentialGateway> {
        Arc::new(AuthorizationGatewaySamImpl::new(self.client.clone()))
    }

    #[must_use]
    pub fn student_gateway(&self) -> Arc<dyn StudentGateway> {
        Arc::new(StudentGatewaySamImpl::new(self.client.clone()))
    }

    #[must_use]
    pub fn student_lessons_gateway(&self) -> Arc<dyn StudentLessonsGateway> {
        Arc::new(StudentLessonsGatewaySamImpl::new(self.client.clone()))
    }

    #[must_use]
    pub fn musician_profile_gateway(&self) -> Arc<dyn MusicianProfileGateway> {
        Arc::new(MusicianProfileGatewaySamImpl::new(self.client.clone()))
    }
}

pub struct SamSite {
    pub base_url: String,
    pub endpoints: SamEndpoints,
}

pub struct CachePolicy {
    pub ttl: CacheTtl,
    pub clock: Arc<dyn Clock>,
}
