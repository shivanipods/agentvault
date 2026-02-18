## 2025-05-22 - Missing Environment Dependencies for Testing

**Learning:** The `tauri` crate pulls in GTK/GLib dependencies which are missing in the sandbox environment by default. This prevents `cargo test` and `cargo check` from running successfully on the backend code if they depend on `tauri`.
**Action:** When working on backend logic that depends on `tauri`, ensure system dependencies like `libglib2.0-dev`, `libgtk-3-dev`, `libsoup-3.0-dev`, `libjavascriptcoregtk-4.1-dev`, and `libwebkit2gtk-4.1-dev` are installed in the environment before running tests. Alternatively, structure the code to decouple backend logic from UI-specific crates to allow headless testing.
