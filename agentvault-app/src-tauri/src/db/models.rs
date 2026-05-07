use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_active: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessLog {
    pub id: i64,
    pub agent_id: String,
    pub agent_name: String,
    pub service: String,
    pub action: String, // "purchase", "login", "update_profile", etc.
    pub success: bool,
    pub timestamp: DateTime<Utc>,
    pub metadata: Option<String>, // JSON metadata
    // Rich action details
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub items: Option<String>,   // JSON array of items
    pub outcome: Option<String>, // Detailed outcome message
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStats {
    pub agent_id: String,
    pub agent_name: String,
    pub total_accesses: i64,
    pub services_accessed: Vec<String>,
    pub last_active: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStats {
    pub service: String,
    pub access_count: i64,
    pub unique_agents: i64,
    pub last_accessed: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsSummary {
    pub total_agents: i64,
    pub total_accesses: i64,
    pub unique_services: i64,
    pub top_services: Vec<ServiceStats>,
    pub active_agents: Vec<AgentStats>,
    pub recent_activity: Vec<AccessLog>,
}
