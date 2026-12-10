#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, BytesN, Env, Symbol};

const BPS_DENOMINATOR: i128 = 10_000;

/// Storage layout version, reported by `version()`.
const CONTRACT_VERSION: u32 = 3;
const MIN_PROPOSAL_BALANCE: i128 = 100_0000000; // 100 sXLM minimum to create proposal

// ---------- TTL constants ----------
const INSTANCE_LIFETIME_THRESHOLD: u32 = 100_800; // ~7 days
const INSTANCE_BUMP_AMOUNT: u32 = 518_400; // bump to ~30 days
const PROPOSAL_LIFETIME_THRESHOLD: u32 = 518_400; // ~30 days
const PROPOSAL_BUMP_AMOUNT: u32 = 3_110_400; // bump to ~180 days

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    SxlmToken,
    VotingPeriodLedgers,
    QuorumBps,
    Initialized,
    ProposalCount,
    Proposal(u64),
    Vote(u64, Address), // (proposal_id, voter) → bool
    /// sXLM escrowed by a voter for a proposal, returned after voting closes.
    VoteWeight(u64, Address),
    // Governable parameter storage (result of executed proposals)
    Param(Symbol),
    /// Ledgers that must pass between voting closing and execution.
    ExecutionDelayLedgers,
}

#[derive(Clone)]
#[contracttype]
pub struct Proposal {
    pub id: u64,
    pub proposer: Address,
    /// Contract the approved change is applied to.
    pub target: Address,
    pub param_key: Symbol,
    pub new_value: i128,
    pub votes_for: i128,
    pub votes_against: i128,
    pub start_ledger: u32,
    pub end_ledger: u32,
    /// Earliest ledger at which this proposal may execute. Voting closing and
    /// execution are deliberately separated so a passing proposal can be seen
    /// and reacted to before it takes effect.
    pub eta: u32,
    /// Share supply at creation. Quorum is measured against this rather than a
    /// figure an admin can set, and freezing it stops a proposal's own
    /// mint/burn activity from moving the bar it has to clear.
    pub supply_snapshot: i128,
    pub executed: bool,
}

// --- Storage helpers ---

fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

fn extend_proposal(env: &Env, id: u64) {
    let key = DataKey::Proposal(id);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            PROPOSAL_LIFETIME_THRESHOLD,
            PROPOSAL_BUMP_AMOUNT,
        );
    }
}

fn extend_vote(env: &Env, proposal_id: u64, voter: &Address) {
    let key = DataKey::Vote(proposal_id, voter.clone());
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            PROPOSAL_LIFETIME_THRESHOLD,
            PROPOSAL_BUMP_AMOUNT,
        );
    }
}

fn read_admin(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::Admin).unwrap()
}

fn read_sxlm_token(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::SxlmToken).unwrap()
}

fn read_voting_period(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::VotingPeriodLedgers)
        .unwrap_or(17280u32) // ~24 hours
}

fn read_execution_delay(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::ExecutionDelayLedgers)
        .unwrap_or(17280u32) // ~24 hours
}

fn read_vote_weight(env: &Env, proposal_id: u64, voter: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::VoteWeight(proposal_id, voter.clone()))
        .unwrap_or(0)
}

fn read_quorum_bps(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::QuorumBps)
        .unwrap_or(1000) // 10%
}

fn next_proposal_id(env: &Env) -> u64 {
    let id: u64 = env
        .storage()
        .instance()
        .get(&DataKey::ProposalCount)
        .unwrap_or(0);
    env.storage()
        .instance()
        .set(&DataKey::ProposalCount, &(id + 1));
    id
}

fn read_proposal(env: &Env, id: u64) -> Proposal {
    let key = DataKey::Proposal(id);
    let proposal: Proposal = env.storage().persistent().get(&key).unwrap();
    // Extend TTL on read
    env.storage()
        .persistent()
        .extend_ttl(&key, PROPOSAL_LIFETIME_THRESHOLD, PROPOSAL_BUMP_AMOUNT);
    proposal
}

fn write_proposal(env: &Env, proposal: &Proposal) {
    let key = DataKey::Proposal(proposal.id);
    env.storage().persistent().set(&key, proposal);
    env.storage()
        .persistent()
        .extend_ttl(&key, PROPOSAL_LIFETIME_THRESHOLD, PROPOSAL_BUMP_AMOUNT);
}

fn has_voted(env: &Env, proposal_id: u64, voter: &Address) -> bool {
    let key = DataKey::Vote(proposal_id, voter.clone());
    let val: bool = env.storage().persistent().get(&key).unwrap_or(false);
    if val {
        env.storage().persistent().extend_ttl(
            &key,
            PROPOSAL_LIFETIME_THRESHOLD,
            PROPOSAL_BUMP_AMOUNT,
        );
    }
    val
}

fn set_voted(env: &Env, proposal_id: u64, voter: &Address) {
    let key = DataKey::Vote(proposal_id, voter.clone());
    env.storage().persistent().set(&key, &true);
    env.storage()
        .persistent()
        .extend_ttl(&key, PROPOSAL_LIFETIME_THRESHOLD, PROPOSAL_BUMP_AMOUNT);
}

#[contract]
pub struct GovernanceContract;

#[contractimpl]
impl GovernanceContract {
    /// Initialize the governance contract.
    pub fn initialize(
        env: Env,
        admin: Address,
        sxlm_token: Address,
        voting_period_ledgers: u32,
        quorum_bps: u32,
        execution_delay_ledgers: u32,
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
            .set(&DataKey::VotingPeriodLedgers, &voting_period_ledgers);
        env.storage()
            .instance()
            .set(&DataKey::QuorumBps, &(quorum_bps as i128));
        assert!(quorum_bps > 0, "quorum must be greater than zero");
        env.storage()
            .instance()
            .set(&DataKey::ExecutionDelayLedgers, &execution_delay_ledgers);
        extend_instance(&env);
    }

    /// Upgrade the contract WASM. Only callable by admin.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        let admin = read_admin(&env);
        admin.require_auth();
        env.deployer().update_current_contract_wasm(new_wasm_hash);
    }

    /// Bump instance TTL — can be called by anyone to keep contract alive.
    pub fn bump_instance(env: Env) {
        extend_instance(&env);
    }

    /// Transfer the admin role. Both the current and the new admin must sign.
    ///
    /// The admin here can only upgrade this contract; proposals, votes and
    /// execution never consult it.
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

    pub fn version(_env: Env) -> u32 {
        CONTRACT_VERSION
    }

    /// Create a new governance proposal. Proposer must hold minimum sXLM balance.
    pub fn create_proposal(
        env: Env,
        proposer: Address,
        target: Address,
        param_key: Symbol,
        new_value: i128,
    ) -> u64 {
        proposer.require_auth();
        extend_instance(&env);

        // Check minimum sXLM balance
        let sxlm = read_sxlm_token(&env);
        let balance = token::Client::new(&env, &sxlm).balance(&proposer);
        assert!(
            balance >= MIN_PROPOSAL_BALANCE,
            "insufficient sXLM to create proposal"
        );

        let id = next_proposal_id(&env);
        let current_ledger = env.ledger().sequence();
        let voting_period = read_voting_period(&env);
        let end_ledger = current_ledger + voting_period;
        let supply_snapshot = SxlmSupplyClient::new(&env, &sxlm).total_supply();
        assert!(supply_snapshot > 0, "no shares in circulation");

        let proposal = Proposal {
            id,
            proposer: proposer.clone(),
            target: target.clone(),
            param_key: param_key.clone(),
            new_value,
            votes_for: 0,
            votes_against: 0,
            start_ledger: current_ledger,
            end_ledger,
            eta: end_ledger + read_execution_delay(&env),
            supply_snapshot,
            executed: false,
        };

        write_proposal(&env, &proposal);

        env.events().publish(
            (soroban_sdk::symbol_short!("propose"),),
            (id, proposer, param_key),
        );

        id
    }

    /// Vote on a proposal by escrowing sXLM for the length of the vote.
    ///
    /// Weight is the amount escrowed, so the same shares cannot vote twice or
    /// be sold in the same ledger they voted in. Returned by `unlock_vote` once
    /// voting closes.
    pub fn vote(env: Env, voter: Address, proposal_id: u64, support: bool, amount: i128) {
        voter.require_auth();
        extend_instance(&env);
        extend_vote(&env, proposal_id, &voter);

        let mut proposal = read_proposal(&env, proposal_id);

        assert!(!proposal.executed, "proposal already executed");
        let current_ledger = env.ledger().sequence();
        assert!(
            current_ledger <= proposal.end_ledger,
            "voting period has ended"
        );
        assert!(!has_voted(&env, proposal_id, &voter), "already voted");
        assert!(amount > 0, "vote weight must be positive");

        // Escrow the shares. This is also the balance check: a voter without
        // the tokens cannot complete the transfer.
        let sxlm = read_sxlm_token(&env);
        token::Client::new(&env, &sxlm).transfer(&voter, &env.current_contract_address(), &amount);

        env.storage()
            .persistent()
            .set(&DataKey::VoteWeight(proposal_id, voter.clone()), &amount);
        env.storage().persistent().extend_ttl(
            &DataKey::VoteWeight(proposal_id, voter.clone()),
            PROPOSAL_LIFETIME_THRESHOLD,
            PROPOSAL_BUMP_AMOUNT,
        );

        if support {
            proposal.votes_for += amount;
        } else {
            proposal.votes_against += amount;
        }

        set_voted(&env, proposal_id, &voter);
        write_proposal(&env, &proposal);

        env.events().publish(
            (soroban_sdk::symbol_short!("voted"),),
            (proposal_id, voter, support, amount),
        );
    }

    /// Reclaim escrowed sXLM once voting on a proposal has closed.
    pub fn unlock_vote(env: Env, voter: Address, proposal_id: u64) {
        voter.require_auth();
        extend_instance(&env);

        let proposal = read_proposal(&env, proposal_id);
        assert!(
            env.ledger().sequence() > proposal.end_ledger,
            "voting period has not ended"
        );

        let weight = read_vote_weight(&env, proposal_id, &voter);
        assert!(weight > 0, "nothing to unlock");

        env.storage()
            .persistent()
            .remove(&DataKey::VoteWeight(proposal_id, voter.clone()));

        let sxlm = read_sxlm_token(&env);
        token::Client::new(&env, &sxlm).transfer(&env.current_contract_address(), &voter, &weight);

        env.events().publish(
            (soroban_sdk::symbol_short!("unlocked"),),
            (proposal_id, voter, weight),
        );
    }

    /// Execute a proposal if quorum met and passed.
    /// Stores the new parameter value on-chain for the admin/backend to read and propagate.
    pub fn execute_proposal(env: Env, proposal_id: u64) {
        extend_instance(&env);
        extend_proposal(&env, proposal_id);

        let mut proposal = read_proposal(&env, proposal_id);

        assert!(!proposal.executed, "proposal already executed");

        let current_ledger = env.ledger().sequence();
        assert!(
            current_ledger > proposal.end_ledger,
            "voting period not ended"
        );
        // Timelock. A proposal that has passed is visible for the delay before
        // it can take effect, which is the whole point of having one.
        assert!(current_ledger >= proposal.eta, "timelock has not elapsed");

        // Quorum against the supply snapshot taken at creation. Unconditional.
        let total_votes = proposal.votes_for + proposal.votes_against;
        assert!(total_votes > 0, "no votes cast");

        let quorum_bps = read_quorum_bps(&env);
        let min_votes_required = proposal.supply_snapshot * quorum_bps / BPS_DENOMINATOR;
        assert!(total_votes >= min_votes_required, "quorum not met");

        // Must pass: votes_for > votes_against
        assert!(
            proposal.votes_for > proposal.votes_against,
            "proposal did not pass"
        );

        // Apply the change to the target contract. Marking the proposal executed
        // first means a target that rejects the value cannot be retried in a
        // loop, and a reverting call takes the whole transaction with it anyway.
        proposal.executed = true;
        write_proposal(&env, &proposal);

        ParamTargetClient::new(&env, &proposal.target)
            .set_param(&proposal.param_key, &proposal.new_value);

        // Keep a local record of what was approved, for reading back.
        let param_key = DataKey::Param(proposal.param_key.clone());
        env.storage()
            .persistent()
            .set(&param_key, &proposal.new_value);
        env.storage().persistent().extend_ttl(
            &param_key,
            PROPOSAL_LIFETIME_THRESHOLD,
            PROPOSAL_BUMP_AMOUNT,
        );

        write_proposal(&env, &proposal);

        env.events().publish(
            (soroban_sdk::symbol_short!("executed"),),
            (proposal_id, proposal.param_key, proposal.new_value),
        );
    }

    // --- Views ---

    pub fn get_proposal(env: Env, id: u64) -> Proposal {
        extend_instance(&env);
        read_proposal(&env, id)
    }

    pub fn proposal_count(env: Env) -> u64 {
        extend_instance(&env);
        env.storage()
            .instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0)
    }

    pub fn get_vote_count(env: Env, id: u64) -> (i128, i128) {
        extend_instance(&env);
        let proposal = read_proposal(&env, id);
        (proposal.votes_for, proposal.votes_against)
    }

    /// sXLM a voter has escrowed on a proposal.
    pub fn get_vote_weight(env: Env, proposal_id: u64, voter: Address) -> i128 {
        extend_instance(&env);
        read_vote_weight(&env, proposal_id, &voter)
    }

    /// Ledgers between voting closing and execution becoming possible.
    pub fn execution_delay(env: Env) -> u32 {
        extend_instance(&env);
        read_execution_delay(&env)
    }

    /// Earliest ledger at which a proposal may execute.
    pub fn proposal_eta(env: Env, id: u64) -> u32 {
        extend_instance(&env);
        read_proposal(&env, id).eta
    }

    /// Read the last approved value for a parameter.
    ///
    /// This is a record, not the source of truth — execution applies the value
    /// to the target contract, and that contract is what to read for the live
    /// setting.
    pub fn get_param(env: Env, key: Symbol) -> i128 {
        extend_instance(&env);
        let param_key = DataKey::Param(key);
        let val: i128 = env.storage().persistent().get(&param_key).unwrap_or(0);
        // Extend TTL if it exists
        if env.storage().persistent().has(&param_key) {
            env.storage().persistent().extend_ttl(
                &param_key,
                PROPOSAL_LIFETIME_THRESHOLD,
                PROPOSAL_BUMP_AMOUNT,
            );
        }
        val
    }
}

use soroban_sdk::contractclient;

/// The SEP-41 token interface has no total supply, so quorum reads it from the
/// sXLM contract's own entrypoint.
#[contractclient(name = "SxlmSupplyClient")]
pub trait SxlmSupplyInterface {
    fn total_supply(env: Env) -> i128;
}

/// Every contract governance can configure implements this.
#[contractclient(name = "ParamTargetClient")]
pub trait ParamTargetInterface {
    fn set_param(env: Env, key: Symbol, value: i128);
}

#[cfg(test)]
mod test {
    extern crate std;
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger};
    use soroban_sdk::{symbol_short, Env, Map};

    /// sXLM stand-in: transferable like the real token and, unlike a Stellar
    /// asset contract, able to report total supply for the quorum check.
    #[contract]
    pub struct MockSxlm;

    #[contractimpl]
    impl MockSxlm {
        pub fn mint(env: Env, to: Address, amount: i128) {
            let mut b: Map<Address, i128> = env
                .storage()
                .instance()
                .get(&symbol_short!("BAL"))
                .unwrap_or(Map::new(&env));
            b.set(to.clone(), b.get(to).unwrap_or(0) + amount);
            env.storage().instance().set(&symbol_short!("BAL"), &b);
            let sup: i128 = env
                .storage()
                .instance()
                .get(&symbol_short!("SUP"))
                .unwrap_or(0);
            env.storage()
                .instance()
                .set(&symbol_short!("SUP"), &(sup + amount));
        }

        pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
            from.require_auth();
            let mut b: Map<Address, i128> = env
                .storage()
                .instance()
                .get(&symbol_short!("BAL"))
                .unwrap_or(Map::new(&env));
            let f = b.get(from.clone()).unwrap_or(0);
            if f < amount {
                panic!("insufficient balance");
            }
            b.set(from, f - amount);
            b.set(to.clone(), b.get(to).unwrap_or(0) + amount);
            env.storage().instance().set(&symbol_short!("BAL"), &b);
        }

        pub fn balance(env: Env, id: Address) -> i128 {
            let b: Map<Address, i128> = env
                .storage()
                .instance()
                .get(&symbol_short!("BAL"))
                .unwrap_or(Map::new(&env));
            b.get(id).unwrap_or(0)
        }

        pub fn total_supply(env: Env) -> i128 {
            env.storage()
                .instance()
                .get(&symbol_short!("SUP"))
                .unwrap_or(0)
        }
    }

    /// Stand-in for a contract governance configures. Records what it was told
    /// and refuses keys it does not know, exactly as the real ones do.
    #[contract]
    pub struct MockTarget;

    #[contractimpl]
    impl MockTarget {
        pub fn set_param(env: Env, key: Symbol, value: i128) {
            if key != symbol_short!("fee_bps") {
                panic!("unknown parameter");
            }
            env.storage().instance().set(&symbol_short!("FEE"), &value);
        }
        pub fn fee(env: Env) -> i128 {
            env.storage()
                .instance()
                .get(&symbol_short!("FEE"))
                .unwrap_or(-1)
        }
    }

    struct Fixture<'a> {
        env: Env,
        gov: GovernanceContractClient<'a>,
        sxlm: MockSxlmClient<'a>,
        target: MockTargetClient<'a>,
        target_id: Address,
        proposer: Address,
        voter: Address,
    }

    /// 100 ledgers of voting, 10% quorum, 50 ledgers of timelock.
    fn setup(env: &Env) -> Fixture<'_> {
        env.mock_all_auths();

        let admin = Address::generate(env);
        let proposer = Address::generate(env);
        let voter = Address::generate(env);

        let sxlm_id = env.register_contract(None, MockSxlm);
        let gov_id = env.register_contract(None, GovernanceContract);

        let gov = GovernanceContractClient::new(env, &gov_id);
        gov.initialize(&admin, &sxlm_id, &100, &1000, &50);

        let sxlm = MockSxlmClient::new(env, &sxlm_id);
        sxlm.mint(&proposer, &10_000_0000000);
        sxlm.mint(&voter, &5_000_0000000);

        let target_id = env.register_contract(None, MockTarget);
        let target = MockTargetClient::new(env, &target_id);

        Fixture {
            env: env.clone(),
            gov,
            sxlm,
            target,
            target_id,
            proposer,
            voter,
        }
    }

    fn advance(env: &Env, ledgers: u32) {
        env.ledger().with_mut(|l| l.sequence_number += ledgers);
    }

    fn propose(f: &Fixture) -> u64 {
        f.gov
            .create_proposal(&f.proposer, &f.target_id, &symbol_short!("fee_bps"), &750)
    }

    #[test]
    fn initializes_with_a_timelock() {
        let env = Env::default();
        let f = setup(&env);
        assert_eq!(f.gov.proposal_count(), 0);
        assert_eq!(f.gov.execution_delay(), 50);
    }

    #[test]
    fn proposal_records_eta_and_supply_snapshot() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);

        let p = f.gov.get_proposal(&id);
        assert_eq!(p.eta, p.end_ledger + 50);
        // Both participants' holdings, frozen at creation.
        assert_eq!(p.supply_snapshot, 15_000_0000000);
    }

    #[test]
    fn voting_escrows_the_shares() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);

        let before = f.sxlm.balance(&f.voter);
        f.gov.vote(&f.voter, &id, &true, &5_000_0000000);

        assert_eq!(f.sxlm.balance(&f.voter), before - 5_000_0000000);
        assert_eq!(f.gov.get_vote_weight(&id, &f.voter), 5_000_0000000);
        assert_eq!(f.gov.get_vote_count(&id), (5_000_0000000, 0));
    }

    /// Escrow means shares voted with are no longer transferable, so a second
    /// voter cannot receive and reuse them.
    #[test]
    #[should_panic(expected = "insufficient balance")]
    fn the_same_shares_cannot_vote_twice() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);

        f.gov.vote(&f.voter, &id, &true, &5_000_0000000);

        // Voter tries to pass their (now escrowed) shares to an accomplice.
        let accomplice = Address::generate(&env);
        f.sxlm.transfer(&f.voter, &accomplice, &5_000_0000000);
        f.gov.vote(&accomplice, &id, &true, &5_000_0000000);
    }

    #[test]
    #[should_panic(expected = "already voted")]
    fn a_voter_cannot_vote_twice() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);
        f.gov.vote(&f.voter, &id, &true, &1_000_0000000);
        f.gov.vote(&f.voter, &id, &true, &1_000_0000000);
    }

    #[test]
    fn escrow_is_returned_after_voting_closes() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);

        let before = f.sxlm.balance(&f.voter);
        f.gov.vote(&f.voter, &id, &true, &5_000_0000000);
        advance(&env, 101);
        f.gov.unlock_vote(&f.voter, &id);

        assert_eq!(f.sxlm.balance(&f.voter), before);
        assert_eq!(f.gov.get_vote_weight(&id, &f.voter), 0);
    }

    #[test]
    #[should_panic(expected = "voting period has not ended")]
    fn escrow_is_locked_until_voting_closes() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);
        f.gov.vote(&f.voter, &id, &true, &5_000_0000000);
        f.gov.unlock_vote(&f.voter, &id);
    }

    #[test]
    #[should_panic(expected = "timelock has not elapsed")]
    fn execution_waits_for_the_timelock() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);
        f.gov.vote(&f.proposer, &id, &true, &10_000_0000000);

        // Voting is over, but the delay has not passed.
        advance(&env, 101);
        f.gov.execute_proposal(&id);
    }

    #[test]
    fn execution_succeeds_once_the_timelock_elapses() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);
        f.gov.vote(&f.proposer, &id, &true, &10_000_0000000);

        advance(&env, 151);
        f.gov.execute_proposal(&id);

        // The approved value reached the target contract, not just governance.
        assert_eq!(f.target.fee(), 750);
        assert_eq!(f.gov.get_param(&symbol_short!("fee_bps")), 750);
        assert!(f.gov.get_proposal(&id).executed);
    }

    /// Quorum is measured against the creation-time supply snapshot and always
    /// applies.
    #[test]
    #[should_panic(expected = "quorum not met")]
    fn quorum_is_enforced() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);

        // 10% of a 15,000 sXLM supply is 1,500. This is well under.
        f.gov.vote(&f.voter, &id, &true, &100_0000000);

        advance(&env, 151);
        f.gov.execute_proposal(&id);
    }

    #[test]
    #[should_panic(expected = "proposal did not pass")]
    fn a_defeated_proposal_cannot_execute() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);

        f.gov.vote(&f.proposer, &id, &false, &10_000_0000000);
        f.gov.vote(&f.voter, &id, &true, &5_000_0000000);

        advance(&env, 151);
        f.gov.execute_proposal(&id);
    }

    #[test]
    fn unset_params_read_zero() {
        let env = Env::default();
        let f = setup(&env);
        assert_eq!(f.gov.get_param(&symbol_short!("nothing")), 0);
    }

    /// A proposal naming a parameter the target does not have must fail loudly
    /// at execution rather than appear to succeed.
    #[test]
    #[should_panic(expected = "unknown parameter")]
    fn an_unknown_parameter_fails_at_execution() {
        let env = Env::default();
        let f = setup(&env);
        let id = f
            .gov
            .create_proposal(&f.proposer, &f.target_id, &symbol_short!("nonsense"), &1);
        f.gov.vote(&f.proposer, &id, &true, &10_000_0000000);
        advance(&env, 151);
        f.gov.execute_proposal(&id);
    }

    #[test]
    fn the_target_is_untouched_until_the_timelock_passes() {
        let env = Env::default();
        let f = setup(&env);
        let id = propose(&f);
        f.gov.vote(&f.proposer, &id, &true, &10_000_0000000);

        advance(&env, 101);
        assert_eq!(f.target.fee(), -1, "target changed before the timelock");

        advance(&env, 50);
        f.gov.execute_proposal(&id);
        assert_eq!(f.target.fee(), 750);
    }

    #[test]
    fn reports_version_3() {
        let env = Env::default();
        let f = setup(&env);
        assert_eq!(f.gov.version(), 3);
    }

    #[test]
    fn admin_rotation_needs_both_keys() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let sxlm_id = env.register_contract(None, MockSxlm);
        let gov_id = env.register_contract(None, GovernanceContract);
        let gov = GovernanceContractClient::new(&env, &gov_id);
        gov.initialize(&admin, &sxlm_id, &100, &1000, &50);
        assert_eq!(gov.admin(), admin);

        let next = Address::generate(&env);
        gov.set_admin(&next);
        let signers: std::vec::Vec<Address> = env.auths().iter().map(|a| a.0.clone()).collect();
        assert!(signers.contains(&admin));
        assert!(signers.contains(&next));
        assert_eq!(gov.admin(), next);
    }
}
