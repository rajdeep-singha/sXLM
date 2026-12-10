# Production Readiness — Evidence Index

Where the evidence for each piece of the production-readiness work lives, as of 2026-12-10.

## Protocol design, demo and wallet flows

| Evidence | Where | State |
|---|---|---|
| Mapping from the protocol design to its implementation | `docs/PROTOCOL_MAPPING.md`: every claim in the protocol documentation (stellofi.com/docs) against the contract function and the test that proves it | Done |
| Live application | https://stellofi.com, connected to the mainnet contracts | Live |
| Product demo | Walkthrough of deposit → sXLM → withdraw and borrow: https://youtu.be/BwbYVPFS46w | Done |
| Wallet-flow notes | `docs/WALLET_FLOWS.md`: Freighter connect, deposit, withdraw and claim, lending, liquidity, governance, and the failure cases | Done |
| Public update links | Posts on X by @stello_fi: https://x.com/stello_fi/status/2099453644689334598, https://x.com/stello_fi/status/2102265482229190700, https://x.com/stello_fi/status/2103371561520771099, https://x.com/stello_fi/status/2104476685659992338, https://x.com/stello_fi/status/2105002599003169223, https://x.com/stello_fi/status/2119763146298757472, https://x.com/stello_fi/status/2125620806281830567 | Done |

## 1. Admin multisig, keeper split, governance wiring

| Evidence | Where | State |
|---|---|---|
| Keeper on its own key, permissionless calls only | `backend/src/keeper/`, `backend/tests/keeper.test.ts` (checks each keeper method against the contract source) | Done; deployed |
| Keeper public key is not the admin key | Keeper `GBT4TLLF…OQKV`, admin `GDWXTIIR…VZ5N`; the backend refuses to start the keeper with the admin key | Done |
| Keeper liveness on the new key | Horizon transactions of `GBT4TLLF…OQKV`: on 2026-11-25 18:26–18:27 UTC `settle_interest` plus `bump_instance` on all five contracts, all successful; `/health` `keeper.lastTtlBumpAt` | Done; running in production |
| Multisig tooling that refuses lockout plans | `backend/src/multisig/`, `backend/tests/multisig.test.ts` | Done |
| Multisig rehearsal: conversion, one signature refused, two accepted | `docs/evidence/testnet-rehearsal.md`, sections 2–4 | Done on testnet |
| Admin rotation available on all five contracts | `set_admin` in every contract, two-party; tests `admin_rotation_needs_both_keys` | Done in version 3 |
| Governance bypass closed | Tests `legacy_setters_answer_to_governance_once_set` (lending), `the_cooldown_setter_answers_to_governance_once_set` (vault), `parameters_answer_to_governance_once_set` (LP); rehearsal section 5 | Done in version 3 |
| `set_governance` on vault, token, lending, LP pool | `docs/DEPLOYMENT_REGISTER.md`, *Mainnet cutover* (four mainnet hashes); rehearsal section 5 | Done on mainnet, 2026-12-10 |
| Governance proposal executed end to end | Rehearsal section 6 | Done on testnet |
| Mainnet conversion and upgrade hashes | `docs/DEPLOYMENT_REGISTER.md`, *Mainnet cutover*; `scripts/cutover/check-mainnet.sh after`: 20 of 20 | Done on mainnet, 2026-12-10 |
| Why the admin was converted in place rather than moved with `set_admin` | `docs/evidence/admin-multisig.md`: same result, one atomic transaction, proof and repeatable check | Done |
| Signer keys held by separate people, backup seed offline | `docs/evidence/admin-multisig.md`, *Key custody*: A and B with different team members on their own devices, backup C's phrase split between them on paper; three rotation transactions on 2026-12-10 | Done |
| Recovery runbook | `docs/OPERATIONS.md`, *Admin key compromise* | Done |
| Timed compromise-recovery drill | Rehearsal section 8 (seconds from decision to verified rotation) | Done on testnet |

## 2. Production alerts and RPC / Horizon failover

| Evidence | Where | State |
|---|---|---|
| Six alerts plus solvency, each with a threshold | `backend/src/monitor/checks.ts`; table in `docs/OPERATIONS.md` | Done |
| Alert when a single keeper call keeps failing | `keeper_call_failing`: per-call consecutive failures from the keeper, tests in `backend/tests/monitor.test.ts`; live in production since 2026-12-10 (`/health` `keeper.callFailures`) | Done |
| Every threshold unit-tested | `backend/tests/monitor.test.ts` | Done |
| Live evaluation against mainnet | `npm run alerts -- check` on 2026-11-23: three stale withdrawals, 88.68% utilisation, silent keeper | Done |
| One recorded test fire per alert | `docs/evidence/alert-test-fire.md`: all eight rules, including `keeper_call_failing`, delivered to Slack `#stellofi-alerts` on 2026-12-10 (HTTP 200 each); screenshot `alert-test-fire.png` | Done |
| Two or more RPC and Horizon endpoints | Three RPC and two Horizon endpoints by default (`backend/src/config/index.ts`); frontend the same | Done |
| Forced primary failure still completes a read | `backend/tests/network.test.ts`: refused, 503 and dropped primary endpoints, call completes on the fallback; observed live when `mainnet.sorobanrpc.com` refused connections on 2026-11-23 | Done |
| Failover behind the paid provider | Chainstack node, then `mainnet.sorobanrpc.com`, `soroban-rpc.mainnet.stellar.gateway.fm`, `rpc.lightsail.network` (`STELLAR_RPC_URLS`) | Done |
| Paid RPC plan | Ankr pay-as-you-go deposit, invoice S48C4XSU-0001, 10 Dec 2026, US$10.00 (`docs/evidence/rpc-invoice.png`, billing details removed); Ankr is first of five RPC endpoints in production since 2026-12-10 14:02 UTC (`/health`) | Done |

## 3. Withdrawal-queue scale, property tests, source verification

| Evidence | Where | State |
|---|---|---|
| Queue storage that stays callable as entries grow | Vault version 3; test `claims_stay_cheap_as_requests_accumulate` (400 requests, flat claim cost) | Done in version 3 |
| Legacy queue migration | `migrate_withdrawals`; tests seeded with the five mainnet entries; run on mainnet 2026-12-10 (`docs/DEPLOYMENT_REGISTER.md`) | Done on mainnet |
| Property tests: deposit-withdraw symmetry, rate never rises without inflow, queue liability | `contracts/vault/src/lib.rs` `mod properties`; `contracts/lending/src/lib.rs` `mod properties` | Done; run in CI |
| Upgrade safety against live storage | Tests `reads_the_live_mainnet_storage_unchanged` and `the_live_pool_resumes_protocol_fees_after_upgrade` | Done |
| State preserved across the upgrade | Rehearsal section 3; on mainnet, `check-mainnet.sh` before/after: exchange rate and LP reserves unchanged | Done on mainnet |
| Verifiable release build | Tag `contracts-v0.3.0`: five releases, each WASM attested by `stellar-expert/soroban-build-workflow`; hashes in `docs/DEPLOYMENT_REGISTER.md` | Done |
| Rehearsal with the release files | `docs/evidence/testnet-rehearsal-release.md`: 52 checks passed, 0 failed (2026-11-25) | Done on testnet |
| Live contracts run the attested release | All five mainnet contracts' code equals the release SHA-256 (`check-mainnet.sh after`); upgraded 2026-12-10 | Done |
| Source shown on a public explorer | stellar.expert shows *Source code: rajdeep-singha/sxlm* for all five contracts at their v0.3.0 hashes (vault, token, lending, LP pool, governance; checked 2026-12-10). The source match is submitted from GitHub Actions by `release-contracts.yml`, and can be resubmitted with `.github/workflows/explorer-source-match.yml` | Done |
