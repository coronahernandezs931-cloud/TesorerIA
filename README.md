# TesorerIA

> **Let AI agents pay suppliers for small businesses in Mexico, within on-chain Soroban rules no agent can bypass.**

[![Live App](https://img.shields.io/badge/Live_App-tesoreria.lat-0f766e?style=flat-square)](https://tesoreria.lat)
[![Mainnet Docs](https://img.shields.io/badge/Stellar_Mainnet-docs%2Fmainnet.md-2563eb?style=flat-square)](docs/mainnet.md)
[![Anti-Fraud Simulator](https://img.shields.io/badge/Anti--Fraud_Simulator-tesoreria.lat%2Freto-b45309?style=flat-square)](https://tesoreria.lat/reto)
[![Soroban Tests](https://img.shields.io/badge/Soroban_Tests-26_passing_%7C_0_warnings-15803d?style=flat-square)](contracts/)

**[Read in English](#-overview-english)** · **[Leer en Español](#-resumen-español)**

---

## 🌐 Overview (English)

Small and mid-sized businesses (SMBs) in Mexico lose money and hours every week to manual supplier payments, duplicate XML invoices (*CFDI 4.0*), tax-blacklisted shell vendors (*SAT Art. 69-B*), and social-engineering "we changed our bank account" fraud. Giving an AI voice or workflow agent direct access to company funds speeds up operations—but a single prompt injection, speech-to-text error, or hallucination can drain a treasury.

**TesorerIA** separates **AI intent** from **financial execution** using **Stellar + Soroban**:
- **AI proposes, Soroban disposes:** Voice and automation agents can *request* supplier payments, inspect invoices, and prepare settlements, **never** bypass policy rules enforced on-chain by `TreasuryGuard`.
- **Mexican Fiscal Context Built In:** Parses official Mexican **CFDI 4.0 XML** invoices, locks each 36-character SAT fiscal `UUID` on-chain so an invoice can never be paid twice, and flags irregular bank/wallet change requests before a peso leaves.
- **Human-in-the-Loop Above Threshold:** Routine, whitelisted supplier invoices under policy limits settle automatically; high-value payments or supplier account changes freeze on-chain (`Pending`) until the business owner approves from their phone.

### 🔗 Live Links & Deployed Contracts

- **Live Production App & Voice Demo:** [**https://tesoreria.lat**](https://tesoreria.lat)
- **Live Anti-Fraud & Prompt-Injection Simulator:** [**https://tesoreria.lat/reto**](https://tesoreria.lat/reto) *(test how `TreasuryGuard` blocks unauthorized payment attempts)*
- **Mainnet Architecture & Verified Transactions:** [**`docs/mainnet.md`**](docs/mainnet.md) · [**https://tesoreria.lat/mainnet**](https://tesoreria.lat/mainnet)
- **SEP-1 (`stellar.toml`):** [**https://tesoreria.lat/.well-known/stellar.toml**](https://tesoreria.lat/.well-known/stellar.toml)
- **Demo Video (YouTube):** [**Watch TesorerIA Demo**](https://www.youtube.com/watch?v=trMrPiDqwtA)

| Network | Contract / Asset | Explorer (`stellar.expert`) | Source & Role |
|---|---|---|---|
| **Stellar Public Mainnet** | `TreasuryMainnet` | [`CDPDGQLX...IHBSHRS7`](https://stellar.expert/explorer/public/contract/CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7) | [`contracts/treasury-mainnet`](contracts/treasury-mainnet/src/lib.rs) — Supplier whitelist, per-tx cap, daily cap & CFDI anti-double-pay lock |
| **Stellar Public Mainnet** | `TreasuryMainnetOps` | [`CDBUJWHQ...HABQDLWC`](https://stellar.expert/explorer/public/contract/CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC) | [`contracts/treasury-mainnet-ops`](contracts/treasury-mainnet-ops/src/lib.rs) — Tax withholding split, batch disbursement & reserve sweep |
| **Stellar Testnet** | `TreasuryGuard` *(Live App)* | [`CBTYXTKM...JF4MDAF2`](https://stellar.expert/explorer/testnet/contract/CBTYXTKM3MQ47G4GG6U6YCDU5WHVPYLCSRC4NZY6SWWSNRVUJF4MDAF2) | Active vault wired to [`tesoreria.lat`](https://tesoreria.lat) & Tesa voice agent |
| **Stellar Testnet** | `TreasuryGuard` *(Extended)* | [`CCFOB4PW...WXY7WGB2`](https://stellar.expert/explorer/testnet/contract/CCFOB4PWZMTZZMWVZ5RP5YGJPKP57NF7W4OJHBXAPJ3INVIGWXY7WGB2) | [`contracts/treasury-guard`](contracts/treasury-guard/src/lib.rs) — Full policy vault (24 unit tests, reserve locks, circuit breaker, pre-IVA withholding) |
| **Stellar Testnet** | `MXNe` SAC | [`CCTXGBFW...W7GYRNOI`](https://stellar.expert/explorer/testnet/contract/CCTXGBFW57Y2YCZ5K22FAK5HRUECEQR47LSPAK7NUTPFQ5JRW7GYRNOI) | Stellar Asset Contract used by `TreasuryGuard` on Testnet |

### ✅ What Works Today vs. Transparent MVP Scope

#### Live & On-Chain Today
1. **Deterministic `TreasuryGuard` Policy Vault (Soroban):** Enforces supplier whitelist (`NotWhitelisted`), per-supplier transaction limit (`ExceedsTxLimit`), daily spending limit (`ExceedsDailyLimit`), owner approval threshold (`> 50,000` held as `Pending`), emergency vault pause (`VaultPaused`), solvency-protected reserve sweeps, credit-note netting, and pre-IVA (`tax_base`) tax withholding (`pay_with_withholding`).
2. **Cryptographic CFDI UUID Anti-Double-Pay Lock:** Every domestic invoice payment locks its SAT fiscal `UUID` in persistent Soroban contract storage (`DataKey::Invoice(uuid)`), deterministically rejecting re-submitted XMLs (`DuplicateInvoice`).
3. **Spanish Voice & Web AI Operator ("Tesa"):** Live bidirectional voice agent via Retell AI (`create_agent.py` + `server.py`) enabling operators to inspect cash flow, audit invoices, and trigger policy-checked supplier payments in natural Mexican Spanish—while guest/red-team callers on `/reto` cannot move funds.
4. **Mexican CFDI 4.0 XML Parser:** Reads real CFDI 4.0 XML structure (`demo_cfdi/`), extracting `Emisor`/`Receptor` RFCs, `TimbreFiscalDigital` UUID, `Serie`/`Folio`, subtotal, total, and currency, and blocking duplicate or blacklisted demo RFCs before execution.
5. **Cross-Border FX via Stellar DEX Path Payments:** Settles USD invoices for foreign suppliers (`MXNe → USDC`) atomically via `path_payment_strict_receive` against on-chain Stellar DEX liquidity.
6. **Supplier Account-Change Fraud Defense (`/aprobar`):** Flags unverified "we changed our bank account" requests (e.g., lookalike `@gmail.com` spoofing a supplier's corporate domain), surfaces direct phone verification for the supplier, and requires explicit director approval.

#### Transparent Note: What Is Simulated or Scoped Out Today
- **SAT Status & Art. 69-B Blacklist:** Real-time queries to the Mexican SAT web service and the full Art. 69-B *EFOS* blacklist are currently **simulated** using a local test fixture (`CFA190221R56`).
- **SPEI Fiat Banking Settlement:** The public demo settles test `MXNe` / `USDC` on Stellar Testnet (and bounded XLM transactions on Stellar Mainnet); **live Mexican SPEI bank wire settlement (CLABE / Banxico CEP) is simulated / out of scope** until connected via a regulated ramp or pre-SPEI batch workflow.
- **Demo Key Custody & Single Operator:** In the current hosted demo, `TreasuryGuard` uses a single `operator` key, cross-border DEX path payments sign outside the Soroban vault, and `/aprobar` signs owner approvals server-side—all directly addressed in our 30-day engineering roadmap below.

### 🚀 Next 30-Day Engineering Roadmap

1. **Multi-Agent Policies + Official MCP Server & Pre-Flight API**
   - Upgrade `TreasuryGuard` on Soroban (`DataKey::Agent(Address)` per-agent persistent storage entries) so an SMB owner registers multiple AI agents (voice, Claude/OpenAI via MCP, `x402`, n8n), each with independent per-payment caps, daily budgets, allowed supplier subsets, and instant on-chain revocation.
   - Replace `mock_all_auths()` with strict per-invocation Soroban authorization tests proving unregistered, revoked, and over-budget agents fail on-chain.
   - Ship an official **MCP Server + clean REST API (`/v1/guard/check`, `/v1/payments/request`) + webhooks** so external agents and ERPs can run pre-flight policy checks without going through Retell.
2. **Native Soroban `secp256r1` Passkey Mobile Owner & Accountant Approval**
   - Eliminate server-held owner keys by integrating **Soroban Custom Account (`__check_auth`) WebAuthn Passkeys (`secp256r1` signature verification)** in `/aprobar` with unprivileged fee-relayer submission, allowing business owners to sign approvals from their phone via FaceID/fingerprint with zero crypto browser extensions.
   - Add an optional **sequential 2-of-2 second approver role (Accountant)** for high-value or tax-flagged invoices alongside verified supplier account-change workflows.
3. **Real SAT / 69-B CFDI 4.0 Validation + Self-serve web Pre-SPEI Shadow Mode (/sombra)**
   - Upgrade CFDI 4.0 inspection (`MetodoPago` `PUE`/`PPD`, `TipoDeComprobante`, pre-IVA `SubTotal` withholding math) wired to SAT CFDI 4.0 status verification (with deterministic cached fallback fixtures for offline CI and reviewer testing) and the full official Art. 69-B blacklist.
   - Launch a **Self-serve web Pre-SPEI Shadow Mode (`/sombra`)** where Mexican SMBs and accountants upload real-format / anonymized CFDI 4.0 XML batches to audit what `TreasuryGuard v2` blocks on Stellar before releasing bank transfers—exporting standard bank dispersion & CONTPAQi-compatible CSV layouts.

### Ecosystem Recognition & Validation

- **BAF Mexico — *Ship It: Builder Challenge* (Nov 2026):** **Golden Ticket Winner** — built and shipped live Soroban policy contracts on Stellar Testnet and compact proof-of-execution vaults on Stellar Public Mainnet ([`docs/mainnet.md`](docs/mainnet.md) · [`ship-it-2026` branch](https://github.com/coronahernandezs931-cloud/TesorerIA/tree/ship-it-2026)).
- **Goya Hack 2026:** **1st Place (AI Track)** & **2nd Place (Content Track)** — conversational payment operations prototype evolved into TesorerIA's non-custodial Soroban architecture.
- **CANACINTRA Morelos Blockchain Summit (Nov 23, 2026 — Cuernavaca, Mexico):** Live demonstration and workflow validation session with local industrial SMB owners and public accountants on CFDI 4.0 duplicate-invoice locks and supplier bank-account spoofing defense.

### 🗂️ Repository Structure & Reproducible Build

```text
TesorerIA/
├── contracts/
│   ├── Cargo.toml              # Lean Soroban workspace (3 production-connected crates)
│   ├── treasury-guard/         # Core policy vault + 24 unit tests (src/lib.rs, src/test.rs)
│   ├── treasury-mainnet/       # Compact Stellar Mainnet supplier & CFDI guard
│   ├── treasury-mainnet-ops/   # Mainnet tax split, batch disbursement & reserve sweep
│   ├── build.sh                # Reproducible WSL/Linux test & WASM build script
│   └── deploy.sh               # Stellar Testnet deployment & SAC setup script
├── server.py                   # FastAPI backend: Soroban RPC, CFDI 4.0 parser, DEX FX, voice tools
├── create_agent.py             # Retell AI configuration & prompt rules for Tesa
├── modal_app.py                # Serverless deployment definition (Modal -> tesoreria.lat)
├── web/                        # Dashboard (index.html), mobile approval (aprobar.html), audit views
├── docs/mainnet.md             # Stellar Public Mainnet contracts, call paths & live tx hashes
├── demo_cfdi/                  # Sample CFDI 4.0 XML invoices (valid, duplicate UUID, 69-B vendor)
├── state/public_state.json     # Public Testnet addresses, contracts & demo catalog (no secrets)
└── herramientas/               # Local runner, Testnet setup, XML generator & E2E test suite
```

```bash
# 1. Run all Soroban contract unit tests & compile WASM (Linux / WSL)
bash contracts/build.sh
# -> 26 passed (24 treasury-guard + 1 treasury-mainnet + 1 treasury-mainnet-ops), 0 warnings

# 2. Run the web dashboard locally (read-only mode works without private keys)
pip install "stellar-sdk==17.*" "fastapi[standard]" requests
uvicorn server:api --port 8787
```

---

## 🇲🇽 Resumen (Español)

> **TesorerIA — Deja que tus agentes de IA paguen a proveedores en PyMEs de México, bajo reglas on-chain en Soroban que ningún agente puede saltarse.**

Las PyMEs mexicanas pierden horas y dinero cada semana entre facturas XML duplicadas (*CFDI 4.0*), proveedores fantasma en lista negra (*Art. 69-B del SAT*) y el fraude clásico de *"cambiamos de cuenta bancaria"*. Conectar un agente de IA por voz o automatización acelera la operación, pero darle acceso directo al dinero es inaceptable si una alucinación o *prompt injection* puede vaciar la caja.

**TesorerIA** separa la **intención del agente** de la **ejecución financiera** sobre **Stellar + Soroban**:
- **La IA propone, el contrato dispone:** Tesa (nuestra operadora por voz y web) y futuros agentes externos solo pueden *solicitar* pagos; el contrato inteligente `TreasuryGuard` valida en cadena la lista blanca, los topes y la unicidad de la factura antes de mover un centavo.
- **Candado Fiscal CFDI 4.0:** Lee el XML del SAT, extrae el `UUID` fiscal del `TimbreFiscalDigital` y lo bloquea permanentemente en almacenamiento persistente de Soroban para impedir pagos dobles.
- **Segundo Factor Humano en el Celular:** Pagos dentro de política se liquidan al instante; montos mayores al umbral (`> $50,000`) o alertas de cambio de cuenta quedan retenidos (`Pending`) hasta que el director autoriza desde `/aprobar`.

### 🔗 Enlaces en Vivo y Contratos en Stellar

- **Aplicación en producción:** [**https://tesoreria.lat**](https://tesoreria.lat)
- **Simulador Antifraude en Vivo:** [**https://tesoreria.lat/reto**](https://tesoreria.lat/reto)
- **Evidencia y Documentación Stellar Mainnet:** [**`docs/mainnet.md`**](docs/mainnet.md) · [**https://tesoreria.lat/mainnet**](https://tesoreria.lat/mainnet)
- **Estándar SEP-1 (`stellar.toml`):** [**https://tesoreria.lat/.well-known/stellar.toml**](https://tesoreria.lat/.well-known/stellar.toml)
- **Video Demo (YouTube):** [**Ver Demo Oficial**](https://www.youtube.com/watch?v=trMrPiDqwtA)
- **Contratos desplegados (`stellar.expert`):**
  - **Mainnet `TreasuryMainnet`:** [`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`](https://stellar.expert/explorer/public/contract/CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7)
  - **Mainnet `TreasuryMainnetOps`:** [`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`](https://stellar.expert/explorer/public/contract/CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC)
  - **Testnet `TreasuryGuard` (App en vivo):** [`CBTYXTKM3MQ47G4GG6U6YCDU5WHVPYLCSRC4NZY6SWWSNRVUJF4MDAF2`](https://stellar.expert/explorer/testnet/contract/CBTYXTKM3MQ47G4GG6U6YCDU5WHVPYLCSRC4NZY6SWWSNRVUJF4MDAF2)
  - **Testnet `TreasuryGuard` (Extendido, 24 tests / 0 warnings):** [`CCFOB4PWZMTZZMWVZ5RP5YGJPKP57NF7W4OJHBXAPJ3INVIGWXY7WGB2`](https://stellar.expert/explorer/testnet/contract/CCFOB4PWZMTZZMWVZ5RP5YGJPKP57NF7W4OJHBXAPJ3INVIGWXY7WGB2)

### ✅ Qué Funciona Hoy vs. Nota de Transparencia

- **Funcionando hoy on-chain y en vivo:**
  - Reglas deterministas en `TreasuryGuard` (lista blanca de proveedores, tope por operación, límite diario, umbral de firma del director, candado anti-doble pago por `UUID` CFDI, pausa de emergencia y retención fiscal sobre `SubTotal` antes de IVA en `pay_with_withholding`).
  - Agente telefónico y web en español mexicano (**Tesa** con Retell AI) conectado a herramientas reales del servidor y bloqueos on-chain verificables en `/api/chain`.
  - Lector de facturas XML **CFDI 4.0** (`demo_cfdi/`), pagos internacionales atómicos `MXNe → USDC` vía **Path Payments** en el DEX de Stellar, alerta antifraude por cambio de cuenta en `/aprobar` con verificación telefónica del proveedor y exportación contable CSV en horario `America/Mexico_City`.
- **Nota transparente (qué es simulado hoy en el MVP):**
  - La consulta en tiempo real al Web Service del **SAT** y el listado completo del **Art. 69-B (EFOS)** están **simulados** con datos de demostración (`CFA190221R56`).
  - La liquidación bancaria directa por **SPEI (CLABE / CEP Banxico)** está **simulada / fuera del alcance actual**: la demo opera con activos de prueba `MXNe`/`USDC` en Stellar Testnet y transacciones acotadas en XLM sobre Stellar Mainnet.

### 🚀 Hoja de Ruta de Ingeniería — Próximos 30 Días

1. **Políticas Multi-Agente + Servidor MCP Oficial y API Pre-Flight:** Actualizar `TreasuryGuard` (`DataKey::Agent(Address)` en almacenamiento persistente) para registrar múltiples agentes de IA con presupuestos diarios, topes por pago, proveedores permitidos y revocación inmediata on-chain (con pruebas estrictas de autorización por invocación, cero `mock_all_auths()`), acompañado de un **Servidor MCP oficial + API REST (`/v1/guard/check`, `/v1/payments/request`) + webhooks**.
2. **Aprobación Móvil de Dueño y Contadora con Passkeys Nativas (`secp256r1`):** Eliminar llaves custodiadas en el servidor integrando **Cuentas Personalizadas de Soroban (`__check_auth`) con WebAuthn Passkeys (`secp256r1`)** en `/aprobar` para autorizar con FaceID/huella desde el celular sin extensiones cripto, sumando co-firma secuencial 2-de-2 opcional de la **Contadora** y verificación reforzada de cambio de cuenta.
3. **Validación Real SAT / 69-B + Modo Sombra Web Pre-SPEI de Autoservicio (`/sombra`):** Conectar validación de estatus CFDI 4.0 (`PUE`/`PPD`, `TipoDeComprobante`, retenciones sobre subtotal con respaldo determinista para pruebas offline/CI) y lista oficial 69-B completa, lanzando un **Modo Sombra Web Pre-SPEI de autoservicio (`/sombra`)** donde cualquier PyME audite lotes de XML en Stellar antes de dispersar en su banco y descargue layouts estándar de dispersión bancaria y CSV compatibles con CONTPAQi.
