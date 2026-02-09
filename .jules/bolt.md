## BOLT'S JOURNAL

## 2025-02-18 - CLI Adapter Latency
**Learning:** Adapters relying on external CLIs (like 1Password 'op') introduce significant latency due to process startup and IPC. Fetching details for multiple items in parallel on startup (N+1) causes UI freezes and excessive log entries.
**Action:** Always prefer lazy loading for item details when using external CLI adapters. Defer expensive fetches until the user explicitly requests the view.
