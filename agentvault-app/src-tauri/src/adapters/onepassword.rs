use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::process::Command;
use std::time::{Duration, Instant};
use crate::core::{CredentialProvider, Credentials, CredentialContext};
use crate::utils::{Result, AgentVaultError};

// Cache for 60 seconds
const CACHE_TTL: u64 = 60;

type CachedItems = (Vec<serde_json::Value>, Instant);

pub struct OnePasswordAdapter {
    cache: Arc<Mutex<Option<CachedItems>>>,
}

impl Default for OnePasswordAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl OnePasswordAdapter {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(Mutex::new(None)),
        }
    }

    async fn execute_op(&self, args: &[&str]) -> Result<String> {
        let output = Command::new("op")
            .args(args)
            .output()
            .await
            .map_err(|e| {
                // Check if 'op' command is not found
                if e.kind() == std::io::ErrorKind::NotFound {
                    AgentVaultError::PasswordManagerUnavailable {
                        provider: "1Password".to_string(),
                        reason: "1Password CLI ('op') not found. Install from: https://1password.com/downloads/command-line/".to_string(),
                    }
                } else {
                    AgentVaultError::CommandExecutionError(format!("Failed to execute 'op' command: {}", e))
                }
            })?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);

            // Provide helpful error messages based on common issues
            let reason = if err.contains("not currently signed in") || err.contains("You are not authenticated") {
                "Not signed in to 1Password CLI. Run: op signin".to_string()
            } else if err.contains("OP_SERVICE_ACCOUNT_TOKEN") {
                "Service account token not configured. Set OP_SERVICE_ACCOUNT_TOKEN environment variable.".to_string()
            } else if err.contains("item not found") {
                "Item not found in 1Password. Check the service name is correct.".to_string()
            } else {
                format!("1Password error: {}", err.trim())
            };

            return Err(AgentVaultError::PasswordManagerUnavailable {
                provider: "1Password".to_string(),
                reason,
            });
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    async fn get_cached_items(&self) -> Result<Vec<serde_json::Value>> {
        // Check cache first
        {
            let cache = self.cache.lock().await;
            if let Some((items, timestamp)) = &*cache {
                if timestamp.elapsed() < Duration::from_secs(CACHE_TTL) {
                    return Ok(items.clone());
                }
            }
        }

        // Cache miss or expired
        let output = self.execute_op(&["item", "list", "--format=json"]).await?;
        let items: Vec<serde_json::Value> = serde_json::from_str(&output)?;

        // Update cache
        {
            let mut cache = self.cache.lock().await;
            *cache = Some((items.clone(), Instant::now()));
        }

        Ok(items)
    }
}

#[async_trait]
impl CredentialProvider for OnePasswordAdapter {
    fn id(&self) -> &str {
        "1password"
    }

    fn name(&self) -> &str {
        "1Password"
    }

    async fn is_available(&self) -> bool {
        which::which("op").is_ok()
    }

    async fn list_services(&self) -> Result<Vec<String>> {
        // Use cached items instead of calling op directly
        let items = self.get_cached_items().await?;

        Ok(items
            .iter()
            .filter_map(|item| item["title"].as_str().map(String::from))
            .collect())
    }

    async fn has_credentials(&self, service: &str) -> Result<bool> {
        // Check cached list first - much faster than `op item get`
        let items = self.get_cached_items().await?;
        Ok(items
            .iter()
            .any(|item| item["title"].as_str() == Some(service) || item["id"].as_str() == Some(service)))
    }

    async fn get_context(&self, service: &str) -> Result<CredentialContext> {
        // For service accounts, we need to search across all vaults
        // Use cached items to find the ID and Vault ID
        let items = self.get_cached_items().await?;

        let item_data = items
            .iter()
            .find(|item| item["title"].as_str() == Some(service) || item["id"].as_str() == Some(service))
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        let vault_id = item_data["vault"]["id"].as_str().unwrap_or("");
        let item_id = item_data["id"].as_str().unwrap_or(service);

        // Get item with vault specified
        let output = self.execute_op(&["item", "get", item_id, "--vault", vault_id, "--format=json"]).await?;
        let item: serde_json::Value = serde_json::from_str(&output)?;

        let username = item["fields"]
            .as_array()
            .and_then(|fields| {
                fields.iter()
                    .find(|f| f["id"] == "username" || f["label"] == "username")
                    .and_then(|f| f["value"].as_str())
            })
            .map(String::from);

        Ok(CredentialContext {
            domain: service.to_string(),
            username,
            has_credentials: true,
            can_autofill: true,
            source: self.id().to_string(),
        })
    }

    async fn get_credentials(&self, service: &str) -> Result<Credentials> {
        // For service accounts, find the item and vault first
        // Use cached items to find the ID and Vault ID
        let items = self.get_cached_items().await?;

        let item_data = items
            .iter()
            .find(|item| item["title"].as_str() == Some(service) || item["id"].as_str() == Some(service))
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        let vault_id = item_data["vault"]["id"].as_str().unwrap_or("");
        let item_id = item_data["id"].as_str().unwrap_or(service);

        let output = self.execute_op(&["item", "get", item_id, "--vault", vault_id, "--format=json"]).await?;
        let item: serde_json::Value = serde_json::from_str(&output)?;

        let fields = item["fields"].as_array()
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        let username = fields.iter()
            .find(|f| f["id"] == "username" || f["label"] == "username")
            .and_then(|f| f["value"].as_str())
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        let password = fields.iter()
            .find(|f| f["id"] == "password" || f["type"] == "CONCEALED")
            .and_then(|f| f["value"].as_str())
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        Ok(Credentials {
            username: username.to_string(),
            password: password.to_string(),
            metadata: HashMap::new(),
        })
    }
}
