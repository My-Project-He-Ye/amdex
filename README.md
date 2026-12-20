# AMDEX

Premium multi-agent AI workspace for Windows — Tauri 2 + Rust + React.

AMDEX is a derivative work of [Multi-Agent Account Manager (Diehao / 叠号)](https://github.com/ldjx7/multi-agent-account-manager) by ldjx7, used under the Apache License 2.0. See `NOTICE` for attribution. AMDEX retains and improves the original's legitimate capabilities (multi-agent orchestration, MCP bridge, Computer Use with approvals, Global Notebook, encrypted sync, browser companion) and rebuilds the product around official provider APIs with a premium Soft Light 3D interface.

## Status
Foundation milestone in progress: premium UI shell, official provider layer (OpenAI, Gemini, Anthropic, OpenRouter, Ollama), agent orchestration, cost tracking, Windows CI installers (.exe NSIS + .msi).

## Development
```bash
npm ci
npm run tauri dev      # desktop dev
npm run build          # frontend build
cargo test --manifest-path src-tauri/Cargo.toml
```

## License
Apache-2.0. Original project © ldjx7 and contributors. AMDEX modifications © AMDEX contributors.
