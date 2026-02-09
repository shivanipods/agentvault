# AgentVault × OpenClaw Integration

✅ **Tested and Working!**

## What This Does

Integrates AgentVault with OpenClaw agents to provide:
- 🔐 Secure credential access (zero-knowledge)
- 📊 Automatic action tracking
- 💰 Spending analytics
- 📈 Agent behavior monitoring

## Architecture

```
OpenClaw Agent → AgentVault API → 1Password
                       ↓
                  Analytics DB
```

## Quick Start

### 1. Install the Skill

```bash
# Copy to OpenClaw skills directory
cp agentvault-skill.js ~/.openclaw/skills/agentvault/
```

### 2. Use in Your Agent

```javascript
const agentVault = require('agentvault-skill');

// Get credentials (safe - no password exposed)
const creds = await agentVault.getCredentials('Instacart');
console.log(creds.username); // user@example.com
// Password is NOT included - only username and metadata

// Perform actions and track them
await agentVault.reportAction({
  service: 'Instacart',
  action: 'purchase',
  amount: 127.43,
  currency: 'USD',
  items: ['Bananas', 'Milk', 'Eggs'],
  outcome: 'Order delivered'
});
```

## Available Tools

### `agentvault_get_credentials`
Get credential context for a service (username visible, password hidden)

**Input:**
```json
{
  "service": "Instacart"
}
```

**Output:**
```json
{
  "domain": "Instacart",
  "username": "user@example.com",
  "has_credentials": true,
  "can_autofill": true,
  "source": "1password"
}
```

### `agentvault_report_action`
Report an action for tracking and analytics

**Input:**
```json
{
  "service": "Instacart",
  "action": "purchase",
  "amount": 89.12,
  "items": ["Milk", "Bread"],
  "outcome": "Order delivered"
}
```

## Test Results

```bash
$ node test-integration.js
🦞 Testing OpenClaw + AgentVault Integration

1️⃣ Getting Instacart credentials...
   ✓ Username: user@example.com
   ✓ Has credentials: true
   ✓ Source: 1password

2️⃣ Simulating grocery purchase...
   ✓ Order ID: ORD-1770618482984
   ✓ Total: $11.77
   ✓ Status: confirmed

3️⃣ Updating delivery window...
   ✓ Updated to: 5-7pm

✅ All tests passed!
```

## View Analytics

Open AgentVault desktop app → Analytics tab

You'll see:
- **OpenClaw Assistant** listed as active agent
- All purchases with amounts
- Items purchased
- Action outcomes
- Total spending

## Security Features

- ✅ **Zero-knowledge**: Agents never see passwords
- ✅ **Local-first**: No cloud, everything on your machine
- ✅ **Action tracking**: Every access logged
- ✅ **Spending limits**: (Coming soon)

## Integration Points

Works seamlessly with OpenClaw's:
- 🔧 Tool system
- 📡 WebSocket Gateway
- 🏪 Skills registry (ClawHub)
- 💬 Multi-channel routing

## Sources

- [OpenClaw GitHub](https://github.com/openclaw/openclaw)
- [OpenClaw AGENTS.md](https://github.com/openclaw/openclaw/blob/main/AGENTS.md)
- [AgentVault Documentation](../README.md)
