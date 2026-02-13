use rusqlite::{Connection, Result};
use std::path::PathBuf;

pub const SCHEMA_VERSION: i32 = 1;

pub fn init_database(db_path: Option<PathBuf>) -> Result<Connection> {
    let path = db_path.unwrap_or_else(|| {
        let mut path = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."));
        path.push("agentvault");
        std::fs::create_dir_all(&path).ok();
        path.push("agentvault.db");
        path
    });

    let conn = Connection::open(path)?;
    create_tables(&conn)?;
    Ok(conn)
}

pub(crate) fn create_tables(conn: &Connection) -> Result<()> {
    // Agents table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS agents (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL,
            last_active TEXT
        )",
        [],
    )?;

    // Access logs table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS access_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            agent_id TEXT NOT NULL,
            agent_name TEXT NOT NULL,
            service TEXT NOT NULL,
            action TEXT NOT NULL,
            success INTEGER NOT NULL,
            timestamp TEXT NOT NULL,
            metadata TEXT,
            amount REAL,
            currency TEXT,
            items TEXT,
            outcome TEXT,
            FOREIGN KEY (agent_id) REFERENCES agents(id)
        )",
        [],
    )?;

    // Create indexes for faster queries
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_access_logs_agent_id
         ON access_logs(agent_id)",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_access_logs_timestamp
         ON access_logs(timestamp DESC)",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_access_logs_service
         ON access_logs(service)",
        [],
    )?;

    // Schema version table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY
        )",
        [],
    )?;

    // Insert or update schema version
    conn.execute(
        "INSERT OR REPLACE INTO schema_version (version) VALUES (?1)",
        [SCHEMA_VERSION],
    )?;

    Ok(())
}
