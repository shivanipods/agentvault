# How to Integrate AgentVault with Your Fo Agent

## 📋 Simple 3-Step Guide

### Step 1: Copy These Two Functions to Your Fo Agent

Add these to your Fo agent code (e.g., `Fo/src/utils.py` or `Fo/agent.py`):

```python
import requests

AGENTVAULT_API = "http://localhost:3456/api"
AGENT_ID = "fo-agent"
AGENT_NAME = "Fo Assistant"

def get_credentials(service_name):
    """Get credentials from AgentVault"""
    response = requests.get(
        f"{AGENTVAULT_API}/context/{service_name}",
        headers={
            "X-Agent-Id": AGENT_ID,
            "X-Agent-Name": AGENT_NAME
        }
    )
    return response.json()

def report_action(service, action_type, amount=None, items=None, outcome=None):
    """Report action to AgentVault"""
    payload = {
        "service": service,
        "action": action_type,
        "success": True
    }
    if amount:
        payload["amount"] = amount
        payload["currency"] = "USD"
    if items:
        payload["items"] = items
    if outcome:
        payload["outcome"] = outcome

    requests.post(
        f"{AGENTVAULT_API}/actions/report",
        headers={
            "Content-Type": "application/json",
            "X-Agent-Id": AGENT_ID,
            "X-Agent-Name": AGENT_NAME
        },
        json=payload
    )
```

### Step 2: Replace Your Credential Code

**BEFORE (your old code):**
```python
def shop_on_instacart():
    username = os.getenv("INSTACART_USER")
    password = os.getenv("INSTACART_PASS")
    # ... your shopping code
```

**AFTER (with AgentVault):**
```python
def shop_on_instacart():
    creds = get_credentials("Instacart")
    username = creds['username']
    # Password stays secure in AgentVault
    # ... your shopping code
```

### Step 3: Report Actions

Whenever your agent does something important, report it:

```python
def shop_on_instacart():
    creds = get_credentials("Instacart")

    # Your shopping code here...
    total = place_order(items)

    # Report what happened
    report_action(
        service="Instacart",
        action_type="purchase",
        amount=total,
        items=["Bananas", "Milk"],
        outcome="Order delivered"
    )
```

## 🎯 Real Example

Here's what it looks like in your actual Fo agent:

```python
# In your Fo agent's shopping function

def autonomous_grocery_shopping():
    """Fo agent shops for groceries"""

    # 1. Get credentials from AgentVault
    creds = get_credentials("Instacart")
    print(f"Shopping as: {creds['username']}")

    # 2. Your existing Fo code to shop
    items_bought = [
        {"name": "Organic Bananas", "price": 3.99},
        {"name": "Almond Milk", "price": 4.49}
    ]

    total = sum(item['price'] for item in items_bought)

    # 3. Place the order (your existing code)
    order_id = place_instacart_order(items_bought)

    # 4. Report to AgentVault
    report_action(
        service="Instacart",
        action_type="purchase",
        amount=total,
        items=[item['name'] for item in items_bought],
        outcome=f"Order {order_id} placed successfully"
    )

    return order_id
```

## 📊 View Results

1. Open AgentVault desktop app
2. Click **Analytics** tab
3. See:
   - **Fo Assistant** listed as active agent
   - All purchases with amounts
   - What was bought
   - Total spending

## 🧪 Test It First

Before modifying your Fo agent:

```bash
cd /Users/shivanipoddar/agentvault/examples
python3 fo-agent-example.py
```

This will show you exactly how it works!

## ❓ Where to Add This in Your Fo Agent

Common places:
- `Fo/src/credentials.py` - Add get_credentials()
- `Fo/src/actions.py` - Add report_action()
- `Fo/agent.py` - Use them in your main agent logic

## 💡 Key Points

1. **Password never exposed** - Your Fo agent only sees the username
2. **Automatic tracking** - Every action logged in AgentVault
3. **Two functions** - That's all you need: `get_credentials()` and `report_action()`
4. **Works locally** - No cloud, everything on your machine

## Need Help?

The working example is at:
`/Users/shivanipoddar/agentvault/examples/fo-agent-example.py`

Just copy the functions and use them in your Fo agent!
