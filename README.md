<div align="center">
  <img src="logo.svg" alt="AgentVault" width="600"/>

  <p align="center">
    <a href="#quick-start"><strong>Quick Start</strong></a> ·
    <a href="#api"><strong>API</strong></a> ·
    <a href="docs/openclaw.md"><strong>OpenClaw</strong></a> ·
    <a href="#documentation"><strong>Docs</strong></a>
  </p>

  <p align="center">
    <img src="https://img.shields.io/badge/rust-🦀-orange?style=flat-square" alt="Rust"/>
    <img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="License"/>
    <img src="https://img.shields.io/badge/status-alpha-yellow?style=flat-square" alt="Status"/>
    <img src="https://img.shields.io/badge/localhost-only-green?style=flat-square" alt="Localhost"/>
  </p>
</div>

---

**Secure credentials and accountability tracking for AI agents**

AgentVault lets AI agents like OpenClaw securely access credentials from your password manager (1Password, Bitwarden) while providing complete transparency and audit trails. Passwords are never exposed—only usernames—and every action is logged for accountability.

<div align="center">
  <img src="screenshots/demo.gif" alt="AgentVault Demo" width="800"/>
</div>

## Quick Start

```bash
# Clone and run
git clone https://github.com/yourusername/agentvault
cd agentvault/agentvault-app
npm install
npm run tauri dev
```

## How It Works

1. **Connect your password manager** (1Password CLI)
2. **Agents request credentials** via REST API
3. **AgentVault returns username only** (passwords stay hidden)
4. **Track all agent actions** in the analytics dashboard

```javascript
// Agent gets credential context (password hidden)
const creds = await fetch('http://localhost:3456/api/context/Instacart', {
  headers: {
    'X-Agent-Id': 'my-agent',
    'X-Agent-Name': 'My Agent'
  }
});
// Returns: { username: "user@example.com", has_credentials: true, source: "1password" }
```

## API

```bash
# Get credentials (username only, password hidden)
GET /api/context/{service}

# Report action for tracking
POST /api/actions/report
{
  "service": "Instacart",
  "action": "purchase",
  "amount": 89.12,
  "items": ["Milk", "Bread"]
}

# View analytics
GET /api/analytics/summary
```

## Setup 1Password

```bash
# Install 1Password CLI
brew install 1password-cli

# Set service account token
export OP_SERVICE_ACCOUNT_TOKEN="your-token"

# Add to .env
echo "OP_SERVICE_ACCOUNT_TOKEN=your-token" > agentvault-app/.env
```

## Integrations

- **OpenClaw**: See `docs/openclaw.md`
- **Fo Agent**: See `docs/fo-agent.md`
- **Custom agents**: Simple REST API, works with any HTTP client

## Architecture

```
Your Computer (localhost only)
├── AgentVault Desktop App (port 1420)
├── AgentVault API (port 3456)
├── 1Password CLI
└── AI Agents → call localhost:3456
```

Everything runs locally. No cloud. No network calls.

## Security

- ✅ Passwords **never** exposed to agents
- ✅ All actions logged with agent ID
- ✅ Localhost-only (no public API)
- ✅ Encrypted SQLite database

## Development

```bash
# Frontend (React + TypeScript)
cd agentvault-app
npm run dev

# Backend (Rust + Tauri)
npm run tauri dev

# Database location
~/Library/Application Support/agentvault/agentvault.db

# Generate mock data for screenshots/demos
cd examples/mock-data
node generate-mock-data.js
```

## Project Structure

```
agentvault/
├── agentvault-app/          # Main Tauri app
│   ├── src/                 # React frontend
│   └── src-tauri/           # Rust backend
│       ├── src/adapters/    # Password manager adapters
│       ├── src/api/         # REST API server
│       ├── src/db/          # SQLite database
│       └── src/core/        # Core types and traits
├── openclaw-integration/    # OpenClaw skill
├── examples/                # Integration examples
└── docs/                    # Detailed documentation
```

## Documentation

- [OpenClaw Integration](docs/openclaw.md)
- [Fo Agent Integration](docs/fo-agent.md)
- [Full API Spec](docs/AGENTVAULT_SPEC.md)
- [Architecture](docs/PRODUCTION_ARCHITECTURE.md)

## Roadmap

- [x] 1Password adapter
- [x] Analytics dashboard
- [x] REST API
- [x] OpenClaw integration
- [ ] Bitwarden adapter
- [ ] Browser extension
- [ ] Policy engine

## License

MIT - See [LICENSE](LICENSE)

## Contributing

PRs welcome! This is an early-stage project.

---

**Status:** Alpha - Works with OpenClaw, ready for testing

**Made with** 🦀 Rust + ⚛️ React + 🖥️ Tauri
