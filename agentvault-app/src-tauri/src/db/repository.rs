use crate::db::models::*;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, Result};
use std::sync::{Arc, Mutex};

pub struct Repository {
    conn: Arc<Mutex<Connection>>,
}

impl Repository {
    pub fn new(conn: Connection) -> Self {
        Self {
            conn: Arc::new(Mutex::new(conn)),
        }
    }

    /// Register or update an agent
    pub fn upsert_agent(
        &self,
        agent_id: &str,
        agent_name: &str,
        description: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO agents (id, name, description, created_at, last_active)
             VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                last_active = excluded.last_active",
            params![agent_id, agent_name, description, now],
        )?;

        Ok(())
    }

    /// Log an access attempt with rich action details
    pub fn log_action(
        &self,
        agent_id: &str,
        agent_name: &str,
        service: &str,
        action: &str,
        success: bool,
        amount: Option<f64>,
        currency: Option<&str>,
        items: Option<String>,
        outcome: Option<&str>,
        metadata: Option<String>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let timestamp = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO access_logs (agent_id, agent_name, service, action, success, timestamp, amount, currency, items, outcome, metadata)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![agent_id, agent_name, service, action, success as i32, timestamp, amount, currency, items, outcome, metadata],
        )?;

        // Update agent's last_active
        conn.execute(
            "UPDATE agents SET last_active = ?1 WHERE id = ?2",
            params![timestamp, agent_id],
        )?;

        Ok(())
    }

    /// Log a simple access (backward compatibility)
    pub fn log_access(
        &self,
        agent_id: &str,
        agent_name: &str,
        service: &str,
        action: &str,
        success: bool,
        metadata: Option<String>,
    ) -> Result<()> {
        self.log_action(
            agent_id, agent_name, service, action, success, None, None, None, None, metadata,
        )
    }

    fn _log_access_old(
        &self,
        agent_id: &str,
        agent_name: &str,
        service: &str,
        action: &str,
        success: bool,
        metadata: Option<String>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let timestamp = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO access_logs (agent_id, agent_name, service, action, success, timestamp, metadata, amount, currency, items, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, NULL, NULL, NULL)",
            params![agent_id, agent_name, service, action, success as i32, timestamp, metadata],
        )?;

        // Update agent's last_active
        conn.execute(
            "UPDATE agents SET last_active = ?1 WHERE id = ?2",
            params![timestamp, agent_id],
        )?;

        Ok(())
    }

    /// Get all agents with their statistics
    pub fn get_agent_stats(&self) -> Result<Vec<AgentStats>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT
                a.id,
                a.name,
                a.created_at,
                a.last_active,
                COUNT(l.id) as total_accesses,
                GROUP_CONCAT(DISTINCT l.service) as services
             FROM agents a
             LEFT JOIN access_logs l ON a.id = l.agent_id
             GROUP BY a.id
             ORDER BY total_accesses DESC",
        )?;

        let stats = stmt
            .query_map([], |row| {
                let services: String = row.get(5)?;
                let services_accessed: Vec<String> = if services.is_empty() {
                    vec![]
                } else {
                    services.split(',').map(|s| s.to_string()).collect()
                };

                Ok(AgentStats {
                    agent_id: row.get(0)?,
                    agent_name: row.get(1)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(2)?)
                        .unwrap()
                        .with_timezone(&Utc),
                    last_active: row
                        .get::<_, Option<String>>(3)?
                        .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                        .map(|dt| dt.with_timezone(&Utc)),
                    total_accesses: row.get(4)?,
                    services_accessed,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(stats)
    }

    /// Get service statistics
    pub fn get_service_stats(&self) -> Result<Vec<ServiceStats>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT
                service,
                COUNT(*) as access_count,
                COUNT(DISTINCT agent_id) as unique_agents,
                MAX(timestamp) as last_accessed
             FROM access_logs
             WHERE success = 1
             GROUP BY service
             ORDER BY access_count DESC
             LIMIT 10",
        )?;

        let stats = stmt
            .query_map([], |row| {
                Ok(ServiceStats {
                    service: row.get(0)?,
                    access_count: row.get(1)?,
                    unique_agents: row.get(2)?,
                    last_accessed: row
                        .get::<_, Option<String>>(3)?
                        .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                        .map(|dt| dt.with_timezone(&Utc)),
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(stats)
    }

    /// Get recent access logs
    pub fn get_recent_activity(&self, limit: i64) -> Result<Vec<AccessLog>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, agent_id, agent_name, service, action, success, timestamp, metadata, amount, currency, items, outcome
             FROM access_logs
             ORDER BY timestamp DESC
             LIMIT ?1"
        )?;

        let logs = stmt
            .query_map(params![limit], |row| {
                Ok(AccessLog {
                    id: row.get(0)?,
                    agent_id: row.get(1)?,
                    agent_name: row.get(2)?,
                    service: row.get(3)?,
                    action: row.get(4)?,
                    success: row.get::<_, i32>(5)? == 1,
                    timestamp: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                        .unwrap()
                        .with_timezone(&Utc),
                    metadata: row.get(7)?,
                    amount: row.get(8)?,
                    currency: row.get(9)?,
                    items: row.get(10)?,
                    outcome: row.get(11)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(logs)
    }

    /// Get complete analytics summary
    pub fn get_analytics_summary(&self) -> Result<AnalyticsSummary> {
        let conn = self.conn.lock().unwrap();

        // ⚡ Bolt Optimization: Consolidate independent COUNT queries.
        // What: Packed three single-value queries into one tuple via subqueries.
        // Why: Reduces SQLite round-trips from 3 to 1 and minimizes Mutex<Connection> lock duration.
        // Impact: Eliminates ~66% of network/database overhead for this block.
        let (total_agents, total_accesses, unique_services): (i64, i64, i64) = conn.query_row(
            "SELECT
                (SELECT COUNT(*) FROM agents),
                (SELECT COUNT(*) FROM access_logs),
                (SELECT COUNT(DISTINCT service) FROM access_logs)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

        drop(conn);

        let top_services = self.get_service_stats()?;
        let active_agents = self.get_agent_stats()?;
        let recent_activity = self.get_recent_activity(20)?;

        Ok(AnalyticsSummary {
            total_agents,
            total_accesses,
            unique_services,
            top_services,
            active_agents,
            recent_activity,
        })
    }
}
