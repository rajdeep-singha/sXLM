# Admin Multisig: In-Place Conversion Instead of `set_admin`

## What was planned and what was done

The plan was to call `set_admin` on all five contracts, moving admin rights from the single key
`GDWXTIIROGCVBSNQMBJFH6HOWQ4YSRVMKSUS53CH6MP56WSWD6J4VZ5N` to a new multisig account. Instead, that
same account was converted into a 2-of-3 multisig in place on 2026-12-10. There are therefore no
`set_admin` transactions: the admin address on every contract is unchanged, and what changed is who
can sign for it.

## Why the outcome is the same

Each contract checks the admin with `admin.require_auth()`. For a classic Stellar account, the
network satisfies that check from the account's signers and thresholds. After the conversion:

| Account property | Before | After |
|---|---|---|
| Original key weight | 1 (could act alone) | **0** (can sign nothing) |
| Other signers | none | three keys, weight 1 each |
| Thresholds (low / medium / high) | 0 / 0 / 0 | **2 / 2 / 2** |

So every admin action on every contract (upgrade, pause, fee withdrawal) now needs two of the three
signer keys, and the original key alone is powerless. That is exactly the result `set_admin` to a new
multisig would have produced.

## Why in place was preferred

| | `set_admin` to a new account | In-place conversion (done) |
|---|---|---|
| Transactions | Five, one per contract, each needing the old and the new admin | One `set_options` transaction |
| Contract state touched | The admin entry of all five contracts | None |
| Risk of a partial switch | Some contracts on the new admin, some on the old, if any call failed | None: one atomic transaction |
| Effect on the old key | Must still be retired separately | Weight 0 in the same transaction |
| Future rotation | Another round of `set_admin` | One `set_options` signed by two signers (drill: 4 seconds) |

`set_admin` remains available on all five contracts (version 3, requiring both the current and the
new admin), so moving to a different admin account later is still possible.

## Proof

| Evidence | Where |
|---|---|
| Conversion transaction | `8007b16bf779477f1c2a066c102af8eec97e3720ba79253db89907e8ebd9af03` (ledger 65,920,491) |
| Account state now | `https://horizon.stellar.org/accounts/GDWXTIIROGCVBSNQMBJFH6HOWQ4YSRVMKSUS53CH6MP56WSWD6J4VZ5N`: three signers of weight 1, original key weight 0, thresholds 2 |
| Every later admin action carried two signatures | Five upgrades and four `set_governance` calls, hashes in `docs/DEPLOYMENT_REGISTER.md` |
| One signature is refused | Testnet rehearsal with the release build, sections 3 and 4 (`docs/evidence/testnet-rehearsal-release.md`) |
| Repeatable check | `scripts/cutover/check-mainnet.sh after` reads the account and reports the weights and thresholds |

## Key custody

The three signer keys are to be held by different people: signer A by one team member, signer B by
the second team member, and signer C as an offline backup whose seed phrase is stored on paper. Each
change of signer is a single `set_options` transaction signed by two current signers, recorded in
`docs/DEPLOYMENT_REGISTER.md`.
