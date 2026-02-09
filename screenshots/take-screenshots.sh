#!/bin/bash

echo "📸 AgentVault Screenshot Tool"
echo ""
echo "Instructions:"
echo "1. Make sure AgentVault app is visible on screen"
echo "2. Navigate to the tab you want to capture"
echo "3. This script will capture after 3 seconds"
echo ""

# Create screenshots directory
mkdir -p screenshots

# Overview
echo "📍 Position the OVERVIEW tab and press Enter..."
read
echo "Capturing in 3 seconds..."
sleep 3
screencapture -x screenshots/01-overview.png
echo "✅ Saved: screenshots/01-overview.png"
echo ""

# Password Managers
echo "📍 Switch to PASSWORD MANAGERS tab and press Enter..."
read
echo "Capturing in 3 seconds..."
sleep 3
screencapture -x screenshots/02-password-managers.png
echo "✅ Saved: screenshots/02-password-managers.png"
echo ""

# Analytics
echo "📍 Switch to ANALYTICS tab and press Enter..."
read
echo "Capturing in 3 seconds..."
sleep 3
screencapture -x screenshots/03-analytics.png
echo "✅ Saved: screenshots/03-analytics.png"
echo ""

echo "🎉 All screenshots captured!"
echo "📁 Location: $(pwd)/screenshots/"
