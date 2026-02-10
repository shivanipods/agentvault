use async_trait::async_trait;
use tokio::process::Command;
use std::collections::HashMap;
use crate::core::{CredentialProvider, Credentials, CredentialContext};
use crate::utils::{Result, AgentVaultError};

pub struct OnePasswordAdapter;

impl OnePasswordAdapter {
    pub fn new() -> Self {
        Self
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

    async fn get_item_details(&self, item_id: &str, vault_id: &str, title: &str) -> Result<CredentialContext> {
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
            domain: title.to_string(),
            username,
            has_credentials: true,
            can_autofill: true,
            source: self.id().to_string(),
        })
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
        let output = self.execute_op(&["item", "list", "--format=json"]).await?;
        let items: Vec<serde_json::Value> = serde_json::from_str(&output)?;

        Ok(items
            .iter()
            .filter_map(|item| item["title"].as_str().map(String::from))
            .collect())
    }

    async fn has_credentials(&self, service: &str) -> Result<bool> {
        match self.execute_op(&["item", "get", service, "--format=json"]).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    async fn list_services_with_context(&self, limit: Option<usize>) -> Result<Vec<CredentialContext>> {
        // Optimize: fetch list once
        let output = self.execute_op(&["item", "list", "--format=json"]).await?;
        let mut items: Vec<serde_json::Value> = serde_json::from_str(&output)?;

        // Filter valid items
        items.retain(|item| item["title"].as_str().is_some());

        if let Some(l) = limit {
            items.truncate(l);
        }

        // Fetch context in parallel
        let mut tasks = Vec::new();
        for item in items {
            let title = item["title"].as_str().unwrap().to_string();
            let vault_id = item["vault"]["id"].as_str().unwrap_or("").to_string();
            let item_id = item["id"].as_str().unwrap_or(&title).to_string();

            // Since OnePasswordAdapter is stateless, we can instantiate it in the task
            // to avoid lifetime issues with &self across thread boundaries
            tasks.push(tokio::spawn(async move {
                let adapter = OnePasswordAdapter::new();
                adapter.get_item_details(&item_id, &vault_id, &title).await
            }));
        }

        let mut contexts = Vec::new();
        for task in tasks {
            // Ignore task failures and context fetch failures for individual items
            if let Ok(Ok(ctx)) = task.await {
                contexts.push(ctx);
            }
        }

        Ok(contexts)
    }

    async fn get_context(&self, service: &str) -> Result<CredentialContext> {
        // For service accounts, we need to search across all vaults
        // First try to find the item ID from the list
        let list_output = self.execute_op(&["item", "list", "--format=json"]).await?;
        let items: Vec<serde_json::Value> = serde_json::from_str(&list_output)?;

        let item_data = items
            .iter()
            .find(|item| item["title"].as_str() == Some(service))
            .ok_or_else(|| AgentVaultError::CredentialNotFound {
                service: service.to_string(),
            })?;

        let vault_id = item_data["vault"]["id"].as_str().unwrap_or("");
        let item_id = item_data["id"].as_str().unwrap_or(service);

        self.get_item_details(item_id, vault_id, service).await
    }

    async fn get_credentials(&self, service: &str) -> Result<Credentials> {
        // For service accounts, find the item and vault first
        let list_output = self.execute_op(&["item", "list", "--format=json"]).await?;
        let items: Vec<serde_json::Value> = serde_json::from_str(&list_output)?;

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
