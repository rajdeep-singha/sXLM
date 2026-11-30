# Deployment Register

Stellar mainnet. Read from the chain on 2026-08-31, not from configuration files.

## Contracts and deployed artifacts

| Contract | Address | WASM sha256 | Size |
|---|---|---|---|
| Vault | `CDYXKWVDGEVA6OSIGN7GRAPPRN6AKID35OJL5ZZQIBCMECZ35KGL45PS` | `d981274684cd0bd1…` | 19,059 B |
| sXLM Token | `CCGFHMW3NZD5Z7ATHYHZSEG6ABCJADUHP5HIAWFPR37CP4VGNEDQO7FJ` | `3bd9aa86a2349ef1…` | 7,812 B |
| Lending | `CAOWXZ6BWA2ZYY7GHD75OFKADKUJS4WCKPDYGGXULQWFJRB55TXAQNJG` | `fe0c999b04b5a298…` | 17,819 B |
| LP Pool | `CAW2DRMOI3CCJWKVMEUWYJUEQHXB4S4DR72HNL2DWQCMQQUH3LFFVLHV` | `a895bd9e243e3643…` | 13,077 B |
| Governance | `CB7LV3FBQ7US26GVC7SM7RMX22IEEHAEUL7V3TDDWM32DHA5TDFDDEP4` | `acf5bdebcfee8ceb…` | 11,781 B |

Addresses are unchanged since first deployment on 2026-02-23. The code behind each was replaced by
upgrade on 2026-08-31; storage, balances and token holders were preserved.

Source is **not yet verified** on public explorers. The hashes above are the means to check it once it is.

## Roles

`GDWXTIIROGCVBSNQMBJFH6HOWQ4YSRVMKSUS53CH6MP56WSWD6J4VZ5N` is contract admin on all five contracts
**and** the account the keeper signs with. It is a single Stellar account, not a multisig. It can
upgrade every contract, pause the vault, withdraw accrued fees, and set every parameter.

Governance is deployed but `set_governance` has not been called on any contract, so parameter control
still sits with the admin key.

| Role | Holder | Can do |
|---|---|---|
| Admin (×5) | `GDWXTIIR…VZ5N` | Upgrade any contract, pause, withdraw fees, set all parameters |
| Keeper | `GDWXTIIR…VZ5N` | TTL bumps every 24h, harvest every 6h — same key as admin |
| Minter | Vault contract | Only the vault mints or burns sXLM; changing it is governance-gated |
| Governance | Deployed, not wired | Escrowed voting, quorum, 24h timelock — controls nothing yet |

## Services and providers

| | |
|---|---|
| Frontend | stellofi.com — Vercel, deployed from `main` by GitHub Actions |
| Backend | sxlm.onrender.com — Render, deploy hook from GitHub Actions |
| Soroban RPC | `https://mainnet.sorobanrpc.com` |
| Horizon | `https://horizon.stellar.org` |
| Database | PostgreSQL on Render (Prisma) |
| Keeper cadence | TTL bump 24h · harvest 6h · solvency check 5min |
| **Strategy addresses** | **None.** No capital is deployed to any external protocol |

RPC and Horizon are single public endpoints with no fallback. TTL bumping depends on the backend
staying up; if it stops for roughly 30 days the contracts archive and become uncallable until restored.

## Vault state

| Reading | Value | Note |
|---|---|---|
| `idle_balance` | 707,565,055 | 70.7565055 XLM actually held |
| `pending_withdrawals` | 38,114,885 | 3.8114885 XLM owed on three unclaimed exits |
| `total_assets` | 669,450,170 | Derived: idle + deployed − pending − treasury |
| `total_sxlm_supply` | 329,453,105 | Includes 1,000 permanently locked shares |
| `get_exchange_rate` | 20,320,044 | 2.0320044 XLM per sXLM |
| `treasury_balance` | 0 | No protocol fees accrued |
| `is_paused` | false | Open |

### Live parameters

| | |
|---|---|
| Protocol fee | 1000 bps |
| Withdrawal fee | 10 bps |
| Flash loan fee | 5 bps |
| Cooldown | 181,440 ledgers (~10.5 days) |
| Collateral factor | 7500 bps |
| Liquidation threshold | 8000 bps |
| Borrow rate | 500 bps |
| Reserve utilisation cap | 9000 bps |
| Liquidation surcharge | 100 bps |
| Interest share to holders | 8000 bps |

Lending: 6.2000031 XLM borrowed against 0.7999969 XLM of pool liquidity. The pool has lent out more
than it currently holds — ordinary for a lending market, but there is no headroom for new borrowing
or for suppliers to exit until loans are repaid.

## Update: read from the chain on 2026-11-23

Contract addresses, WASM hashes and admin are unchanged since 2026-08-31. Changes since:

| Item | Reading | Note |
|---|---|---|
| Keeper account | `GBT4TLLF7NZHQNUYVBXIVS3DVN6QSBGDX7MBT4GIDTOLCQHRILTOOQKV` | Created 2026-11-22 with 11 XLM. Separate from the admin; not a signer. No transaction sent from it yet |
| Admin last transaction | 2026-10-24 | Keeper duty under the old setup. The admin is still a single key |
| Contract TTL | live until ledgers 66,282,370 – 66,282,740 | About 37 days at ledger 65,634,706 |
| `idle_balance` | 816,664,719 | 81.6664719 XLM |
| `pending_withdrawals` | 38,114,885 | Unchanged: the same three requests (ids 1, 2, 3), claimable for 221–226 days |
| `get_exchange_rate` | 20,321,760 | 2.0321760 XLM per sXLM |
| Lending utilisation | 88.68% | 6.2698709 XLM lent, 0.7999969 XLM left in the pool |
| LP `ProtocolFeeBps` | absent | The pool predates the field and reads it as 0, so swaps have paid no protocol fee since the 2026-08-31 upgrade. Version 3 reads the default, 5 bps |
| Vault legacy queue | 5 entries | `WithdrawalCounter` = 5; ids 0 and 4 claimed |

## Version 3 release build (2026-11-25)

Built by `.github/workflows/release-contracts.yml` from tag `contracts-v0.3.0` (commit `fb71c14`),
Rust 1.100.0, soroban-sdk 21.7.7, Stellar CLI 28.1.0. Each file carries a build attestation signed by
`stellar-expert/soroban-build-workflow`, verified on 2026-11-26. Not yet uploaded to mainnet.

| Contract | File | Size | SHA-256 |
|---|---|---|---|
| Vault | `sxlm-vault_v0.3.0.wasm` | 23,332 B | `2073603930a85f5f6ce797af305a3f85161cbb62596a4bf3cbcf4b109dea9d03` |
| sXLM token | `sxlm-token_v0.3.0.wasm` | 8,049 B | `5a9a1cd6279d93d793de159cc10a619798f4931d55a3f0a3922d211c282b8cac` |
| Lending | `sxlm-lending_v0.3.0.wasm` | 18,115 B | `86ab873c3640faa0da681de9d2ca7fd5dd41f5ae1f8a8e17c32d58d2fb348ce4` |
| LP pool | `sxlm-lp-pool_v0.3.0.wasm` | 15,131 B | `11f569b55fa77ebab858479d7d22e071a52af5139195ea8d5cf85f53657e3db2` |
| Governance | `sxlm-governance_v0.3.0.wasm` | 12,199 B | `5398f600edc45f446cfafab93118bc40a6da26e835d85802e4153f5572e677c0` |

The upload hash on chain equals the SHA-256 of the file, so after the upgrade each contract's
executable hash must match this table.
