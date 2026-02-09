use thiserror::Error;

/// Core error types for AgentVault
#[derive(Error, Debug)]
pub enum AgentVaultError {
    #[error("Credential not found for service: {service}")]
    CredentialNotFound { service: String },

    #[error("Agent not authorized: {agent_id}")]
    AgentNotAuthorized { agent_id: String },

    #[error("Policy violation: {reason}")]
    PolicyViolation { reason: String },

    #[error("Password manager unavailable: {provider} - {reason}")]
    PasswordManagerUnavailable { provider: String, reason: String },

    #[error("Invalid signature from agent: {agent_id}")]
    InvalidSignature { agent_id: String },

    #[error("Session expired: {session_id}")]
    SessionExpired { session_id: String },

    #[error("Database error: {0}")]
    DatabaseError(#[from] rusqlite::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Encryption error: {0}")]
    EncryptionError(String),

    #[error("Command execution failed: {0}")]
    CommandExecutionError(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

pub type Result<T> = std::result::Result<T, AgentVaultError>;

impl AgentVaultError {
    /// User-friendly error message with suggestions
    pub fn user_message(&self) -> String {
        match self {
            Self::CredentialNotFound { service } => {
                format!(
                    "No credentials found for {}.\n\n💡 Add credentials in Settings → Services",
                    service
                )
            }
            Self::AgentNotAuthorized { agent_id } => {
                format!(
                    "Agent '{}' is not authorized.\n\n💡 Authorize this agent in Settings → Agents",
                    agent_id
                )
            }
            Self::PolicyViolation { reason } => {
                format!(
                    "Cannot proceed: {}\n\n💡 Adjust limits in Settings or contact support",
                    reason
                )
            }
            Self::PasswordManagerUnavailable { provider, reason } => {
                format!(
                    "{} is not available: {}\n\n💡 Install {} CLI or check configuration",
                    provider, reason, provider
                )
            }
            _ => self.to_string(),
        }
    }
}
