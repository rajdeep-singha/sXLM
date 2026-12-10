const MAINNET_PASSPHRASE = 'Public Global Stellar Network ; September 2015';
const TESTNET_PASSPHRASE = 'Test SDF Network ; September 2015';

/**
 * The network passphrase must match the network byte for byte, so only the two
 * real values are accepted. A mistyped setting (a missing space, a stray comma)
 * is mapped to the network it names instead of being used as is: anything
 * mentioning "Test" is testnet, everything else is mainnet.
 */
function canonicalPassphrase(configured: string | undefined): string {
  const value = (configured ?? '').trim();
  if (value === MAINNET_PASSPHRASE || value === TESTNET_PASSPHRASE) return value;
  if (value) {
    console.warn(`VITE_NETWORK_PASSPHRASE "${value}" is not a Stellar network passphrase; using the closest match`);
  }
  return /test/i.test(value) ? TESTNET_PASSPHRASE : MAINNET_PASSPHRASE;
}

const networkPassphrase: string = canonicalPassphrase(import.meta.env.VITE_NETWORK_PASSPHRASE);
const onMainnet = networkPassphrase === MAINNET_PASSPHRASE;

/**
 * Ordered endpoint list: the comma-separated `*_URLS` variable (or the single
 * `*_URL` variable) first, then, on mainnet, the public fallbacks. Fallbacks
 * are always appended, so configuring one endpoint never removes failover.
 * Only public endpoints belong here: everything in the frontend ships to every
 * visitor, so a keyed provider URL must never be set in these variables.
 */
function endpoints(list: string | undefined, single: string | undefined, fallbacks: string[]): string[] {
  const configured = list ? list.split(',') : [single ?? ''];
  const urls = [...configured, ...(onMainnet ? fallbacks : [])];
  return [...new Set(urls.map((u) => u.trim()).filter(Boolean))];
}

const sorobanRpcUrls = endpoints(
  import.meta.env.VITE_SOROBAN_RPC_URLS,
  import.meta.env.VITE_SOROBAN_RPC_URL,
  [
    'https://soroban-rpc.mainnet.stellar.gateway.fm',
    'https://mainnet.sorobanrpc.com',
    'https://rpc.lightsail.network',
  ],
);
const horizonUrls = endpoints(
  import.meta.env.VITE_HORIZON_URLS,
  import.meta.env.VITE_HORIZON_URL,
  ['https://horizon.stellar.org', 'https://horizon.stellar.lobstr.co'],
);

export const NETWORK = {
  name: import.meta.env.VITE_NETWORK_NAME || 'MAINNET',
  networkPassphrase,
  /** Primary endpoints. Calls go through lib/stellarNetwork.ts, which fails over. */
  horizonUrl: horizonUrls[0] ?? 'https://horizon.stellar.org',
  sorobanRpcUrl: sorobanRpcUrls[0] ?? 'https://soroban-rpc.mainnet.stellar.gateway.fm',
  horizonUrls,
  sorobanRpcUrls,
  friendbotUrl: '',
} as const;

export const CONTRACTS = {
  // Deployed to mainnet ✅
  sxlmToken: import.meta.env.VITE_SXLM_TOKEN_CONTRACT_ID || 'CCGFHMW3NZD5Z7ATHYHZSEG6ABCJADUHP5HIAWFPR37CP4VGNEDQO7FJ',
  staking: import.meta.env.VITE_STAKING_CONTRACT_ID || 'CDYXKWVDGEVA6OSIGN7GRAPPRN6AKID35OJL5ZZQIBCMECZ35KGL45PS',
  lending: import.meta.env.VITE_LENDING_CONTRACT_ID || 'CAOWXZ6BWA2ZYY7GHD75OFKADKUJS4WCKPDYGGXULQWFJRB55TXAQNJG',
  lpPool: import.meta.env.VITE_LP_POOL_CONTRACT_ID || 'CAW2DRMOI3CCJWKVMEUWYJUEQHXB4S4DR72HNL2DWQCMQQUH3LFFVLHV',
  governance: import.meta.env.VITE_GOVERNANCE_CONTRACT_ID || 'CB7LV3FBQ7US26GVC7SM7RMX22IEEHAEUL7V3TDDWM32DHA5TDFDDEP4',
} as const;

export const API_BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:3001';

export const PROTOCOL_CONFIG = {
  minStakeAmount: 1,
  maxStakeAmount: 1_000_000,
  instantWithdrawFeePercent: 0.5,
  decimals: 7,
  xlmDecimals: 7,
  tokenSymbol: 'sXLM',
  nativeSymbol: 'XLM',
} as const;
