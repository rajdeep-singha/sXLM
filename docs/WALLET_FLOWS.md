# Wallet Flows

How each action in the StelloFi app (stellofi.com) moves from the user's wallet to the chain. The
app uses the Freighter browser wallet; keys never leave it.

## The common pattern

Every write action follows the same four steps:

1. **Build.** The app asks the backend to build the transaction
   (`POST /api/<area>/<action>`, for example `/api/staking/stake`). The backend simulates it
   against Soroban RPC and returns the unsigned transaction (XDR) and the network passphrase. It
   signs nothing.
2. **Review and sign.** Freighter shows the transaction; the user approves it, and Freighter signs
   it locally.
3. **Submit.** The app posts the signed XDR to `POST /api/staking/submit`. The backend sends it to
   the network (with RPC failover) and waits for the result.
4. **Refresh.** The app re-reads balances and positions from the chain.

Reads (balances, rates, positions, proposals) use `GET` endpoints and on-chain view calls and need
no signature.

## Connect

1. Click **Connect wallet**. The app calls Freighter `requestAccess()`; the user approves.
2. Freighter returns the public key. Freighter must be set to Mainnet: transactions are built with
   the mainnet passphrase (`Public Global Stellar Network ; September 2015`), and a wallet on
   another network cannot sign them for submission here.
3. The app signs in to the backend (`POST /api/auth/login`) and keeps a session token, used only to
   label requests by wallet. It grants no authority over funds.

## Deposit XLM, receive sXLM

| Step | What happens | Contract call |
|---|---|---|
| Enter an XLM amount on **Stake** | The app shows the sXLM to be received at the current vault rate | `vault::get_exchange_rate` (view) |
| Confirm | Built, signed in Freighter, submitted | `vault::deposit(user, xlm_amount)` |
| Result | XLM moves into the vault; sXLM is minted to the wallet | |

## Withdraw sXLM for XLM

| Step | What happens | Contract call |
|---|---|---|
| Enter an sXLM amount on **Withdraw** | The app shows the XLM to be received and the current cooldown | `vault::get_exchange_rate`, cooldown read from the vault |
| Confirm | Built, signed, submitted | `vault::request_withdrawal(user, sxlm_amount)` |
| If the vault has enough free XLM | Paid in the same transaction | |
| Otherwise | sXLM is burned now; the XLM is reserved and unlocks after the cooldown (currently 181,440 ledgers, about 10.5 days). The request appears under **Pending withdrawals** | |
| After unlock, click **Claim** | Built, signed, submitted; the request is deleted once paid | `vault::claim_withdrawal(user, withdrawal_id)` |

The **Pending withdrawals** list comes from the backend's record of requests. When a claim is
built, the backend looks the request up on chain (`vault::get_user_withdrawals`) so the claim
always targets the request the contract holds. Only the wallet that owns a request can claim it;
**Claim** stays disabled until the request's unlock time.

## Borrow against sXLM

| Action on **Lending** | Contract call |
|---|---|
| Deposit sXLM as collateral | `lending::deposit_collateral(user, sxlm_amount)` |
| Borrow XLM (limited by the collateral factor and the reserve utilisation cap) | `lending::borrow(user, xlm_amount)` |
| Repay | `lending::repay(user, xlm_amount)` |
| Withdraw collateral (only while the position stays healthy) | `lending::withdraw_collateral(user, sxlm_amount)` |
| Liquidate an unhealthy position | `lending::liquidate(liquidator, borrower)` |

The app shows the position's current health factor (`lending::health_factor`): green above 1.5,
orange above 1.0, red at or below 1.0.

## Provide liquidity and swap

| Action on **Liquidity** | Contract call |
|---|---|
| Add XLM and sXLM | `lp_pool::add_liquidity` |
| Remove liquidity | `lp_pool::remove_liquidity` |
| Swap XLM → sXLM | `lp_pool::swap_xlm_to_sxlm` |
| Swap sXLM → XLM | `lp_pool::swap_sxlm_to_xlm` |

## Governance

| Action on **Governance** | Contract call |
|---|---|
| Create a proposal (needs 100 sXLM) | `governance::create_proposal` |
| Vote for or against, locking sXLM as weight until voting closes | `governance::vote(voter, proposal_id, support, amount)` |
| Execute a passed proposal after the timelock | `governance::execute_proposal(proposal_id)` |

## What can go wrong, and what the user sees

| Situation | Behaviour |
|---|---|
| User rejects in Freighter | Nothing is sent; the app shows the cancellation |
| Freighter set to a different network | The transaction cannot be signed for mainnet; switch Freighter to Mainnet and retry |
| Simulation fails (for example, borrowing past the limit) | The backend returns the contract error before anything is signed |
| Vault paused by the admin signers | Deposits, withdrawals and claims are refused by the contract |
| Withdrawal still in cooldown | **Claim** stays disabled until the unlock ledger |
