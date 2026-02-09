/**
 * AgentVault Skill for OpenClaw
 * Secure credential access for AI agents
 */

const AGENTVAULT_API = 'http://localhost:3456/api';
const AGENT_ID = 'openclaw-agent';
const AGENT_NAME = 'OpenClaw Assistant';

/**
 * Get credential context (safe for agents - no password exposed)
 */
async function getCredentials(service) {
  const response = await fetch(`${AGENTVAULT_API}/context/${encodeURIComponent(service)}`, {
    headers: {
      'X-Agent-Id': AGENT_ID,
      'X-Agent-Name': AGENT_NAME
    }
  });

  if (!response.ok) {
    throw new Error(`Failed to get credentials for ${service}`);
  }

  return await response.json();
}

/**
 * Report an action (e.g., purchase, login, etc.)
 */
async function reportAction(action) {
  const response = await fetch(`${AGENTVAULT_API}/actions/report`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'X-Agent-Id': AGENT_ID,
      'X-Agent-Name': AGENT_NAME
    },
    body: JSON.stringify(action)
  });

  if (!response.ok) {
    console.error('Failed to report action to AgentVault');
  }

  return await response.json();
}

/**
 * Example: Shop on Instacart
 */
async function shopOnInstacart(items) {
  // 1. Get credentials from AgentVault
  const creds = await getCredentials('Instacart');
  console.log(`✓ Using account: ${creds.username}`);

  // 2. Perform the actual shopping (simulated)
  const orderTotal = items.reduce((sum, item) => sum + item.price, 0);

  // Simulate API call to Instacart
  // In reality, this would use the credentials to authenticate
  const orderResult = {
    orderId: `ORD-${Date.now()}`,
    total: orderTotal,
    status: 'confirmed',
    deliveryTime: '2-4pm tomorrow'
  };

  // 3. Report the action to AgentVault for tracking
  await reportAction({
    service: 'Instacart',
    action: 'purchase',
    success: true,
    amount: orderTotal,
    currency: 'USD',
    items: items.map(i => i.name),
    outcome: `Order ${orderResult.orderId} placed. Delivery: ${orderResult.deliveryTime}`
  });

  return orderResult;
}

/**
 * Example: Update delivery window
 */
async function updateDelivery(service, newWindow) {
  const creds = await getCredentials(service);

  // Simulate updating delivery
  await reportAction({
    service: service,
    action: 'update_delivery',
    success: true,
    outcome: `Changed delivery window to ${newWindow}`
  });

  return { success: true, newWindow };
}

// Export tools for OpenClaw
module.exports = {
  getCredentials,
  reportAction,
  shopOnInstacart,
  updateDelivery,

  // Tool definitions for OpenClaw
  tools: [
    {
      name: 'agentvault_get_credentials',
      description: 'Get credential context from AgentVault for a service',
      inputSchema: {
        type: 'object',
        properties: {
          service: {
            type: 'string',
            description: 'Service name (e.g., Instacart, Amazon)'
          }
        },
        required: ['service']
      },
      handler: async ({ service }) => getCredentials(service)
    },
    {
      name: 'agentvault_report_action',
      description: 'Report an action to AgentVault for tracking and analytics',
      inputSchema: {
        type: 'object',
        properties: {
          service: { type: 'string' },
          action: { type: 'string', description: 'Action type: purchase, login, update, etc.' },
          amount: { type: 'number', description: 'Optional: transaction amount' },
          items: { type: 'array', items: { type: 'string' }, description: 'Optional: items purchased' },
          outcome: { type: 'string', description: 'Optional: result description' }
        },
        required: ['service', 'action']
      },
      handler: async (params) => reportAction({
        ...params,
        success: true
      })
    }
  ]
};
