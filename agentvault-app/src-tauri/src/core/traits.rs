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

    /// Get credential context for multiple services efficiently (batched)
    /// Default implementation is sequential, but providers should override for parallelism
    async fn list_services_with_context(&self, limit: Option<usize>) -> Result<Vec<CredentialContext>> {
        let all_services = self.list_services().await?;
        let services = if let Some(l) = limit {
            all_services.into_iter().take(l).collect()
        } else {
            all_services
        };

        let mut contexts = Vec::new();
        for service in services {
            // Best effort - ignore errors for individual services to keep the list populated
            if let Ok(ctx) = self.get_context(&service).await {
                contexts.push(ctx);
            }
        }
        Ok(contexts)
    }

    /// Fetch actual credentials (internal use only, never exposed to agents)
    async fn get_credentials(&self, service: &str) -> Result<Credentials>;
}

/// Repository pattern - storage is pluggable (SQLite, Postgres, etc.)
#[async_trait]
pub trait AgentRepository: Send + Sync {
    async fn get_agent(&self, agent_id: &str) -> Result<Option<crate::core::models::Agent>>;
    async fn save_agent(&self, agent: &crate::core::models::Agent) -> Result<()>;
    async fn list_agents(&self) -> Result<Vec<crate::core::models::Agent>>;
    async fn delete_agent(&self, agent_id: &str) -> Result<()>;
}

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn create_session(&self, session: &crate::core::models::Session) -> Result<()>;
    async fn get_session(&self, session_id: &str) -> Result<Option<crate::core::models::Session>>;
    async fn delete_session(&self, session_id: &str) -> Result<()>;
    async fn cleanup_expired(&self) -> Result<usize>;
}

#[async_trait]
pub trait UsageRepository: Send + Sync {
    async fn record_access(&self, agent_id: &str, service: &str, amount: Option<f64>) -> Result<()>;
    async fn get_usage(&self, agent_id: &str, service: &str, period: &str) -> Result<crate::core::models::UsageStats>;
}
