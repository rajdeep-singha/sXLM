# Testnet rehearsal 20261125211341

Date: 2026-11-25T21:13:41Z. Network: Stellar testnet. CLI: stellar 27.1.0 (8e402ea28202950b272fbabc34caad4d2f64fe87).

Old code: the five WASMs fetched from mainnet. New code: version 3, the exact release files built from
tag `contracts-v0.3.0` (commit `fb71c14`) by `.github/workflows/release-contracts.yml`, the same files
mainnet will receive. Full hashes in `docs/DEPLOYMENT_REGISTER.md`.

| Contract | Mainnet WASM (old) | Version 3 WASM (new) |
|---|---|---|
| token | `3bd9aa86a2349ef1…` | `5a9a1cd6279d93d7…` |
| vault | `d981274684cd0bd1…` | `2073603930a85f5f…` |
| lending | `fe0c999b04b5a298…` | `86ab873c3640faa0…` |
| lp | `a895bd9e243e3643…` | `11f569b55fa77eba…` |
| gov | `acf5bdebcfee8ceb…` | `5398f600edc45f44…` |

Shortened for the rehearsal only: cooldown 12 ledgers, voting period 24, timelock 6.

### Accounts

| Role | Address |
|---|---|
| admin | `GDWQV7VVZAPIOCBIH6TPB552BNHDH44NZUAFIGQ2FT6CN7SPB44R3BR4` |
| signer-a | `GBIOSHKIEIVIZAJNV3JZ527DRTHXLD5AML5SBHY64TNYUKCKE3P4KFOD` |
| signer-b | `GCPUQZO4IJEA7ZZR6PPOSMZEGOXSVBN336S5H6CVYURIFR6GSSUQQGA2` |
| signer-c | `GBZQ5SLFF2SX2XKJB2VN7VFHSEV6V7QGNGER2TK3MNRNMLYPPQJ3ULDQ` |
| signer-d | `GCG3JBFP4JVDWM6CLDB5UFUP7PWFIJKMLBAR5OCKPCQS3K7FPPLPZHQA` |
| keeper | `GBUZLJMOXIZZFJBKPITRSL2TQADUAARMCYX2GMZDRZY47PUCVQV62VVL` |
| user1 | `GCJJU3QNKXVEKXXQDPD5XMIPV64EXGPZDBQV6EWYMMAZN7BL3NNCXXJS` |
| user2 | `GAF423V3HDBN7JAF6JXFT7VV6DU5V4NKMT4JTN2VUGQ2C5FN6IYC2MN6` |

### 1. Deploy the mainnet code on testnet

| Contract | Testnet id |
|---|---|
| TOKEN | [`CDJSEC5AYQWNVUWI74RTX77RND3LN6UFG6RPE5ZFFSFFF6YT7NPRKBCG`](https://stellar.expert/explorer/testnet/contract/CDJSEC5AYQWNVUWI74RTX77RND3LN6UFG6RPE5ZFFSFFF6YT7NPRKBCG) |
| VAULT | [`CDS3S2XPG3GC7CL4EGMJBHZZC6BU66CAT5HCCCYK3BHOJDV754NQVU4X`](https://stellar.expert/explorer/testnet/contract/CDS3S2XPG3GC7CL4EGMJBHZZC6BU66CAT5HCCCYK3BHOJDV754NQVU4X) |
| LENDING | [`CAGDHL3WR3TDWFQAAIROWICFW732QVFZ6MXUB3HZLHV4D6A42XL65OC3`](https://stellar.expert/explorer/testnet/contract/CAGDHL3WR3TDWFQAAIROWICFW732QVFZ6MXUB3HZLHV4D6A42XL65OC3) |
| LP | [`CCCMQIBSJVZPOD7AZFBD5UO2V24IOJGKP4U5IKH7EVACH3EGPCQIUW7Z`](https://stellar.expert/explorer/testnet/contract/CCCMQIBSJVZPOD7AZFBD5UO2V24IOJGKP4U5IKH7EVACH3EGPCQIUW7Z) |
| GOV | [`CCNT5MNO2PMAM4E4RKDB66MU7Y5ORFC3LXBKQZ7YBGTYAOF2T2IGFCDI`](https://stellar.expert/explorer/testnet/contract/CCNT5MNO2PMAM4E4RKDB66MU7Y5ORFC3LXBKQZ7YBGTYAOF2T2IGFCDI) |
- [x] five contracts deployed from the mainnet WASM and initialised with mainnet parameters

### Seed state

- [x] deposits, a 20 XLM loan against sXLM, LP liquidity and a swap
```
rate=10000000
supply=2500000000
u1_sxlm=1499999000
u2_sxlm=309496595
collateral=500000000
reserves=209995000,190503405
lp_supply=200000000
```

### 2. Convert the admin account to 2-of-3

- [x] plan passes npm run multisig -- check
- [x] conversion transaction [dbc5a78d5bb2…](https://stellar.expert/explorer/testnet/tx/dbc5a78d5bb2ba16d111743076731c65e5eedb6e6c443a86e94bc727d6ff39af)
- [x] npm run multisig -- verify: account matches the plan

### 3. Upgrade all five contracts through the multisig

- [x] TOKEN upgrade refused with one signature ()
- [x] TOKEN upgraded with two signatures [4a12e0fbbc97…](https://stellar.expert/explorer/testnet/tx/4a12e0fbbc97ea897a8a1be4bbc3a8b470109d59b68fcd17396dfd7120076e20)
- [x] VAULT upgrade refused with one signature ()
- [x] VAULT upgraded with two signatures [308cf400a04f…](https://stellar.expert/explorer/testnet/tx/308cf400a04f70ab7aae5c1e8ca37d344efacc0b99bf18ea2bc0283f7c164cda)
- [x] LENDING upgrade refused with one signature ()
- [x] LENDING upgraded with two signatures [197f058e65aa…](https://stellar.expert/explorer/testnet/tx/197f058e65aa122ccff3fdfbe5d4c60e712d00ea814d679614798760bc83f0b6)
- [x] LP upgrade refused with one signature ()
- [x] LP upgraded with two signatures [7800e98c2fa3…](https://stellar.expert/explorer/testnet/tx/7800e98c2fa368c60f13a3f066b8f5e3b3aae9397cda992cd1287a34c0a37a71)
- [x] GOV upgrade refused with one signature ()
- [x] GOV upgraded with two signatures [9bd89e66f845…](https://stellar.expert/explorer/testnet/tx/9bd89e66f8452f69b5c0def7f990a4626fd6cf038f340b499297300860adb809)
- [x] TOKEN version() (3)
- [x] VAULT version() (3)
- [x] LENDING version() (3)
- [x] LP version() (3)
- [x] GOV version() (3)
- [x] loan debt 200000000 -> 200000020 stroops: interest kept accruing across the upgrade
- [x] rate, supply, balances, collateral, reserves and LP supply identical before and after the upgrade
- [x] vault legacy queue entries (0)
- [x] LP protocol fee (5)

### 4. The old admin key alone can no longer act

- [x] pause signed by the old admin key alone is refused
- [x] pause by two signers [6ffaa7b40e30…](https://stellar.expert/explorer/testnet/tx/6ffaa7b40e30d42ea885a835a2a6531371e67dc2357f9b10c3535341c37f0dde)
- [x] unpause by two signers [2f5c5b7d6a34…](https://stellar.expert/explorer/testnet/tx/2f5c5b7d6a34a10efdfd771f5963a1231feaf5126dc08dd113cfeefcfb02ba7d)

### 5. Hand parameters to governance

- [x] set_governance on VAULT [5a9d18554cf6…](https://stellar.expert/explorer/testnet/tx/5a9d18554cf607a4a14b1efd55be015a20e6539dc6d39e828b2452bb1375d5df)
- [x] VAULT governance() (CCNT5MNO2PMAM4E4RKDB66MU7Y5ORFC3LXBKQZ7YBGTYAOF2T2IGFCDI)
- [x] set_governance on TOKEN [23cb00a9aa40…](https://stellar.expert/explorer/testnet/tx/23cb00a9aa40ed680ac574a96324fb74415f80fcc4c3720432ba1094c7f66d32)
- [x] TOKEN governance() (CCNT5MNO2PMAM4E4RKDB66MU7Y5ORFC3LXBKQZ7YBGTYAOF2T2IGFCDI)
- [x] set_governance on LENDING [8ff8a0d55c7d…](https://stellar.expert/explorer/testnet/tx/8ff8a0d55c7d2cf3e2d2f4a016555459d62b74f9793bf34eaccd13a651013488)
- [x] LENDING governance() (CCNT5MNO2PMAM4E4RKDB66MU7Y5ORFC3LXBKQZ7YBGTYAOF2T2IGFCDI)
- [x] set_governance on LP [0e9d44ff7fbb…](https://stellar.expert/explorer/testnet/tx/0e9d44ff7fbb7b5bdc422c84199778565a83e15ad06fa8daed05a95950187bfc)
- [x] LP governance() (CCNT5MNO2PMAM4E4RKDB66MU7Y5ORFC3LXBKQZ7YBGTYAOF2T2IGFCDI)
- [x] update_borrow_rate by the admin multisig is refused once governance is set ()
- [x] set_protocol_fee_bps by the admin multisig is refused once governance is set ()

### 6. A governance proposal, end to end

- [x] proposal #0: lending bor_rate 500 -> 700
- [x] voted for with 100 sXLM escrowed
- [x] lending borrow rate after execution (700)

### 7. Keeper calls from a key with no admin rights

- [x] keeper bump_instance on TOKEN
- [x] keeper bump_instance on VAULT
- [x] keeper bump_instance on LENDING
- [x] keeper bump_instance on LP
- [x] keeper bump_instance on GOV
- [x] keeper settle_interest
- [x] keeper collect_protocol_fees

### 8. Timed drill: signer A's key is compromised

- [x] signer A removed and signer D added by B and C in 4 s [af3d26944b49…](https://stellar.expert/explorer/testnet/tx/af3d26944b49165faeaf7d4bd3759379c6da88e6bf766f6e0b4aff98330efbac)
- [x] account matches the rotated plan
- [x] A + B is refused: the compromised key no longer counts ()
- [x] B + D pause the vault [188841003096…](https://stellar.expert/explorer/testnet/tx/188841003096ffe5da3078acd9fa0dab4a739bcdb595f9065e500eaaff9178ad)
- [x] C + D unpause it

Recovery time from decision to verified rotation: **4 seconds**.

## Result: 52 checks passed, 0 failed
