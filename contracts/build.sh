#!/bin/bash
# Compila y prueba el contrato dentro de WSL (copia a disco Linux por velocidad)
set -e
source ~/.cargo/env 2>/dev/null || true; export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
SRC="$(cd "$(dirname "$0")" && pwd)"
rm -rf ~/tesoreria-contracts/treasury-* ~/tesoreria-contracts/Cargo.toml
mkdir -p ~/tesoreria-contracts && cp -r "$SRC/Cargo.toml" "$SRC/treasury-guard" "$SRC/treasury-mainnet" "$SRC/treasury-mainnet-ops" ~/tesoreria-contracts/
cd ~/tesoreria-contracts
cargo test --workspace
stellar contract build --quiet 2>&1 | tail -5 || stellar contract build
mkdir -p "$SRC/../state" && cp target/wasm32v1-none/release/treasury_guard.wasm "$SRC/../state/"
ls -la "$SRC/../state/treasury_guard.wasm"
