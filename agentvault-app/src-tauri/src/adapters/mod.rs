pub mod onepassword;

use crate::core::CredentialProvider;
use std::sync::Arc;

/// Manager that discovers and provides access to all available credential providers
/// Completely dynamic - no hard-coding of which providers exist
pub struct AdapterManager {
    providers: Vec<Arc<dyn CredentialProvider>>,
}

impl AdapterManager {
    pub async fn new() -> Self {
        let mut providers: Vec<Arc<dyn CredentialProvider>> = Vec::new();

        // Auto-discover providers that are available
        let onepass = Arc::new(onepassword::OnePasswordAdapter::new());
        if onepass.is_available().await {
            providers.push(onepass);
        }

        // Future providers will auto-register here
        // let bitwarden = Arc::new(bitwarden::BitwardenAdapter::new());
        // if bitwarden.is_available().await {
        //     providers.push(bitwarden);
        // }

        Self { providers }
    }

    pub fn get_provider(&self, id: &str) -> Option<Arc<dyn CredentialProvider>> {
        self.providers.iter()
            .find(|p| p.id() == id)
            .cloned()
    }

    pub fn get_any_provider(&self) -> Option<Arc<dyn CredentialProvider>> {
        self.providers.first().cloned()
    }

    pub fn list_available(&self) -> Vec<String> {
        self.providers.iter().map(|p| p.id().to_string()).collect()
    }
}
