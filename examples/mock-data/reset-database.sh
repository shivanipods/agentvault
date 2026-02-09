#!/bin/bash

# Reset AgentVault Database
# Clears all analytics and action data for a fresh start

DB_PATH="$HOME/Library/Application Support/agentvault/agentvault.db"

echo "🔄 AgentVault Database Reset"
echo ""

if [ -f "$DB_PATH" ]; then
    echo "📁 Found database at: $DB_PATH"
    read -p "⚠️  Are you sure you want to delete all data? (y/N) " -n 1 -r
    echo ""

    if [[ $REPLY =~ ^[Yy]$ ]]; then
        rm "$DB_PATH"
        rm "${DB_PATH}-shm" 2>/dev/null
        rm "${DB_PATH}-wal" 2>/dev/null
        echo "✅ Database deleted!"
        echo ""
        echo "Next steps:"
        echo "1. Restart AgentVault app"
        echo "2. Database will be recreated empty"
        echo "3. Run generate-mock-data.js to populate"
    else
        echo "❌ Cancelled - no data was deleted"
    fi
else
    echo "❌ Database not found at: $DB_PATH"
    echo "   The database is created when you first run the app."
fi
