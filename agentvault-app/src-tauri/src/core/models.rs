use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Universal credential context - what agents receive (never raw passwords)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialContext {
    pub domain: String,
    pub username: Option<String>,
    pub has_credentials: bool,
    pub can_autofill: bool,
    pub source: String, // "1password", "bitwarden", etc.
}

/// Internal credentials (NEVER exposed to agents)
#[derive(Debug, Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
    pub metadata: HashMap<String, String>,
}

/// Agent definition - completely dynamic, no hard-coding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub authorized_at: i64,
    pub permissions: AgentPermissions,
}

/// Dynamic permissions - agents request what they need
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPermissions {
    pub services: HashMap<String, ServicePermission>,
    pub global_limits: Option<GlobalLimits>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicePermission {
    pub access_types: Vec<String>, // ["login", "payment", "read"]
    pub spending_limits: Option<SpendingLimits>,
    pub requires_confirmation: Option<ConfirmationRules>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpendingLimits {
    pub per_transaction: Option<f64>,
    pub daily: Option<f64>,
    pub monthly: Option<f64>,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmationRules {
    pub above_amount: Option<f64>,
    pub unusual_activity: bool,
    pub always: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalLimits {
    pub total_monthly: Option<f64>,
    pub max_services: Option<usize>,
}

/// Policy check result - tells agents what they can do
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyResult {
    pub allowed: bool,
    pub requires_confirmation: bool,
    pub warnings: Vec<String>,
    pub block_reasons: Vec<String>,
    pub current_usage: Option<UsageStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageStats {
    pub today: f64,
    pub this_month: f64,
    pub count_today: i32,
}

/// Session - time-limited access token (not credentials!)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub agent_id: String,
    pub service: String,
    pub created_at: i64,
    pub expires_at: i64,
}

/// API request/response types
#[derive(Debug, Deserialize)]
pub struct CheckAuthRequest {
    pub agent_id: String,
    pub service: String,
}

#[derive(Debug, Deserialize)]
pub struct PolicyCheckRequest {
    pub agent_id: String,
    pub service: String,
    pub action: String,
    pub amount: Option<f64>,
    pub metadata: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
pub struct SessionRequest {
    pub agent_id: String,
    pub service: String,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub session_id: String,
    pub expires_at: i64,
    pub context: CredentialContext,
}

#[derive(Debug, Deserialize)]
pub struct AutofillRequest {
    pub session_id: String,
    pub url: String,
    pub selectors: Option<HashMap<String, String>>,
}

#[derive(Debug, Serialize)]
pub struct AutofillResponse {
    pub success: bool,
    pub fields_filled: Vec<String>,
}
