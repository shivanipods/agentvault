#!/usr/bin/env node

/**
 * Mock Data Generator for AgentVault
 *
 * Generates realistic spending data across multiple agents and services
 * for demo and screenshot purposes.
 */

const API_BASE = 'http://localhost:3456';

// Mock agents - OpenClaw and Fo Agent
const AGENTS = [
  { id: 'openclaw-agent', name: 'OpenClaw Assistant' },
  { id: 'fo-agent', name: 'Fo Agent' }
];

// Mock services and actions
const SERVICES = {
  'Instacart': [
    { action: 'purchase', items: ['Organic Milk', 'Whole Wheat Bread', 'Free Range Eggs'], amount: 24.50 },
    { action: 'purchase', items: ['Fresh Salmon', 'Asparagus', 'Brown Rice'], amount: 45.80 },
    { action: 'purchase', items: ['Greek Yogurt', 'Blueberries', 'Granola', 'Honey'], amount: 32.40 },
    { action: 'purchase', items: ['Chicken Breast', 'Bell Peppers', 'Onions', 'Garlic'], amount: 28.90 },
    { action: 'purchase', items: ['Avocados', 'Tomatoes', 'Cilantro', 'Lime'], amount: 15.60 }
  ],
  'DoorDash': [
    { action: 'order', items: ['Chicken Tikka Masala', 'Garlic Naan', 'Mango Lassi'], amount: 38.75 },
    { action: 'order', items: ['California Roll', 'Spicy Tuna Roll', 'Miso Soup'], amount: 42.30 },
    { action: 'order', items: ['Margherita Pizza', 'Caesar Salad'], amount: 29.50 },
    { action: 'order', items: ['Pad Thai', 'Spring Rolls', 'Thai Iced Tea'], amount: 35.80 }
  ],
  'Amazon': [
    { action: 'purchase', items: ['USB-C Cable (3-pack)', 'Laptop Stand'], amount: 45.99 },
    { action: 'purchase', items: ['Book: "Thinking, Fast and Slow"'], amount: 18.99 },
    { action: 'purchase', items: ['Wireless Mouse', 'Mousepad'], amount: 34.50 },
    { action: 'purchase', items: ['Coffee Beans (2lb)', 'Coffee Filters'], amount: 28.75 }
  ],
  'Uber': [
    { action: 'ride', items: ['Home to Airport'], amount: 45.20 },
    { action: 'ride', items: ['Downtown to Office'], amount: 18.50 },
    { action: 'ride', items: ['Restaurant to Home'], amount: 22.80 }
  ],
  'Netflix': [
    { action: 'subscription', items: ['Premium Plan - Monthly'], amount: 22.99 }
  ],
  'Spotify': [
    { action: 'subscription', items: ['Premium Individual - Monthly'], amount: 10.99 }
  ]
};

// Generate random timestamp within last 30 days
function randomTimestamp() {
  const now = Date.now();
  const thirtyDaysAgo = now - (30 * 24 * 60 * 60 * 1000);
  return new Date(thirtyDaysAgo + Math.random() * (now - thirtyDaysAgo));
}

// Make API call to report action
async function reportAction(agent, service, actionData) {
  try {
    const response = await fetch(`${API_BASE}/api/actions/report`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-Agent-Id': agent.id,
        'X-Agent-Name': agent.name
      },
      body: JSON.stringify({
        service: service,
        action: actionData.action,
        success: Math.random() > 0.05, // 95% success rate
        amount: actionData.amount,
        currency: 'USD',
        items: actionData.items,
        outcome: `${actionData.action} completed successfully`,
        metadata: {
          timestamp: randomTimestamp().toISOString(),
          generated: true
        }
      })
    });

    if (!response.ok) {
      throw new Error(`HTTP ${response.status}: ${await response.text()}`);
    }

    return await response.json();
  } catch (error) {
    console.error(`❌ Failed to report action:`, error.message);
    return null;
  }
}

// Generate mock data
async function generateMockData() {
  console.log('🎭 AgentVault Mock Data Generator\n');
  console.log('📊 Generating realistic spending data...\n');

  let successCount = 0;
  let totalAmount = 0;

  // Generate actions for OpenClaw and Fo Agent
  for (const service of Object.keys(SERVICES)) {
    const actions = SERVICES[service];

    // Each agent does 2-3 actions per service
    for (const agent of AGENTS) {
      const numActions = Math.floor(Math.random() * 2) + 2;

      for (let i = 0; i < numActions; i++) {
        const action = actions[Math.floor(Math.random() * actions.length)];

        console.log(`📝 ${agent.name} → ${service} (${action.action}): $${action.amount}`);

        const result = await reportAction(agent, service, action);
        if (result) {
          successCount++;
          totalAmount += action.amount;
        }

        // Small delay to avoid overwhelming the API
        await new Promise(resolve => setTimeout(resolve, 100));
      }
    }
  }

  console.log('\n✅ Mock data generation complete!');
  console.log(`📊 Generated ${successCount} actions`);
  console.log(`💰 Total spending: $${totalAmount.toFixed(2)}`);
  console.log(`\n🌐 View analytics: http://localhost:1420`);
  console.log(`📡 API summary: ${API_BASE}/api/analytics/summary`);
}

// Check if API is running
async function checkAPI() {
  try {
    const response = await fetch(`${API_BASE}/api/health`);
    if (!response.ok) throw new Error('API not healthy');
    return true;
  } catch (error) {
    console.error('❌ AgentVault API is not running on http://localhost:3456');
    console.error('   Start the app first: cd agentvault-app && npm run tauri dev\n');
    return false;
  }
}

// Main execution
(async () => {
  if (await checkAPI()) {
    await generateMockData();
  } else {
    process.exit(1);
  }
})();
