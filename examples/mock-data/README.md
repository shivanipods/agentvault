# Mock Data Generator

Generate realistic spending data for AgentVault screenshots and demos.

## Quick Start

```bash
# 1. Start AgentVault app
cd agentvault-app
npm run tauri dev

# 2. In another terminal, generate mock data
cd examples/mock-data
node generate-mock-data.js
```

## What It Does

Creates realistic spending data:

- **Agents**: OpenClaw Assistant, Fo Agent
- **Services**: Instacart, DoorDash, Amazon, Uber, Netflix, Spotify
- **Actions**: 25-40 purchases, orders, subscriptions with realistic amounts

## Mock Data Includes

### Instacart
- Grocery orders ($15-45)
- Fresh produce, proteins, dairy

### DoorDash
- Restaurant deliveries ($29-42)
- Various cuisines

### Amazon
- Electronics, books ($18-45)
- Office supplies

### Uber
- Rides to airport, office, home ($18-45)

### Subscriptions
- Netflix Premium: $22.99/month
- Spotify Premium: $10.99/month

## View Results

After generation:
- Open AgentVault app → **Analytics** tab
- See spending by agent, service, and time period
- View detailed action logs

## Reset Database

To clear all data and start fresh:

```bash
# Stop the app, then:
rm ~/Library/Application\ Support/agentvault/agentvault.db

# Restart the app - database will be recreated empty
```

## API Endpoints Used

The script calls:
- `POST /api/actions/report` - Report each spending action
- `GET /api/health` - Check if API is running

All data is timestamped randomly within the last 30 days for realistic analytics charts.
