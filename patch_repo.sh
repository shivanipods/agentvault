#!/bin/bash
# Remove empty lines created by previous replacement
sed -i '/^[[:space:]]*$/d' agentvault-app/src-tauri/src/db/repository.rs
