# TesorerIA — Live Stellar Public Mainnet Audit & Architecture

**[Read in English](#-english--live-stellar-public-mainnet-audit--architecture)** · **[Leer en Español](#-español--auditoría-y-arquitectura-en-stellar-public-mainnet)**

---

## 🌐 English — Live Stellar Public Mainnet Audit & Architecture

**Live public audit console:** [**https://tesoreria.lat/mainnet**](https://tesoreria.lat/mainnet) (linked from the *Stellar Verification (Technical Audit)* drawer on the main dashboard in [`web/index.html#L289`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/index.html#L289)).

### Publicly Auditable Contracts on Stellar Public Mainnet (`public`)

*(Architectural note: `TreasuryMainnet` and `TreasuryMainnetOps` are compact proof-of-execution Soroban vaults settling bounded XLM via the native Stellar Asset Contract on Public Mainnet alongside our full 24-test `TreasuryGuard` policy vault in [`contracts/treasury-guard/src/lib.rs`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-guard/src/lib.rs).)*

1. **`TreasuryMainnet` (Supplier allowlist, per-invoice spending cap & CFDI anti-double-pay lock):**
   - Deployed contract (`stellar.expert`): [`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`](https://stellar.expert/explorer/public/contract/CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7)
   - Rust source code: [`contracts/treasury-mainnet/src/lib.rs`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs)
2. **`TreasuryMainnetOps` (IVA/ISR tax withholding split, atomic batch disbursement & reserve sweep):**
   - Deployed contract (`stellar.expert`): [`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`](https://stellar.expert/explorer/public/contract/CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC)
   - Rust source code: [`contracts/treasury-mainnet-ops/src/lib.rs`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs)

### On-Chain Operations & End-to-End Code Traceability

*(Access & audit model: `GET /api/mainnet/state` exposes public read-only telemetry queried directly from Stellar Public Mainnet RPC; write endpoints `POST /api/mainnet/*` require the director credential header `x-dash-key` and return `HTTP 401` on unauthorized requests.)*

#### 1. `set_supplier(supplier, max_tx)` — Supplier Allowlist & Per-Invoice Cap
- **On-chain control:** Registers or updates an authorized supplier address in the Mainnet vault together with its maximum allowed amount per invoice.
- **Contract implementation:** [`contracts/treasury-mainnet/src/lib.rs#L21`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs#L21) (`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`)
- **Audit console UI card:** `/mainnet` view, `#card-set-supplier` section in [`web/mainnet.html#L70`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L70)
- **Client → server call path:** `#btnFn1` → `invokeMainnet(..., '/api/mainnet/set-supplier', ...)` in [`web/mainnet.html#L213`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L213), handled by `mainnet_set_supplier()` in [`server.py#L1259`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1259).
- **On-chain transaction receipt (Stellar Mainnet):** [`2726379d5447141ddb9b9514b63093f1ab86da7d1622f7c9f4dfdcf78526d87b`](https://stellar.expert/explorer/public/tx/2726379d5447141ddb9b9514b63093f1ab86da7d1622f7c9f4dfdcf78526d87b)

#### 2. `pay_invoice(supplier, amount, folio)` — Invoice Settlement with CFDI Anti-Double-Pay Lock
- **On-chain control:** Enforces allowlist membership, per-transaction cap, cumulative vault budget, and one-time fiscal invoice `folio` uniqueness before transferring XLM via the Stellar Asset Contract (SAC).
- **Contract implementation:** [`contracts/treasury-mainnet/src/lib.rs#L30`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs#L30) (`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`)
- **Audit console UI card:** `/mainnet` view, `#card-pay-invoice` section in [`web/mainnet.html#L82`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L82)
- **Client → server call path:** `#btnFn2` → `invokeMainnet(..., '/api/mainnet/pay', ...)` in [`web/mainnet.html#L217`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L217), handled by `mainnet_pay()` in [`server.py#L1275`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1275).
- **On-chain transaction receipt (Stellar Mainnet):** [`cedba955671419423a1db03d797ec30fb3c716ed96b651707f0d9442c914797f`](https://stellar.expert/explorer/public/tx/cedba955671419423a1db03d797ec30fb3c716ed96b651707f0d9442c914797f)

#### 3. `pay_with_tax(supplier, tax_vault, gross, tax_bps, folio)` — Automated Tax Withholding Split (IVA/ISR)
- **On-chain control:** Deterministically computes tax withholding in basis points (`tax_bps`), transfers the net payout to the supplier, atomically routes withheld tax to the dedicated `tax_vault`, and locks `folio` against replay.
- **Contract implementation:** [`contracts/treasury-mainnet-ops/src/lib.rs#L19`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L19) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Audit console UI card:** `/mainnet` view, `#card-pay-with-tax` section in [`web/mainnet.html#L94`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L94)
- **Client → server call path:** `#btnFn3` → `invokeMainnet(..., '/api/mainnet/pay-tax', ...)` in [`web/mainnet.html#L221`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L221), handled by `mainnet_pay_tax()` in [`server.py#L1291`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1291).
- **On-chain transaction receipt (Stellar Mainnet):** [`3af7772fe29de34c72f64b5f5c665a3341888fe3e2a939bb4152c5a241cc74c7`](https://stellar.expert/explorer/public/tx/3af7772fe29de34c72f64b5f5c665a3341888fe3e2a939bb4152c5a241cc74c7)

#### 4. `batch_payroll(w1, w2, amount_each, period)` — Atomic Multi-Recipient Batch Disbursement
- **On-chain control:** Executes a single atomic Soroban transaction disbursing funds to multiple recipients on Stellar Mainnet and records `period` in storage to prevent duplicate batch execution.
- **Contract implementation:** [`contracts/treasury-mainnet-ops/src/lib.rs#L43`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L43) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Audit console UI card:** `/mainnet` view, `#card-batch-payroll` section in [`web/mainnet.html#L106`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L106)
- **Client → server call path:** `#btnFn4` → `invokeMainnet(..., '/api/mainnet/payroll', ...)` in [`web/mainnet.html#L225`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L225), handled by `mainnet_payroll()` in [`server.py#L1309`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1309).
- **On-chain transaction receipt (Stellar Mainnet):** [`56d63fbbb4ad7bef7510ba4cd8c1ec670b30294d7ed14298d858d41379a4c5de`](https://stellar.expert/explorer/public/tx/56d63fbbb4ad7bef7510ba4cd8c1ec670b30294d7ed14298d858d41379a4c5de)

#### 5. `sweep_reserve(dest, amount)` — Authorized Excess Reserve Sweep
- **On-chain control:** Allows the authorized administrator to sweep excess liquidity from the operational contract back to the master treasury destination (`dest`) and returns the remaining vault balance.
- **Contract implementation:** [`contracts/treasury-mainnet-ops/src/lib.rs#L65`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L65) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Audit console UI card:** `/mainnet` view, `#card-sweep-reserve` section in [`web/mainnet.html#L118`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L118)
- **Client → server call path:** `#btnFn5` → `invokeMainnet(..., '/api/mainnet/sweep', ...)` in [`web/mainnet.html#L229`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L229), handled by `mainnet_sweep()` in [`server.py#L1326`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1326).
- **On-chain transaction receipt (Stellar Mainnet):** [`49a127b2a8fb7883edf8b844c307ac5cbc142ae76f38c9b3880d5e893d228898`](https://stellar.expert/explorer/public/tx/49a127b2a8fb7883edf8b844c307ac5cbc142ae76f38c9b3880d5e893d228898)

---

## 🇲🇽 Español — Auditoría y Arquitectura en Stellar Public Mainnet

**Consola pública de auditoría en vivo:** [**https://tesoreria.lat/mainnet**](https://tesoreria.lat/mainnet) (enlazada desde la sección *Verificación en Stellar (Auditoría técnica)* del tablero principal en [`web/index.html#L289`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/index.html#L289)).

### Contratos Auditables en Stellar Public Mainnet (`public`)
1. **`TreasuryMainnet` (Lista blanca de proveedores, topes y candado anti-doble pago CFDI):**
   - Contrato desplegado (`stellar.expert`): [`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`](https://stellar.expert/explorer/public/contract/CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7)
   - Código fuente Rust: [`contracts/treasury-mainnet/src/lib.rs`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs)
2. **`TreasuryMainnetOps` (Segregación fiscal IVA/ISR, dispersión en lote y barrido de reserva):**
   - Contrato desplegado (`stellar.expert`): [`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`](https://stellar.expert/explorer/public/contract/CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC)
   - Código fuente Rust: [`contracts/treasury-mainnet-ops/src/lib.rs`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs)

### Operaciones On-Chain y Trazabilidad de Extremo a Extremo

*(Modelo de acceso y auditoría: `GET /api/mainnet/state` expone lectura pública verificable contra Stellar Public Mainnet RPC; los endpoints de ejecución `POST /api/mainnet/*` requieren credencial del director `x-dash-key` y devuelven `401` ante peticiones sin autorización.)*

#### 1. `set_supplier(supplier, max_tx)` — Autorización y Límite en Lista Blanca
- **Control on-chain:** Registra o actualiza un proveedor autorizado en la bóveda Mainnet junto con su tope máximo permitido por factura.
- **Implementación en contrato:** [`contracts/treasury-mainnet/src/lib.rs#L21`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs#L21) (`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-set-supplier` en [`web/mainnet.html#L70`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L70)
- **Flujo cliente → servidor:** Acción `#btnFn1` → `invokeMainnet(..., '/api/mainnet/set-supplier', ...)` en [`web/mainnet.html#L213`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L213), procesada por `mainnet_set_supplier()` en [`server.py#L1259`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1259).
- **Comprobante en Stellar Mainnet:** [`2726379d5447141ddb9b9514b63093f1ab86da7d1622f7c9f4dfdcf78526d87b`](https://stellar.expert/explorer/public/tx/2726379d5447141ddb9b9514b63093f1ab86da7d1622f7c9f4dfdcf78526d87b)

#### 2. `pay_invoice(supplier, amount, folio)` — Liquidación de Factura con Candado Anti-Doble Pago CFDI
- **Control on-chain:** Valida pertenencia a lista blanca, tope por operación, presupuesto acumulado y unicidad histórica del folio fiscal (`folio`) antes de liquidar XLM vía Stellar Asset Contract (SAC).
- **Implementación en contrato:** [`contracts/treasury-mainnet/src/lib.rs#L30`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs#L30) (`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-pay-invoice` en [`web/mainnet.html#L82`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L82)
- **Flujo cliente → servidor:** Acción `#btnFn2` → `invokeMainnet(..., '/api/mainnet/pay', ...)` en [`web/mainnet.html#L217`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L217), procesada por `mainnet_pay()` en [`server.py#L1275`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1275).
- **Comprobante en Stellar Mainnet:** [`cedba955671419423a1db03d797ec30fb3c716ed96b651707f0d9442c914797f`](https://stellar.expert/explorer/public/tx/cedba955671419423a1db03d797ec30fb3c716ed96b651707f0d9442c914797f)

#### 3. `pay_with_tax(supplier, tax_vault, gross, tax_bps, folio)` — Liquidación con Retención Fiscal Automática (IVA/ISR)
- **Control on-chain:** Calcula de forma determinista la retención fiscal en puntos base (`tax_bps`), transfiere el monto neto al proveedor y segrega atómicamente el impuesto retenido hacia la bóveda fiscal (`tax_vault`), sellando el folio contra reutilización.
- **Implementación en contrato:** [`contracts/treasury-mainnet-ops/src/lib.rs#L19`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L19) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-pay-with-tax` en [`web/mainnet.html#L94`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L94)
- **Flujo cliente → servidor:** Acción `#btnFn3` → `invokeMainnet(..., '/api/mainnet/pay-tax', ...)` en [`web/mainnet.html#L221`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L221), procesada por `mainnet_pay_tax()` en [`server.py#L1291`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1291).
- **Comprobante en Stellar Mainnet:** [`3af7772fe29de34c72f64b5f5c665a3341888fe3e2a939bb4152c5a241cc74c7`](https://stellar.expert/explorer/public/tx/3af7772fe29de34c72f64b5f5c665a3341888fe3e2a939bb4152c5a241cc74c7)

#### 4. `batch_payroll(w1, w2, amount_each, period)` — Dispersión Atómica en Lote
- **Control on-chain:** Ejecuta en una sola transacción atómica de Soroban la dispersión a múltiples beneficiarios en Stellar Mainnet y registra el periodo (`period`) como liquidado para impedir pagos duplicados.
- **Implementación en contrato:** [`contracts/treasury-mainnet-ops/src/lib.rs#L43`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L43) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-batch-payroll` en [`web/mainnet.html#L106`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L106)
- **Flujo cliente → servidor:** Acción `#btnFn4` → `invokeMainnet(..., '/api/mainnet/payroll', ...)` en [`web/mainnet.html#L225`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L225), procesada por `mainnet_payroll()` en [`server.py#L1309`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1309).
- **Comprobante en Stellar Mainnet:** [`56d63fbbb4ad7bef7510ba4cd8c1ec670b30294d7ed14298d858d41379a4c5de`](https://stellar.expert/explorer/public/tx/56d63fbbb4ad7bef7510ba4cd8c1ec670b30294d7ed14298d858d41379a4c5de)

#### 5. `sweep_reserve(dest, amount)` — Barrido Seguro de Reserva Excedente
- **Control on-chain:** Permite a la administración transferir liquidez excedente desde el contrato operativo hacia la cuenta maestra de tesorería (`dest`) y retorna el saldo remanente en bóveda.
- **Implementación en contrato:** [`contracts/treasury-mainnet-ops/src/lib.rs#L65`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L65) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-sweep-reserve` en [`web/mainnet.html#L118`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L118)
- **Flujo cliente → servidor:** Acción `#btnFn5` → `invokeMainnet(..., '/api/mainnet/sweep', ...)` en [`web/mainnet.html#L229`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L229), procesada por `mainnet_sweep()` en [`server.py#L1326`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1326).
- **Comprobante en Stellar Mainnet:** [`49a127b2a8fb7883edf8b844c307ac5cbc142ae76f38c9b3880d5e893d228898`](https://stellar.expert/explorer/public/tx/49a127b2a8fb7883edf8b844c307ac5cbc142ae76f38c9b3880d5e893d228898)
