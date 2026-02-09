# AgentVault: Settings, Policies & Agent Authorization

## Core Concept: "Configure Once, Control Everything"

Users configure their credential vault once, then grant specific agents access with behavioral limits.

---

## 1. User Settings Panel

### One-Time Credential Setup

```
┌─────────────────────────────────────────────────────────┐
│  AgentVault Settings                                    │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  📦 Connected Services                                  │
│  ┌───────────────────────────────────────────────────┐ │
│  │ ✓ Instacart       [Configure]                     │ │
│  │   └─ Email: user@email.com                        │ │
│  │   └─ Source: 1Password                            │ │
│  │                                                    │ │
│  │ ✓ Amazon          [Configure]                     │ │
│  │   └─ Email: user@email.com                        │ │
│  │   └─ Source: Browser Saved Passwords              │ │
│  │                                                    │ │
│  │ ✓ Chase Bank      [Configure]                     │ │
│  │   └─ Card: ****1234                               │ │
│  │   └─ Source: 1Password                            │ │
│  │                                                    │ │
│  │ + Add New Service                                 │ │
│  └───────────────────────────────────────────────────┘ │
│                                                         │
│  🤖 Authorized Agents                                   │
│  ┌───────────────────────────────────────────────────┐ │
│  │ Fo Assistant                                      │ │
│  │ ├─ Signature: 0x7a9f...                           │ │
│  │ ├─ Access: Instacart, Amazon                      │ │
│  │ ├─ Limits: $200/month total                       │ │
│  │ └─ [Manage]  [Revoke]                             │ │
│  │                                                    │ │
│  │ + Authorize New Agent                             │ │
│  └───────────────────────────────────────────────────┘ │
│                                                         │
│  📊 Activity Log        🔒 Security        ⚙️ Advanced  │
└─────────────────────────────────────────────────────────┘
```

---

## 2. Agent Signature System

### Agent Identity & Trust

Every agent has a unique cryptographic signature:

```javascript
// When agent is installed/first run
const agentIdentity = {
  id: 'fo-assistant-v1',
  name: 'Fo',
  version: '1.0.0',
  developer: 'Shivani Poddar',
  publicKey: '0x7a9f4e8b2c1d...', // Agent's public key
  verificationUrl: 'https://fo.app/verify',
  capabilities: [
    'order_groceries',
    'book_appointments',
    'send_emails'
  ]
};

// Agent signs requests with private key
const signature = await agent.sign({
  action: 'access_credentials',
  domain: 'instacart.com',
  timestamp: Date.now()
});

// AgentVault verifies signature
const isValid = await agentVault.verify(signature, agentIdentity.publicKey);
```

### Trust Levels

```
┌────────────────────────────────────────┐
│  Trust Levels                          │
├────────────────────────────────────────┤
│  🟢 Verified Developer                 │
│     • Signed by known developer        │
│     • Code publicly audited            │
│     • Example: Fo (your app)           │
│                                        │
│  🟡 Community Verified                 │
│     • Open source                      │
│     • Community reviewed               │
│     • Not officially verified          │
│                                        │
│  🔴 Unverified                         │
│     • Unknown developer                │
│     • User must manually approve       │
│     • Extra warnings shown             │
└────────────────────────────────────────┘
```

---

## 3. Permission Matrix

### Granular Access Control

```javascript
// User grants Fo assistant specific permissions
const permissions = {
  agentId: 'fo-assistant-v1',
  agentSignature: '0x7a9f4e8b2c1d...',

  // What credentials can this agent access?
  credentials: [
    {
      service: 'instacart.com',
      access: ['login', 'payment'], // or just ['login']

      // Behavioral limits
      limits: {
        spending: {
          perTransaction: 100, // Max $100 per order
          daily: 150,
          monthly: 500,
          currency: 'USD'
        },
        frequency: {
          maxPerDay: 3, // Max 3 orders per day
          maxPerWeek: 10
        },
        timeWindows: {
          allowedHours: [8, 22], // Only 8am-10pm
          blockedDays: [] // Block on certain days?
        }
      },

      // Require confirmation?
      requireConfirmation: {
        above: 50, // Confirm if order > $50
        always: false
      }
    },
    {
      service: 'amazon.com',
      access: ['login'],
      limits: {
        spending: {
          monthly: 200
        }
      }
    }
  ],

  // Global limits across all services
  globalLimits: {
    spending: {
      monthly: 600, // Total across all services
      annual: 5000
    },
    accessFrequency: {
      maxPerDay: 10 // Max 10 credential accesses per day
    }
  },

  // Auto-expire?
  expiresAt: '2026-08-07T00:00:00Z', // 6 months from now

  // Can be revoked anytime
  revocable: true
};
```

### Settings UI for Individual Agent

```
┌─────────────────────────────────────────────────────────┐
│  Authorize Fo Assistant                                 │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  🤖 Agent Details                                       │
│     Name: Fo                                            │
│     Developer: Shivani Poddar                           │
│     Trust Level: 🟢 Verified Developer                  │
│     Website: https://fo.app                             │
│                                                         │
│  📋 Requested Access                                    │
│  ┌───────────────────────────────────────────────────┐ │
│  │ ☑ Instacart                                       │ │
│  │   ☑ Login credentials                             │ │
│  │   ☑ Payment information                           │ │
│  │   Settings:                                       │ │
│  │   ├─ Max per order:     [$100  ] USD             │ │
│  │   ├─ Max per month:     [$500  ] USD             │ │
│  │   ├─ Max orders per day: [3    ]                 │ │
│  │   └─ Confirm above:     [$50   ] USD             │ │
│  │                                                    │ │
│  │ ☑ Amazon                                          │ │
│  │   ☑ Login credentials                             │ │
│  │   ☐ Payment information (not requested)          │ │
│  │   Settings:                                       │ │
│  │   └─ Max per month:     [$200  ] USD             │ │
│  │                                                    │ │
│  │ ☐ Chase Bank (not requested)                     │ │
│  └───────────────────────────────────────────────────┘ │
│                                                         │
│  🛡️ Global Limits                                       │
│  ┌───────────────────────────────────────────────────┐ │
│  │ Total spending (all services): [$600  ] per month │ │
│  │ Total access requests:         [10   ] per day   │ │
│  │ Authorization expires:         [6    ] months    │ │
│  └───────────────────────────────────────────────────┘ │
│                                                         │
│  [ Deny ]                                   [ Allow ]  │
└─────────────────────────────────────────────────────────┘
```

---

## 4. Policy Engine

### Real-Time Limit Checking

```javascript
// When Fo tries to make a purchase
const request = {
  agentId: 'fo-assistant-v1',
  signature: '0x...',
  service: 'instacart.com',
  action: 'checkout',
  amount: 75.50,
  items: ['Bananas', 'Milk', 'Bread']
};

// AgentVault checks all policies
const policyCheck = await agentVault.checkPolicy(request);

// Returns:
{
  allowed: true,
  warnings: [
    'This will exceed your $50 confirmation threshold',
    'You have $424.50 remaining this month'
  ],

  requiresUserConfirmation: true, // Because amount > $50

  limits: {
    spending: {
      current: {
        today: 0,
        thisMonth: 75.50
      },
      remaining: {
        perTransaction: 24.50, // $100 - $75.50
        monthly: 424.50        // $500 - $75.50
      }
    },
    frequency: {
      accessesToday: 1,
      remainingToday: 2
    }
  },

  // If exceeded:
  blocked: false,
  blockReasons: [] // e.g., ['Monthly limit exceeded', 'Outside allowed hours']
}
```

### Confirmation Flow

```
┌─────────────────────────────────────────────────────────┐
│  ⚠️ Confirm Purchase                                     │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  Fo wants to purchase from Instacart:                   │
│                                                         │
│  Items:                                                 │
│    • Bananas (2 lbs)                                    │
│    • Milk (1 gallon)                                    │
│    • Bread (1 loaf)                                     │
│                                                         │
│  Total: $75.50                                          │
│                                                         │
│  💡 This requires confirmation because:                 │
│     • Amount exceeds $50 threshold                      │
│                                                         │
│  📊 Your Limits:                                        │
│     • Per transaction: $100 (this: $75.50)              │
│     • This month: $75.50 / $500                         │
│     • Orders today: 1 / 3                               │
│                                                         │
│  [ Deny ]        [ Adjust Limits ]        [ Approve ]  │
└─────────────────────────────────────────────────────────┘
```

---

## 5. Enhanced Data Model

### User Configuration Schema

```javascript
{
  userId: 'user_123',

  // Connected services (one-time setup)
  services: [
    {
      serviceId: 'instacart',
      domain: 'instacart.com',
      credentialSource: 'onepassword', // or 'bitwarden', 'browser'
      credentialPath: 'Personal/Instacart', // Path in password manager
      lastVerified: '2026-02-07T12:00:00Z',
      status: 'active'
    },
    {
      serviceId: 'amazon',
      domain: 'amazon.com',
      credentialSource: 'browser',
      lastVerified: '2026-02-07T12:00:00Z',
      status: 'active'
    }
  ],

  // Authorized agents
  agents: [
    {
      agentId: 'fo-assistant-v1',
      name: 'Fo',
      publicKey: '0x7a9f4e8b2c1d...',
      trustLevel: 'verified',
      authorizedAt: '2026-02-07T12:00:00Z',
      expiresAt: '2026-08-07T00:00:00Z',

      // Permissions per service
      servicePermissions: [
        {
          serviceId: 'instacart',
          access: ['login', 'payment'],
          limits: {
            spending: { perTransaction: 100, monthly: 500 },
            frequency: { maxPerDay: 3 }
          },
          requireConfirmation: { above: 50 }
        }
      ],

      // Global limits
      globalLimits: {
        spending: { monthly: 600 },
        accessFrequency: { maxPerDay: 10 }
      }
    }
  ],

  // Usage tracking
  usage: {
    'fo-assistant-v1': {
      'instacart': {
        accessCount: 15,
        lastAccess: '2026-02-07T11:00:00Z',
        spending: {
          today: 0,
          thisWeek: 145.50,
          thisMonth: 285.75
        }
      }
    }
  }
}
```

---

## 6. Implementation: Settings Component

### React Component (Example)

```javascript
// components/AgentVaultSettings.jsx
import React, { useState } from 'react';
import { AgentVault } from '@agentvault/client';

export function AgentVaultSettings() {
  const [services, setServices] = useState([]);
  const [agents, setAgents] = useState([]);

  // Load user's configuration
  useEffect(() => {
    const vault = new AgentVault();
    vault.getConfig().then(config => {
      setServices(config.services);
      setAgents(config.agents);
    });
  }, []);

  // Add new service
  const addService = async (serviceName, credentialSource) => {
    const vault = new AgentVault();

    // Verify credentials are accessible
    const verified = await vault.verifyServiceCredentials({
      service: serviceName,
      source: credentialSource
    });

    if (verified) {
      await vault.addService({
        serviceId: serviceName.toLowerCase(),
        domain: `${serviceName.toLowerCase()}.com`,
        credentialSource
      });

      // Refresh list
      const config = await vault.getConfig();
      setServices(config.services);
    }
  };

  return (
    <div className="agent-vault-settings">
      <h2>AgentVault Settings</h2>

      {/* Services Section */}
      <section>
        <h3>Connected Services</h3>
        {services.map(service => (
          <ServiceCard
            key={service.serviceId}
            service={service}
            onRemove={() => removeService(service.serviceId)}
          />
        ))}
        <button onClick={() => setShowAddService(true)}>
          + Add New Service
        </button>
      </section>

      {/* Agents Section */}
      <section>
        <h3>Authorized Agents</h3>
        {agents.map(agent => (
          <AgentCard
            key={agent.agentId}
            agent={agent}
            services={services}
            onUpdate={(agentId, permissions) =>
              updateAgentPermissions(agentId, permissions)
            }
            onRevoke={(agentId) => revokeAgent(agentId)}
          />
        ))}
      </section>
    </div>
  );
}

// Agent permission editor
function AgentCard({ agent, services, onUpdate, onRevoke }) {
  const [permissions, setPermissions] = useState(agent.servicePermissions);

  return (
    <div className="agent-card">
      <div className="agent-header">
        <h4>{agent.name}</h4>
        <span className={`trust-badge ${agent.trustLevel}`}>
          {agent.trustLevel === 'verified' ? '🟢' : '🟡'} {agent.trustLevel}
        </span>
      </div>

      {/* Per-service permissions */}
      {permissions.map(perm => (
        <ServicePermission
          key={perm.serviceId}
          service={services.find(s => s.serviceId === perm.serviceId)}
          permission={perm}
          onChange={(updated) => {
            const newPerms = permissions.map(p =>
              p.serviceId === perm.serviceId ? updated : p
            );
            setPermissions(newPerms);
          }}
        />
      ))}

      <div className="agent-actions">
        <button onClick={() => onUpdate(agent.agentId, permissions)}>
          Save Changes
        </button>
        <button onClick={() => onRevoke(agent.agentId)} className="danger">
          Revoke Access
        </button>
      </div>
    </div>
  );
}

// Individual service permission editor
function ServicePermission({ service, permission, onChange }) {
  return (
    <div className="service-permission">
      <h5>{service.serviceId}</h5>

      <label>
        <input
          type="checkbox"
          checked={permission.access.includes('login')}
          onChange={(e) => {
            const access = e.target.checked
              ? [...permission.access, 'login']
              : permission.access.filter(a => a !== 'login');
            onChange({ ...permission, access });
          }}
        />
        Login credentials
      </label>

      <label>
        <input
          type="checkbox"
          checked={permission.access.includes('payment')}
          onChange={(e) => {
            const access = e.target.checked
              ? [...permission.access, 'payment']
              : permission.access.filter(a => a !== 'payment');
            onChange({ ...permission, access });
          }}
        />
        Payment information
      </label>

      {/* Spending limits */}
      <div className="limits">
        <label>
          Max per transaction: $
          <input
            type="number"
            value={permission.limits.spending.perTransaction}
            onChange={(e) => onChange({
              ...permission,
              limits: {
                ...permission.limits,
                spending: {
                  ...permission.limits.spending,
                  perTransaction: Number(e.target.value)
                }
              }
            })}
          />
        </label>

        <label>
          Max per month: $
          <input
            type="number"
            value={permission.limits.spending.monthly}
            onChange={(e) => onChange({
              ...permission,
              limits: {
                ...permission.limits,
                spending: {
                  ...permission.limits.spending,
                  monthly: Number(e.target.value)
                }
              }
            })}
          />
        </label>

        <label>
          Confirm above: $
          <input
            type="number"
            value={permission.requireConfirmation.above}
            onChange={(e) => onChange({
              ...permission,
              requireConfirmation: {
                ...permission.requireConfirmation,
                above: Number(e.target.value)
              }
            })}
          />
        </label>
      </div>
    </div>
  );
}
```

---

## 7. API Updates

### Agent Authorization Request

```javascript
// In Fo agent code
import AgentVault from '@agentvault/client';

// When Fo first launches
async function initializeFoAgent() {
  const vault = new AgentVault();

  // Check if already authorized
  const isAuthorized = await vault.isAgentAuthorized({
    agentId: 'fo-assistant-v1',
    publicKey: FO_PUBLIC_KEY
  });

  if (!isAuthorized) {
    // Request authorization from user
    const auth = await vault.requestAgentAuthorization({
      agentId: 'fo-assistant-v1',
      name: 'Fo',
      developer: 'Shivani Poddar',
      publicKey: FO_PUBLIC_KEY,
      verificationUrl: 'https://fo.app/verify',

      // What services do we need access to?
      requestedServices: [
        {
          service: 'instacart',
          access: ['login', 'payment'],
          reason: 'Order groceries on your behalf'
        },
        {
          service: 'amazon',
          access: ['login'],
          reason: 'Order products you request'
        }
      ],

      // Suggested limits (user can adjust)
      suggestedLimits: {
        instacart: {
          spending: { perTransaction: 100, monthly: 500 },
          frequency: { maxPerDay: 3 }
        },
        amazon: {
          spending: { monthly: 200 }
        }
      }
    });

    if (!auth.approved) {
      console.log('User denied authorization');
      return false;
    }

    console.log('Authorized! Can access:', auth.authorizedServices);
  }

  return true;
}

// When making a purchase
async function orderGroceries(items, estimatedTotal) {
  const vault = new AgentVault();

  // Sign the request
  const signature = await signRequest({
    action: 'checkout',
    service: 'instacart',
    amount: estimatedTotal,
    timestamp: Date.now()
  }, FO_PRIVATE_KEY);

  // Check if allowed by user's policies
  const policyCheck = await vault.checkPolicy({
    agentId: 'fo-assistant-v1',
    signature,
    service: 'instacart',
    action: 'checkout',
    amount: estimatedTotal
  });

  if (!policyCheck.allowed) {
    console.error('Policy violation:', policyCheck.blockReasons);
    return {
      error: 'Cannot complete order',
      reason: policyCheck.blockReasons[0],
      suggestion: 'Ask user to adjust limits in AgentVault settings'
    };
  }

  if (policyCheck.requiresUserConfirmation) {
    // Show confirmation modal to user
    const confirmed = await vault.requestConfirmation({
      service: 'instacart',
      action: 'Purchase',
      amount: estimatedTotal,
      details: {
        items: items.map(i => i.name),
        warnings: policyCheck.warnings
      }
    });

    if (!confirmed) {
      return { error: 'User denied confirmation' };
    }
  }

  // Get credentials and proceed
  const session = await vault.requestAccess({
    agentId: 'fo-assistant-v1',
    signature,
    service: 'instacart',
    reason: `Order ${items.length} items ($${estimatedTotal})`
  });

  // Proceed with order...
  // AgentVault tracks spending automatically
}
```

---

## 8. Activity Dashboard

### User View

```
┌─────────────────────────────────────────────────────────┐
│  📊 AgentVault Activity                                 │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  This Month: $285.75 / $600.00                          │
│  [████████████░░░░░░░░░░] 47.6%                        │
│                                                         │
│  📅 Recent Activity                                     │
│  ┌───────────────────────────────────────────────────┐ │
│  │ Today, 11:30 AM                                   │ │
│  │ 🤖 Fo → Instacart                                 │ │
│  │ Ordered: Bananas, Milk, Bread                     │ │
│  │ Amount: $75.50                                    │ │
│  │ Status: ✓ Approved (with confirmation)            │ │
│  │                                                    │ │
│  │ Yesterday, 3:15 PM                                │ │
│  │ 🤖 Fo → Amazon                                    │ │
│  │ Searched: "wireless mouse"                        │ │
│  │ Amount: $0 (no purchase)                          │ │
│  │ Status: ✓ Login only                              │ │
│  │                                                    │ │
│  │ Feb 5, 6:45 PM                                    │ │
│  │ 🤖 Fo → Instacart                                 │ │
│  │ Ordered: Coffee, Eggs, Yogurt                     │ │
│  │ Amount: $42.25                                    │ │
│  │ Status: ✓ Approved (auto)                         │ │
│  └───────────────────────────────────────────────────┘ │
│                                                         │
│  📈 Spending by Service                                 │
│  Instacart:   $285.75  [████████████████░░] 57%        │
│  Amazon:      $150.00  [████████░░░░░░░░░░] 30%        │
│  Other:       $64.25   [███░░░░░░░░░░░░░░░] 13%        │
│                                                         │
│  [ Export Log ]    [ Adjust Limits ]    [ Settings ]   │
└─────────────────────────────────────────────────────────┘
```

---

## 9. Security Enhancements

### Agent Signature Verification

```javascript
// When agent makes a request
const request = {
  agentId: 'fo-assistant-v1',
  action: 'access_credentials',
  service: 'instacart',
  timestamp: Date.now(),
  nonce: crypto.randomBytes(16).toString('hex')
};

// Agent signs with its private key
const signature = await crypto.subtle.sign(
  'RSASSA-PKCS1-v1_5',
  agentPrivateKey,
  Buffer.from(JSON.stringify(request))
);

// AgentVault verifies
const isValid = await crypto.subtle.verify(
  'RSASSA-PKCS1-v1_5',
  agentPublicKey,
  signature,
  Buffer.from(JSON.stringify(request))
);

if (!isValid) {
  throw new Error('Invalid agent signature');
}

// Check timestamp (prevent replay attacks)
const age = Date.now() - request.timestamp;
if (age > 60000) { // 1 minute
  throw new Error('Request expired');
}

// Check nonce (prevent replay attacks)
if (usedNonces.has(request.nonce)) {
  throw new Error('Nonce already used');
}
usedNonces.add(request.nonce);
```

---

## 10. Next Steps

### Implementation Plan

**Week 1: Core Settings**
- [ ] User configuration schema
- [ ] Settings UI (services management)
- [ ] Credential verification

**Week 2: Agent Authorization**
- [ ] Agent signature system
- [ ] Authorization flow
- [ ] Permission editor UI

**Week 3: Policy Engine**
- [ ] Spending limits tracking
- [ ] Frequency limits
- [ ] Confirmation flows

**Week 4: Integration**
- [ ] Integrate with Fo agent
- [ ] Activity dashboard
- [ ] Testing & refinement

---

## Questions for Next Steps

1. **Storage:** Where should user config live? (LocalStorage, backend DB, or hybrid?)
2. **Agent Distribution:** How do users discover and install agents? (App store? Web?)
3. **Payment Tracking:** How to track spending accurately? (Web scraping receipts? User reports?)
4. **Multi-device:** Should settings sync across devices?
