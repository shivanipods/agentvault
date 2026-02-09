# AgentVault API Specification

## Mission
Provide a secure, open-source API for AI agents to access user credentials from password managers with explicit consent, optimized for browser form-filling use cases.

## Design Principles

1. **User Credentials Stay Local** - Never transmitted to external servers
2. **Explicit Consent Required** - Every access requires user approval
3. **Zero-Knowledge Architecture** - API never sees plaintext credentials
4. **Time-Bounded Access** - Sessions expire automatically
5. **Auditable** - Complete access logs for user review

---

## Architecture

### Components

```
┌─────────────────────────────────────────────────────────────┐
│                    Client-Side (Browser)                     │
│                                                              │
│  ┌────────────────┐                                         │
│  │  AI Agent      │  1. Request credential context          │
│  │  (e.g., Fo)    │────────────────────────────┐            │
│  └────────────────┘                            │            │
│                                                 ▼            │
│                                    ┌─────────────────────┐  │
│                                    │  AgentVault Client  │  │
│                                    │  (JavaScript SDK)   │  │
│                                    └─────────────────────┘  │
│                                                 │            │
│                         2. Show approval UI     ▼            │
│                                    ┌─────────────────────┐  │
│                                    │  Consent Manager    │  │
│                                    │  (Modal UI)         │  │
│                                    └─────────────────────┘  │
│                                                 │            │
│                         3. User approves        ▼            │
│                                    ┌─────────────────────┐  │
│                                    │  Provider Adapter   │  │
│                                    │  (1Password/etc)    │  │
│                                    └─────────────────────┘  │
│                                                 │            │
│                         4. Fetch credentials    ▼            │
│                                    ┌─────────────────────┐  │
│                                    │  Password Manager   │  │
│                                    │  • 1Password CLI    │  │
│                                    │  • Bitwarden CLI    │  │
│                                    │  • Browser API      │  │
│                                    └─────────────────────┘  │
│                                                 │            │
│                         5. Return context       ▼            │
│                                    ┌─────────────────────┐  │
│  ┌────────────────┐                │  Secure Context    │  │
│  │  AI Agent      │◀───────────────│  (No plaintext)    │  │
│  │  Continues...  │  6. Autofill   └─────────────────────┘  │
│  └────────────────┘                                         │
└─────────────────────────────────────────────────────────────┘
```

---

## API Reference

### 1. Initialize AgentVault

```javascript
import AgentVault from '@agentvault/client';

const vault = new AgentVault({
  provider: 'onepassword', // or 'bitwarden', 'browser', 'custom'
  agentId: 'fo-assistant',
  agentName: 'Fo',
  version: '1.0.0'
});
```

### 2. Request Credential Access

```javascript
// Agent requests access to credentials for a domain
const session = await vault.requestAccess({
  domain: 'amazon.com',
  reason: 'Complete your grocery order',
  scope: {
    fields: ['username', 'password'],
    actions: ['autofill'],
    duration: 300, // seconds
  }
});

// Returns:
// {
//   sessionId: 'sess_abc123',
//   approved: true,
//   expiresAt: '2026-02-07T13:45:00Z',
//   context: {
//     domain: 'amazon.com',
//     hasCredentials: true,
//     canAutofill: true,
//     username: 'user@email.com', // shown to agent
//     // password: NEVER included in context
//   }
// }
```

### 3. Autofill Credentials

```javascript
// Agent triggers autofill (user already approved)
const result = await vault.autofill({
  sessionId: session.sessionId,
  url: 'https://www.amazon.com/ap/signin',
  selectors: {
    username: '#ap_email',
    password: '#ap_password'
  }
});

// AgentVault fills the form directly via DOM manipulation
// Agent never sees the password value
```

### 4. Check Session Status

```javascript
const status = await vault.getSession(session.sessionId);
// {
//   active: true,
//   expiresIn: 240, // seconds
//   actionsRemaining: ['autofill'], // revocable mid-session
// }
```

### 5. Revoke Access

```javascript
// User or agent can revoke anytime
await vault.revokeSession(session.sessionId);
```

---

## Security Model

### Zero-Knowledge Design

```javascript
// ❌ NEVER DO THIS (exposing plaintext)
const password = await vault.getPassword('amazon.com');

// ✅ DO THIS (capability-based access)
const canFill = await vault.canAutofill('amazon.com');
if (canFill) {
  await vault.autofill({ url: 'https://amazon.com/login' });
}
```

### Approval Flow

```
Agent Request → User Sees Modal → User Reviews:
  ┌────────────────────────────────────┐
  │  🔐 Credential Access Request      │
  │                                    │
  │  Fo wants to access:               │
  │  • Domain: amazon.com              │
  │  • Username: user@email.com        │
  │  • Action: Autofill login form     │
  │  • Duration: 5 minutes             │
  │                                    │
  │  ⚠️  Fo will NOT see your password │
  │                                    │
  │  [ Deny ]       [ Allow ]          │
  └────────────────────────────────────┘
```

### Audit Log

```javascript
// User can view all access attempts
const logs = await vault.getAuditLog();
// [
//   {
//     timestamp: '2026-02-07T12:30:00Z',
//     agent: 'Fo',
//     domain: 'amazon.com',
//     action: 'autofill',
//     approved: true,
//     ipAddress: '192.168.1.1'
//   }
// ]
```

---

## Provider Adapters

### 1Password Adapter

```javascript
class OnePasswordAdapter {
  async getCredentials(domain) {
    // Uses 1Password CLI with user's personal vault
    const result = execSync(
      `op item get "${domain}" --format json`,
      { env: { OP_SESSION_USER: userSession } }
    );
    return JSON.parse(result);
  }

  async autofill(credentials, selectors) {
    // Inject via secure DOM manipulation
    document.querySelector(selectors.username).value = credentials.username;
    document.querySelector(selectors.password).value = credentials.password;
  }
}
```

### Bitwarden Adapter

```javascript
class BitwardenAdapter {
  async getCredentials(domain) {
    // Uses Bitwarden CLI
    const result = execSync(`bw get item ${domain}`);
    return JSON.parse(result);
  }
}
```

### Browser Credentials API Adapter

```javascript
class BrowserAdapter {
  async getCredentials(domain) {
    // Uses native browser credential management
    const cred = await navigator.credentials.get({
      password: true,
      mediation: 'required' // always ask user
    });
    return {
      username: cred.id,
      password: cred.password
    };
  }
}
```

---

## Integration with Fo Agent

### Current Fo Implementation
Fo uses its own service account credentials:
```javascript
// app/libs/foCredentialManager.js
const creds = await getFoCredentials('Instacart');
// Returns: Fo's Instacart account (not user's)
```

### New: User Credential Access
```javascript
// app/agents/tools/agentvault_integration.js
import AgentVault from '@agentvault/client';

export async function getUserCredentials(domain, reason) {
  const vault = new AgentVault({
    provider: getUserPreferredProvider(), // user's choice
    agentId: 'fo-assistant',
    agentName: 'Fo'
  });

  // Request access (shows user approval modal)
  const session = await vault.requestAccess({
    domain,
    reason,
    scope: { actions: ['autofill'], duration: 300 }
  });

  if (!session.approved) {
    return { error: 'User denied access' };
  }

  return {
    sessionId: session.sessionId,
    context: session.context,
    autofill: (url, selectors) => vault.autofill({
      sessionId: session.sessionId,
      url,
      selectors
    })
  };
}
```

### Example: Fo Ordering Instacart with User's Account

```javascript
// User asks: "Order bananas from Instacart"

// Option 1: Use Fo's account (current behavior)
const foCreds = await getFoCredentials('Instacart');

// Option 2: Use user's own Instacart account (NEW!)
const userSession = await getUserCredentials(
  'instacart.com',
  'Order bananas from your Instacart account'
);

if (userSession.context.hasCredentials) {
  // Agent knows user has Instacart login
  await fillWebFormBrowserbase(
    'https://www.instacart.com',
    {
      // Agent provides URL and selectors
      // AgentVault handles autofill
    },
    {
      taskDescription: 'Log in and add bananas to cart',
      // AgentVault session enables autofill
      agentVaultSession: userSession.sessionId
    }
  );
}
```

---

## Differentiation from Existing Solutions

| Feature | AgentVault | 1Password+Browserbase | Bitwarden MCP | Browser API |
|---------|------------|----------------------|---------------|-------------|
| **Open Source** | ✅ Yes | ❌ Proprietary | ⚠️ MCP only | ✅ W3C Standard |
| **Multi-provider** | ✅ 1Pass/Bitwarden/Browser | ❌ 1Password only | ❌ Bitwarden only | ✅ Browser only |
| **Zero-knowledge** | ✅ Client-side only | ✅ Yes | ⚠️ CLI access | ✅ Yes |
| **AI Agent optimized** | ✅ Context API | ✅ Agentic autofill | ⚠️ Full access | ❌ Not designed for agents |
| **Developer friendly** | ✅ Simple JS SDK | ❌ Requires Browserbase | ❌ Requires MCP server | ⚠️ Low-level API |
| **Cross-browser** | ✅ Works everywhere | ⚠️ Extension required | ✅ CLI-based | ⚠️ Browser-specific |

---

## Roadmap

### Phase 1: MVP (2-3 weeks)
- [ ] Core JavaScript SDK
- [ ] 1Password CLI adapter
- [ ] Browser Credentials API adapter
- [ ] Basic consent UI
- [ ] Fo agent integration example

### Phase 2: Security & UX (2 weeks)
- [ ] Bitwarden CLI adapter
- [ ] Time-bounded sessions
- [ ] Audit logging
- [ ] Session revocation
- [ ] Better approval UX

### Phase 3: Advanced (4 weeks)
- [ ] Payment credential support (with extra warnings)
- [ ] Multi-factor auth handling
- [ ] Passkey support
- [ ] Browser extension for better UX
- [ ] Analytics dashboard

### Phase 4: Open Source (2 weeks)
- [ ] Documentation website
- [ ] API reference
- [ ] Integration guides
- [ ] Security audit
- [ ] Community governance

---

## Security Considerations

### Threat Model

1. **Malicious Agent**
   - Mitigation: User approval required, audit logs, time limits

2. **Compromised Browser**
   - Mitigation: Same security as password manager (if browser compromised, passwords already at risk)

3. **Man-in-the-Middle**
   - Mitigation: All operations client-side, no network transmission

4. **Credential Leakage**
   - Mitigation: Zero-knowledge design, credentials never in agent context

### Best Practices

```javascript
// ✅ Good: Request access only when needed
await vault.requestAccess({ domain: 'amazon.com' });

// ❌ Bad: Request broad access upfront
await vault.requestAccess({ domain: '*' }); // NOT ALLOWED

// ✅ Good: Short sessions
scope: { duration: 300 } // 5 minutes

// ❌ Bad: Long sessions
scope: { duration: 3600 } // 1 hour - too long!

// ✅ Good: Specific actions
actions: ['autofill']

// ❌ Bad: Broad actions
actions: ['autofill', 'export', 'copy'] // Too permissive
```

---

## Open Source Strategy

### License
- MIT License for core SDK
- Apache 2.0 for provider adapters
- Creative Commons for documentation

### Repository Structure
```
agentvault/
├── packages/
│   ├── client/          # Main SDK
│   ├── adapters/        # Provider adapters
│   │   ├── onepassword/
│   │   ├── bitwarden/
│   │   └── browser/
│   └── ui/              # Consent UI components
├── examples/
│   ├── fo-integration/  # Your Fo agent example
│   ├── basic-demo/
│   └── payment-forms/
├── docs/
│   ├── api-reference.md
│   ├── security.md
│   └── integrations/
└── tests/
```

### Community
- GitHub Discussions for Q&A
- Discord for real-time chat
- Monthly security reviews
- Bounty program for vulnerabilities

---

## Next Steps

1. **Validate with Fo**: Ensure this design works for your use case
2. **Build MVP**: Start with 1Password + Browser API adapters
3. **Security Review**: Audit before release
4. **Beta Test**: Test with Fo agent users
5. **Open Source**: Launch publicly with docs

---

## Questions for You

1. Does the "context API" approach (agent knows *about* credentials but doesn't see them) work for Fo's needs?
2. Would Fo users prefer using their own Instacart/Amazon accounts vs. Fo's shared account?
3. Should we prioritize browser extension for better UX, or keep it pure JS initially?
4. Any specific security concerns from your Fo implementation experience?
