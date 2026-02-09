# AgentVault ↔ OpenClaw Integration

## Overview

**OpenClaw** is a local-first AI assistant platform that connects messaging channels (WhatsApp, Telegram, etc.) to AI agents with browser automation capabilities.

**AgentVault** provides secure credential access for those agents.

Together: OpenClaw agents can authenticate into websites using user credentials securely managed by AgentVault.

---

## Integration Architecture

```
┌────────────────────────────────────────────────────────┐
│  User's Device (Local)                                 │
│                                                        │
│  ┌──────────────────────────────────────────────────┐ │
│  │  Messaging Apps                                   │ │
│  │  WhatsApp, Telegram, Signal, etc.                │ │
│  └────────────┬─────────────────────────────────────┘ │
│               │                                        │
│               ▼                                        │
│  ┌──────────────────────────────────────────────────┐ │
│  │  OpenClaw Gateway                                │ │
│  │  ws://127.0.0.1:18789                            │ │
│  │                                                   │ │
│  │  ┌─────────────────────────────────────────┐    │ │
│  │  │  AI Agent + Tools                       │    │ │
│  │  │  ├─ Browser automation                  │    │ │
│  │  │  ├─ Canvas manipulation                 │    │ │
│  │  │  ├─ Voice interaction                   │    │ │
│  │  │  └─ AgentVault Tool ← NEW!             │    │ │
│  │  └─────────────────────────────────────────┘    │ │
│  └────────────┬─────────────────────────────────────┘ │
│               │                                        │
│               ▼                                        │
│  ┌──────────────────────────────────────────────────┐ │
│  │  AgentVault Client                               │ │
│  │  (Credential Provider)                           │ │
│  │                                                   │ │
│  │  ┌────────────────────────────────────────────┐ │ │
│  │  │  User's Password Managers:                 │ │ │
│  │  │  • 1Password                               │ │ │
│  │  │  • Bitwarden                               │ │ │
│  │  │  • Browser Saved Passwords                 │ │ │
│  │  └────────────────────────────────────────────┘ │ │
│  └──────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────┘
```

---

## Why This Works Perfectly

### 1. **Both are Local-First**
- OpenClaw runs on user's device (`ws://127.0.0.1:18789`)
- AgentVault keeps credentials local
- No cloud servers = maximum security

### 2. **OpenClaw Needs Credentials**
- Browser automation requires login
- Agents need to authenticate into websites
- Currently no standard way to handle this securely

### 3. **AgentVault Provides Missing Piece**
- Secure credential access
- User approval flows
- Spending limits and policies
- Multi-password manager support

---

## Implementation: AgentVault as OpenClaw Tool

### Step 1: Register AgentVault Tool

```python
# openclaw/tools/agentvault_tool.py
from typing import Optional, Dict, Any
import aiohttp
import asyncio

class AgentVaultTool:
    """
    Tool for OpenClaw agents to access user credentials via AgentVault.

    Allows agents to:
    1. Request access to credentials for specific domains
    2. Check if credentials are available
    3. Trigger autofill in browser automation
    """

    def __init__(self, agent_id: str, agent_name: str, private_key: str):
        self.agent_id = agent_id
        self.agent_name = agent_name
        self.private_key = private_key
        self.vault_url = "http://localhost:3456"  # AgentVault local server

    async def request_credential_access(
        self,
        domain: str,
        reason: str,
        scope: Optional[Dict[str, Any]] = None
    ) -> Dict[str, Any]:
        """
        Request access to user's credentials for a domain.

        Args:
            domain: The domain to access (e.g., "amazon.com")
            reason: Human-readable reason for access
            scope: Optional scope limiting access (actions, duration)

        Returns:
            Session info with access token if approved, error otherwise
        """

        # Sign request
        signature = self._sign_request({
            "action": "request_access",
            "domain": domain,
            "timestamp": time.time()
        })

        # Request from AgentVault (running locally)
        async with aiohttp.ClientSession() as session:
            async with session.post(
                f"{self.vault_url}/api/request-access",
                json={
                    "agentId": self.agent_id,
                    "agentName": self.agent_name,
                    "signature": signature,
                    "domain": domain,
                    "reason": reason,
                    "scope": scope or {
                        "actions": ["autofill"],
                        "duration": 300  # 5 minutes
                    }
                }
            ) as resp:
                result = await resp.json()

                if result.get("approved"):
                    # User approved! We have access
                    return {
                        "success": True,
                        "sessionId": result["sessionId"],
                        "context": result["context"],
                        "expiresAt": result["expiresAt"]
                    }
                else:
                    # User denied
                    return {
                        "success": False,
                        "error": "User denied credential access",
                        "reason": result.get("denyReason")
                    }

    async def check_credential_availability(
        self,
        domain: str
    ) -> Dict[str, bool]:
        """
        Check if user has credentials saved for a domain.
        Doesn't require approval - just checks availability.
        """

        async with aiohttp.ClientSession() as session:
            async with session.get(
                f"{self.vault_url}/api/check-credentials",
                params={"domain": domain}
            ) as resp:
                result = await resp.json()
                return {
                    "available": result.get("hasCredentials", False),
                    "source": result.get("source")  # "1password", "bitwarden", etc.
                }

    async def autofill_credentials(
        self,
        session_id: str,
        url: str,
        selectors: Optional[Dict[str, str]] = None
    ) -> Dict[str, Any]:
        """
        Trigger credential autofill in the browser.

        Args:
            session_id: Session ID from request_credential_access
            url: Current page URL
            selectors: Optional CSS selectors for form fields

        Returns:
            Success status
        """

        async with aiohttp.ClientSession() as session:
            async with session.post(
                f"{self.vault_url}/api/autofill",
                json={
                    "sessionId": session_id,
                    "url": url,
                    "selectors": selectors or {
                        "username": "input[type='email'], input[name='username']",
                        "password": "input[type='password']"
                    }
                }
            ) as resp:
                result = await resp.json()
                return {
                    "success": result.get("success", False),
                    "filled": result.get("fieldsFilled", [])
                }

    def _sign_request(self, data: Dict[str, Any]) -> str:
        """Sign request with agent's private key"""
        import hashlib
        import hmac

        message = json.dumps(data, sort_keys=True)
        signature = hmac.new(
            self.private_key.encode(),
            message.encode(),
            hashlib.sha256
        ).hexdigest()

        return signature


# Register tool with OpenClaw
def register_agentvault_tool(agent_config: Dict[str, Any]):
    """Register AgentVault as an OpenClaw tool"""

    return AgentVaultTool(
        agent_id=agent_config["agent_id"],
        agent_name=agent_config["agent_name"],
        private_key=agent_config["private_key"]
    )
```

### Step 2: Use in OpenClaw Agent

```python
# Example: OpenClaw agent ordering from Amazon

async def handle_order_request(message: str, tools: Dict[str, Any]):
    """
    User: "Order me a wireless mouse from Amazon"
    """

    # Extract intent
    intent = {
        "action": "order_product",
        "product": "wireless mouse",
        "platform": "amazon"
    }

    # Check if we have credentials
    agentvault = tools["agentvault"]

    cred_check = await agentvault.check_credential_availability("amazon.com")

    if not cred_check["available"]:
        return {
            "response": "I don't have access to your Amazon credentials. Please set up AgentVault first.",
            "requiresSetup": True
        }

    # Request access with explanation
    access = await agentvault.request_credential_access(
        domain="amazon.com",
        reason=f"Order '{intent['product']}' from Amazon as you requested",
        scope={
            "actions": ["autofill"],
            "duration": 600  # 10 minutes for shopping
        }
    )

    if not access["success"]:
        return {
            "response": "You denied access to Amazon credentials. I can't complete the order without them.",
            "error": access["error"]
        }

    # We have access! Proceed with browser automation
    browser = tools["browser"]

    # Navigate to Amazon
    await browser.navigate("https://www.amazon.com")

    # Trigger autofill for login
    await agentvault.autofill_credentials(
        session_id=access["sessionId"],
        url="https://www.amazon.com/ap/signin",
        selectors={
            "username": "#ap_email",
            "password": "#ap_password"
        }
    )

    # Continue with shopping...
    await browser.click("input[type='submit']")  # Submit login
    await browser.wait_for_navigation()

    # Search for product
    await browser.type("#twotabsearchtextbox", intent["product"])
    await browser.click("#nav-search-submit-button")

    # ... rest of order flow

    return {
        "response": f"I've logged into your Amazon account and found '{intent['product']}'. Here are the options...",
        "products": [...]
    }
```

### Step 3: OpenClaw Configuration

```yaml
# openclaw/config.yaml

agents:
  - id: "shopping-assistant"
    name: "Shopping Agent"
    capabilities:
      - browser_automation
      - credential_access  # NEW!

    tools:
      - name: "browser"
        type: "playwright"
        config:
          headless: false

      - name: "agentvault"  # NEW!
        type: "credential_provider"
        config:
          agentId: "openclaw-shopping-assistant-v1"
          agentName: "OpenClaw Shopping Assistant"
          privateKey: "${AGENT_PRIVATE_KEY}"
          vaultUrl: "http://localhost:3456"

    policies:
      - type: "spending_limit"
        services:
          amazon: 200  # $200/month
          instacart: 500  # $500/month

channels:
  - type: "whatsapp"
    enabled: true
  - type: "telegram"
    enabled: true
```

---

## User Experience Flow

### 1. Initial Setup

```
User (via WhatsApp): "Order bananas from Instacart"

OpenClaw Agent: "To order from Instacart, I need access to your
                 Instacart credentials.

                 AgentVault will ask for your approval.

                 [Requesting access...]"

AgentVault (shows modal on user's device):
┌────────────────────────────────────────┐
│  🔐 Credential Access Request          │
│                                        │
│  OpenClaw Shopping Assistant wants to: │
│  • Access: Instacart login             │
│  • Reason: Order bananas as requested  │
│  • Duration: 10 minutes                │
│                                        │
│  OpenClaw will NOT see your password   │
│                                        │
│  [ Deny ]              [ Allow ]       │
└────────────────────────────────────────┘

User: [Clicks Allow]

OpenClaw Agent: "✓ Access granted! Logging into Instacart...

                 Found bananas:
                 1. Organic Bananas (2 lbs) - $3.99
                 2. Cavendish Bananas (3 lbs) - $2.49

                 Which would you like?"

User: "Option 1"

OpenClaw Agent: "Adding to cart... Ready to checkout?"

User: "Yes"

AgentVault (spending check):
┌────────────────────────────────────────┐
│  ⚠️ Confirm Purchase                    │
│                                        │
│  OpenClaw wants to purchase:           │
│  • Organic Bananas (2 lbs) - $3.99    │
│                                        │
│  Your limits:                          │
│  • This month: $3.99 / $500.00        │
│  • Orders today: 1 / 3                │
│                                        │
│  [ Deny ]              [ Approve ]     │
└────────────────────────────────────────┘

User: [Clicks Approve]

OpenClaw Agent: "✓ Order placed! Delivery tomorrow 10am-12pm"
```

### 2. Subsequent Orders (Same Session)

```
User (via Telegram this time): "Also get milk"

OpenClaw Agent: "Adding milk to your Instacart order...

                 (Still have access from earlier - no need to
                  ask again)

                 Found:
                 1. Whole Milk (1 gal) - $4.99

                 Adding to cart... Done! ✓"
```

---

## Benefits of Integration

### For OpenClaw Users:
1. **Secure credential access** - No hardcoded passwords
2. **Multi-platform support** - Works with 1Password, Bitwarden, browser
3. **Spending controls** - Set limits per service
4. **Transparent activity** - See what agents accessed

### For AgentVault:
1. **Real-world agent platform** - OpenClaw is production-ready
2. **Multiple channels** - WhatsApp, Telegram, etc. all benefit
3. **Local-first validation** - Proves concept works offline
4. **Open source synergy** - Both projects benefit

### For Developers:
1. **Simple API** - Just 3 methods: check, request, autofill
2. **Tool pattern** - Fits OpenClaw's architecture
3. **Async-native** - Python asyncio support
4. **Well-documented** - Clear integration path

---

## Technical Details

### Communication Protocol

```typescript
// AgentVault exposes local HTTP API
interface AgentVaultAPI {
  // Check if credentials exist (no approval needed)
  GET /api/check-credentials?domain=amazon.com
  Response: {
    hasCredentials: boolean,
    source: "1password" | "bitwarden" | "browser"
  }

  // Request access (shows user approval modal)
  POST /api/request-access
  Body: {
    agentId: string,
    agentName: string,
    signature: string,
    domain: string,
    reason: string,
    scope: {
      actions: string[],
      duration: number
    }
  }
  Response: {
    approved: boolean,
    sessionId?: string,
    context?: {
      domain: string,
      hasCredentials: boolean,
      canAutofill: boolean,
      username: string  // shown, password NOT shown
    },
    expiresAt?: string
  }

  // Trigger autofill (requires active session)
  POST /api/autofill
  Body: {
    sessionId: string,
    url: string,
    selectors: {
      username: string,
      password: string
    }
  }
  Response: {
    success: boolean,
    fieldsFilled: string[]
  }
}
```

### Security Flow

```
1. OpenClaw agent needs credentials
   ↓
2. Calls AgentVault.request_access() with signed request
   ↓
3. AgentVault verifies agent signature
   ↓
4. AgentVault shows approval modal to user
   ↓
5. User reviews request and approves/denies
   ↓
6. If approved: AgentVault creates time-limited session
   ↓
7. OpenClaw receives session ID (NOT password)
   ↓
8. OpenClaw calls autofill() with session ID
   ↓
9. AgentVault checks session validity and policy limits
   ↓
10. AgentVault fills form fields via DOM injection
    ↓
11. OpenClaw continues automation (never saw password)
```

---

## Installation & Setup

### 1. Install AgentVault

```bash
# Install AgentVault client
npm install -g @agentvault/cli

# Start AgentVault server (local)
agentvault start

# Configure password manager
agentvault config --provider onepassword
```

### 2. Generate Agent Key Pair

```bash
# Generate keys for OpenClaw agent
agentvault keygen \
  --agent-id "openclaw-shopping-v1" \
  --output ./openclaw-agent-keys.json

# Outputs:
# {
#   "publicKey": "0x7a9f4e8b2c1d...",
#   "privateKey": "0x1a2b3c4d5e6f..."
# }
```

### 3. Configure OpenClaw

```bash
# Add to OpenClaw config
cd ~/openclaw

# Set environment variable
export AGENT_PRIVATE_KEY="0x1a2b3c4d5e6f..."

# Update config.yaml (add agentvault tool)
vim config.yaml
```

### 4. Authorize Agent in AgentVault

```bash
# Open AgentVault UI
agentvault ui

# Navigate to: Settings → Authorize Agent
# Enter agent details:
#   - Agent ID: openclaw-shopping-v1
#   - Name: OpenClaw Shopping Assistant
#   - Public Key: 0x7a9f4e8b2c1d...
#   - Services: Instacart, Amazon
#   - Limits: $500/month Instacart, $200/month Amazon
```

### 5. Test Integration

```bash
# Test from OpenClaw
cd ~/openclaw
python test_agentvault_integration.py

# Should show:
# ✓ AgentVault connection successful
# ✓ Credential check working
# ✓ Access request working (check UI for approval)
# ✓ Autofill working
```

---

## Example Use Cases

### 1. Shopping Assistant
```
User: "Buy coffee from Instacart"
→ Agent uses AgentVault to access Instacart login
→ Places order with user approval
→ Monthly report shows spending
```

### 2. Travel Booking
```
User: "Book flight to NYC"
→ Agent accesses airline website credentials
→ Searches flights
→ Books with user confirmation
→ Spending tracked against travel budget
```

### 3. Bill Payment
```
User: "Pay electricity bill"
→ Agent accesses utility company login
→ Checks bill amount
→ Pays if under limit, otherwise asks user
→ Activity logged in AgentVault
```

### 4. Form Filling
```
User: "Fill out job application at company.com"
→ Agent requests access to generic form data
→ Fills personal info from AgentVault
→ User reviews before submitting
```

---

## Roadmap

### Phase 1: Basic Integration (Week 1-2)
- [ ] AgentVault local server
- [ ] OpenClaw tool implementation
- [ ] Basic approval flow
- [ ] 1Password adapter

### Phase 2: Enhanced Features (Week 3-4)
- [ ] Spending limits enforcement
- [ ] Multiple password manager support
- [ ] Activity logging
- [ ] Browser extension for better UX

### Phase 3: Production Ready (Week 5-6)
- [ ] Security audit
- [ ] Documentation
- [ ] Example agents
- [ ] Monthly reports

### Phase 4: Community (Week 7-8)
- [ ] Open source both projects
- [ ] Integration guide
- [ ] Video tutorials
- [ ] Community support

---

## Contributing

Both projects welcome contributions:

- **OpenClaw**: https://github.com/openclaw/openclaw
- **AgentVault**: https://github.com/yourusername/agentvault (coming soon!)

Integration maintained jointly by both communities.

---

## Questions?

- **AgentVault**: feedback@agentvault.io
- **OpenClaw**: https://github.com/openclaw/openclaw/discussions
- **Integration**: Open an issue in either repo with `[integration]` tag
