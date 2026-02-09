use async_trait::async_trait;
use crate::core::models::{Credentials, CredentialContext};
use crate::utils::Result;

/// Universal trait for credential providers (1Password, Bitwarden, Browser, etc.)
/// Implementations are completely pluggable - add new providers without changing core logic
#[async_trait]
pub trait CredentialProvider: Send + Sync {
    /// Provider identifier (e.g., "1password", "bitwarden")
    fn id(&self) -> &str;

    /// Human-readable name
    fn name(&self) -> &str;

    /// Check if this provider is available on the system
    async fn is_available(&self) -> bool;

    /// List all services/domains this provider has credentials for
    async fn list_services(&self) -> Result<Vec<String>>;

    /// Check if credentials exist for a service (fast, no fetch)
    async fn has_credentials(&self, service: &str) -> Result<bool>;

    /// Get credential context (what agents see - no password!)
    async fn get_context(&self, service: &str) -> Result<CredentialContext>;

    /// Fetch actual credentials (internal use only, never exposed to agents)
    async fn get_credentials(&self, service: &str) -> Result<Credentials>;
}
