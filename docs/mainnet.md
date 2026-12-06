# TesorerIA · Auditoría y Transparencia en Stellar Public Mainnet

**Consola pública de auditoría en vivo:** [**https://tesoreria.lat/mainnet**](https://tesoreria.lat/mainnet) (enlazada desde la sección *Verificación en Stellar (Auditoría técnica)* del tablero principal en [`web/index.html#L289`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/index.html#L289)).

## Contratos Auditables en Stellar Public Mainnet (`public`)
1. **`TreasuryMainnet` (Lista blanca de proveedores, topes y candado anti-doble pago CFDI):**
   - Contrato verificado: [`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`](https://stellar.expert/explorer/public/contract/CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7)
   - Código fuente Rust: [`contracts/treasury-mainnet/src/lib.rs`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs)
2. **`TreasuryMainnetOps` (Segregación fiscal IVA/ISR, dispersión en lote y barrido de reserva):**
   - Contrato verificado: [`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`](https://stellar.expert/explorer/public/contract/CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC)
   - Código fuente Rust: [`contracts/treasury-mainnet-ops/src/lib.rs`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs)

---

## Operaciones On-Chain y Trazabilidad de Extremo a Extremo

*(Modelo de acceso y auditoría: `GET /api/mainnet/state` expone lectura pública verificable contra Stellar Public Mainnet RPC; los endpoints de ejecución `POST /api/mainnet/*` requieren credencial del director `x-dash-key` y devuelven `401` ante peticiones sin autorización.)*

### 1. `set_supplier(supplier, max_tx)` — Autorización y Límite en Lista Blanca
- **Control on-chain:** Registra o actualiza un proveedor autorizado en la bóveda Mainnet junto con su tope máximo permitido por factura.
- **Implementación en contrato:** [`contracts/treasury-mainnet/src/lib.rs#L21`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs#L21) (`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-set-supplier` en [`web/mainnet.html#L70`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L70)
- **Flujo cliente → servidor:** Acción `#btnFn1` → `invokeMainnet(..., '/api/mainnet/set-supplier', ...)` en [`web/mainnet.html#L213`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L213), procesada por `mainnet_set_supplier()` en [`server.py#L1259`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1259).
- **Comprobante verificable en Stellar Mainnet:** [`2726379d5447141ddb9b9514b63093f1ab86da7d1622f7c9f4dfdcf78526d87b`](https://stellar.expert/explorer/public/tx/2726379d5447141ddb9b9514b63093f1ab86da7d1622f7c9f4dfdcf78526d87b)

### 2. `pay_invoice(supplier, amount, folio)` — Liquidación de Factura con Candado Anti-Doble Pago CFDI
- **Control on-chain:** Valida pertenencia a lista blanca, tope por operación, presupuesto diario disponible y unicidad histórica del folio fiscal (`folio`) antes de liquidar XLM vía Stellar Asset Contract (SAC).
- **Implementación en contrato:** [`contracts/treasury-mainnet/src/lib.rs#L30`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet/src/lib.rs#L30) (`CDPDGQLXFSKWFAPKE5OL6DUWRYLEZ3SWL5ENMXEYCZ47H7Z6IHBSHRS7`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-pay-invoice` en [`web/mainnet.html#L82`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L82)
- **Flujo cliente → servidor:** Acción `#btnFn2` → `invokeMainnet(..., '/api/mainnet/pay', ...)` en [`web/mainnet.html#L217`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L217), procesada por `mainnet_pay()` en [`server.py#L1275`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1275).
- **Comprobante verificable en Stellar Mainnet:** [`cedba955671419423a1db03d797ec30fb3c716ed96b651707f0d9442c914797f`](https://stellar.expert/explorer/public/tx/cedba955671419423a1db03d797ec30fb3c716ed96b651707f0d9442c914797f)

### 3. `pay_with_tax(supplier, tax_vault, gross, tax_bps, folio)` — Liquidación con Retención Fiscal Automática (IVA/ISR)
- **Control on-chain:** Calcula de forma determinista la retención fiscal en puntos base (`tax_bps`), transfiere el monto neto al proveedor y segrega atómicamente el impuesto retenido hacia la bóveda fiscal (`tax_vault`), sellando el folio contra reutilización.
- **Implementación en contrato:** [`contracts/treasury-mainnet-ops/src/lib.rs#L19`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L19) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-pay-with-tax` en [`web/mainnet.html#L94`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L94)
- **Flujo cliente → servidor:** Acción `#btnFn3` → `invokeMainnet(..., '/api/mainnet/pay-tax', ...)` en [`web/mainnet.html#L221`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L221), procesada por `mainnet_pay_tax()` en [`server.py#L1291`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1291).
- **Comprobante verificable en Stellar Mainnet:** [`3af7772fe29de34c72f64b5f5c665a3341888fe3e2a939bb4152c5a241cc74c7`](https://stellar.expert/explorer/public/tx/3af7772fe29de34c72f64b5f5c665a3341888fe3e2a939bb4152c5a241cc74c7)

### 4. `batch_payroll(w1, w2, amount_each, period)` — Dispersión Atómica en Lote
- **Control on-chain:** Ejecuta en una sola transacción atómica de Soroban la dispersión quincenal a múltiples beneficiarios en Stellar Mainnet y registra el periodo (`period`) como liquidado para impedir pagos duplicados.
- **Implementación en contrato:** [`contracts/treasury-mainnet-ops/src/lib.rs#L43`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L43) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-batch-payroll` en [`web/mainnet.html#L106`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L106)
- **Flujo cliente → servidor:** Acción `#btnFn4` → `invokeMainnet(..., '/api/mainnet/payroll', ...)` en [`web/mainnet.html#L225`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L225), procesada por `mainnet_payroll()` en [`server.py#L1309`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1309).
- **Comprobante verificable en Stellar Mainnet:** [`56d63fbbb4ad7bef7510ba4cd8c1ec670b30294d7ed14298d858d41379a4c5de`](https://stellar.expert/explorer/public/tx/56d63fbbb4ad7bef7510ba4cd8c1ec670b30294d7ed14298d858d41379a4c5de)

### 5. `sweep_reserve(dest, amount)` — Barrido Seguro de Reserva Excedente
- **Control on-chain:** Permite a la administración transferir liquidez excedente desde el contrato operativo hacia la cuenta maestra de tesorería (`dest`) y retorna el saldo remanente en bóveda.
- **Implementación en contrato:** [`contracts/treasury-mainnet-ops/src/lib.rs#L65`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/contracts/treasury-mainnet-ops/src/lib.rs#L65) (`CDBUJWHQ34RJS2WLK3RUOHIPQHHT5BCMIE3JIQZPSSDBXMFJHABQDLWC`)
- **Módulo en consola de auditoría:** Vista `/mainnet`, bloque `#card-sweep-reserve` en [`web/mainnet.html#L118`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L118)
- **Flujo cliente → servidor:** Acción `#btnFn5` → `invokeMainnet(..., '/api/mainnet/sweep', ...)` en [`web/mainnet.html#L229`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/web/mainnet.html#L229), procesada por `mainnet_sweep()` en [`server.py#L1326`](https://github.com/coronahernandezs931-cloud/TesorerIA/blob/main/server.py#L1326).
- **Comprobante verificable en Stellar Mainnet:** [`49a127b2a8fb7883edf8b844c307ac5cbc142ae76f38c9b3880d5e893d228898`](https://stellar.expert/explorer/public/tx/49a127b2a8fb7883edf8b844c307ac5cbc142ae76f38c9b3880d5e893d228898)
