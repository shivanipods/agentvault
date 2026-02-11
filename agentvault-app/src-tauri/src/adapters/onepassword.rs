use async_trait::async_trait;
use tokio::process::Command;
use tokio::sync::RwLock;
use std::collections::HashMap;
use std::time::{Instant, Duration};
use crate::core::{CredentialProvider, Credentials, CredentialContext};
use crate::utils::{Result, AgentVaultError};

struct CacheEntry {
    timestamp: Instant,
    items: Vec<serde_json::Value>,
}

pub struct OnePasswordAdapter {
    cache: RwLock<Option<CacheEntry>>,
}

impl OnePasswordAdapter {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(None),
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
                format!("Item not found in 1Password. Check the service name is correct.")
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
        // 1. Try to read from cache (fast path)
        {
            let cache = self.cache.read().await;
            if let Some(entry) = &*cache {
                if entry.timestamp.elapsed() < Duration::from_secs(300) { // 5 minutes cache
                    return Ok(entry.items.clone());
                }
            }
        }

        // 2. Cache miss or expired - fetch fresh data
        // Use write lock to update cache
        let mut cache = self.cache.write().await;

        // Double-check pattern: check again in case another thread updated it while we were waiting for write lock
        if let Some(entry) = &*cache {
            if entry.timestamp.elapsed() < Duration::from_secs(300) {
                return Ok(entry.items.clone());
            }
        }

        // Fetch from 1Password
        let output = self.execute_op(&["item", "list", "--format=json"]).await?;
        let items: Vec<serde_json::Value> = serde_json::from_str(&output)?;

        // Update cache
        *cache = Some(CacheEntry {
            timestamp: Instant::now(),
            items: items.clone(),
        });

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
        let items = self.get_cached_items().await?;

        Ok(items
            .iter()
            .filter_map(|item| item["title"].as_str().map(String::from))
            .collect())
    }

    async fn has_credentials(&self, service: &str) -> Result<bool> {
        // Use cached list first to avoid CLI call if possible
        // Note: this is an approximation, but much faster.
        // If strict check needed, we could fall back to `op item get`.
        // But for UI "has credentials?" checks, list is sufficient.
        let items = self.get_cached_items().await?;

        Ok(items.iter().any(|item| item["title"].as_str() == Some(service)))
    }

    async fn get_context(&self, service: &str) -> Result<CredentialContext> {
        // Use cached list to find item ID and Vault ID
        let items = self.get_cached_items().await?;

        let item_data = items
            .iter()
            .find(|item| item["title"].as_str() == Some(service))
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        let vault_id = item_data["vault"]["id"].as_str().unwrap_or("");
        let item_id = item_data["id"].as_str().unwrap_or(service);

        // Get item with vault specified
        // We still need to fetch the full item details (username/password)
        // But we saved one "op item list" call!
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
        // Use cached list to find item ID and Vault ID
        let items = self.get_cached_items().await?;

        let item_data = items
            .iter()
            .find(|item| item["title"].as_str() == Some(service))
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
