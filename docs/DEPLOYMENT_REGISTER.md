# Deployment Register

Stellar mainnet, read from the chain on 2026-12-10 after the mainnet cutover. Dated sections below
record earlier readings and each change.

## Current state

| Contract | Address | Code (release v0.3.0) | Version |
|---|---|---|---|
| Vault | `CDYXKWVDGEVA6OSIGN7GRAPPRN6AKID35OJL5ZZQIBCMECZ35KGL45PS` | `2073603930a85f5f…` | 3 |
| sXLM Token | `CCGFHMW3NZD5Z7ATHYHZSEG6ABCJADUHP5HIAWFPR37CP4VGNEDQO7FJ` | `5a9a1cd6279d93d7…` | 3 |
| Lending | `CAOWXZ6BWA2ZYY7GHD75OFKADKUJS4WCKPDYGGXULQWFJRB55TXAQNJG` | `86ab873c3640faa0…` | 3 |
| LP Pool | `CAW2DRMOI3CCJWKVMEUWYJUEQHXB4S4DR72HNL2DWQCMQQUH3LFFVLHV` | `11f569b55fa77eba…` | 3 |
| Governance | `CB7LV3FBQ7US26GVC7SM7RMX22IEEHAEUL7V3TDDWM32DHA5TDFDDEP4` | `5398f600edc45f44…` | 3 |

Every contract runs the attested release build (full hashes under *Version 3 release build*).
Addresses are unchanged since first deployment on 2026-02-23.

| Role | Holder | Can do |
|---|---|---|
| Admin (×5) | `GDWXTIIR…VZ5N`, 2-of-3 multisig, previous key at weight 0 | Upgrade, pause, withdraw fees; two signatures per action |
| Keeper | `GBT4TLLF…OQKV`, not a signer | Permissionless upkeep only: TTL bumps, interest settlement, protocol-fee collection |
| Minter | Vault contract | Only the vault mints or burns sXLM |
| Governance | Wired on vault, token, lending and LP pool | Every parameter changes only through a passed proposal and its timelock |

| Service | |
|---|---|
| Frontend | stellofi.com on Vercel, deployed from `main` by GitHub Actions |
| Backend | sxlm.onrender.com on Render, deploy hook from GitHub Actions; kept awake by `.github/workflows/keep-alive.yml` |
| Soroban RPC | Ankr (paid, primary), then a Chainstack node, `mainnet.sorobanrpc.com`, `soroban-rpc.mainnet.stellar.gateway.fm`, `rpc.lightsail.network`, in failover order (`STELLAR_RPC_URLS`) |
| Horizon | Failover across `horizon.stellar.org`, `horizon.stellar.lobstr.co` |
| Monitoring | Eight alert rules to Slack every 5 minutes (`docs/OPERATIONS.md`) |
| Strategy addresses | None. No capital is deployed to any external protocol |

| Vault reading | Value |
|---|---|
| `idle_balance` | 286.7337510 XLM |
| `pending_withdrawals` | 3.8114885 XLM, the same three unclaimed requests |
| `get_exchange_rate` | 2.0339311 XLM per sXLM |
| sXLM supply | 139.1012009 |
| `treasury_balance` | 0 |
| Cooldown | 181,440 ledgers (~10.5 days) |
| `is_paused` | false |

## 2026-08-31: upgrade and accounting fixes

### Contracts and deployed artifacts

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

### Roles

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

### Services and providers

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

### Vault state

| Reading | Value | Note |
|---|---|---|
| `idle_balance` | 707,565,055 | 70.7565055 XLM actually held |
| `pending_withdrawals` | 38,114,885 | 3.8114885 XLM owed on three unclaimed exits |
| `total_assets` | 669,450,170 | Derived: idle + deployed − pending − treasury |
| `total_sxlm_supply` | 329,453,105 | Includes 1,000 permanently locked shares |
| `get_exchange_rate` | 20,320,044 | 2.0320044 XLM per sXLM |
| `treasury_balance` | 0 | No protocol fees accrued |
| `is_paused` | false | Open |

#### Live parameters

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

## 2026-11-23: chain reading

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

## 2026-11-25: Version 3 release build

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

## 2026-12-10: Mainnet cutover

Admin account `GDWXTIIROGCVBSNQMBJFH6HOWQ4YSRVMKSUS53CH6MP56WSWD6J4VZ5N` converted to 2-of-3, all five
contracts upgraded to release v0.3.0, the legacy withdrawal queue migrated, and every parameter handed
to governance. `scripts/cutover/check-mainnet.sh after`: 20 passed, 0 failed. Exchange rate, LP
reserves and lending debt unchanged across the cutover (debt +143 stroops of accrued interest).

### Signers

| Signer | Address | Weight |
|---|---|---|
| Signer | Holder | Address | Weight |
|---|---|---|---|
| A | First team member, own device; recovery phrase on paper | `GDCEFI2CO3VYKNCICK56DUWKXFIIKWYHH5BNLDBNACNCRO3A6UC34QB6` | 1 |
| B | Second team member, own device | `GBW4RA3IBS5PU6JDMK2C4JZY644VWOBKIXQLG3K5AD6PI5AS4B2MCYME` | 1 |
| C | Backup; recovery phrase split, words 1–12 with A's holder and 13–24 with B's holder, on paper | `GAWIGWFPGAZDW6O2PGKJMM5YXMXNYOKYT27E72O25EXB6AHPTCSF2PMZ` | 1 |
| Previous admin key | — | `GDWXTIIROGCVBSNQMBJFH6HOWQ4YSRVMKSUS53CH6MP56WSWD6J4VZ5N` | 0 |

Thresholds low, medium and high are 2. No person holds two signing keys: C can be rebuilt only by
both team members together, so any admin action needs both of them, or one of them plus the joint
backup. The keys used during the cutover on 2026-12-10 (temporary B `GBNXCRKT…WSOC`, first backup
`GBOI5IRI…VDI` and first A `GC4G2F3N…H2ZY`) were replaced the same day and have no weight.

### Transactions

| Step | Transaction |
|---|---|
| Upload token WASM | `360f48a74652ff5e463fab3ffb13f0b3ebf4044b944279f8bdd5748e6cf4d5d2` |
| Upload vault WASM | `e94d5ce97e1df673049e80cc511cc701cc8f8d54a587e63357033d27ffbe273e` |
| Upload lending WASM | `040d60d8437bd6a2df03adce1021a2c4791295f710e0a2ca52930019facfbc60` |
| Upload LP pool WASM | `53ba5d5b8b99d0bbd37852fa5e206832f67fe82076556bd46c9dd4bfd240803d` |
| Upload governance WASM | `4cd88731a446f4e68ac581a747b3aa14f83d166bafd84d37dae365d372180d27` |
| Admin converted to 2-of-3 | `8007b16bf779477f1c2a066c102af8eec97e3720ba79253db89907e8ebd9af03` |
| Token upgraded (two signatures) | `51589c6dc67e93aaf5962c501baac88d6b6be8a9af31beb6d50a595940ce26ab` |
| Vault upgraded | `0d907653046607673697726d25bf91b5d4362eaf480c2b9cefc8a13c5f63ad6c` |
| Lending upgraded | `4b7ace10a03fecf1410ce4e5be2ecf94062c41c31595c1f4bb7e8908a557038e` |
| LP pool upgraded | `845240b6ca93de642426c4d18ce59b4f2aeb738778ccdb2cf43049290ec61389` |
| Governance upgraded | `f75cb80ec751138a1efee7afc073a3dbca63a2a2617a9a38c932fec0d1e4f77f` |
| `migrate_withdrawals` (5 legacy entries, keeper key) | `149b3d6646abfbd979e63399b186434577e8217e246df1fe331e8521d5e1eac4` |
| Team deposit, 205 XLM (100.79 sXLM, enough to open proposals) | `97c80030506ab9cd2b01d25cc4631b08b1aee79a04b24ac688567e3007ef1eb6` |
| `set_governance` vault | `70929d8c0b53f3de8f38de11057896d65416b1d2e6ac7cebe63fd89e62162e0e` |
| `set_governance` token | `44ee16dcbbf634496f25e1a799255de68c8ec6e46067b1ddfb4d35c99d687f86` |
| `set_governance` lending | `71faedaa74384e0458e47fe10eb90f6952963678c90f2849988cf1a5257c9655` |
| `set_governance` LP pool | `3303df19f128467f9b253e11e09ac129626f7a9b53fa8f072407951d095f111b` |
| Signer B replaced by the second team member's key (signed by A and C) | `a693cfdb6fab15ae7dfdae29f17445580e28195def30f6152b54988fa6abd59c` |
| Backup signer C replaced; its phrase split between the two team members (signed by A and B) | `15a7ca8a43405580495e7e23c2e560112dac92770e5e54a8a19ff1de501ad23f` |
| Signer A replaced by a key with a paper recovery phrase (signed by A and C) | `10a59aaf118a25fc2b15ab05100de4747719c45d9ffa5d8aeafb65f87061b675` |

Governance requires 100 sXLM to open a proposal; the team deposit above was made first so parameters
remain changeable. The LP pool's protocol fee now reads its 5 bps default.
