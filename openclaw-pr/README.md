# AgentVault Skill for OpenClaw

Secure credential management and action tracking for OpenClaw agents.

## What is AgentVault?

[AgentVault](https://github.com/yourusername/agentvault) provides secure credential access for AI agents with:
- 🔐 Zero-knowledge credential access (agents never see passwords)
- 📊 Automatic action tracking and analytics
- 💰 Spending monitoring
- 📈 Agent behavior insights
- 🔒 Local-first architecture (no cloud)

## Installation

### 1. Install AgentVault

```bash
# Install AgentVault desktop app
# Download from: https://github.com/yourusername/agentvault/releases

# Or build from source
git clone https://github.com/yourusername/agentvault
cd agentvault/agentvault-app
npm install
npm run tauri dev
```

### 2. Configure Credentials

Add your 1Password service account token to `.env`:

```bash
echo "OP_SERVICE_ACCOUNT_TOKEN=your_token_here" > .env
```

### 3. Install Skill

Copy the skill to your OpenClaw installation:

```bash
cp agentvault-skill.js ~/.openclaw/skills/agentvault/
```

## Usage

### Get Credentials (Zero-Knowledge)

```javascript
const agentVault = require('agentvault-skill');

// Get credential context - password stays hidden
const creds = await agentVault.getCredentials('Instacart');
console.log(creds.username);      // "user@example.com"
console.log(creds.has_credentials); // true
// creds.password does NOT exist - password never leaves AgentVault
```

### Report Actions for Tracking

```javascript
// Report a purchase
await agentVault.reportAction({
  service: 'Instacart',
  action: 'purchase',
  success: true,
  amount: 127.43,
  currency: 'USD',
  items: ['Organic Bananas', 'Almond Milk', 'Bread'],
  outcome: 'Order delivered successfully'
});

// Report other actions
await agentVault.reportAction({
  service: 'Gmail',
  action: 'send_email',
  success: true,
  outcome: 'Email sent to 3 recipients'
});
```

## OpenClaw Tool Integration

AgentVault provides two tools for OpenClaw:

### `agentvault_get_credentials`

Get credential context for a service.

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

Report an agent action for tracking.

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

## Example: Shopping Agent

```javascript
const agentVault = require('agentvault-skill');

async function shopForGroceries(items) {
  // 1. Get credentials (password stays secure)
  const creds = await agentVault.getCredentials('Instacart');
  console.log(`Shopping as: ${creds.username}`);

  // 2. Place order (your implementation)
  const total = items.reduce((sum, item) => sum + item.price, 0);
  const orderId = await placeOrder(creds.username, items);

  // 3. Report action for tracking
  await agentVault.reportAction({
    service: 'Instacart',
    action: 'purchase',
    amount: total,
    currency: 'USD',
    items: items.map(i => i.name),
    outcome: `Order ${orderId} placed. Delivery: tomorrow 2-4pm`
  });

  return orderId;
}
```

## View Analytics

Open the AgentVault desktop app to see:
- All agent actions with timestamps
- Total spending per service
- Items purchased
- Action outcomes
- Agent behavior patterns

## Security

- ✅ **Zero-knowledge**: Passwords never leave your password manager
- ✅ **Local-first**: Everything runs on localhost
- ✅ **Transparent**: All actions logged and visible
- ✅ **Auditable**: Complete action history

## API Documentation

Full API documentation: [AgentVault API Spec](https://github.com/yourusername/agentvault/blob/main/AGENTVAULT_SPEC.md)

## Contributing

Issues and PRs welcome at [github.com/yourusername/agentvault](https://github.com/yourusername/agentvault)

## License

MIT License - See [LICENSE](LICENSE) file for details

## Related

- [OpenClaw](https://github.com/openclaw/openclaw) - Personal AI Assistant
- [AgentVault](https://github.com/yourusername/agentvault) - Secure Credential Management for AI Agents
