use async_trait::async_trait;
use tokio::process::Command;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::{Instant, Duration};
use crate::core::{CredentialProvider, Credentials, CredentialContext};
use crate::utils::{Result, AgentVaultError};

#[derive(Clone)]
struct CachedItems {
    items: Vec<serde_json::Value>,
    timestamp: Instant,
}

pub struct OnePasswordAdapter {
    cache: Arc<Mutex<Option<CachedItems>>>,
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

    async fn get_all_items(&self) -> Result<Vec<serde_json::Value>> {
        // Check cache first
        {
            let cache = self.cache.lock().await;
            if let Some(cached) = &*cache {
                if cached.timestamp.elapsed() < Duration::from_secs(60) {
                    return Ok(cached.items.clone());
                }
            }
        }

        // Cache miss or expired, fetch from op
        let output = self.execute_op(&["item", "list", "--format=json"]).await?;
        let items: Vec<serde_json::Value> = serde_json::from_str(&output)?;

        // Update cache
        {
            let mut cache = self.cache.lock().await;
            *cache = Some(CachedItems {
                items: items.clone(),
                timestamp: Instant::now(),
            });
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
        let items = self.get_all_items().await?;

        Ok(items
            .iter()
            .filter_map(|item| item["title"].as_str().map(String::from))
            .collect())
    }

    async fn has_credentials(&self, service: &str) -> Result<bool> {
        // Use cached list to check existence first to avoid expensive CLI call
        if let Ok(items) = self.get_all_items().await {
            if items.iter().any(|item| item["title"].as_str() == Some(service)) {
                return Ok(true);
            }
        }

        // Fallback to direct check if cache fails or item not in list (might be new)
        match self.execute_op(&["item", "get", service, "--format=json"]).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    async fn get_context(&self, service: &str) -> Result<CredentialContext> {
        // For service accounts, we need to search across all vaults
        // Use cached list to find item ID
        let items = self.get_all_items().await?;

        let item_data = items
            .iter()
            .find(|item| item["title"].as_str() == Some(service))
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        let vault_id = item_data["vault"]["id"].as_str().unwrap_or("");
        let item_id = item_data["id"].as_str().unwrap_or(service);

        // Get item with vault specified
        // This still requires a call to 'op' to get details (username etc)
        // unless 'op item list' provided them (it usually doesn't)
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
        let items = self.get_all_items().await?;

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
