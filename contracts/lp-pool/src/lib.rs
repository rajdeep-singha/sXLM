#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, BytesN, Env, Symbol};

const BPS_DENOMINATOR: i128 = 10_000;

/// Storage layout version, reported by `version()`.
const CONTRACT_VERSION: u32 = 3;

/// Swap fee when none is stored.
const DEFAULT_FEE_BPS: i128 = 30; // 0.3%

/// Part of the swap fee taken as protocol fee, when none is stored.
///
/// Pools initialised before this field existed have no entry for it. Reading a
/// missing entry as zero (as versions before 3 did) switched protocol fees off
/// on the live pool after its upgrade; reading it as the default restores them.
const DEFAULT_PROTOCOL_FEE_BPS: i128 = 5; // 0.05% of swap input

/// Highest swap fee governance may set.
const MAX_FEE_BPS: i128 = 100; // 1%

// ---------- TTL constants ----------
const INSTANCE_LIFETIME_THRESHOLD: u32 = 100_800; // ~7 days
const INSTANCE_BUMP_AMOUNT: u32 = 518_400; // bump to ~30 days
const LP_LIFETIME_THRESHOLD: u32 = 518_400; // ~30 days
const LP_BUMP_AMOUNT: u32 = 3_110_400; // bump to ~180 days

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    SxlmToken,
    NativeToken,
    FeeBps,
    Initialized,
    ReserveXlm,
    ReserveSxlm,
    TotalLpSupply,
    LpBalance(Address),
    ProtocolFeeBps,
    AccruedProtocolFees,
    /// Vault address. Used to check the seed ratio, and as the destination for
    /// the vault's share of protocol fees.
    Vault,
    /// Share of protocol fees passed to the vault, in basis points.
    VaultShareBps,
    /// Governance contract. Once set, parameters need a passed proposal.
    Governance,
}

// --- Storage helpers ---

fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

fn extend_lp_balance(env: &Env, user: &Address) {
    let key = DataKey::LpBalance(user.clone());
    if env.storage().persistent().has(&key) {
        env.storage()
            .persistent()
            .extend_ttl(&key, LP_LIFETIME_THRESHOLD, LP_BUMP_AMOUNT);
    }
}

fn read_i128(env: &Env, key: &DataKey) -> i128 {
    env.storage().instance().get(key).unwrap_or(0)
}

fn write_i128(env: &Env, key: &DataKey, val: i128) {
    env.storage().instance().set(key, &val);
}

fn read_sxlm_token(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::SxlmToken).unwrap()
}

fn read_native_token(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::NativeToken).unwrap()
}

fn read_fee_bps(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::FeeBps)
        .unwrap_or(DEFAULT_FEE_BPS)
}

fn read_protocol_fee_bps(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::ProtocolFeeBps)
        .unwrap_or(DEFAULT_PROTOCOL_FEE_BPS)
}

fn read_vault_share_bps(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::VaultShareBps)
        .unwrap_or(DEFAULT_VAULT_SHARE_BPS)
}

/// Authorise a parameter change: governance once configured, admin until then.
fn require_param_authority(env: &Env) {
    match env
        .storage()
        .instance()
        .get::<DataKey, Address>(&DataKey::Governance)
    {
        Some(gov) => gov.require_auth(),
        None => read_admin(env).require_auth(),
    }
}

/// Validate and store one governable parameter.
fn apply_param(env: &Env, key: Symbol, value: i128) {
    if key == soroban_sdk::symbol_short!("swap_fee") {
        assert!(value >= 0 && value <= MAX_FEE_BPS, "swap fee out of range");
        assert!(
            value >= read_protocol_fee_bps(env),
            "swap fee below protocol fee"
        );
        write_i128(env, &DataKey::FeeBps, value);
    } else if key == soroban_sdk::symbol_short!("proto_fee") {
        // The protocol fee is carved out of the swap fee, so it cannot exceed it.
        assert!(
            value >= 0 && value <= read_fee_bps(env),
            "protocol fee above swap fee"
        );
        write_i128(env, &DataKey::ProtocolFeeBps, value);
    } else if key == soroban_sdk::symbol_short!("vlt_share") {
        assert!(
            value >= 0 && value <= BPS_DENOMINATOR,
            "vault share out of range"
        );
        write_i128(env, &DataKey::VaultShareBps, value);
    } else {
        panic!("unknown parameter");
    }
    env.events()
        .publish((soroban_sdk::symbol_short!("param"),), (key, value));
}

fn read_admin(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::Admin).unwrap()
}

fn read_lp_balance(env: &Env, user: &Address) -> i128 {
    let key = DataKey::LpBalance(user.clone());
    let val: i128 = env.storage().persistent().get(&key).unwrap_or(0);
    if val > 0 {
        env.storage()
            .persistent()
            .extend_ttl(&key, LP_LIFETIME_THRESHOLD, LP_BUMP_AMOUNT);
    }
    val
}

fn write_lp_balance(env: &Env, user: &Address, val: i128) {
    let key = DataKey::LpBalance(user.clone());
    env.storage().persistent().set(&key, &val);
    env.storage()
        .persistent()
        .extend_ttl(&key, LP_LIFETIME_THRESHOLD, LP_BUMP_AMOUNT);
}

/// Integer square root using Newton's method.
fn isqrt(n: i128) -> i128 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// How far the seeded ratio may sit from the vault rate, in basis points.
const SEED_TOLERANCE_BPS: i128 = 200; // 2%

/// Share of collected protocol fees that reaches sXLM holders.
const DEFAULT_VAULT_SHARE_BPS: i128 = 8000; // 80%

/// Reject an opening deposit that prices sXLM far from what the vault says a
/// share is worth. Skipped when no vault is configured, which is only the case
/// for a pool deployed before this check existed and not yet migrated.
fn require_seed_near_vault_rate(env: &Env, xlm_amount: i128, sxlm_amount: i128) {
    let vault: Option<Address> = env.storage().instance().get(&DataKey::Vault);
    let vault = match vault {
        Some(v) => v,
        None => return,
    };

    let rate = VaultRateClient::new(env, &vault).get_exchange_rate();
    if rate <= 0 {
        return;
    }

    // Price the pool would open at, scaled the same way as the vault rate.
    let implied = xlm_amount * 10_000_000 / sxlm_amount;
    let drift = if implied > rate {
        implied - rate
    } else {
        rate - implied
    };
    assert!(
        drift * 10_000 <= rate * SEED_TOLERANCE_BPS,
        "seed ratio too far from the vault exchange rate"
    );
}

#[contract]
pub struct LpPoolContract;

#[contractimpl]
impl LpPoolContract {
    /// Initialize the LP pool.
    pub fn initialize(
        env: Env,
        admin: Address,
        sxlm_token: Address,
        native_token: Address,
        fee_bps: u32,
        vault: Address,
    ) {
        let already: bool = env
            .storage()
            .instance()
            .get(&DataKey::Initialized)
            .unwrap_or(false);
        if already {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Initialized, &true);
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::SxlmToken, &sxlm_token);
        env.storage()
            .instance()
            .set(&DataKey::NativeToken, &native_token);
        assert!((fee_bps as i128) <= MAX_FEE_BPS, "swap fee out of range");
        assert!(
            (fee_bps as i128) >= DEFAULT_PROTOCOL_FEE_BPS,
            "swap fee below protocol fee"
        );
        env.storage()
            .instance()
            .set(&DataKey::FeeBps, &(fee_bps as i128));
        env.storage().instance().set(&DataKey::Vault, &vault);
        write_i128(&env, &DataKey::ProtocolFeeBps, DEFAULT_PROTOCOL_FEE_BPS);
        write_i128(&env, &DataKey::AccruedProtocolFees, 0);
        extend_instance(&env);
    }

    /// Upgrade the contract WASM. Only callable by admin.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        let admin = read_admin(&env);
        admin.require_auth();
        env.deployer().update_current_contract_wasm(new_wasm_hash);
    }

    /// Point the pool at the vault, once. Only needed to migrate a pool
    /// deployed before the seed-ratio check existed.
    pub fn set_vault(env: Env, vault: Address) {
        let admin = read_admin(&env);
        admin.require_auth();
        if env.storage().instance().has(&DataKey::Vault) {
            panic!("vault already set");
        }
        extend_instance(&env);
        env.storage().instance().set(&DataKey::Vault, &vault);
    }

    pub fn vault(env: Env) -> Address {
        extend_instance(&env);
        env.storage()
            .instance()
            .get(&DataKey::Vault)
            .expect("vault not configured")
    }

    /// Bump instance TTL — can be called by anyone to keep contract alive.
    pub fn bump_instance(env: Env) {
        extend_instance(&env);
    }

    /// Add liquidity to the pool. Returns LP tokens minted.
    /// Only transfers the proportional amounts needed; excess stays with the user.
    pub fn add_liquidity(env: Env, user: Address, xlm_amount: i128, sxlm_amount: i128) -> i128 {
        user.require_auth();
        assert!(
            xlm_amount > 0 && sxlm_amount > 0,
            "amounts must be positive"
        );
        extend_instance(&env);

        let reserve_xlm = read_i128(&env, &DataKey::ReserveXlm);
        let reserve_sxlm = read_i128(&env, &DataKey::ReserveSxlm);
        let total_lp = read_i128(&env, &DataKey::TotalLpSupply);

        // Calculate actual amounts and LP tokens
        let (actual_xlm, actual_sxlm, lp_minted) = if total_lp == 0 {
            // First deposit sets the price for everyone who follows. sXLM is a
            // claim on the vault, so its fair price is the vault exchange rate
            // — not 1:1. Seeding at parity when a share is worth more than one
            // XLM simply hands the difference to the first arbitrageur.
            require_seed_near_vault_rate(&env, xlm_amount, sxlm_amount);
            (xlm_amount, sxlm_amount, isqrt(xlm_amount * sxlm_amount))
        } else {
            // Proportional: use the limiting side, compute the other
            let lp_from_xlm = xlm_amount * total_lp / reserve_xlm;
            let lp_from_sxlm = sxlm_amount * total_lp / reserve_sxlm;
            if lp_from_xlm < lp_from_sxlm {
                // XLM is the limiting factor
                let needed_sxlm = lp_from_xlm * reserve_sxlm / total_lp;
                (xlm_amount, needed_sxlm, lp_from_xlm)
            } else {
                // sXLM is the limiting factor
                let needed_xlm = lp_from_sxlm * reserve_xlm / total_lp;
                (needed_xlm, sxlm_amount, lp_from_sxlm)
            }
        };
        assert!(lp_minted > 0, "insufficient liquidity minted");
        assert!(actual_xlm > 0 && actual_sxlm > 0, "zero deposit");

        // Only transfer the amounts actually needed (no excess taken)
        let native = read_native_token(&env);
        let sxlm = read_sxlm_token(&env);
        token::Client::new(&env, &native).transfer(
            &user,
            &env.current_contract_address(),
            &actual_xlm,
        );
        token::Client::new(&env, &sxlm).transfer(
            &user,
            &env.current_contract_address(),
            &actual_sxlm,
        );

        // Update state with actual amounts
        write_i128(&env, &DataKey::ReserveXlm, reserve_xlm + actual_xlm);
        write_i128(&env, &DataKey::ReserveSxlm, reserve_sxlm + actual_sxlm);
        write_i128(&env, &DataKey::TotalLpSupply, total_lp + lp_minted);

        let user_lp = read_lp_balance(&env, &user);
        write_lp_balance(&env, &user, user_lp + lp_minted);

        env.events().publish(
            (soroban_sdk::symbol_short!("add_liq"),),
            (user, actual_xlm, actual_sxlm, lp_minted),
        );

        lp_minted
    }

    /// Remove liquidity from the pool. Returns (xlm_out, sxlm_out).
    pub fn remove_liquidity(env: Env, user: Address, lp_amount: i128) -> (i128, i128) {
        user.require_auth();
        assert!(lp_amount > 0, "amount must be positive");
        extend_instance(&env);

        let user_lp = read_lp_balance(&env, &user);
        assert!(user_lp >= lp_amount, "insufficient LP balance");

        let reserve_xlm = read_i128(&env, &DataKey::ReserveXlm);
        let reserve_sxlm = read_i128(&env, &DataKey::ReserveSxlm);
        let total_lp = read_i128(&env, &DataKey::TotalLpSupply);

        let xlm_out = lp_amount * reserve_xlm / total_lp;
        let sxlm_out = lp_amount * reserve_sxlm / total_lp;

        assert!(xlm_out > 0 && sxlm_out > 0, "insufficient output");

        // Update state
        write_i128(&env, &DataKey::ReserveXlm, reserve_xlm - xlm_out);
        write_i128(&env, &DataKey::ReserveSxlm, reserve_sxlm - sxlm_out);
        write_i128(&env, &DataKey::TotalLpSupply, total_lp - lp_amount);
        write_lp_balance(&env, &user, user_lp - lp_amount);

        // Transfer tokens out
        let native = read_native_token(&env);
        let sxlm = read_sxlm_token(&env);
        token::Client::new(&env, &native).transfer(
            &env.current_contract_address(),
            &user,
            &xlm_out,
        );
        token::Client::new(&env, &sxlm).transfer(&env.current_contract_address(), &user, &sxlm_out);

        env.events().publish(
            (soroban_sdk::symbol_short!("rm_liq"),),
            (user, lp_amount, xlm_out, sxlm_out),
        );

        (xlm_out, sxlm_out)
    }

    /// Swap XLM for sXLM. Returns sXLM received. min_out provides slippage protection.
    pub fn swap_xlm_to_sxlm(env: Env, user: Address, xlm_amount: i128, min_out: i128) -> i128 {
        user.require_auth();
        assert!(xlm_amount > 0, "amount must be positive");
        extend_instance(&env);

        let fee_bps = read_fee_bps(&env);
        let amount_after_fee = xlm_amount * (BPS_DENOMINATOR - fee_bps) / BPS_DENOMINATOR;

        let reserve_xlm = read_i128(&env, &DataKey::ReserveXlm);
        let reserve_sxlm = read_i128(&env, &DataKey::ReserveSxlm);
        assert!(reserve_xlm > 0 && reserve_sxlm > 0, "pool has no liquidity");

        // x * y = k → sxlm_out = reserve_sxlm - k / (reserve_xlm + amount_after_fee)
        let sxlm_out =
            reserve_sxlm - (reserve_xlm * reserve_sxlm) / (reserve_xlm + amount_after_fee);
        assert!(
            sxlm_out > 0 && sxlm_out < reserve_sxlm,
            "insufficient liquidity"
        );
        assert!(sxlm_out >= min_out, "slippage: output below minimum");

        // Transfer
        let native = read_native_token(&env);
        let sxlm = read_sxlm_token(&env);
        token::Client::new(&env, &native).transfer(
            &user,
            &env.current_contract_address(),
            &xlm_amount,
        );
        token::Client::new(&env, &sxlm).transfer(&env.current_contract_address(), &user, &sxlm_out);

        // Protocol fee: carve out a portion of the LP fee for the protocol.
        // Bounded by the fee itself, so a misconfigured pair can never take
        // more than the swapper paid.
        let total_fee = xlm_amount - amount_after_fee;
        let protocol_fee_bps = read_protocol_fee_bps(&env);
        let protocol_cut = if fee_bps <= 0 {
            0
        } else {
            let cut = total_fee * protocol_fee_bps / fee_bps;
            if cut > total_fee {
                total_fee
            } else {
                cut
            }
        };

        // Reserve gets full amount MINUS protocol cut
        write_i128(
            &env,
            &DataKey::ReserveXlm,
            reserve_xlm + xlm_amount - protocol_cut,
        );
        write_i128(&env, &DataKey::ReserveSxlm, reserve_sxlm - sxlm_out);

        // Accumulate protocol fees
        let accrued = read_i128(&env, &DataKey::AccruedProtocolFees);
        write_i128(&env, &DataKey::AccruedProtocolFees, accrued + protocol_cut);

        env.events().publish(
            (soroban_sdk::symbol_short!("swap"),),
            (user, xlm_amount, sxlm_out),
        );

        sxlm_out
    }

    /// Swap sXLM for XLM. Returns XLM received. min_out provides slippage protection.
    pub fn swap_sxlm_to_xlm(env: Env, user: Address, sxlm_amount: i128, min_out: i128) -> i128 {
        user.require_auth();
        assert!(sxlm_amount > 0, "amount must be positive");
        extend_instance(&env);

        let fee_bps = read_fee_bps(&env);
        let amount_after_fee = sxlm_amount * (BPS_DENOMINATOR - fee_bps) / BPS_DENOMINATOR;

        let reserve_xlm = read_i128(&env, &DataKey::ReserveXlm);
        let reserve_sxlm = read_i128(&env, &DataKey::ReserveSxlm);
        assert!(reserve_xlm > 0 && reserve_sxlm > 0, "pool has no liquidity");

        let xlm_out =
            reserve_xlm - (reserve_xlm * reserve_sxlm) / (reserve_sxlm + amount_after_fee);
        assert!(
            xlm_out > 0 && xlm_out < reserve_xlm,
            "insufficient liquidity"
        );
        assert!(xlm_out >= min_out, "slippage: output below minimum");

        // Transfer
        let native = read_native_token(&env);
        let sxlm = read_sxlm_token(&env);
        token::Client::new(&env, &sxlm).transfer(
            &user,
            &env.current_contract_address(),
            &sxlm_amount,
        );
        token::Client::new(&env, &native).transfer(
            &env.current_contract_address(),
            &user,
            &xlm_out,
        );

        // Update reserves
        write_i128(&env, &DataKey::ReserveSxlm, reserve_sxlm + sxlm_amount);
        write_i128(&env, &DataKey::ReserveXlm, reserve_xlm - xlm_out);

        env.events().publish(
            (soroban_sdk::symbol_short!("swap"),),
            (user, sxlm_amount, xlm_out),
        );

        xlm_out
    }

    // ==========================================================
    // Protocol fee management
    // ==========================================================

    /// Collect accrued protocol fees. Admin-only. Transfers XLM to admin and resets counter.
    /// Sweep accrued protocol fees.
    ///
    /// The vault's share is transferred to it directly — the vault derives its
    /// assets from its own balance, so XLM arriving raises the exchange rate for
    /// every sXLM holder without a call. The remainder goes to the admin as
    /// protocol revenue.
    ///
    /// Callable by anyone: it only moves fees to their two fixed destinations.
    pub fn collect_protocol_fees(env: Env) -> i128 {
        extend_instance(&env);

        let accrued = read_i128(&env, &DataKey::AccruedProtocolFees);
        if accrued <= 0 {
            return 0;
        }
        write_i128(&env, &DataKey::AccruedProtocolFees, 0);

        let native = read_native_token(&env);
        let native_client = token::Client::new(&env, &native);

        let share_bps = read_vault_share_bps(&env);

        let to_vault = match env
            .storage()
            .instance()
            .get::<DataKey, Address>(&DataKey::Vault)
        {
            Some(vault) => {
                let share = accrued * share_bps / 10_000;
                if share > 0 {
                    native_client.transfer(&env.current_contract_address(), &vault, &share);
                }
                share
            }
            // No vault configured yet: everything goes to the admin rather than
            // being stranded.
            None => 0,
        };

        let to_admin = accrued - to_vault;
        if to_admin > 0 {
            let admin = read_admin(&env);
            native_client.transfer(&env.current_contract_address(), &admin, &to_admin);
        }

        env.events().publish(
            (soroban_sdk::symbol_short!("fees_out"),),
            (to_vault, to_admin),
        );

        accrued
    }

    /// Set protocol fee in basis points (portion of LP fee taken for protocol).
    /// Same power as `set_param("proto_fee", ..)`: governance once configured,
    /// the admin until then. Kept for existing callers.
    pub fn set_protocol_fee_bps(env: Env, bps: u32) {
        require_param_authority(&env);
        extend_instance(&env);
        apply_param(&env, soroban_sdk::symbol_short!("proto_fee"), bps as i128);
    }

    /// Apply a governance-approved parameter change.
    pub fn set_param(env: Env, key: Symbol, value: i128) {
        require_param_authority(&env);
        extend_instance(&env);
        apply_param(&env, key, value);
    }

    /// Hand parameter control to the governance contract, once.
    pub fn set_governance(env: Env, governance: Address) {
        let admin = read_admin(&env);
        admin.require_auth();
        if env.storage().instance().has(&DataKey::Governance) {
            panic!("governance already set");
        }
        extend_instance(&env);
        env.storage()
            .instance()
            .set(&DataKey::Governance, &governance);
        env.events()
            .publish((soroban_sdk::symbol_short!("gov_set"),), governance);
    }

    pub fn governance(env: Env) -> Address {
        extend_instance(&env);
        env.storage()
            .instance()
            .get(&DataKey::Governance)
            .expect("governance not configured")
    }

    /// Transfer the admin role. Both the current and the new admin must sign.
    pub fn set_admin(env: Env, new_admin: Address) {
        let admin = read_admin(&env);
        admin.require_auth();
        new_admin.require_auth();
        extend_instance(&env);
        env.storage().instance().set(&DataKey::Admin, &new_admin);
        env.events()
            .publish((soroban_sdk::symbol_short!("admin"),), (admin, new_admin));
    }

    pub fn admin(env: Env) -> Address {
        extend_instance(&env);
        read_admin(&env)
    }

    pub fn fee_bps(env: Env) -> i128 {
        extend_instance(&env);
        read_fee_bps(&env)
    }

    pub fn vault_share_bps(env: Env) -> i128 {
        extend_instance(&env);
        read_vault_share_bps(&env)
    }

    pub fn version(_env: Env) -> u32 {
        CONTRACT_VERSION
    }

    // --- Views ---

    /// Returns accrued protocol fees in XLM stroops.
    pub fn accrued_protocol_fees(env: Env) -> i128 {
        extend_instance(&env);
        read_i128(&env, &DataKey::AccruedProtocolFees)
    }

    /// Returns protocol fee in basis points.
    pub fn protocol_fee_bps(env: Env) -> i128 {
        extend_instance(&env);
        read_protocol_fee_bps(&env)
    }

    /// Returns (reserve_xlm, reserve_sxlm).
    pub fn get_reserves(env: Env) -> (i128, i128) {
        extend_instance(&env);
        (
            read_i128(&env, &DataKey::ReserveXlm),
            read_i128(&env, &DataKey::ReserveSxlm),
        )
    }

    /// Returns price of sXLM in XLM (scaled by 1e7).
    pub fn get_price(env: Env) -> i128 {
        extend_instance(&env);
        let reserve_xlm = read_i128(&env, &DataKey::ReserveXlm);
        let reserve_sxlm = read_i128(&env, &DataKey::ReserveSxlm);
        if reserve_sxlm == 0 {
            return 10_000_000; // 1:1 default
        }
        reserve_xlm * 10_000_000 / reserve_sxlm
    }

    pub fn get_lp_balance(env: Env, user: Address) -> i128 {
        extend_instance(&env);
        extend_lp_balance(&env, &user);
        read_lp_balance(&env, &user)
    }

    pub fn total_lp_supply(env: Env) -> i128 {
        extend_instance(&env);
        read_i128(&env, &DataKey::TotalLpSupply)
    }
}

use soroban_sdk::contractclient;

#[contractclient(name = "VaultRateClient")]
pub trait VaultRateInterface {
    fn get_exchange_rate(env: Env) -> i128;
}

#[cfg(test)]
mod test {
    extern crate std;
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{symbol_short, token::StellarAssetClient, Env};

    /// Vault stand-in exposing only the rate the seed check reads.
    #[contract]
    pub struct MockVault;

    #[contractimpl]
    impl MockVault {
        pub fn set_rate(env: Env, rate: i128) {
            env.storage().instance().set(&symbol_short!("RATE"), &rate);
        }
        pub fn get_exchange_rate(env: Env) -> i128 {
            env.storage()
                .instance()
                .get(&symbol_short!("RATE"))
                .unwrap_or(10_000_000)
        }
    }

    fn setup_test() -> (Env, Address, Address, Address, Address, Address) {
        let (env, id, sx, na, u, ad, _v) = setup_with_vault();
        (env, id, sx, na, u, ad)
    }

    fn setup_with_vault() -> (Env, Address, Address, Address, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let user = Address::generate(&env);

        let sxlm_id = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let native_id = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();

        let contract_id = env.register_contract(None, LpPoolContract);
        let vault_id = env.register_contract(None, MockVault);
        let client = LpPoolContractClient::new(&env, &contract_id);
        client.initialize(&admin, &sxlm_id, &native_id, &30, &vault_id);

        // Mint tokens to user
        StellarAssetClient::new(&env, &sxlm_id).mint(&user, &1_000_000_0000000);
        StellarAssetClient::new(&env, &native_id).mint(&user, &1_000_000_0000000);

        (env, contract_id, sxlm_id, native_id, user, admin, vault_id)
    }

    #[test]
    fn test_initialize() {
        let (env, contract_id, _, _, _, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);
        let (rx, rs) = client.get_reserves();
        assert_eq!(rx, 0);
        assert_eq!(rs, 0);
        assert_eq!(client.total_lp_supply(), 0);
    }

    #[test]
    fn test_add_liquidity_first() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        let lp = client.add_liquidity(&user, &10_000_0000000, &10_000_0000000);
        assert!(lp > 0);
        assert_eq!(client.get_lp_balance(&user), lp);
        assert_eq!(client.total_lp_supply(), lp);

        let (rx, rs) = client.get_reserves();
        assert_eq!(rx, 10_000_0000000);
        assert_eq!(rs, 10_000_0000000);
    }

    #[test]
    fn test_add_and_remove_liquidity() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        let lp = client.add_liquidity(&user, &10_000_0000000, &10_000_0000000);

        // Remove half
        let (xlm_out, sxlm_out) = client.remove_liquidity(&user, &(lp / 2));
        assert!(xlm_out > 0);
        assert!(sxlm_out > 0);

        let (rx, rs) = client.get_reserves();
        assert!(rx > 0);
        assert!(rs > 0);
    }

    #[test]
    fn test_swap_xlm_to_sxlm() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        // Add liquidity first
        client.add_liquidity(&user, &100_000_0000000, &100_000_0000000);

        // Swap 1000 XLM for sXLM
        let sxlm_out = client.swap_xlm_to_sxlm(&user, &1_000_0000000, &0);
        assert!(sxlm_out > 0);
        // Due to constant product, should be slightly less than 1000
        assert!(sxlm_out < 1_000_0000000);
    }

    #[test]
    fn test_swap_sxlm_to_xlm() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        client.add_liquidity(&user, &100_000_0000000, &100_000_0000000);

        let xlm_out = client.swap_sxlm_to_xlm(&user, &1_000_0000000, &0);
        assert!(xlm_out > 0);
        assert!(xlm_out < 1_000_0000000);
    }

    /// Opening the pool at parity when a share is worth more than one XLM
    /// hands the gap to whoever arbitrages it first.
    #[test]
    #[should_panic(expected = "seed ratio too far from the vault exchange rate")]
    fn seeding_far_from_the_vault_rate_is_refused() {
        let (env, contract_id, _, _, user, _, vault_id) = setup_with_vault();
        MockVaultClient::new(&env, &vault_id).set_rate(&20_320_044);

        // 1:1, while the vault says a share is worth 2.032 XLM.
        LpPoolContractClient::new(&env, &contract_id).add_liquidity(
            &user,
            &10_000_0000000,
            &10_000_0000000,
        );
    }

    #[test]
    fn seeding_at_the_vault_rate_is_accepted() {
        let (env, contract_id, _, _, user, _, vault_id) = setup_with_vault();
        MockVaultClient::new(&env, &vault_id).set_rate(&20_320_044);

        let client = LpPoolContractClient::new(&env, &contract_id);
        // 20,320 XLM against 10,000 sXLM ≈ the vault rate.
        let lp = client.add_liquidity(&user, &20_320_0440000, &10_000_0000000);
        assert!(lp > 0);
        assert_eq!(client.vault(), vault_id);
    }

    /// Swap fees are the pool's second yield source for sXLM holders: the
    /// vault's share is transferred straight to it, raising the exchange rate.
    #[test]
    fn protocol_fees_reach_the_vault() {
        let (env, contract_id, _, native_id, user, admin, vault_id) = setup_with_vault();
        let client = LpPoolContractClient::new(&env, &contract_id);
        client.add_liquidity(&user, &10_000_0000000, &10_000_0000000);

        // Swaps accrue a protocol cut on the input side.
        client.swap_xlm_to_sxlm(&user, &1_000_0000000, &0);
        let accrued = client.accrued_protocol_fees();
        assert!(accrued > 0, "no protocol fee accrued on a swap");

        let native = token::Client::new(&env, &native_id);
        let vault_before = native.balance(&vault_id);
        let admin_before = native.balance(&admin);

        let collected = client.collect_protocol_fees();
        assert_eq!(collected, accrued);

        let to_vault = native.balance(&vault_id) - vault_before;
        let to_admin = native.balance(&admin) - admin_before;

        assert_eq!(to_vault, accrued * 8000 / 10_000, "vault share wrong");
        assert_eq!(to_vault + to_admin, accrued, "fees went missing");
        assert_eq!(client.accrued_protocol_fees(), 0);
    }

    #[test]
    fn test_get_price() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        client.add_liquidity(&user, &100_000_0000000, &100_000_0000000);

        let price = client.get_price();
        // 1:1 only because this pool was seeded 1:1 against a vault still at
        // parity. It is not a peg — see seeding_far_from_the_vault_rate_is_refused.
        assert_eq!(price, 10_000_000);
    }

    #[test]
    fn test_price_changes_after_swap() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        client.add_liquidity(&user, &100_000_0000000, &100_000_0000000);

        // Swap XLM → sXLM (more XLM in pool, less sXLM)
        client.swap_xlm_to_sxlm(&user, &10_000_0000000, &0);

        let price = client.get_price();
        // sXLM should now be worth more XLM
        assert!(price > 10_000_000);
    }

    #[test]
    fn test_constant_product_invariant() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        client.add_liquidity(&user, &100_000_0000000, &100_000_0000000);
        let (rx0, rs0) = client.get_reserves();
        let k_before = rx0 * rs0;

        client.swap_xlm_to_sxlm(&user, &5_000_0000000, &0);
        let (rx1, rs1) = client.get_reserves();
        let k_after = rx1 * rs1;

        // k should increase (fees stay in pool)
        assert!(k_after >= k_before);
    }

    #[test]
    fn test_protocol_fee_collection() {
        let (env, contract_id, _, native_id, user, admin) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        client.add_liquidity(&user, &100_000_0000000, &100_000_0000000);

        assert_eq!(client.accrued_protocol_fees(), 0);
        assert_eq!(client.protocol_fee_bps(), 5);

        client.swap_xlm_to_sxlm(&user, &10_000_0000000, &0);

        let accrued = client.accrued_protocol_fees();
        assert!(accrued > 0, "protocol fees should accrue on XLM→sXLM swap");
        assert_eq!(accrued, 5_0000000);

        let admin_balance_before = token::Client::new(&env, &native_id).balance(&admin);
        let collected = client.collect_protocol_fees();
        let admin_balance_after = token::Client::new(&env, &native_id).balance(&admin);

        assert_eq!(collected, accrued);
        // The admin keeps the protocol share; the rest goes to sXLM holders.
        assert_eq!(
            admin_balance_after - admin_balance_before,
            accrued * 2000 / 10_000
        );
        assert_eq!(client.accrued_protocol_fees(), 0);
    }

    #[test]
    fn test_sxlm_to_xlm_no_protocol_fee() {
        let (env, contract_id, _, _, user, _) = setup_test();
        let client = LpPoolContractClient::new(&env, &contract_id);

        client.add_liquidity(&user, &100_000_0000000, &100_000_0000000);
        client.swap_sxlm_to_xlm(&user, &10_000_0000000, &0);
        assert_eq!(client.accrued_protocol_fees(), 0);
    }

    // ------------------------------------------------------------------
    // Version 3
    // ------------------------------------------------------------------

    #[test]
    fn reports_version_3() {
        let (env, id, ..) = setup_test();
        assert_eq!(LpPoolContractClient::new(&env, &id).version(), 3);
    }

    /// The live pool has no ProtocolFeeBps entry: it was initialised before
    /// the field existed. Version 3 reads the missing entry as the default, so
    /// protocol fees resume on the first swap after the upgrade.
    #[test]
    fn the_live_pool_resumes_protocol_fees_after_upgrade() {
        #[derive(Clone)]
        #[contracttype]
        enum Orphan {
            Paused,
        }

        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let sxlm = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let native = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let vault = env.register_contract(None, MockVault);
        let id = env.register_contract(None, LpPoolContract);
        StellarAssetClient::new(&env, &native).mint(&id, &119_999_999);
        StellarAssetClient::new(&env, &sxlm).mint(&id, &60_000_000);
        StellarAssetClient::new(&env, &native).mint(&user, &10_0000000);

        // Instance storage exactly as read from mainnet on 2026-11-23.
        env.as_contract(&id, || {
            let st = env.storage().instance();
            st.set(&DataKey::Admin, &admin);
            st.set(&DataKey::FeeBps, &30i128);
            st.set(&DataKey::Initialized, &true);
            st.set(&DataKey::NativeToken, &native);
            st.set(&DataKey::ReserveSxlm, &60_000_000i128);
            st.set(&DataKey::ReserveXlm, &119_999_999i128);
            st.set(&DataKey::SxlmToken, &sxlm);
            st.set(&DataKey::TotalLpSupply, &84_852_812i128);
            st.set(&DataKey::Vault, &vault);
            st.set(&Orphan::Paused, &false);
        });

        let c = LpPoolContractClient::new(&env, &id);
        assert_eq!(c.protocol_fee_bps(), 5, "missing entry read as zero");
        assert_eq!(c.fee_bps(), 30);
        assert_eq!(c.vault_share_bps(), 8_000);
        assert_eq!(c.get_reserves(), (119_999_999, 60_000_000));

        c.swap_xlm_to_sxlm(&user, &1_0000000, &0);
        assert!(
            c.accrued_protocol_fees() > 0,
            "protocol fee still off after upgrade"
        );
    }

    #[test]
    fn the_protocol_fee_cannot_exceed_the_swap_fee() {
        let (env, id, ..) = setup_test();
        let c = LpPoolContractClient::new(&env, &id);
        assert!(c.try_set_protocol_fee_bps(&31).is_err());
        assert!(c.try_set_param(&symbol_short!("proto_fee"), &31).is_err());
        assert!(
            c.try_set_param(&symbol_short!("swap_fee"), &4).is_err(),
            "swap fee below protocol fee"
        );
        assert!(c.try_set_param(&symbol_short!("swap_fee"), &101).is_err());
        assert!(c
            .try_set_param(&symbol_short!("vlt_share"), &10_001)
            .is_err());
        assert!(c.try_set_param(&symbol_short!("nope"), &1).is_err());

        c.set_param(&symbol_short!("swap_fee"), &50);
        c.set_param(&symbol_short!("proto_fee"), &50);
        c.set_param(&symbol_short!("vlt_share"), &9_000);
        assert_eq!(c.fee_bps(), 50);
        assert_eq!(c.protocol_fee_bps(), 50);
        assert_eq!(c.vault_share_bps(), 9_000);
    }

    /// The protocol cut is bounded by the fee the swapper paid, whatever is
    /// stored. Before version 3 a stored protocol fee above the swap fee took
    /// more than the fee out of the reserve.
    #[test]
    fn the_protocol_cut_never_exceeds_the_fee_paid() {
        let (env, id, _, _, user, _) = setup_test();
        let c = LpPoolContractClient::new(&env, &id);
        c.add_liquidity(&user, &10_000_0000000, &10_000_0000000);
        env.as_contract(&id, || write_i128(&env, &DataKey::ProtocolFeeBps, 90));

        let amount = 100_0000000;
        c.swap_xlm_to_sxlm(&user, &amount, &0);
        let fee_paid = amount - amount * (BPS_DENOMINATOR - 30) / BPS_DENOMINATOR;
        assert!(c.accrued_protocol_fees() <= fee_paid);
    }

    #[test]
    fn parameters_answer_to_governance_once_set() {
        let (env, id, _, _, _, admin) = setup_test();
        let c = LpPoolContractClient::new(&env, &id);
        c.set_protocol_fee_bps(&10);
        assert_eq!(env.auths()[0].0, admin);

        let gov = Address::generate(&env);
        c.set_governance(&gov);
        assert_eq!(c.governance(), gov);
        assert!(
            c.try_set_governance(&Address::generate(&env)).is_err(),
            "governance set twice"
        );

        c.set_protocol_fee_bps(&20);
        assert_eq!(env.auths()[0].0, gov, "the admin key bypassed governance");
        c.set_param(&symbol_short!("proto_fee"), &25);
        assert_eq!(env.auths()[0].0, gov);
        assert_eq!(c.protocol_fee_bps(), 25);
    }

    #[test]
    fn admin_rotation_needs_both_keys() {
        let (env, id, _, _, _, admin) = setup_test();
        let c = LpPoolContractClient::new(&env, &id);
        let next = Address::generate(&env);
        c.set_admin(&next);
        let signers: std::vec::Vec<Address> = env.auths().iter().map(|a| a.0.clone()).collect();
        assert!(signers.contains(&admin));
        assert!(signers.contains(&next));
        assert_eq!(c.admin(), next);
    }
}
