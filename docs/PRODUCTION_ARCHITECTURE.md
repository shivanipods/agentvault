# AgentVault: Production Architecture

## Design Philosophy

1. **Local-First**: Credentials NEVER leave user's device
2. **Zero-Setup**: One command installation
3. **Always Running**: Background service, no maintenance
4. **Drop-in Integration**: Works with existing OpenClaw/Fo setups
5. **Production-Grade**: Security, logging, monitoring, updates

---

## Architecture Overview

### Where Does It Live? **Local Desktop Application**

```
┌──────────────────────────────────────────────────────────┐
│  USER'S COMPUTER (Local)                                 │
│                                                          │
│  ┌────────────────────────────────────────────────────┐ │
│  │  AgentVault Desktop App (Tauri/Electron)           │ │
│  │  - System tray icon                                │ │
│  │  - Local web UI (http://localhost:3456)            │ │
│  │  - Background service (always running)             │ │
│  │  - Auto-start on boot                              │ │
│  └────────────────────────────────────────────────────┘ │
│                          ↕                               │
│  ┌────────────────────────────────────────────────────┐ │
│  │  Local API Server (Rust/Go)                        │ │
│  │  - Port 3456 (localhost only)                      │ │
│  │  - REST + WebSocket                                │ │
│  │  - Policy engine                                   │ │
│  │  - Session management                              │ │
│  └────────────────────────────────────────────────────┘ │
│                          ↕                               │
│  ┌────────────────────────────────────────────────────┐ │
│  │  Credential Adapters                               │ │
│  │  - 1Password CLI                                   │ │
│  │  - Bitwarden CLI                                   │ │
│  │  - Browser Credentials API                         │ │
│  └────────────────────────────────────────────────────┘ │
│                          ↕                               │
│  ┌────────────────────────────────────────────────────┐ │
│  │  Local Storage (SQLite)                            │ │
│  │  - User config (encrypted)                         │ │
│  │  - Agent permissions                               │ │
│  │  - Usage logs                                      │ │
│  │  - Audit trail                                     │ │
│  └────────────────────────────────────────────────────┘ │
│                                                          │
│  ┌────────────────────────────────────────────────────┐ │
│  │  Agents (Connect to AgentVault)                    │ │
│  │  - OpenClaw (ws://127.0.0.1:18789)                 │ │
│  │  - Fo (your app)                                   │ │
│  │  - Other agents                                    │ │
│  └────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────┘
                          ↕
        (OPTIONAL: Config sync only, no credentials)
┌──────────────────────────────────────────────────────────┐
│  CLOUD SERVICES (Optional)                               │
│  - Settings backup (encrypted)                           │
│  - Monthly report delivery                               │
│  - Update notifications                                  │
│  - Anonymous usage analytics                             │
└──────────────────────────────────────────────────────────┘
```

---

## Installation: One Command

### macOS/Linux

```bash
# Install AgentVault
curl -fsSL https://install.agentvault.dev | sh

# OR with Homebrew
brew install agentvault

# Starts automatically:
# ✓ System tray icon appears
# ✓ Background service running
# ✓ UI at http://localhost:3456
# ✓ API at http://localhost:3456/api
```

### Windows

```powershell
# PowerShell (as Admin)
irm https://install.agentvault.dev/windows | iex

# OR with winget
winget install AgentVault

# Starts automatically:
# ✓ System tray icon appears
# ✓ Background service running
# ✓ UI at http://localhost:3456
```

### What Happens During Install

```bash
#!/bin/bash
# install.sh

set -e

echo "🚀 Installing AgentVault..."

# 1. Detect OS and architecture
OS=$(uname -s)
ARCH=$(uname -m)

# 2. Download appropriate binary
URL="https://releases.agentvault.dev/latest/${OS}-${ARCH}/agentvault"
curl -fsSL $URL -o /usr/local/bin/agentvault
chmod +x /usr/local/bin/agentvault

# 3. Install system service (auto-start on boot)
agentvault install-service

# 4. Start the service
agentvault start

# 5. Open setup wizard
sleep 2
open http://localhost:3456/setup

echo "✅ AgentVault installed!"
echo ""
echo "Next steps:"
echo "  1. Complete setup at http://localhost:3456"
echo "  2. Connect your password manager"
echo "  3. Authorize your first agent"
echo ""
echo "Docs: https://docs.agentvault.dev"
```

---

## OpenClaw Integration: Drop-in Patch

### Super Simple Installation

```bash
# From OpenClaw directory
cd ~/openclaw

# Install AgentVault plugin (one command!)
./openclaw plugin install agentvault

# OR manually:
curl -fsSL https://raw.githubusercontent.com/agentvault/openclaw-plugin/main/install.sh | sh

# That's it! OpenClaw now has credential access.
```

### What the Plugin Does

```bash
#!/bin/bash
# openclaw-plugin/install.sh

# 1. Download AgentVault plugin for OpenClaw
curl -o tools/agentvault_tool.py \
  https://raw.githubusercontent.com/agentvault/openclaw-plugin/main/agentvault_tool.py

# 2. Add to OpenClaw config
cat >> config.yaml <<EOF

# AgentVault Integration (auto-added)
tools:
  - name: agentvault
    type: credential_provider
    enabled: true
    config:
      url: http://localhost:3456
      agent_id: openclaw-${HOSTNAME}
      auto_register: true
EOF

# 3. Generate agent keys
python3 -c "
from cryptography.hazmat.primitives.asymmetric import rsa
from cryptography.hazmat.primitives import serialization

key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
private = key.private_bytes(
    encoding=serialization.Encoding.PEM,
    format=serialization.PrivateFormat.PKCS8,
    encryption_algorithm=serialization.NoEncryption()
)
public = key.public_key().public_bytes(
    encoding=serialization.Encoding.PEM,
    format=serialization.PublicFormat.SubjectPublicKeyInfo
)

with open('.openclaw/agentvault_private.pem', 'wb') as f:
    f.write(private)
with open('.openclaw/agentvault_public.pem', 'wb') as f:
    f.write(public)

print('Keys generated: .openclaw/agentvault_*.pem')
"

# 4. Done!
echo "✅ AgentVault plugin installed!"
echo ""
echo "Next: Authorize OpenClaw in AgentVault"
echo "  1. Open http://localhost:3456"
echo "  2. Click 'Authorize Agent'"
echo "  3. Select 'OpenClaw'"
echo ""
echo "Then test with:"
echo "  python3 test_agentvault.py"
```

---

## Tech Stack (Production-Ready)

### Core Application (Local Desktop App)

**Option 1: Tauri (Recommended)**
- **Frontend**: React/Svelte (Web UI)
- **Backend**: Rust (Fast, secure, native)
- **Size**: ~5MB binary
- **Platforms**: macOS, Linux, Windows
- **Auto-updates**: Built-in
- **System tray**: Built-in

```rust
// src-tauri/src/main.rs
use tauri::SystemTray;
use actix_web::{web, App, HttpServer};

#[tauri::command]
async fn get_credentials(domain: String) -> Result<CredentialContext, String> {
    // Credential logic here
}

fn main() {
    // Start local API server (port 3456)
    tokio::spawn(async {
        HttpServer::new(|| {
            App::new()
                .route("/api/check-credentials", web::get().to(check_credentials))
                .route("/api/request-access", web::post().to(request_access))
                .route("/api/autofill", web::post().to(autofill))
        })
        .bind("127.0.0.1:3456")
        .unwrap()
        .run()
        .await
    });

    // Start Tauri app (system tray + UI)
    tauri::Builder::default()
        .system_tray(SystemTray::new())
        .invoke_handler(tauri::generate_handler![get_credentials])
        .run(tauri::generate_context!())
        .expect("error running app");
}
```

**Option 2: Electron (Alternative)**
- More mature ecosystem
- Larger binary (~150MB)
- Easier for web developers

### Local API Server

**Language: Rust or Go**
- Fast, secure, low memory usage
- Single binary deployment
- Cross-platform

```
API Endpoints (localhost:3456 only):

Health:
  GET /api/health
  → { status: "ok", version: "1.0.0" }

Credential Check:
  GET /api/check-credentials?domain=amazon.com
  → { available: true, source: "1password" }

Request Access (shows UI modal):
  POST /api/request-access
  Body: { agentId, domain, reason, scope }
  → { approved: true, sessionId: "...", expiresAt: "..." }

Autofill:
  POST /api/autofill
  Body: { sessionId, url, selectors }
  → { success: true, fieldsFilled: ["username", "password"] }

Check Policy:
  POST /api/check-policy
  Body: { agentId, service, action, amount }
  → { allowed: true, requiresConfirmation: false }

Record Transaction:
  POST /api/transaction
  Body: { sessionId, amount, items }
  → { success: true, tracked: true }

Get Activity:
  GET /api/activity?period=month
  → { transactions: [...], spending: {...} }
```

### Data Storage

**SQLite (Local)**
```sql
-- All data encrypted at rest

-- User configuration
CREATE TABLE config (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL,  -- JSON, encrypted
  updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Connected services
CREATE TABLE services (
  id TEXT PRIMARY KEY,
  domain TEXT NOT NULL,
  credential_source TEXT NOT NULL,  -- "1password", "bitwarden", etc.
  credential_path TEXT,
  status TEXT DEFAULT 'active',
  last_verified TIMESTAMP,
  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Authorized agents
CREATE TABLE agents (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  public_key TEXT NOT NULL,
  trust_level TEXT DEFAULT 'unverified',
  permissions TEXT NOT NULL,  -- JSON, encrypted
  authorized_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  expires_at TIMESTAMP,
  status TEXT DEFAULT 'active'
);

-- Active sessions
CREATE TABLE sessions (
  id TEXT PRIMARY KEY,
  agent_id TEXT NOT NULL,
  service_id TEXT NOT NULL,
  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  expires_at TIMESTAMP NOT NULL,
  status TEXT DEFAULT 'active',
  FOREIGN KEY (agent_id) REFERENCES agents(id),
  FOREIGN KEY (service_id) REFERENCES services(id)
);

-- Transaction log
CREATE TABLE transactions (
  id TEXT PRIMARY KEY,
  session_id TEXT NOT NULL,
  agent_id TEXT NOT NULL,
  service_id TEXT NOT NULL,
  amount REAL,
  currency TEXT DEFAULT 'USD',
  items TEXT,  -- JSON
  timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (session_id) REFERENCES sessions(id)
);

-- Audit log
CREATE TABLE audit_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  agent_id TEXT,
  action TEXT NOT NULL,
  details TEXT,  -- JSON
  ip_address TEXT,
  user_agent TEXT,
  timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Usage tracking (for reports)
CREATE TABLE usage (
  agent_id TEXT NOT NULL,
  service_id TEXT NOT NULL,
  period TEXT NOT NULL,  -- "2026-02"
  access_count INTEGER DEFAULT 0,
  total_spent REAL DEFAULT 0,
  last_access TIMESTAMP,
  PRIMARY KEY (agent_id, service_id, period)
);
```

### Security

**Encryption at Rest**
```rust
use aes_gcm::{Aes256Gcm, Key, Nonce};
use argon2::Argon2;

// User's master key derived from OS keychain
fn get_master_key() -> Vec<u8> {
    // macOS: Keychain
    // Windows: DPAPI
    // Linux: libsecret
    keyring::Entry::new("agentvault", "master_key")
        .get_password()
        .unwrap()
        .as_bytes()
        .to_vec()
}

// Encrypt sensitive data before storing
fn encrypt_data(data: &[u8]) -> Vec<u8> {
    let key = Key::from_slice(&get_master_key());
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(b"unique nonce");
    cipher.encrypt(nonce, data).unwrap()
}
```

**Agent Signature Verification**
```rust
use ed25519_dalek::{PublicKey, Signature, Verifier};

fn verify_agent_request(
    agent_id: &str,
    request: &serde_json::Value,
    signature: &str
) -> Result<bool, Error> {
    // Get agent's public key from DB
    let agent = db.get_agent(agent_id)?;
    let public_key = PublicKey::from_bytes(&agent.public_key)?;

    // Verify signature
    let message = serde_json::to_vec(request)?;
    let sig = Signature::from_bytes(&hex::decode(signature)?)?;

    match public_key.verify(&message, &sig) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false)
    }
}
```

**Network Security**
- API only binds to `127.0.0.1` (localhost)
- No external network access required
- Optional cloud sync uses E2E encryption

**Credential Security**
- Credentials NEVER stored in AgentVault
- Only fetched on-demand from password manager
- Held in memory briefly, never written to disk
- Zeroize memory after use

```rust
use zeroize::Zeroize;

struct Credentials {
    username: String,
    password: String,
}

impl Drop for Credentials {
    fn drop(&mut self) {
        self.username.zeroize();
        self.password.zeroize();
    }
}
```

---

## System Tray Interface

### macOS Menu Bar

```
┌─────────────────────────┐
│ 🔐 AgentVault           │
├─────────────────────────┤
│ Status: Active          │
│ Agents: 2 authorized    │
│ This month: $235 / $600 │
├─────────────────────────┤
│ Open Dashboard...       │
│ Activity Log...         │
│ Settings...             │
├─────────────────────────┤
│ Pause AgentVault        │
│ Check for Updates       │
│ Quit AgentVault         │
└─────────────────────────┘
```

### Notifications

```rust
use notify_rust::Notification;

// When agent accesses credentials
Notification::new()
    .summary("AgentVault")
    .body("Fo accessed Instacart credentials")
    .icon("agentvault")
    .show()
    .unwrap();

// When spending threshold reached
Notification::new()
    .summary("AgentVault")
    .body("You've used 80% of your Instacart budget")
    .urgency(notify_rust::Urgency::Normal)
    .show()
    .unwrap();
```

---

## Configuration Files

### User Config (~/.agentvault/)

```
~/.agentvault/
├── config.db              # SQLite database (encrypted)
├── logs/
│   ├── app.log           # Application logs
│   ├── audit.log         # Security audit log
│   └── transactions.log  # Transaction log
├── cache/
│   └── session_*.json    # Active sessions (encrypted)
└── keys/
    ├── master.key        # Master encryption key (OS keychain)
    └── agents/
        ├── openclaw.pub  # Agent public keys
        └── fo.pub
```

### Agent Config (in agent's directory)

```yaml
# ~/openclaw/config.yaml (added by plugin)

tools:
  - name: agentvault
    type: credential_provider
    enabled: true
    config:
      # AgentVault API endpoint
      url: http://localhost:3456

      # Agent identity
      agent_id: openclaw-macbook-pro
      agent_name: "OpenClaw Shopping Assistant"

      # Agent keys
      private_key_path: .openclaw/agentvault_private.pem
      public_key_path: .openclaw/agentvault_public.pem

      # Auto-register on first run
      auto_register: true

      # Timeout for user approvals (during setup only)
      approval_timeout: 300  # 5 minutes

      # Retry policy
      retry_attempts: 3
      retry_delay: 1000  # ms
```

---

## Logging & Monitoring

### Structured Logging

```rust
use tracing::{info, warn, error};
use tracing_subscriber;

// Initialize logger
tracing_subscriber::fmt()
    .with_max_level(tracing::Level::INFO)
    .with_file(true)
    .with_line_number(true)
    .init();

// Log events
info!(
    agent_id = "openclaw-v1",
    service = "instacart",
    action = "credential_access",
    "Agent accessed credentials"
);

warn!(
    agent_id = "openclaw-v1",
    spending = 450.00,
    limit = 500.00,
    "Approaching spending limit"
);

error!(
    agent_id = "unknown",
    reason = "invalid_signature",
    "Agent authentication failed"
);
```

### Health Checks

```rust
// Health endpoint for monitoring
async fn health_check() -> impl Responder {
    let status = HealthStatus {
        version: env!("CARGO_PKG_VERSION"),
        uptime: get_uptime_seconds(),
        active_sessions: db.count_active_sessions().await,
        agents_authorized: db.count_agents().await,
        status: "ok"
    };

    HttpResponse::Ok().json(status)
}

// Self-diagnostics
async fn run_diagnostics() -> DiagnosticReport {
    DiagnosticReport {
        api_server: check_api_server().await,
        database: check_database().await,
        password_managers: check_password_managers().await,
        disk_space: check_disk_space().await,
        permissions: check_permissions().await
    }
}
```

---

## Updates & Maintenance

### Auto-Updates (Tauri Built-in)

```rust
use tauri::updater;

// Check for updates on startup
tauri::Builder::default()
    .setup(|app| {
        let handle = app.handle();
        tauri::async_runtime::spawn(async move {
            match handle.updater().check().await {
                Ok(update) => {
                    if update.is_update_available() {
                        // Download and install
                        update.download_and_install().await.unwrap();
                    }
                }
                Err(e) => println!("Update check failed: {}", e),
            }
        });
        Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error running app");
```

### Version Compatibility

```rust
// Ensure agent plugin version matches
const MIN_PLUGIN_VERSION: &str = "1.0.0";

fn check_plugin_compatibility(agent_version: &str) -> Result<(), String> {
    if Version::parse(agent_version)? < Version::parse(MIN_PLUGIN_VERSION)? {
        return Err(format!(
            "Agent plugin version {} is too old. Please update to {}+",
            agent_version, MIN_PLUGIN_VERSION
        ));
    }
    Ok(())
}
```

---

## Error Handling

### User-Friendly Errors

```rust
#[derive(Debug, Serialize)]
pub enum AgentVaultError {
    CredentialNotFound {
        service: String,
        suggestion: String,
    },
    AgentNotAuthorized {
        agent_id: String,
        suggestion: String,
    },
    PolicyViolation {
        reason: String,
        current_usage: f64,
        limit: f64,
        suggestion: String,
    },
    PasswordManagerUnavailable {
        provider: String,
        reason: String,
        suggestion: String,
    },
}

impl fmt::Display for AgentVaultError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::CredentialNotFound { service, suggestion } => {
                write!(
                    f,
                    "No credentials found for {}.\n\n💡 {}",
                    service, suggestion
                )
            }
            Self::PolicyViolation { reason, current_usage, limit, suggestion } => {
                write!(
                    f,
                    "Cannot proceed: {}\n\nCurrent: ${:.2} / ${:.2}\n\n💡 {}",
                    reason, current_usage, limit, suggestion
                )
            }
            // ... other errors
        }
    }
}
```

---

## Testing

### Integration Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_end_to_end_flow() {
        // 1. Setup test environment
        let vault = AgentVault::new_test().await;

        // 2. Register agent
        vault.authorize_agent(AgentConfig {
            id: "test-agent",
            name: "Test Agent",
            permissions: vec![
                ServicePermission {
                    service: "test.com",
                    limits: SpendingLimits {
                        per_transaction: 100.0,
                        monthly: 500.0,
                    }
                }
            ]
        }).await.unwrap();

        // 3. Check authorization
        let auth = vault.check_authorization("test-agent", "test.com").await;
        assert!(auth.authorized);

        // 4. Check policy
        let policy = vault.check_policy(PolicyCheck {
            agent_id: "test-agent",
            service: "test.com",
            amount: 50.0,
        }).await.unwrap();
        assert!(policy.allowed);
        assert!(!policy.requires_confirmation);

        // 5. Get session
        let session = vault.get_session(SessionRequest {
            agent_id: "test-agent",
            service: "test.com",
            reason: "Test order",
        }).await.unwrap();
        assert!(session.session_id.len() > 0);

        // 6. Record transaction
        vault.record_transaction(Transaction {
            session_id: session.session_id,
            amount: 50.0,
            items: vec!["Test item".to_string()],
        }).await.unwrap();

        // 7. Verify spending tracked
        let usage = vault.get_usage("test-agent", "test.com").await;
        assert_eq!(usage.total_spent, 50.0);
    }
}
```

---

## Performance

### Benchmarks (Target)

- API response time: < 10ms (95th percentile)
- Credential fetch: < 500ms (depends on password manager)
- Autofill: < 100ms
- Memory usage: < 50MB (idle), < 100MB (active)
- Startup time: < 2 seconds
- CPU usage: < 1% (idle), < 5% (active)

### Optimization

```rust
// Connection pooling for database
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

lazy_static! {
    static ref DB_POOL: Pool<SqliteConnectionManager> = {
        let manager = SqliteConnectionManager::file("~/.agentvault/config.db");
        Pool::new(manager).unwrap()
    };
}

// Caching for frequently accessed data
use cached::proc_macro::cached;

#[cached(time = 60)]  // Cache for 60 seconds
async fn get_agent_permissions(agent_id: String) -> Result<Permissions> {
    DB_POOL.get()?.query_row(
        "SELECT permissions FROM agents WHERE id = ?",
        params![agent_id],
        |row| row.get(0)
    )
}
```

---

## Deployment

### Release Process

```bash
# Build for all platforms (GitHub Actions)
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  build:
    strategy:
      matrix:
        os: [macos-latest, ubuntu-latest, windows-latest]

    steps:
      - uses: actions/checkout@v2

      - name: Build
        run: |
          cargo build --release
          cargo tauri build

      - name: Create Release
        uses: softprops/action-gh-release@v1
        with:
          files: |
            target/release/agentvault*
            target/release/bundle/**/*
```

### Distribution

- **GitHub Releases**: Binaries for all platforms
- **Homebrew** (macOS/Linux): `brew install agentvault`
- **Winget** (Windows): `winget install AgentVault`
- **npm** (Node.js): `npm install -g agentvault` (wrapper)

---

## Summary: Production-Ready Checklist

### ✅ Installation
- [x] One-command install
- [x] Auto-start on boot
- [x] System tray icon
- [x] Cross-platform (macOS, Linux, Windows)

### ✅ Security
- [x] Local-first (credentials never leave device)
- [x] Encryption at rest (AES-256)
- [x] Agent signature verification (Ed25519)
- [x] Localhost-only API
- [x] Memory zeroization
- [x] Audit logging

### ✅ Integration
- [x] Drop-in OpenClaw plugin
- [x] Simple API (3 endpoints)
- [x] Auto-registration
- [x] SDK for other agents

### ✅ UX
- [x] One-time setup
- [x] Web UI (localhost:3456)
- [x] System notifications
- [x] Monthly reports
- [x] Activity dashboard

### ✅ Engineering
- [x] Rust/Tauri (fast, secure)
- [x] SQLite (local storage)
- [x] Structured logging
- [x] Auto-updates
- [x] Error handling
- [x] Integration tests

### ✅ Operations
- [x] Health checks
- [x] Diagnostics
- [x] Performance monitoring
- [x] Crash reporting
- [x] Usage analytics (opt-in)

Ready to build! 🚀
