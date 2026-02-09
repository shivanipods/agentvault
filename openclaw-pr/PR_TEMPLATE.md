# Pull Request: AgentVault Skill for OpenClaw

## Summary

Adds AgentVault skill to OpenClaw for secure credential management and agent action tracking.

## What is AgentVault?

AgentVault provides secure, zero-knowledge credential access for AI agents with automatic action tracking and spending analytics. This skill integrates AgentVault with OpenClaw.

## Features

- 🔐 **Zero-knowledge credential access** - Agents see username only, password stays secure
- 📊 **Automatic action tracking** - Every agent action logged with details
- 💰 **Spending analytics** - Track purchases, amounts, items
- 🔒 **Local-first** - Everything runs on localhost, no cloud dependencies
- 📈 **Visual analytics** - Desktop app shows agent behavior and spending

## How It Works

```javascript
// Get credentials (password hidden)
const creds = await agentVault.getCredentials('Instacart');
// creds.username available, creds.password does NOT exist

// Report actions
await agentVault.reportAction({
  service: 'Instacart',
  action: 'purchase',
  amount: 127.43,
  items: ['Bananas', 'Milk'],
  outcome: 'Order delivered'
});
```

## Files Added

- `agentvault-skill.js` - Main skill implementation
- `README.md` - Documentation and usage examples
- `package.json` - Package metadata
- `CONTRIBUTING.md` - Contribution guidelines

## Testing

✅ Tested with OpenClaw agent
✅ Credentials retrieved successfully
✅ Actions reported and tracked
✅ Analytics display correctly

## Installation

Users can install by:
1. Installing AgentVault desktop app
2. Configuring 1Password token
3. Copying skill to `~/.openclaw/skills/agentvault/`

## Dependencies

- AgentVault running on `localhost:3456`
- 1Password CLI or Bitwarden CLI (optional)

## Security Considerations

- Passwords never exposed to agents
- All communication via localhost
- No external network calls
- User controls which services agents can access

## Related Issues

Closes #[issue-number] (if applicable)

## Checklist

- [x] Code follows OpenClaw skill conventions
- [x] Documentation is clear and complete
- [x] No sensitive data in code
- [x] Tested with real OpenClaw agent
- [x] Examples provided
- [x] MIT License

## Screenshots

(Add screenshots of AgentVault analytics dashboard showing tracked actions)

## Questions for Reviewers

1. Does this fit OpenClaw's skill architecture?
2. Should this be in core or as a community skill?
3. Any security concerns?

---

**Note**: AgentVault is open source (MIT) and runs entirely locally for privacy and security.
