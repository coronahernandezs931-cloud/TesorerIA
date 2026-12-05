#![no_std]
#![allow(deprecated)]
//! TreasuryGuard — bóveda de tesorería con políticas, sobre Soroban (Stellar).
//!
//! Idea central: la IA de voz NUNCA tiene acceso libre al dinero.
//! El agente (operator) solo puede *solicitar* pagos; el contrato aplica las reglas:
//!   1. Lista blanca: solo proveedores dados de alta por el dueño (admin).
//!   2. Tope por transacción por proveedor.
//!   3. Tope diario global de gasto.
//!   4. Umbral de aprobación: arriba de cierto monto el pago queda "Pending"
//!      hasta que el dueño lo apruebe (segundo factor humano).
//! Los fondos viven en el contrato (token MXNB vía Stellar Asset Contract).

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, symbol_short, token,
    Address, Env, String, Vec,
};

const DAY_SECS: u64 = 86_400;
const INSTANCE_TTL: u32 = 518_400; // ~30 días en ledgers de 5s
const PERSIST_TTL: u32 = 3_110_400; // ~180 días

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub admin: Address,
    pub operator: Address,
    pub token: Address,
    pub daily_limit: i128,
    pub approval_threshold: i128,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct Supplier {
    pub name: String,
    pub max_per_tx: i128,
    pub active: bool,
}

#[contracttype]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Status {
    Pending = 0,
    Paid = 1,
    Rejected = 2,
    Scheduled = 3,
    Expired = 4,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct Payment {
    pub id: u64,
    pub supplier: Address,
    pub amount: i128,
    pub invoice: String,
    pub status: Status,
    pub created_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct BatchItem {
    pub supplier: Address,
    pub amount: i128,
    pub invoice: String,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct InstallmentPlan {
    pub id: u64,
    pub supplier: Address,
    pub total: i128,
    pub remaining: i128,
    pub installments: u32,
    pub paid_count: u32,
    pub invoice: String,
    pub active: bool,
}

#[contracttype]
pub enum DataKey {
    Config,
    NextId,
    Paused,
    PauseReason,
    Reserved,
    Supplier(Address),
    Payment(u64),
    Plan(u64),
    ReleaseAfter(u64),
    Spent(u64),
    Boost(u64),
    PendingAdmin,
    Invoice(String),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotWhitelisted = 1,
    ExceedsTxLimit = 2,
    ExceedsDailyLimit = 3,
    InvalidAmount = 4,
    NotFound = 5,
    NotPending = 6,
    InsufficientFunds = 7,
    DuplicateInvoice = 8,
    Expired = 9,
    VaultPaused = 10,
    EmptyBatch = 11,
    ReservedFundsLocked = 12,
    TimelockActive = 13,
    InvalidBasisPoints = 14,
    InstallmentCompleted = 15,
    CreditExceedsInvoice = 16,
}

const PENDING_TTL_SECS: u64 = 3 * DAY_SECS; // un pago retenido caduca a los 3 días

#[contract]
pub struct TreasuryGuard;

fn config(env: &Env) -> Config {
    env.storage().instance().get(&DataKey::Config).unwrap()
}

fn bump(env: &Env) {
    env.storage().instance().extend_ttl(INSTANCE_TTL / 2, INSTANCE_TTL);
}

fn today(env: &Env) -> u64 {
    env.ledger().timestamp() / DAY_SECS
}

fn spent(env: &Env) -> i128 {
    env.storage().temporary().get(&DataKey::Spent(today(env))).unwrap_or(0)
}

fn boost_today(env: &Env) -> i128 {
    env.storage().temporary().get(&DataKey::Boost(today(env))).unwrap_or(0)
}

fn require_not_paused(env: &Env) {
    if env.storage().instance().get(&DataKey::Paused).unwrap_or(false) {
        panic_with_error!(env, Error::VaultPaused);
    }
}

fn reserved(env: &Env) -> i128 {
    env.storage().instance().get(&DataKey::Reserved).unwrap_or(0)
}

fn add_reserved(env: &Env, delta: i128) {
    let next = (reserved(env) + delta).max(0);
    env.storage().instance().set(&DataKey::Reserved, &next);
}

fn available_balance(env: &Env, cfg: &Config) -> i128 {
    let tk = token::Client::new(env, &cfg.token);
    tk.balance(&env.current_contract_address()) - reserved(env)
}

fn record_spent(env: &Env, cfg: &Config, delta: i128) {
    let new_spent = spent(env) + delta;
    if new_spent > cfg.daily_limit + boost_today(env) {
        panic_with_error!(env, Error::ExceedsDailyLimit);
    }
    let key = DataKey::Spent(today(env));
    env.storage().temporary().set(&key, &new_spent);
    env.storage().temporary().extend_ttl(&key, 17_280 * 2, 17_280 * 2);
}

fn require_active_supplier(env: &Env, supplier: &Address) -> Supplier {
    let s: Supplier = env
        .storage()
        .persistent()
        .get(&DataKey::Supplier(supplier.clone()))
        .unwrap_or_else(|| panic_with_error!(env, Error::NotWhitelisted));
    if !s.active {
        panic_with_error!(env, Error::NotWhitelisted);
    }
    s
}

fn lock_invoice_id(env: &Env, invoice: &String) -> u64 {
    let inv_key = DataKey::Invoice(invoice.clone());
    if env.storage().persistent().has(&inv_key) {
        panic_with_error!(env, Error::DuplicateInvoice);
    }
    let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(1);
    env.storage().persistent().set(&inv_key, &id);
    env.storage().persistent().extend_ttl(&inv_key, PERSIST_TTL / 2, PERSIST_TTL);
    env.storage().instance().set(&DataKey::NextId, &(id + 1));
    id
}

fn save_payment(env: &Env, p: &Payment) {
    let key = DataKey::Payment(p.id);
    env.storage().persistent().set(&key, p);
    env.storage().persistent().extend_ttl(&key, PERSIST_TTL / 2, PERSIST_TTL);
}

/// Mueve los fondos y actualiza el gasto del día. Revalida tope diario y saldo.
fn execute(env: &Env, cfg: &Config, p: &mut Payment) {
    let new_spent = spent(env) + p.amount;
    if new_spent > cfg.daily_limit + boost_today(env) {
        panic_with_error!(env, Error::ExceedsDailyLimit);
    }
    let tk = token::Client::new(env, &cfg.token);
    let me = env.current_contract_address();
    if tk.balance(&me) < p.amount {
        panic_with_error!(env, Error::InsufficientFunds);
    }
    tk.transfer(&me, &p.supplier, &p.amount);

    let key = DataKey::Spent(today(env));
    env.storage().temporary().set(&key, &new_spent);
    env.storage().temporary().extend_ttl(&key, 17_280 * 2, 17_280 * 2);

    p.status = Status::Paid;
    save_payment(env, p);
    env.events()
        .publish((symbol_short!("paid"), p.supplier.clone()), (p.id, p.amount));
}

#[contractimpl]
impl TreasuryGuard {
    pub fn __constructor(
        env: Env,
        admin: Address,
        operator: Address,
        token: Address,
        daily_limit: i128,
        approval_threshold: i128,
    ) {
        let cfg = Config { admin, operator, token, daily_limit, approval_threshold };
        env.storage().instance().set(&DataKey::Config, &cfg);
        env.storage().instance().set(&DataKey::NextId, &1u64);
        bump(&env);
    }

    // ---------- Administración (solo el dueño) ----------

    pub fn set_supplier(env: Env, supplier: Address, name: String, max_per_tx: i128) {
        let cfg = config(&env);
        cfg.admin.require_auth();
        if max_per_tx <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let key = DataKey::Supplier(supplier.clone());
        env.storage().persistent().set(&key, &Supplier { name, max_per_tx, active: true });
        env.storage().persistent().extend_ttl(&key, PERSIST_TTL / 2, PERSIST_TTL);
        env.events().publish((symbol_short!("supplier"), supplier), max_per_tx);
        bump(&env);
    }

    pub fn remove_supplier(env: Env, supplier: Address) {
        let cfg = config(&env);
        cfg.admin.require_auth();
        let key = DataKey::Supplier(supplier.clone());
        let mut s: Supplier = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        s.active = false;
        env.storage().persistent().set(&key, &s);
        bump(&env);
        env.events().publish((symbol_short!("removed"), supplier), ());
    }

    pub fn set_limits(env: Env, daily_limit: i128, approval_threshold: i128) {
        let mut cfg = config(&env);
        cfg.admin.require_auth();
        cfg.daily_limit = daily_limit;
        cfg.approval_threshold = approval_threshold;
        env.storage().instance().set(&DataKey::Config, &cfg);
        bump(&env);
    }

    /// Solo para ensayos: el dueño reinicia el gasto del día (el límite NO cambia).
    pub fn reset_day(env: Env) {
        let cfg = config(&env);
        cfg.admin.require_auth();
        env.storage().temporary().remove(&DataKey::Spent(today(&env)));
        env.events().publish((symbol_short!("reset"),), today(&env));
        bump(&env);
    }

    /// Amplía temporalmente el tope diario solo por el día en curso (sin alterar el límite permanente).
    pub fn grant_daily_boost(env: Env, extra_amount: i128) -> i128 {
        let cfg = config(&env);
        cfg.admin.require_auth();
        if extra_amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let day = today(&env);
        let next_boost = boost_today(&env) + extra_amount;
        let key = DataKey::Boost(day);
        env.storage().temporary().set(&key, &next_boost);
        env.storage().temporary().extend_ttl(&key, 17_280 * 2, 17_280 * 2);
        bump(&env);
        env.events().publish((symbol_short!("boost"), cfg.admin), (day, next_boost));
        cfg.daily_limit + next_boost
    }

    /// Botón de pánico antifraude: congela todas las salidas de fondos de la bóveda al instante.
    pub fn pause_vault(env: Env, reason: String) {
        let cfg = config(&env);
        cfg.admin.require_auth();
        env.storage().instance().set(&DataKey::Paused, &true);
        env.storage().instance().set(&DataKey::PauseReason, &reason);
        bump(&env);
        env.events()
            .publish((symbol_short!("paused"), cfg.admin), (env.ledger().timestamp(), reason));
    }

    /// Reactiva la operación de la bóveda tras auditoría del director.
    pub fn unpause_vault(env: Env) {
        let cfg = config(&env);
        cfg.admin.require_auth();
        let was_paused: bool = env.storage().instance().get(&DataKey::Paused).unwrap_or(false);
        if !was_paused {
            panic_with_error!(&env, Error::NotPending);
        }
        env.storage().instance().set(&DataKey::Paused, &false);
        env.storage().instance().remove(&DataKey::PauseReason);
        bump(&env);
        env.events()
            .publish((symbol_short!("unpaused"), cfg.admin), env.ledger().timestamp());
    }

    /// Retiro de reserva de tesorería protegido por solvencia: el director solo puede retirar
    /// liquidez excedente sin tocar jamás fondos comprometidos en pagos Pending.
    pub fn withdraw_reserve(env: Env, recipient: Address, amount: i128) -> i128 {
        let cfg = config(&env);
        cfg.admin.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let tk = token::Client::new(&env, &cfg.token);
        let me = env.current_contract_address();
        let bal = tk.balance(&me);
        let locked = reserved(&env);
        let available = bal - locked;
        if amount > available {
            panic_with_error!(&env, Error::ReservedFundsLocked);
        }
        tk.transfer(&me, &recipient, &amount);
        bump(&env);
        let remaining = available - amount;
        env.events()
            .publish((symbol_short!("sweep"), recipient), (amount, remaining));
        remaining
    }

    /// Rotación criptográfica de la llave del agente operador en caso de cambio o revocación de sesión.
    pub fn rotate_operator(env: Env, new_operator: Address) -> Address {
        let mut cfg = config(&env);
        cfg.admin.require_auth();
        if new_operator == cfg.operator {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let prev = cfg.operator.clone();
        cfg.operator = new_operator.clone();
        env.storage().instance().set(&DataKey::Config, &cfg);
        bump(&env);
        env.events().publish((symbol_short!("rot_op"), prev), new_operator.clone());
        new_operator
    }

    /// Paso 1 de transferencia segura de gobierno: el director actual propone al nuevo administrador.
    pub fn propose_admin(env: Env, candidate: Address) -> Address {
        let cfg = config(&env);
        cfg.admin.require_auth();
        if candidate == cfg.admin {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        env.storage().instance().set(&DataKey::PendingAdmin, &candidate);
        bump(&env);
        env.events().publish((symbol_short!("prop_adm"), cfg.admin), candidate.clone());
        candidate
    }

    /// Paso 2 de transferencia segura de gobierno: el candidato firma para asumir la administración.
    pub fn accept_admin(env: Env) -> Address {
        let candidate: Address = env
            .storage()
            .instance()
            .get(&DataKey::PendingAdmin)
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotPending));
        candidate.require_auth();
        let mut cfg = config(&env);
        let prev = cfg.admin.clone();
        cfg.admin = candidate.clone();
        env.storage().instance().set(&DataKey::Config, &cfg);
        env.storage().instance().remove(&DataKey::PendingAdmin);
        bump(&env);
        env.events().publish((symbol_short!("new_adm"), prev), candidate.clone());
        candidate
    }

    // ---------- Operación (agente de IA) ----------

    /// El agente solicita un pago. Si está bajo el umbral se liquida al instante;
    /// si lo supera queda Pending hasta que el dueño apruebe.
    pub fn request_payment(env: Env, supplier: Address, amount: i128, invoice: String) -> Payment {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        if amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let s: Supplier = env
            .storage()
            .persistent()
            .get(&DataKey::Supplier(supplier.clone()))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotWhitelisted));
        if !s.active {
            panic_with_error!(&env, Error::NotWhitelisted);
        }
        if amount > s.max_per_tx {
            panic_with_error!(&env, Error::ExceedsTxLimit);
        }

        // Una factura solo se puede pagar (o retener) una vez: candado contra doble pago
        let inv_key = DataKey::Invoice(invoice.clone());
        if env.storage().persistent().has(&inv_key) {
            panic_with_error!(&env, Error::DuplicateInvoice);
        }

        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(1);
        env.storage().persistent().set(&inv_key, &id);
        env.storage().persistent().extend_ttl(&inv_key, PERSIST_TTL / 2, PERSIST_TTL);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        let mut p = Payment {
            id,
            supplier: supplier.clone(),
            amount,
            invoice,
            status: Status::Pending,
            created_at: env.ledger().timestamp(),
        };

        if amount > cfg.approval_threshold {
            add_reserved(&env, amount);
            save_payment(&env, &p);
            env.events().publish((symbol_short!("pending"), supplier), (id, amount));
        } else {
            execute(&env, &cfg, &mut p);
        }
        p
    }

    /// Dispersión atómica multi-proveedor / nómina desde la bóveda: todo o nada.
    /// Valida lista blanca, tope individual, folio único por partida y tope diario acumulado.
    pub fn batch_pay(env: Env, items: Vec<BatchItem>) -> Vec<Payment> {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        if items.is_empty() {
            panic_with_error!(&env, Error::EmptyBatch);
        }

        let mut results = Vec::new(&env);
        for item in items.iter() {
            if item.amount <= 0 || item.amount > cfg.approval_threshold {
                panic_with_error!(&env, Error::InvalidAmount);
            }
            let s: Supplier = env
                .storage()
                .persistent()
                .get(&DataKey::Supplier(item.supplier.clone()))
                .unwrap_or_else(|| panic_with_error!(&env, Error::NotWhitelisted));
            if !s.active {
                panic_with_error!(&env, Error::NotWhitelisted);
            }
            if item.amount > s.max_per_tx {
                panic_with_error!(&env, Error::ExceedsTxLimit);
            }
            let inv_key = DataKey::Invoice(item.invoice.clone());
            if env.storage().persistent().has(&inv_key) {
                panic_with_error!(&env, Error::DuplicateInvoice);
            }
            let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(1);
            env.storage().persistent().set(&inv_key, &id);
            env.storage().persistent().extend_ttl(&inv_key, PERSIST_TTL / 2, PERSIST_TTL);
            env.storage().instance().set(&DataKey::NextId, &(id + 1));

            let mut p = Payment {
                id,
                supplier: item.supplier.clone(),
                amount: item.amount,
                invoice: item.invoice.clone(),
                status: Status::Pending,
                created_at: env.ledger().timestamp(),
            };
            execute(&env, &cfg, &mut p);
            results.push_back(p);
        }
        env.events().publish((symbol_short!("batch"),), results.len());
        results
    }

    /// Programa un pago diferido con timelock en ledger (ej. anticipo o hito a liberar tras entrega).
    pub fn schedule_payment(
        env: Env,
        supplier: Address,
        amount: i128,
        invoice: String,
        delay_secs: u64,
    ) -> Payment {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        if amount <= 0 || amount > cfg.approval_threshold {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let s: Supplier = env
            .storage()
            .persistent()
            .get(&DataKey::Supplier(supplier.clone()))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotWhitelisted));
        if !s.active {
            panic_with_error!(&env, Error::NotWhitelisted);
        }
        if amount > s.max_per_tx {
            panic_with_error!(&env, Error::ExceedsTxLimit);
        }
        let inv_key = DataKey::Invoice(invoice.clone());
        if env.storage().persistent().has(&inv_key) {
            panic_with_error!(&env, Error::DuplicateInvoice);
        }

        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(1);
        env.storage().persistent().set(&inv_key, &id);
        env.storage().persistent().extend_ttl(&inv_key, PERSIST_TTL / 2, PERSIST_TTL);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));

        let release_at = env.ledger().timestamp() + delay_secs;
        let rel_key = DataKey::ReleaseAfter(id);
        env.storage().persistent().set(&rel_key, &release_at);
        env.storage().persistent().extend_ttl(&rel_key, PERSIST_TTL / 2, PERSIST_TTL);

        add_reserved(&env, amount);
        let p = Payment {
            id,
            supplier: supplier.clone(),
            amount,
            invoice,
            status: Status::Scheduled,
            created_at: env.ledger().timestamp(),
        };
        save_payment(&env, &p);
        env.events()
            .publish((symbol_short!("sched"), supplier), (id, amount, release_at));
        p
    }

    /// Liquida un pago programado una vez cumplido su timelock en el ledger.
    pub fn execute_scheduled(env: Env, id: u64) -> Payment {
        let cfg = config(&env);
        require_not_paused(&env);
        let mut p: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        if p.status != Status::Scheduled {
            panic_with_error!(&env, Error::NotPending);
        }
        let release_at: u64 = env
            .storage()
            .persistent()
            .get(&DataKey::ReleaseAfter(id))
            .unwrap_or(p.created_at);
        if env.ledger().timestamp() < release_at {
            panic_with_error!(&env, Error::TimelockActive);
        }
        let s: Supplier = env
            .storage()
            .persistent()
            .get(&DataKey::Supplier(p.supplier.clone()))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotWhitelisted));
        if !s.active {
            panic_with_error!(&env, Error::NotWhitelisted);
        }
        add_reserved(&env, -p.amount);
        execute(&env, &cfg, &mut p);
        bump(&env);
        p
    }

    /// Cancela un pago programado antes de su ejecución, liberando la reserva comprometida y el folio UUID.
    pub fn cancel_scheduled(env: Env, id: u64) -> Payment {
        let cfg = config(&env);
        cfg.admin.require_auth();
        let mut p: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        if p.status != Status::Scheduled {
            panic_with_error!(&env, Error::NotPending);
        }
        add_reserved(&env, -p.amount);
        p.status = Status::Rejected;
        save_payment(&env, &p);
        env.storage().persistent().remove(&DataKey::Invoice(p.invoice.clone()));
        env.storage().persistent().remove(&DataKey::ReleaseAfter(id));
        bump(&env);
        env.events().publish((symbol_short!("can_sch"), p.supplier.clone()), id);
        p
    }

    /// Segundo factor humano: el dueño aprueba un pago retenido.
    pub fn approve(env: Env, id: u64) -> Payment {
        let cfg = config(&env);
        cfg.admin.require_auth();
        require_not_paused(&env);
        let mut p: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        if p.status != Status::Pending {
            panic_with_error!(&env, Error::NotPending);
        }
        if env.ledger().timestamp() > p.created_at + PENDING_TTL_SECS {
            panic_with_error!(&env, Error::Expired);
        }
        // El proveedor debe seguir autorizado al momento de liberar el pago
        let s: Supplier = env
            .storage()
            .persistent()
            .get(&DataKey::Supplier(p.supplier.clone()))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotWhitelisted));
        if !s.active {
            panic_with_error!(&env, Error::NotWhitelisted);
        }
        add_reserved(&env, -p.amount);
        execute(&env, &cfg, &mut p);
        bump(&env);
        p
    }

    pub fn reject(env: Env, id: u64) -> Payment {
        let cfg = config(&env);
        cfg.admin.require_auth();
        let mut p: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        if p.status != Status::Pending {
            panic_with_error!(&env, Error::NotPending);
        }
        add_reserved(&env, -p.amount);
        p.status = Status::Rejected;
        save_payment(&env, &p);
        env.storage().persistent().remove(&DataKey::Invoice(p.invoice.clone()));
        bump(&env);
        env.events().publish((symbol_short!("rejected"), p.supplier.clone()), id);
        p
    }

    /// Limpia una solicitud Pending que excedió su ventana de 72 horas, liberando su folio fiscal y reserva.
    pub fn expire_payment(env: Env, id: u64) -> Payment {
        let mut p: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        if p.status != Status::Pending {
            panic_with_error!(&env, Error::NotPending);
        }
        if env.ledger().timestamp() <= p.created_at + PENDING_TTL_SECS {
            panic_with_error!(&env, Error::TimelockActive);
        }
        add_reserved(&env, -p.amount);
        p.status = Status::Expired;
        save_payment(&env, &p);
        env.storage().persistent().remove(&DataKey::Invoice(p.invoice.clone()));
        bump(&env);
        env.events().publish((symbol_short!("expired"), p.supplier.clone()), id);
        p
    }

    /// Pago fiscal con retención automática sobre base antes de IVA (LISR / LIVA México, ej. 4% IVA
    /// en fletes o retenciones de ISR/IVA en honorarios/RESICO calculadas sobre el `tax_base` / SubTotal
    /// del CFDI y nunca sobre el IVA trasladado): transfiere el neto (`gross_amount - retained`) al
    /// proveedor autorizado y segrega la retención (`retained`) hacia la bóveda fiscal (`tax_vault`).
    pub fn pay_with_withholding(
        env: Env,
        supplier: Address,
        gross_amount: i128,
        tax_base: i128,
        withholding_bps: u32,
        tax_vault: Address,
        invoice: String,
    ) -> Payment {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        if gross_amount <= 0
            || tax_base <= 0
            || tax_base > gross_amount
            || gross_amount > cfg.approval_threshold
            || tax_vault == supplier
        {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        if withholding_bps == 0 || withholding_bps > 3_500 {
            panic_with_error!(&env, Error::InvalidBasisPoints);
        }
        let s = require_active_supplier(&env, &supplier);
        if gross_amount > s.max_per_tx {
            panic_with_error!(&env, Error::ExceedsTxLimit);
        }
        if available_balance(&env, &cfg) < gross_amount {
            panic_with_error!(&env, Error::InsufficientFunds);
        }

        let retained = (tax_base * (withholding_bps as i128)) / 10_000;
        let net_amount = gross_amount - retained;
        if retained <= 0 || net_amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let id = lock_invoice_id(&env, &invoice);
        record_spent(&env, &cfg, gross_amount);

        let tk = token::Client::new(&env, &cfg.token);
        let me = env.current_contract_address();
        tk.transfer(&me, &supplier, &net_amount);
        tk.transfer(&me, &tax_vault, &retained);

        let p = Payment {
            id,
            supplier: supplier.clone(),
            amount: net_amount,
            invoice,
            status: Status::Paid,
            created_at: env.ledger().timestamp(),
        };
        save_payment(&env, &p);
        env.events()
            .publish((symbol_short!("withhold"), supplier), (id, net_amount, retained));
        p
    }

    /// Abre un plan de pagos en parcialidades con anticipo inmediato en cadena y bloqueo de reserva
    /// para las entregas restantes.
    pub fn open_installment_plan(
        env: Env,
        supplier: Address,
        total_amount: i128,
        upfront_bps: u32,
        installments: u32,
        invoice: String,
    ) -> InstallmentPlan {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        if total_amount <= 0 || installments == 0 || installments > 12 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        if upfront_bps < 1_000 || upfront_bps > 5_000 {
            panic_with_error!(&env, Error::InvalidBasisPoints);
        }
        let s = require_active_supplier(&env, &supplier);
        if total_amount > s.max_per_tx {
            panic_with_error!(&env, Error::ExceedsTxLimit);
        }
        if available_balance(&env, &cfg) < total_amount {
            panic_with_error!(&env, Error::InsufficientFunds);
        }

        let upfront = (total_amount * (upfront_bps as i128)) / 10_000;
        let remaining = total_amount - upfront;
        if upfront <= 0 || remaining <= 0 || upfront > cfg.approval_threshold {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let id = lock_invoice_id(&env, &invoice);
        record_spent(&env, &cfg, upfront);
        add_reserved(&env, remaining);

        let tk = token::Client::new(&env, &cfg.token);
        let me = env.current_contract_address();
        tk.transfer(&me, &supplier, &upfront);

        let plan = InstallmentPlan {
            id,
            supplier: supplier.clone(),
            total: total_amount,
            remaining,
            installments,
            paid_count: 0,
            invoice,
            active: true,
        };
        let pkey = DataKey::Plan(id);
        env.storage().persistent().set(&pkey, &plan);
        env.storage().persistent().extend_ttl(&pkey, PERSIST_TTL / 2, PERSIST_TTL);
        env.events()
            .publish((symbol_short!("plan_new"), supplier), (id, upfront, remaining));
        plan
    }

    /// Libera y transfiere el siguiente tramo de un plan de parcialidades desde el escrow reservado.
    pub fn pay_installment(env: Env, plan_id: u64) -> InstallmentPlan {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        let pkey = DataKey::Plan(plan_id);
        let mut plan: InstallmentPlan = env
            .storage()
            .persistent()
            .get(&pkey)
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        if !plan.active || plan.paid_count >= plan.installments {
            panic_with_error!(&env, Error::InstallmentCompleted);
        }
        require_active_supplier(&env, &plan.supplier);

        let left = (plan.installments - plan.paid_count) as i128;
        let tranche = if left == 1 { plan.remaining } else { plan.remaining / left };
        if tranche <= 0 || tranche > cfg.approval_threshold {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let tk = token::Client::new(&env, &cfg.token);
        let me = env.current_contract_address();
        if tk.balance(&me) < tranche {
            panic_with_error!(&env, Error::InsufficientFunds);
        }

        record_spent(&env, &cfg, tranche);
        add_reserved(&env, -tranche);
        tk.transfer(&me, &plan.supplier, &tranche);

        plan.remaining -= tranche;
        plan.paid_count += 1;
        if plan.paid_count == plan.installments {
            plan.active = false;
        }
        env.storage().persistent().set(&pkey, &plan);
        env.storage().persistent().extend_ttl(&pkey, PERSIST_TTL / 2, PERSIST_TTL);
        env.events()
            .publish((symbol_short!("plan_pay"), plan.supplier.clone()), (plan_id, tranche, plan.paid_count));
        plan
    }

    /// Aplica un CFDI de Egreso (nota de crédito) a una factura Pending, libera el excedente
    /// comprometido en la reserva y liquida únicamente el saldo neto al proveedor.
    pub fn settle_with_credit_note(
        env: Env,
        id: u64,
        credit_amount: i128,
        credit_note_uuid: String,
    ) -> Payment {
        let cfg = config(&env);
        cfg.admin.require_auth();
        require_not_paused(&env);
        bump(&env);

        if credit_amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let mut p: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));
        if p.status != Status::Pending {
            panic_with_error!(&env, Error::NotPending);
        }
        if env.ledger().timestamp() > p.created_at + PENDING_TTL_SECS {
            panic_with_error!(&env, Error::Expired);
        }
        if credit_amount >= p.amount {
            panic_with_error!(&env, Error::CreditExceedsInvoice);
        }
        require_active_supplier(&env, &p.supplier);

        let cn_key = DataKey::Invoice(credit_note_uuid.clone());
        if env.storage().persistent().has(&cn_key) {
            panic_with_error!(&env, Error::DuplicateInvoice);
        }
        env.storage().persistent().set(&cn_key, &id);
        env.storage().persistent().extend_ttl(&cn_key, PERSIST_TTL / 2, PERSIST_TTL);

        let original_amount = p.amount;
        p.amount = original_amount - credit_amount;
        add_reserved(&env, -original_amount);
        execute(&env, &cfg, &mut p);
        env.events()
            .publish((symbol_short!("crednote"), p.supplier.clone()), (id, credit_amount, p.amount));
        p
    }

    /// Liquidación anticipada con descuento por pronto pago (0.5% a 20%): paga el neto al proveedor
    /// y transfiere el rendimiento ahorrado a la bóveda de ahorro financiero de la empresa.
    pub fn pay_early_discounted(
        env: Env,
        supplier: Address,
        face_amount: i128,
        discount_bps: u32,
        savings_vault: Address,
        invoice: String,
    ) -> Payment {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        if face_amount <= 0 || face_amount > cfg.approval_threshold || savings_vault == supplier {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        if discount_bps < 50 || discount_bps > 2_000 {
            panic_with_error!(&env, Error::InvalidBasisPoints);
        }
        let s = require_active_supplier(&env, &supplier);
        if face_amount > s.max_per_tx {
            panic_with_error!(&env, Error::ExceedsTxLimit);
        }
        if available_balance(&env, &cfg) < face_amount {
            panic_with_error!(&env, Error::InsufficientFunds);
        }

        let discount = (face_amount * (discount_bps as i128)) / 10_000;
        let net_amount = face_amount - discount;
        if discount <= 0 || net_amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let id = lock_invoice_id(&env, &invoice);
        record_spent(&env, &cfg, face_amount);

        let tk = token::Client::new(&env, &cfg.token);
        let me = env.current_contract_address();
        tk.transfer(&me, &supplier, &net_amount);
        tk.transfer(&me, &savings_vault, &discount);

        let p = Payment {
            id,
            supplier: supplier.clone(),
            amount: net_amount,
            invoice,
            status: Status::Paid,
            created_at: env.ledger().timestamp(),
        };
        save_payment(&env, &p);
        env.events()
            .publish((symbol_short!("pronto"), supplier), (id, net_amount, discount));
        p
    }

    /// Dispersión compartida por centro de costos / pedimento aduanal: divide atómicamente una
    /// operación entre dos proveedores de lista blanca según puntos base (primary_bps).
    pub fn split_cost_center_pay(
        env: Env,
        primary_supplier: Address,
        secondary_supplier: Address,
        total_amount: i128,
        primary_bps: u32,
        invoice: String,
    ) -> Vec<Payment> {
        let cfg = config(&env);
        cfg.operator.require_auth();
        require_not_paused(&env);
        bump(&env);

        if total_amount <= 0 || total_amount > cfg.approval_threshold || primary_supplier == secondary_supplier {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        if primary_bps < 1_000 || primary_bps > 9_000 {
            panic_with_error!(&env, Error::InvalidBasisPoints);
        }
        let s1 = require_active_supplier(&env, &primary_supplier);
        let s2 = require_active_supplier(&env, &secondary_supplier);

        let leg1 = (total_amount * (primary_bps as i128)) / 10_000;
        let leg2 = total_amount - leg1;
        if leg1 <= 0 || leg2 <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        if leg1 > s1.max_per_tx || leg2 > s2.max_per_tx {
            panic_with_error!(&env, Error::ExceedsTxLimit);
        }
        if available_balance(&env, &cfg) < total_amount {
            panic_with_error!(&env, Error::InsufficientFunds);
        }

        let id1 = lock_invoice_id(&env, &invoice);
        let id2: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(id1 + 1);
        env.storage().instance().set(&DataKey::NextId, &(id2 + 1));

        let mut p1 = Payment {
            id: id1,
            supplier: primary_supplier.clone(),
            amount: leg1,
            invoice: invoice.clone(),
            status: Status::Pending,
            created_at: env.ledger().timestamp(),
        };
        let mut p2 = Payment {
            id: id2,
            supplier: secondary_supplier.clone(),
            amount: leg2,
            invoice,
            status: Status::Pending,
            created_at: env.ledger().timestamp(),
        };
        execute(&env, &cfg, &mut p1);
        execute(&env, &cfg, &mut p2);

        let mut out = Vec::new(&env);
        out.push_back(p1);
        out.push_back(p2);
        env.events()
            .publish((symbol_short!("splitpay"), primary_supplier), (id1, id2, total_amount));
        out
    }

    // ---------- Lectura ----------

    pub fn get_config(env: Env) -> Config {
        config(&env)
    }

    pub fn get_supplier(env: Env, supplier: Address) -> Option<Supplier> {
        env.storage().persistent().get(&DataKey::Supplier(supplier))
    }

    pub fn get_payment(env: Env, id: u64) -> Option<Payment> {
        env.storage().persistent().get(&DataKey::Payment(id))
    }

    /// ¿Ya existe un pago (liquidado o retenido) para esta factura? Devuelve su id.
    pub fn invoice_payment(env: Env, invoice: String) -> Option<u64> {
        env.storage().persistent().get(&DataKey::Invoice(invoice))
    }

    pub fn spent_today(env: Env) -> i128 {
        spent(&env)
    }

    pub fn balance(env: Env) -> i128 {
        let cfg = config(&env);
        token::Client::new(&env, &cfg.token).balance(&env.current_contract_address())
    }

    pub fn is_paused(env: Env) -> bool {
        env.storage().instance().get(&DataKey::Paused).unwrap_or(false)
    }

    pub fn get_installment_plan(env: Env, plan_id: u64) -> Option<InstallmentPlan> {
        env.storage().persistent().get(&DataKey::Plan(plan_id))
    }
}

#[cfg(test)]
mod test;
