# Protocol Design to Implementation

Each design claim in the protocol documentation (stellofi.com/docs, source `frontend/src/pages/Docs.tsx`),
the code that implements it, and the test that proves it. Contract paths are under `contracts/`;
functions are the exported contract entrypoints unless noted. Mainnet addresses are in
`docs/DEPLOYMENT_REGISTER.md`.

## sXLM and the exchange rate

| Design claim | Implementation | Proof |
|---|---|---|
| sXLM is a share of the vault, worth `E(t) = total_assets / total_shares` XLM | `vault/src/lib.rs`: `get_exchange_rate`, computed from `total_assets` and the sXLM supply on every read | `users_cannot_move_the_exchange_rate`; property `rate never rises without inflow` |
| Assets are derived, never stored: `idle + deployed − pending_withdrawals − treasury` | `vault/src/lib.rs`: `total_assets` reads the vault's XLM balance; `deployed` is 0 (no strategy) | Accounting review finding 2 (`docs/ACCOUNTING_REVIEW.md`); property tests in `mod properties` |
| Rates are integers at 1e7 (one stroop), arithmetic in i128, division floors against the depositor | `RATE_PRECISION = 10_000_000` in `vault/src/lib.rs`; mint and burn use floor division | Property `deposit/withdraw symmetry` (a round trip never returns more than was put in) |
| The rate rises only when XLM arrives | No entrypoint sets the rate; `add_rewards` transfers XLM in; lending interest arrives through `settle_interest` | `settled_interest_raises_the_vault_rate`; property `rate never falls` |
| First deposit locks 1,000 shares so an empty vault cannot be donated into | `MINIMUM_LIQUIDITY = 1000`, minted to the vault contract in `deposit` | Vault unit tests on the bootstrap deposit |

## Minting and redemption

| Design claim | Implementation | Proof |
|---|---|---|
| Deposit mints `assets × supply / total_assets` shares | `vault::deposit` | Property `deposit/withdraw symmetry` |
| Withdrawal pays at once when the vault has free XLM | `vault::request_withdrawal`: pays immediately when `unencumbered_balance ≥ amount` (event `instant`) | Vault withdrawal tests |
| Otherwise the withdrawal queues for the cooldown, and its XLM becomes a liability the moment the shares burn | `vault::request_withdrawal` records the request with `unlock_ledger = now + cooldown`; `pending_withdrawals` rises in the same call | Property `queue liability equals open requests` |
| A queued withdrawal is claimable once, after unlock | `vault::claim_withdrawal` deletes the request when paid | Property `claims pay exactly once`; `claims_stay_cheap_as_requests_accumulate` (400 requests) |
| Each account sees its own requests | `vault::get_user_withdrawals` (per-account index) | `each_user_sees_only_their_own_requests_in_order` |

## Lending

| Design claim | Implementation | Proof |
|---|---|---|
| Overcollateralised borrowing against sXLM | `lending/src/lib.rs`: `deposit_collateral`, `borrow`, `repay`, `withdraw_collateral` | Lending unit tests |
| `HF = collateral × E(t) × factor / borrowed`; borrowing and withdrawing use the collateral factor, liquidation the looser threshold | `lending::health_factor`; collateral valued at the vault rate read from the vault, not set by an admin | `test_liquidation`; `liquidation_leaves_the_total_equal_to_the_remaining_debts` |
| Reserve utilisation cap bounds recursive leverage | `borrow` refuses past the cap | Lending cap tests; production alert `utilisation_high` |
| Interest is paid to sXLM holders | `lending::settle_interest` sends the holders' share to the vault (called by the keeper) | `settled_interest_raises_the_vault_rate`; property `debts add up` |

## AMM pool

| Design claim | Implementation | Proof |
|---|---|---|
| Constant-product XLM/sXLM pool, no assumed 1:1 peg | `lp-pool/src/lib.rs`: `add_liquidity`, `remove_liquidity`, `swap_xlm_to_sxlm`, `swap_sxlm_to_xlm` | LP pool unit tests |
| An opening deposit must price sXLM within 2% of the vault rate | `SEED_TOLERANCE_BPS = 200`, checked against the vault rate on the first deposit | LP seeding tests |
| Protocol fee never exceeds the swap fee paid | `apply_param` bounds `proto_fee ≤ swap_fee`; fee cut bounded in the swap path | `parameters_answer_to_governance_once_set`; `the_live_pool_resumes_protocol_fees_after_upgrade` |

## Governance

| Design claim | Implementation | Proof |
|---|---|---|
| Voting weight is sXLM locked for the vote and returned after | `governance::vote` escrows the amount | Governance unit tests |
| Quorum against the supply at proposal creation, always applied; default 10% | `QuorumBps` default 1,000 bps; supply snapshot stored on the proposal | Governance unit tests |
| Timelock between voting and execution; default 24 h voting, 24 h delay | `read_voting_period`, `read_execution_delay` (17,280 ledgers each) | Testnet rehearsal section 6 (`docs/evidence/testnet-rehearsal-release.md`) |
| An executed proposal is applied by calling the target contract | `governance::execute_proposal` calls `set_param` on the vault, lending or LP pool | Rehearsal section 6: borrow rate 500 → 700 bps |
| Opening a proposal needs 100 sXLM | `MIN_PROPOSAL_BALANCE = 100 sXLM` in `create_proposal` | Governance unit tests |
| Thirteen governable parameters: vault (protocol fee, cooldown, withdrawal fee, flash-loan fee), lending (collateral factor, liquidation threshold, borrow rate, utilisation cap, liquidation surcharge, holders' interest share), LP pool (swap fee, protocol fee, vault share) | `set_param` in each contract; anything else fails at execution | `legacy_setters_answer_to_governance_once_set`, `the_cooldown_setter_answers_to_governance_once_set`, `parameters_answer_to_governance_once_set` |
| Governance controls these parameters on mainnet | `set_governance` called on vault, token, lending and LP pool on 2026-12-10 | Four transaction hashes in `docs/DEPLOYMENT_REGISTER.md` |

## Risk and security

| Design claim | Implementation | Proof |
|---|---|---|
| No entrypoint sets the exchange rate; lending reads it from the vault | No setter exists in `vault/src/lib.rs`; lending calls the vault | `users_cannot_move_the_exchange_rate` |
| Flash loans cannot be used to manipulate deposits or withdrawals | `require_no_flash_loan` guards deposit, withdrawal and claim | Vault flash-loan tests |
| Solvency is watched every 5 minutes; the watch alerts, it does not pause | `backend/src/monitor/` rule `solvency`; pausing is an admin (2-of-3) action | `backend/tests/monitor.test.ts` |
| Admin actions need two of three signers | Admin account converted to a 2-of-3 multisig on 2026-12-10 | `docs/evidence/admin-multisig.md`; `scripts/cutover/check-mainnet.sh after` |
| Deployed code matches public source | Release v0.3.0 built and attested by `.github/workflows/release-contracts.yml` | Hashes in `docs/DEPLOYMENT_REGISTER.md`; source linked on stellar.expert |

## Off-chain services

| Design claim | Implementation | Proof |
|---|---|---|
| Keeper bumps TTLs, settles interest and collects LP fees with its own key and no admin rights | `backend/src/keeper/`; permissionless calls only | `backend/tests/keeper.test.ts` checks each keeper method for `require_auth` |
| Alerts cover solvency, rate fall, TTL, keeper silence, a failing keeper call, utilisation, admin activity and stale withdrawals | `backend/src/monitor/checks.ts` | `backend/tests/monitor.test.ts` |
| Metrics derive APY from realised rate history | `backend/src/metrics-cron/` | Metrics snapshots in the database |
