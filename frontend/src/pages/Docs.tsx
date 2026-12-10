import { useState, useEffect } from 'react';
import { Link, useLocation } from 'react-router-dom';
import { Hash } from 'lucide-react';

/* ── Types ── */
interface SidebarGroup {
  label: string;
  items: { id: string; title: string }[];
}

/* ── Sidebar structure ── */
const SIDEBAR_GROUPS: SidebarGroup[] = [
  {
    label: 'Start',
    items: [
      { id: 'welcome', title: 'Welcome to StelloFi' },
      { id: 'mission', title: 'Our Mission' },
      { id: 'architecture', title: 'Architecture Overview' },
    ],
  },
  {
    label: 'Core Concepts',
    items: [
      { id: 'sxlm-token', title: 'What is sXLM' },
      { id: 'exchange-rate', title: 'Exchange Rate Model' },
      { id: 'minting-redemption', title: 'Minting & Redemption' },
      { id: 'yield-sources', title: 'Yield Sources' },
    ],
  },
  {
    label: 'Protocol',
    items: [
      { id: 'vault', title: 'Vault Contract' },
      { id: 'lending', title: 'Lending' },
      { id: 'amm-pool', title: 'AMM Pool' },
      { id: 'governance-docs', title: 'Governance' },
    ],
  },
  {
    label: 'Risk & Security',
    items: [
      { id: 'risk-management', title: 'Risk Management' },
      { id: 'liquidity-model', title: 'Liquidity Model' },
      { id: 'current-limits', title: 'Current Limits' },
      { id: 'audit-plan', title: 'Audit Plan' },
    ],
  },
  {
    label: 'Developers',
    items: [
      { id: 'contracts', title: 'Contract Addresses' },
      { id: 'getting-started-dev', title: 'Getting Started' },
    ],
  },
];

/* ── Anchor heading component ── */
function H2({ id, children }: { id: string; children: React.ReactNode }) {
  return (
    <h2 id={id} className="group flex items-center gap-2 text-2xl font-medium text-black mt-12 mb-4 scroll-mt-20" style={{ letterSpacing: '-0.03em' }}>
      {children}
      <a href={`#${id}`} className="opacity-0 group-hover:opacity-40 transition-opacity">
        <Hash className="w-4 h-4" />
      </a>
    </h2>
  );
}

function H3({ id, children }: { id: string; children: React.ReactNode }) {
  return (
    <h3 id={id} className="group flex items-center gap-2 text-lg font-medium text-black mt-8 mb-3 scroll-mt-20" style={{ letterSpacing: '-0.02em' }}>
      {children}
      <a href={`#${id}`} className="opacity-0 group-hover:opacity-40 transition-opacity">
        <Hash className="w-3.5 h-3.5" />
      </a>
    </h3>
  );
}

function P({ children }: { children: React.ReactNode }) {
  return <p className="text-black/70 text-base leading-relaxed mb-4">{children}</p>;
}

function Code({ children }: { children: React.ReactNode }) {
  return <code className="font-mono text-sm bg-[#F5F5F5] px-1.5 py-0.5 rounded text-black border border-[#e5e5e5]">{children}</code>;
}

function Formula({ children }: { children: React.ReactNode }) {
  return (
    <div className="bg-[#F5F5F5] border border-[#e5e5e5] rounded-xl px-6 py-4 my-4 font-mono text-sm text-black">
      {children}
    </div>
  );
}

function InfoCard({ title, desc, tag }: { title: string; desc: string; tag?: string }) {
  return (
    <div className="card p-5 flex flex-col gap-2">
      {tag && <span className="text-xs text-black/40 uppercase tracking-wider">{tag}</span>}
      <p className="font-medium text-black text-sm">{title}</p>
      <p className="text-xs text-black/60 leading-relaxed">{desc}</p>
    </div>
  );
}

/* ── Doc content ── */
function DocContent() {
  return (
    <div className="prose-custom max-w-none">

      {/* ── WELCOME ── */}
      <section id="welcome" className="scroll-mt-20">
        <div className="mb-6">
          <p className="text-sm text-black/50 mb-2">Start</p>
          <h1 className="text-4xl font-medium text-black mb-2" style={{ letterSpacing: '-0.04em' }}>Welcome to StelloFi</h1>
          <p className="text-black/60 text-lg">An XLM vault built on Stellar Soroban.</p>
        </div>

        <P>
          StelloFi is an XLM vault that accepts XLM deposits and issues <strong className="text-black font-medium">sXLM</strong> — a vault share token
          representing a proportional claim on the XLM the vault holds.
        </P>
        <P>
          sXLM is a composable share token backed by pooled XLM and redeemable at the vault rate. That rate rises only when XLM
          is contributed to the vault. <strong className="text-black font-medium">No strategy allocation is implemented, so it does not rise on its own
          today</strong> — see Current Limits.
        </P>

        <div className="grid grid-cols-1 sm:grid-cols-3 gap-4 my-8">
          <InfoCard tag="Base Layer" title="Stellar Network" desc="Built on Stellar Soroban — Rust smart contracts compiled to WebAssembly." />
          <InfoCard tag="Collateral" title="Native XLM" desc="Deposit native XLM to receive sXLM vault share tokens proportionally." />
          <InfoCard tag="Redemption" title="Vault Rate" desc="sXLM redeems for its share of pooled XLM, computed from the balance on every read." />
        </div>

        <H2 id="get-started">Get started</H2>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 my-6">
          <Link to="/stake" className="card p-5 hover:shadow-md transition-shadow" style={{ textDecoration: 'none' }}>
            <p className="font-medium text-black mb-2">Stake XLM →</p>
            <p className="text-sm text-black/60">Deposit XLM and receive sXLM vault share tokens. Your share of the vault grows as strategies generate revenue.</p>
          </Link>
          <Link to="/docs#architecture" className="card p-5 hover:shadow-md transition-shadow" style={{ textDecoration: 'none' }}>
            <p className="font-medium text-black mb-2">Read the Architecture →</p>
            <p className="text-sm text-black/60">Understand the three-layer architecture: Soroban contracts, off-chain engines, and the React client.</p>
          </Link>
        </div>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── MISSION ── */}
      <section id="mission" className="scroll-mt-20">
        <H2 id="mission-h">Our Mission</H2>
        <P>
          StelloFi exists to make XLM productive. Rather than sitting idle in a wallet, XLM deposited into the StelloFi vault
          is routed through conservative, governance-approved DeFi strategies on Stellar — generating real net revenue
          that accrues proportionally to all vault shareholders via the rising exchange rate.
        </P>
        <P>
          The protocol prioritizes <strong className="text-black font-medium">safety, liquidity, and transparent reporting</strong> over high APY targets.
          During early deployment, expected organic yield may be low. That is intentional — capital preservation
          and trustworthy infrastructure come first.
        </P>

        <H3 id="principles">Core Principles</H3>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 my-4">
          {[
            { title: 'Non-custodial', desc: 'Users retain cryptographic control via Stellar Freighter. The protocol never holds signing authority.' },
            { title: 'Transparent', desc: 'Strategy performance, exchange rate history, and risk metrics are reported openly on-chain and via the analytics dashboard.' },
            { title: 'Conservative', desc: 'No capital leaves the vault. Yield comes only from what the protocol itself collects, so there is no external counterparty to fail.' },
            { title: 'Composable', desc: 'sXLM is usable across Stellar DeFi — as collateral in lending markets, in AMM pools, and for governance participation.' },
          ].map((p) => (
            <div key={p.title} className="bg-[#F5F5F5] rounded-xl p-4 border border-[#e5e5e5]">
              <p className="font-medium text-black text-sm mb-1">{p.title}</p>
              <p className="text-xs text-black/60 leading-relaxed">{p.desc}</p>
            </div>
          ))}
        </div>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── ARCHITECTURE ── */}
      <section id="architecture" className="scroll-mt-20">
        <H2 id="architecture-h">Architecture Overview</H2>
        <P>
          StelloFi is orchestrated across three distinct but deeply integrated operational layers:
          the on-chain Soroban execution environment, the off-chain algorithmic backend, and the user-facing client application.
        </P>

        <H3 id="soroban-contracts">Soroban Smart Contracts</H3>
        <P>
          The foundational logic of StelloFi is executed via five core Rust smart contracts deployed to the Stellar network.
          Each contract operates within the strict resource footprint constraints of the Soroban environment, compiled to WebAssembly.
        </P>
        <div className="overflow-x-auto my-4">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-[#e5e5e5]">
                <th className="text-left py-3 px-4 text-xs text-black/40 uppercase tracking-wider font-medium">Contract</th>
                <th className="text-left py-3 px-4 text-xs text-black/40 uppercase tracking-wider font-medium">Address (Mainnet)</th>
                <th className="text-left py-3 px-4 text-xs text-black/40 uppercase tracking-wider font-medium">Purpose</th>
              </tr>
            </thead>
            <tbody>
              {[
                { name: 'sxlm-token', addr: 'CCGF...O7FJ', desc: 'Vault share token — share accounting, minting, burning' },
                { name: 'vault', addr: 'CDYX...45PS', desc: 'Primary entry point — receives XLM, routes to strategies' },
                { name: 'lending', addr: 'CAOW...QNJG', desc: 'Overcollateralized borrowing and lending engine' },
                { name: 'lp-pool', addr: 'CAW2...VLHV', desc: 'AMM for XLM/sXLM liquidity' },
                { name: 'governance', addr: 'CB7L...DEP4', desc: 'Escrowed voting, quorum, timelock, cross-contract parameter changes' },
              ].map((c) => (
                <tr key={c.name} className="border-b border-[#e5e5e5] hover:bg-[#F5F5F5] transition-colors">
                  <td className="py-3 px-4 font-mono text-xs text-black">{c.name}</td>
                  <td className="py-3 px-4 font-mono text-xs text-black/50">{c.addr}</td>
                  <td className="py-3 px-4 text-xs text-black/70">{c.desc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <H3 id="off-chain">Off-Chain Infrastructure</H3>
        <P>
          Because on-chain smart contracts cannot natively schedule execution or efficiently solve complex allocation problems,
          StelloFi relies on off-chain services for indexing, analytics, reporting, and keeper coordination.
          These services do not define user balances or the vault exchange rate — those accounting rules remain enforced by Soroban contracts.
        </P>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 my-4">
          {[
            { name: 'Metrics', desc: 'Snapshots the exchange rate, total staked and sXLM supply for the charts in the app. APY is derived from realised rate history, not projected.' },
            { name: 'Solvency Watch', desc: 'Every five minutes, compares what the vault holds against share claims, queued withdrawals and accrued fees, and alerts the admin signers on a shortfall. It cannot pause the protocol itself.' },
            { name: 'Keeper Service', desc: 'Bumps contract TTLs, settles lending interest to the vault and collects LP fees. Signs with its own key and calls permissionless functions only: it holds no admin rights and cannot move user funds.' },
            { name: 'Event Bus', desc: 'Processes on-chain events from Stellar Horizon for real-time analytics and state indexing.' },
          ].map((s) => (
            <div key={s.name} className="bg-[#F5F5F5] rounded-xl p-4 border border-[#e5e5e5]">
              <p className="font-medium text-black text-sm mb-1">{s.name}</p>
              <p className="text-xs text-black/60 leading-relaxed">{s.desc}</p>
            </div>
          ))}
        </div>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── SXLM TOKEN ── */}
      <section id="sxlm-token" className="scroll-mt-20">
        <p className="text-sm text-black/50 mb-2">Core Concepts</p>
        <H2 id="sxlm-h">What is sXLM</H2>
        <P>
          sXLM is the vault share token of the StelloFi protocol. It is not a stablecoin. It is closer to a vault receipt token
          or share wrapper — a tokenized claim on a proportional share of all XLM held by the vault.
        </P>
        <P>
          Within the Soroban <Code>sxlm-token</Code> smart contract, user balances are not stored as absolute quantities of sXLM.
          Instead, the contract records the number of <strong className="text-black font-medium">abstract shares</strong> owned by each user.
          The XLM value of these shares fluctuates with the total pooled XLM managed by the protocol.
        </P>
        <Formula>
          {'B_u(t) = S_u(t) × E(t)'}
          <br />
          {'where S_u(t) = shares held by user u, E(t) = exchange rate at time t'}
        </Formula>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── EXCHANGE RATE ── */}
      <section id="exchange-rate" className="scroll-mt-20">
        <H2 id="er-h">Exchange Rate Model</H2>
        <P>
          The Core Exchange Rate <Code>E(t)</Code> defines the exact amount of native XLM equivalent to a single unit of sXLM at any moment.
          It is calculated as the ratio of total pooled assets to the total supply of shares:
        </P>
        <Formula>
          {'E(t) = T_XLM(t) / S_total(t)'}
          <br />
          {'where T_XLM(t) = total pooled XLM, S_total(t) = total circulating shares'}
        </Formula>
        <P>
          When XLM is contributed to the vault — from strategy revenue, once strategies exist, or from a direct contribution —
          <Code>T_XLM(t)</Code> increases while <Code>S_total(t)</Code> remains static. Consequently, <Code>E(t)</Code> increases over time,
          assuming no strategy loss, bad debt, or reserve drawdown.
        </P>
        <P>
          The sXLM exchange rate is <strong className="text-black font-medium">not set by an oracle</strong>. It is computed from vault assets and total shares.
          Oracles are used only for external asset pricing, collateral valuation, and liquidation logic.
        </P>

        <H3 id="precision">Fixed-Point Arithmetic</H3>
        <P>
          The Soroban WebAssembly runtime has no floating-point arithmetic, so every rate is an integer.
          StelloFi scales by <Code>1e7</Code> and computes in Soroban's native <Code>i128</Code>.
        </P>
        <Formula>
          {'RATE_PRECISION = 10_000_000  (1e7)'}
          <br />
          {'All arithmetic in i128.'}
        </Formula>
        <P>
          1e7 is chosen because it is exactly the precision of a stroop, the smallest unit of XLM.
          A wider scale — 1e18, 1e27 — would carry digits that cannot correspond to any amount the vault
          is able to hold or pay out, which reads as precision the protocol does not actually have.
          Division floors, and it floors against the depositor rather than the pool.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── MINTING & REDEMPTION ── */}
      <section id="minting-redemption" className="scroll-mt-20">
        <H2 id="mint-h">Minting & Redemption</H2>
        <P>
          When a user deposits <Code>ΔX</Code> XLM into the vault at time <Code>t</Code>, the protocol calculates the exact number of shares <Code>ΔS</Code> to mint:
        </P>
        <Formula>
          {'ΔS = ΔX / E(t)'}
          <br />
          {'After deposit: S_total(t⁺) = S_total(t) + ΔS, T_XLM(t⁺) = T_XLM(t) + ΔX'}
          <br />
          {'Exchange rate preserved: E(t⁺) = E(t) ✓'}
        </Formula>
        <P>
          Conversely, upon withdrawal for <Code>ΔX</Code> XLM, the shares targeted for destruction use the exact same formula.
          Burning shares decreases both total share supply and total pooled XLM symmetrically — preserving the integrity of <Code>E(t)</Code> across all operations.
        </P>

        <H3 id="secondary-market">Secondary Market vs Vault Rate</H3>
        <P>
          Secondary market price may deviate from <Code>E(t)</Code> because of liquidity, withdrawal delays, risk perception, or market stress.
          StelloFi monitors discount or premium to exchange rate, pool liquidity depth, redemption queue duration, oracle deviation, and withdrawal buffer coverage.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── YIELD SOURCES ── */}
      <section id="yield-sources" className="scroll-mt-20">
        <H2 id="yield-h">Yield Sources</H2>
        <P>
          StelloFi does not assume native Stellar staking rewards — <strong className="text-black font-medium">Stellar has no native staking yield or validator slashing mechanism</strong>.
          Today vault yield comes from one source: interest paid by borrowers in StelloFi&rsquo;s own lending market,
          settled to the vault by the keeper. No external strategy is deployed. Any strategy added later must be
          conservative and approved through governance; the candidates are:
        </P>
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 my-4">
          {[
            { title: 'Blend Lending Markets', desc: 'XLM supplied to Stellar lending markets where utilization and risk parameters justify deployment.' },
            { title: 'DEX / AMM Fees', desc: 'XLM or sXLM liquidity deployed only when expected fees exceed impermanent loss, slippage, and withdrawal costs.' },
            { title: 'Protocol Incentives', desc: 'A portion of protocol fees or ecosystem incentives directed to bootstrap sXLM liquidity.' },
          ].map((s) => (
            <div key={s.title} className="card p-4">
              <p className="font-medium text-black text-sm mb-2">{s.title}</p>
              <p className="text-xs text-black/60 leading-relaxed">{s.desc}</p>
            </div>
          ))}
        </div>
        <P>
          Vault APY displayed to users is derived from changes in the vault exchange rate over an observation period.
          The frontend labels APY as an estimate based on realized net strategy performance, not as a guaranteed return.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── VAULT ── */}
      <section id="vault" className="scroll-mt-20">
        <p className="text-sm text-black/50 mb-2">Protocol</p>
        <H2 id="vault-h">Vault Contract</H2>
        <P>
          The <Code>vault</Code> contract is the entry point. It receives XLM deposits, mints and burns sXLM shares,
          and holds the pooled XLM. Share accounting follows the standard vault model: shares are minted at
          <Code>assets × supply / total_assets</Code> and burned symmetrically, with division floored toward the pool.
        </P>
        <P>
          <strong className="text-black font-medium">Assets are derived, not stored.</strong> <Code>total_assets()</Code> is computed on
          every read as idle XLM balance, plus anything deployed to a strategy, minus withdrawals that are already
          owed and protocol fees that have accrued. There is no stored balance an admin could set, and no path that
          raises the exchange rate without XLM arriving first.
        </P>
        <Formula>
          {'total_assets = idle_balance + deployed - pending_withdrawals - treasury'}
          <br />
          {'E(t) = total_assets / total_shares'}
        </Formula>
        <P>
          The first deposit permanently locks 1,000 shares to the contract itself, so the share price can never be
          set by donating to an empty vault.
        </P>
        <P>
          <strong className="text-black font-medium">No strategy allocation exists yet.</strong> The <Code>deployed</Code> term is
          present in the accounting so it never has to be redefined, and is currently always zero — the vault holds
          idle XLM. Because everything is liquid, the withdrawal queue is unreachable today: every exit pays out
          immediately.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── LENDING ── */}
      <section id="lending" className="scroll-mt-20">
        <H2 id="lending-h">Lending</H2>
        <P>
          The <Code>lending</Code> contract supports overcollateralized borrowing. Every supported collateral asset is parameterized by governance:
        </P>
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 my-4">
          {[
            { name: 'Base LTV', desc: 'Maximum borrowing power granted per unit of collateral.' },
            { name: 'Liquidation Threshold', desc: 'Point at which a position becomes liquidatable. Looser than the collateral factor, so a borrower is blocked from withdrawing before they can be liquidated.' },
            { name: 'Liquidation Penalty', desc: 'Fee extracted during liquidation to incentivize liquidators or keeper services.' },
            { name: 'Reserve Utilisation Cap', desc: 'Ceiling on how much of the reserve can be lent at once. Bounds recursive leverage and preserves exit liquidity.' },
          ].map((p) => (
            <div key={p.name} className="bg-[#F5F5F5] rounded-xl p-4 border border-[#e5e5e5]">
              <p className="font-medium text-black text-sm mb-1">{p.name}</p>
              <p className="text-xs text-black/60">{p.desc}</p>
            </div>
          ))}
        </div>
        <Formula>
          {'HF = collateral × E(t) × factor / borrowed'}
          <br />
          {'liquidation uses the liquidation threshold; borrowing and'}
          <br />
          {'withdrawing use the stricter collateral factor'}
          <br />
          {'HF < 1.0 → eligible for liquidation'}
        </Formula>
        <P>
          Recursive leverage using sXLM as collateral is a user-level position, not protocol yield. Borrowed XLM can
          be staked, redeposited as collateral and borrowed against again, compounding reported TVL out of the same
          capital. Note that this cannot be caught by watching total borrowed against total collateral — that ratio
          converges on the collateral factor whether or not anyone is looping. What each turn of the loop does need is
          more XLM out of the reserve, so the reserve utilisation cap is what bounds it, and it keeps exit liquidity
          available at the same time.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── AMM POOL ── */}
      <section id="amm-pool" className="scroll-mt-20">
        <H2 id="amm-h">AMM Pool</H2>
        <P>
          The <Code>lp-pool</Code> contract implements a constant-product AMM for XLM/sXLM liquidity.
          The pool should <strong className="text-black font-medium">not assume a permanent 1:1 peg</strong> — since sXLM represents a claim on vault assets,
          its fair value is determined by the current exchange rate <Code>E(t)</Code>.
        </P>
        <P>
          If 1 sXLM is redeemable for 1.03 XLM, the fair reference price is 1.03 XLM, not 1.00. Because the first
          deposit into an empty pool sets the price for everyone who follows, the contract reads the vault rate and
          <strong className="text-black font-medium">refuses an opening deposit that prices sXLM more than 2% away from it</strong> —
          seeding at parity when a share is worth more simply hands the difference to the first arbitrageur.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── GOVERNANCE ── */}
      <section id="governance-docs" className="scroll-mt-20">
        <H2 id="gov-h">Governance</H2>
        <P>
          A proposal names a target contract, a parameter, and a value. If it passes it is applied by the governance
          contract calling that contract directly — the approved value is not merely recorded somewhere.
        </P>
        <P>
          <strong className="text-black font-medium">Voting escrows sXLM.</strong> Weight is the amount locked, returned once voting
          closes. Weighting by a live balance would let the same tokens vote on every proposal and be sold in the same
          ledger they voted in.
        </P>
        <P>
          Quorum is measured against the share supply recorded when the proposal was created, and always applies.
          Execution waits for a timelock after voting closes, so a passing proposal is visible before it binds.
        </P>

        <H3 id="governable">What governance can change</H3>
        <div className="overflow-x-auto my-4">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-[#e5e5e5]">
                <th className="text-left py-3 px-4 text-xs text-black/40 uppercase tracking-wider font-medium">Parameter</th>
                <th className="text-left py-3 px-4 text-xs text-black/40 uppercase tracking-wider font-medium">Contract</th>
              </tr>
            </thead>
            <tbody>
              {[
                ['Protocol fee', 'vault'],
                ['Withdrawal cooldown', 'vault'],
                ['Withdrawal fee', 'vault'],
                ['Flash loan fee', 'vault'],
                ['Collateral factor', 'lending'],
                ['Liquidation threshold', 'lending'],
                ['Borrow rate', 'lending'],
                ['Reserve utilisation cap', 'lending'],
                ['Liquidation surcharge', 'lending'],
                ['Share of interest paid to holders', 'lending'],
                ['Swap fee', 'lp-pool'],
                ['Protocol fee on swaps', 'lp-pool'],
                ['Vault share of protocol fees', 'lp-pool'],
              ].map(([param, target]) => (
                <tr key={param} className="border-b border-[#e5e5e5] hover:bg-[#F5F5F5] transition-colors">
                  <td className="py-3 px-4 text-xs text-black">{param}</td>
                  <td className="py-3 px-4 font-mono text-xs text-black/50">{target}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <P>
          The set is fixed. A proposal naming anything else fails at execution rather than appearing to succeed.
        </P>
        <P>
          <strong className="text-black font-medium">Governance is in control.</strong> <Code>set_governance</Code> was called on the
          vault, token, lending and LP pool contracts on 10 December 2026, so these parameters change only through a passed
          proposal and its timelock. The admin signers can no longer set them directly.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── RISK MANAGEMENT ── */}
      <section id="risk-management" className="scroll-mt-20">
        <p className="text-sm text-black/50 mb-2">Risk & Security</p>
        <H2 id="risk-h">Risk Management</H2>
        <P>
          StelloFi does not face validator slashing — Stellar has no native staking yield and no validator slashing
          mechanism. With no strategy deployed, the vault is also not exposed to strategy loss today. What remains
          is the accounting itself and the lending market.
        </P>
        <P>
          The invariant the protocol commits to is that total assets are at least the sum of what it owes. An
          off-chain solvency watch checks it on a five-minute interval and alerts the admin signers on a shortfall;
          pausing is their decision and needs two of three signatures.
          Because assets are derived from real balances rather than a stored counter, a shortfall means the contract
          is genuinely short — not that a number drifted.
        </P>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 my-4">
          {[
            { risk: 'Accounting drift', mitigation: 'Assets derived from balances on every read; no stored numerator to diverge from holdings.' },
            { risk: 'Share price manipulation', mitigation: '1,000 shares locked at first deposit, so an empty vault cannot be donated into.' },
            { risk: 'Bad debt in lending', mitigation: 'Conservative collateral factor, liquidation threshold, and a reserve utilisation cap that bounds recursive leverage.' },
            { risk: 'Admin overreach', mitigation: 'No entrypoint sets the exchange rate. Lending reads it from the vault. Governance has a timelock.' },
          ].map((r) => (
            <div key={r.risk} className="card p-4">
              <p className="font-medium text-black text-sm mb-1">{r.risk}</p>
              <p className="text-xs text-black/60 leading-relaxed">{r.mitigation}</p>
            </div>
          ))}
        </div>
        <P>
          <strong className="text-black font-medium">There is no oracle.</strong> sXLM is priced from vault assets and shares,
          not from a market feed, so there is no price to harden. One becomes necessary the moment a strategy or a
          second collateral asset is added.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── LIQUIDITY MODEL ── */}
      <section id="liquidity-model" className="scroll-mt-20">
        <H2 id="liq-h">Liquidity Model</H2>
        <P>
          Every deposited XLM currently sits in the vault contract, so the vault is fully liquid and every withdrawal
          settles immediately. A redemption queue exists in the contract and is exercised only when the free balance
          is smaller than a withdrawal — a state that cannot occur while nothing is deployed.
        </P>
        <P>
          When a withdrawal does queue, its XLM is recorded as a liability the moment the shares are burned, so the
          exchange rate does not rise for remaining holders during the wait. No buffer targeting is implemented; the
          buffer is the entire balance.
        </P>

        <H3 id="depeg">Market Price vs Vault Rate</H3>
        <P>
          sXLM may trade below what the vault would redeem it for during liquidity stress or uncertainty. That is not
          by itself insolvency: the distinction is whether the market price moved away from the vault rate, or whether
          the vault's assets themselves fell. The vault rate is computed from balances and is the one to check.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── INSURANCE FUND ── */}
      <section id="current-limits" className="scroll-mt-20">
        <H2 id="limits-h">Current Limits</H2>
        <P>What the protocol does not yet do:</P>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 my-4">
          {[
            { title: 'No insurance fund', desc: 'Losses are not backstopped.' },
            { title: 'No external strategies', desc: 'Nothing is routed to Blend or other protocols. Vault yield comes only from interest paid by borrowers in this protocol\u2019s own lending market, so it scales with borrowing, not with deposits.' },
            { title: 'No oracle', desc: 'sXLM is priced from vault assets and shares. There is no external price feed, and therefore no feed to harden.' },
            { title: 'No independent audit yet', desc: 'The deployed code matches the public source (attested release builds, linked on stellar.expert), but no external firm has audited it. Treat it accordingly.' },
          ].map((l) => (
            <div key={l.title} className="card p-4">
              <p className="font-medium text-black text-sm mb-1">{l.title}</p>
              <p className="text-xs text-black/60 leading-relaxed">{l.desc}</p>
            </div>
          ))}
        </div>
        <P>
          <strong className="text-black font-medium">sXLM earns what the protocol itself collects, and nothing else.</strong> Five sources,
          none of them external:
        </P>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 my-4">
          {[
            ['Borrow interest', 'Accrues on open loans against a rising index. 80% is transferred to the vault, the rest is protocol revenue.'],
            ['Swap fees', 'A 5 bps protocol cut on XLM/sXLM swaps, split the same way. The 30 bps trading fee stays with liquidity providers.'],
            ['Withdrawal fee', '10 bps on exit, kept by the vault rather than taken as revenue. It is paid by whoever leaves to whoever stays, which is the right way round — leaving is what consumes liquidity.'],
            ['Flash loan fees', '5 bps to borrow idle XLM for the length of one transaction. No credit risk: if it is not returned with the fee, the whole transaction reverts.'],
            ['Liquidation surcharge', '1% paid by the liquidator on top of the debt. Taken from their 5% seizure bonus, never from the borrower\u2019s collateral, and capped below that bonus so liquidating always pays.'],
          ].map(([title, desc]) => (
            <div key={title} className="card p-4">
              <p className="font-medium text-black text-sm mb-1">{title}</p>
              <p className="text-xs text-black/60 leading-relaxed">{desc}</p>
            </div>
          ))}
        </div>
        <P>
          All five scale with <strong className="text-black font-medium">activity, not deposits</strong> — borrowing, trading, churn and
          arbitrage. With little of any, they are close to zero. Depositing more XLM does not increase them.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── AUDIT PLAN ── */}
      <section id="audit-plan" className="scroll-mt-20">
        <H2 id="audit-h">Audit Plan</H2>
        <P>
          The contracts are deployed on Stellar mainnet and their source is <strong className="text-black font-medium">not yet verified</strong> on
          public explorers. Treat the protocol as unaudited. The following are outstanding:
        </P>
        <ul className="space-y-2 my-4 text-sm text-black/70">
          {[
            'Internal unit and integration testing',
            'Property-based testing for share accounting',
            'Invariant testing for deposits, withdrawals, and exchange-rate updates',
            'External audit of Soroban contracts',
            'Source verification on stellar.expert',
            'Oracle manipulation review',
            'Keeper permission review',
            'Economic stress testing',
            'Public bug bounty after audit fixes',
          ].map((item) => (
            <li key={item} className="flex items-start gap-2">
              <span className="text-black mt-0.5">—</span>
              <span>{item}</span>
            </li>
          ))}
        </ul>

        <H3 id="invariants">Invariants the contracts enforce</H3>
        <div className="space-y-2 my-4">
          {[
            'Depositing does not dilute existing holders — shares are minted at the current rate, floored toward the pool',
            'Withdrawing burns shares and records the payout as a liability in the same call',
            'No entrypoint sets the exchange rate. It is computed from balances on every read',
            'The exchange rate cannot rise unless XLM has already been transferred in',
            'Protocol fees are excluded from the assets backing shares until withdrawn',
            'The first 1,000 shares are locked to the contract and can never be redeemed',
            'Lending values sXLM by calling the vault, not from any stored or admin-set number',
          ].map((inv) => (
            <div key={inv} className="flex items-start gap-2 text-sm">
              <span className="text-green-600 font-mono mt-0.5">✓</span>
              <span className="text-black/70">{inv}</span>
            </div>
          ))}
        </div>

        <H3 id="admin-authority">What the admin signers can still do</H3>
        <P>
          The invariants above hold for the contracts as deployed. They do not hold against the admin, and it is
          more honest to say so than to list guarantees the admin could remove. The admin is a 2-of-3 multisig: every
          action below needs two of three signers.
        </P>
        <div className="space-y-2 my-4">
          {[
            ['Upgrade any contract', 'All five accept a new WASM from the admin. New code can do anything, including ignoring every invariant above. This is the root authority — everything else on this list is a consequence of it.'],
            ['Pause deposits and withdrawals', 'Intended for emergencies. There is no time limit on a pause.'],
            ['Withdraw accrued protocol fees', 'Capped at fees actually earned and at unencumbered balance, so it cannot reach the assets backing shares.'],
          ].map(([title, desc]) => (
            <div key={title} className="card p-4">
              <p className="font-medium text-black text-sm mb-1">{title}</p>
              <p className="text-xs text-black/60 leading-relaxed">{desc}</p>
            </div>
          ))}
        </div>
        <P>
          Parameters are no longer on this list: since 10 December 2026 they change only through governance. The original
          single admin key was switched off the same day; the signers and every admin transaction are listed in the
          project&rsquo;s deployment register.
        </P>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── CONTRACT ADDRESSES ── */}
      <section id="contracts" className="scroll-mt-20">
        <p className="text-sm text-black/50 mb-2">Developers</p>
        <H2 id="contracts-h">Contract Addresses</H2>
        <P>All contracts deployed on Stellar Mainnet:</P>
        <div className="space-y-3 my-4">
          {[
            { name: 'sXLM Token', id: 'CCGFHMW3NZD5Z7ATHYHZSEG6ABCJADUHP5HIAWFPR37CP4VGNEDQO7FJ' },
            { name: 'Vault', id: 'CDYXKWVDGEVA6OSIGN7GRAPPRN6AKID35OJL5ZZQIBCMECZ35KGL45PS' },
            { name: 'Lending', id: 'CAOWXZ6BWA2ZYY7GHD75OFKADKUJS4WCKPDYGGXULQWFJRB55TXAQNJG' },
            { name: 'LP Pool', id: 'CAW2DRMOI3CCJWKVMEUWYJUEQHXB4S4DR72HNL2DWQCMQQUH3LFFVLHV' },
            { name: 'Governance', id: 'CB7LV3FBQ7US26GVC7SM7RMX22IEEHAEUL7V3TDDWM32DHA5TDFDDEP4' },
          ].map((c) => (
            <div key={c.name} className="card p-4">
              <p className="text-xs text-black/50 mb-1">{c.name}</p>
              <p className="font-mono text-xs text-black break-all">{c.id}</p>
            </div>
          ))}
        </div>
      </section>

      <div className="border-t border-[#e5e5e5] my-12" />

      {/* ── GETTING STARTED (DEV) ── */}
      <section id="getting-started-dev" className="scroll-mt-20">
        <H2 id="dev-h">Getting Started</H2>
        <P>The StelloFi codebase is a monorepo with three components:</P>
        <div className="space-y-3 my-4">
          {[
            { path: 'frontend/', desc: 'React + Vite + TypeScript client app', detail: 'npm run dev (port 5173)' },
            { path: 'backend/', desc: 'Node.js + Fastify API + Prisma + Redis', detail: 'npm run dev (port 3001)' },
            { path: 'contracts/', desc: 'Rust Soroban smart contracts (Cargo)', detail: 'cargo build --target wasm32-unknown-unknown' },
          ].map((p) => (
            <div key={p.path} className="card p-4">
              <p className="font-mono text-sm text-black mb-1">{p.path}</p>
              <p className="text-xs text-black/60 mb-1">{p.desc}</p>
              <p className="font-mono text-xs text-black/40">{p.detail}</p>
            </div>
          ))}
        </div>

        <H3 id="env-vars">Environment Variables</H3>
        <P>Frontend environment variables (prefix: <Code>VITE_</Code>):</P>
        <Formula>
          {'VITE_SXLM_TOKEN_CONTRACT_ID=CCGF...\nVITE_STAKING_CONTRACT_ID=CDYX...\nVITE_LENDING_CONTRACT_ID=CAOW...\nVITE_LP_POOL_CONTRACT_ID=CAW2...\nVITE_GOVERNANCE_CONTRACT_ID=CB7L...\nVITE_STELLAR_NETWORK=mainnet'}
        </Formula>
      </section>

    </div>
  );
}

/* ── Main Docs Page ── */
export default function Docs() {
  const [activeId, setActiveId] = useState('welcome');
  const location = useLocation();

  useEffect(() => {
    // Every section id in the sidebar; SIDEBAR_GROUPS is static.
    const allIds = SIDEBAR_GROUPS.flatMap(g => g.items.map(i => i.id));
    const observers: IntersectionObserver[] = [];
    allIds.forEach((id) => {
      const el = document.getElementById(id);
      if (!el) return;
      const obs = new IntersectionObserver(
        ([entry]) => { if (entry.isIntersecting) setActiveId(id); },
        { rootMargin: '-20% 0px -70% 0px' }
      );
      obs.observe(el);
      observers.push(obs);
    });
    return () => observers.forEach(o => o.disconnect());
  }, []);

  // Scroll to hash on load
  useEffect(() => {
    if (location.hash) {
      const el = document.getElementById(location.hash.slice(1));
      if (el) setTimeout(() => el.scrollIntoView({ behavior: 'smooth' }), 100);
    }
  }, [location.hash]);

  const scrollTo = (id: string) => {
    const el = document.getElementById(id);
    if (el) el.scrollIntoView({ behavior: 'smooth' });
  };

  // Find current group's items for right panel
  const activeGroup = SIDEBAR_GROUPS.find(g => g.items.some(i => i.id === activeId));

  return (
    <div className="flex h-screen bg-[#F5F5F5]">

      {/* ── Left sidebar ── */}
      <aside className="hidden md:flex flex-col w-56 xl:w-64 flex-shrink-0 border-r border-[#e5e5e5] bg-[#F5F5F5] overflow-y-auto">
        <div className="p-5 pt-6">
          {SIDEBAR_GROUPS.map((group) => (
            <div key={group.label} className="mb-5">
              <p className="text-xs font-semibold text-black/40 uppercase tracking-wider mb-2 px-2">{group.label}</p>
              <div className="space-y-0.5">
                {group.items.map((item) => {
                  const active = activeId === item.id;
                  return (
                    <button
                      key={item.id}
                      onClick={() => scrollTo(item.id)}
                      className="w-full text-left px-3 py-1.5 rounded-lg text-sm transition-colors duration-150"
                      style={{
                        color: active ? '#000' : '#6b7280',
                        background: active ? 'rgba(0,0,0,0.06)' : 'transparent',
                        fontWeight: active ? 500 : 400,
                      }}
                    >
                      {item.title}
                    </button>
                  );
                })}
              </div>
            </div>
          ))}
        </div>
      </aside>

      {/* ── Main content ── */}
      <main className="flex-1 overflow-y-auto">
        <div className="max-w-3xl mx-auto px-6 sm:px-10 py-10">
          <DocContent />
        </div>
      </main>

      {/* ── Right TOC ── */}
      <aside className="hidden xl:flex flex-col w-48 flex-shrink-0 border-l border-[#e5e5e5] bg-[#F5F5F5] overflow-y-auto">
        <div className="p-5 pt-6 sticky top-0">
          <p className="text-xs font-semibold text-black/40 uppercase tracking-wider mb-3 flex items-center gap-1">
            <span>≡</span> On this page
          </p>
          {activeGroup && (
            <div className="space-y-1">
              {activeGroup.items.map((item) => {
                const active = activeId === item.id;
                return (
                  <button
                    key={item.id}
                    onClick={() => scrollTo(item.id)}
                    className="w-full text-left text-xs py-1 transition-colors duration-150"
                    style={{ color: active ? '#000' : '#6b7280', fontWeight: active ? 500 : 400 }}
                  >
                    {item.title}
                  </button>
                );
              })}
            </div>
          )}
        </div>
      </aside>
    </div>
  );
}
