/**
 * Test AgentVault integration with OpenClaw
 */

const skill = require('./agentvault-skill');

async function testIntegration() {
  console.log('🦞 Testing OpenClaw + AgentVault Integration\n');

  try {
    // Test 1: Get credentials
    console.log('1️⃣ Getting Instacart credentials...');
    const creds = await skill.getCredentials('Instacart');
    console.log(`   ✓ Username: ${creds.username}`);
    console.log(`   ✓ Has credentials: ${creds.has_credentials}`);
    console.log(`   ✓ Source: ${creds.source}\n`);

    // Test 2: Simulate a purchase
    console.log('2️⃣ Simulating grocery purchase...');
    const items = [
      { name: 'Organic Bananas', price: 3.99 },
      { name: 'Almond Milk', price: 4.49 },
      { name: 'Whole Wheat Bread', price: 3.29 }
    ];

    const order = await skill.shopOnInstacart(items);
    console.log(`   ✓ Order ID: ${order.orderId}`);
    console.log(`   ✓ Total: $${order.total}`);
    console.log(`   ✓ Status: ${order.status}`);
    console.log(`   ✓ Delivery: ${order.deliveryTime}\n`);

    // Test 3: Update delivery
    console.log('3️⃣ Updating delivery window...');
    const update = await skill.updateDelivery('Instacart', '5-7pm');
    console.log(`   ✓ Updated to: ${update.newWindow}\n`);

    console.log('✅ All tests passed!');
    console.log('\n📊 Check AgentVault analytics at http://localhost:1420');

  } catch (error) {
    console.error('❌ Test failed:', error.message);
    process.exit(1);
  }
}

testIntegration();
