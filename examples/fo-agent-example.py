"""
AgentVault Integration Example for Fo Agent
Copy this code into your Fo agent wherever it needs credentials
"""

import requests
import json

# AgentVault API configuration
AGENTVAULT_API = "http://localhost:3456/api"
AGENT_ID = "fo-agent"
AGENT_NAME = "Fo Assistant"

def get_credentials(service_name):
    """
    Get credentials from AgentVault (password hidden, only username returned)

    Example:
        creds = get_credentials("Instacart")
        print(creds['username'])  # 'user@example.com'
        # Password is NOT included for security
    """
    response = requests.get(
        f"{AGENTVAULT_API}/context/{service_name}",
        headers={
            "X-Agent-Id": AGENT_ID,
            "X-Agent-Name": AGENT_NAME
        }
    )

    if response.status_code == 200:
        return response.json()
    else:
        raise Exception(f"Failed to get credentials: {response.text}")

def report_action(service, action_type, amount=None, items=None, outcome=None):
    """
    Report an action to AgentVault for tracking

    Example:
        report_action(
            service="Instacart",
            action_type="purchase",
            amount=89.12,
            items=["Milk", "Bread", "Eggs"],
            outcome="Order delivered successfully"
        )
    """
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

    response = requests.post(
        f"{AGENTVAULT_API}/actions/report",
        headers={
            "Content-Type": "application/json",
            "X-Agent-Id": AGENT_ID,
            "X-Agent-Name": AGENT_NAME
        },
        json=payload
    )

    return response.json()

# ============================================
# EXAMPLE 1: Shopping task
# ============================================

def shop_for_groceries(items_to_buy):
    """Example: Your Fo agent shops on Instacart"""

    # Step 1: Get credentials from AgentVault
    creds = get_credentials("Instacart")
    print(f"✓ Using account: {creds['username']}")

    # Step 2: Use credentials to shop (your existing Fo code here)
    # In your real agent, this would be browser automation or API calls
    total_spent = sum(item['price'] for item in items_to_buy)

    # Simulate placing order
    order_id = f"ORD-{int(time.time())}"

    # Step 3: Report the action to AgentVault
    report_action(
        service="Instacart",
        action_type="purchase",
        amount=total_spent,
        items=[item['name'] for item in items_to_buy],
        outcome=f"Order {order_id} placed. Delivery scheduled."
    )

    print(f"✓ Order placed: ${total_spent}")
    return order_id

# ============================================
# EXAMPLE 2: Login task
# ============================================

def login_to_service(service_name):
    """Example: Your Fo agent logs into a service"""

    # Get credentials
    creds = get_credentials(service_name)

    # Use credentials to login (your existing Fo code)
    # success = your_login_function(creds['username'], ...)

    # Report the login
    report_action(
        service=service_name,
        action_type="login",
        outcome="Successfully logged in"
    )

    print(f"✓ Logged into {service_name}")

# ============================================
# HOW TO USE IN YOUR FO AGENT
# ============================================

"""
1. Copy the get_credentials() and report_action() functions above

2. In your Fo agent code, wherever you need credentials:

   OLD CODE:
   username = os.getenv("INSTACART_USER")
   password = os.getenv("INSTACART_PASS")

   NEW CODE:
   creds = get_credentials("Instacart")
   username = creds['username']
   # Password stays in AgentVault, never exposed

3. After any important action, report it:

   report_action(
       service="Instacart",
       action_type="purchase",
       amount=127.50,
       items=["Groceries"],
       outcome="Order delivered"
   )

4. View analytics in AgentVault desktop app → Analytics tab
"""

# ============================================
# TEST IT
# ============================================

if __name__ == "__main__":
    import time

    print("🤖 Testing Fo Agent + AgentVault\n")

    # Test 1: Get credentials
    print("1. Getting Instacart credentials...")
    creds = get_credentials("Instacart")
    print(f"   ✓ Username: {creds['username']}")
    print(f"   ✓ Source: {creds['source']}\n")

    # Test 2: Simulate shopping
    print("2. Shopping for groceries...")
    items = [
        {"name": "Bananas", "price": 3.99},
        {"name": "Milk", "price": 4.49},
        {"name": "Bread", "price": 3.29}
    ]
    order_id = shop_for_groceries(items)
    print(f"   ✓ Order: {order_id}\n")

    print("✅ Done! Check AgentVault analytics at http://localhost:1420")
