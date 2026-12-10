#!/usr/bin/env bash
#
# Read-only check of the mainnet cutover (docs/MAINNET_CUTOVER.md).
#
#   scripts/cutover/check-mainnet.sh before   record state before the cutover
#   scripts/cutover/check-mainnet.sh after    check every cutover step landed,
#                                             and compare with the "before" record
#
# Signs nothing and sends nothing. Reads Horizon and simulates view calls.
# Exits non-zero in "after" mode if any check fails.
set -uo pipefail

MODE=${1:-after}
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
STATE_DIR="$ROOT/scripts/cutover/state"
mkdir -p "$STATE_DIR"

VAULT=CDYXKWVDGEVA6OSIGN7GRAPPRN6AKID35OJL5ZZQIBCMECZ35KGL45PS
TOKEN=CCGFHMW3NZD5Z7ATHYHZSEG6ABCJADUHP5HIAWFPR37CP4VGNEDQO7FJ
LENDING=CAOWXZ6BWA2ZYY7GHD75OFKADKUJS4WCKPDYGGXULQWFJRB55TXAQNJG
LP=CAW2DRMOI3CCJWKVMEUWYJUEQHXB4S4DR72HNL2DWQCMQQUH3LFFVLHV
GOV=CB7LV3FBQ7US26GVC7SM7RMX22IEEHAEUL7V3TDDWM32DHA5TDFDDEP4
ADMIN=GDWXTIIROGCVBSNQMBJFH6HOWQ4YSRVMKSUS53CH6MP56WSWD6J4VZ5N
KEEPER=GBT4TLLF7NZHQNUYVBXIVS3DVN6QSBGDX7MBT4GIDTOLCQHRILTOOQKV
HORIZON=${HORIZON:-https://horizon.stellar.org}

# SHA-256 of the contracts-v0.3.0 release files (docs/DEPLOYMENT_REGISTER.md).
release_hash() {
  case $1 in
    VAULT) echo 2073603930a85f5f6ce797af305a3f85161cbb62596a4bf3cbcf4b109dea9d03 ;;
    TOKEN) echo 5a9a1cd6279d93d793de159cc10a619798f4931d55a3f0a3922d211c282b8cac ;;
    LENDING) echo 86ab873c3640faa0da681de9d2ca7fd5dd41f5ae1f8a8e17c32d58d2fb348ce4 ;;
    LP) echo 11f569b55fa77ebab858479d7d22e071a52af5139195ea8d5cf85f53657e3db2 ;;
    GOV) echo 5398f600edc45f446cfafab93118bc40a6da26e835d85802e4153f5572e677c0 ;;
  esac
}

PASS=0 FAIL=0
ok()  { PASS=$((PASS + 1)); printf '  ok    %s\n' "$*"; }
bad() { FAIL=$((FAIL + 1)); printf '  FAIL  %s\n' "$*"; }
info() { printf '        %s\n' "$*"; }

# view <contract> <fn> [args...]: simulate a read; prints the value, or "-" if
# the function does not exist on the deployed code.
view() {
  local id=$1; shift
  stellar contract invoke --id "$id" --network mainnet --source-account "$KEEPER" --send no -- "$@" 2>/dev/null \
    | tail -1 | tr -d '"' || true
}

wasm_hash() {
  local f
  f=$(mktemp)
  if stellar contract fetch --id "$1" --network mainnet -o "$f" >/dev/null 2>&1; then
    shasum -a 256 "$f" | cut -d' ' -f1
  else
    echo "-"
  fi
  rm -f "$f"
}

snapshot() {
  echo "vault.exchange_rate=$(view $VAULT get_exchange_rate)"
  echo "token.total_supply=$(view $TOKEN total_supply)"
  echo "lending.total_borrowed=$(view $LENDING total_borrowed)"
  echo "lp.reserves=$(view $LP get_reserves | tr -d ' \n')"
}

echo "== Mainnet cutover check ($MODE) $(date -u +%Y-%m-%dT%H:%M:%SZ)"

if [ "$MODE" = before ]; then
  snapshot | tee "$STATE_DIR/before.env"
  echo
  echo "Saved to scripts/cutover/state/before.env. Run 'after' once the cutover is done."
  exit 0
fi

echo
echo "1. Admin account is a 2-of-3 multisig with the old key switched off"
acct=$(curl -s "$HORIZON/accounts/$ADMIN")
master=$(jq -r --arg a "$ADMIN" '.signers[] | select(.key == $a) | .weight' <<<"$acct")
others=$(jq -r --arg a "$ADMIN" '[.signers[] | select(.key != $a and .weight > 0)] | length' <<<"$acct")
high=$(jq -r '.thresholds.high_threshold' <<<"$acct")
med=$(jq -r '.thresholds.med_threshold' <<<"$acct")
keeper_signer=$(jq -r --arg k "$KEEPER" '[.signers[] | select(.key == $k)] | length' <<<"$acct")
[ "${master:-1}" = 0 ] && ok "old admin key weight is 0" || bad "old admin key weight is ${master:-?} (must be 0)"
[ "$others" = 3 ] && ok "three signers" || bad "$others signers (expected 3)"
[ "$high" = 2 ] && [ "$med" = 2 ] && ok "thresholds 2 (medium and high)" || bad "thresholds medium=$med high=$high (expected 2)"
[ "$keeper_signer" = 0 ] && ok "keeper is not a signer" || bad "keeper is a signer on the admin account"

echo
echo "2. Every contract runs the attested v0.3.0 release"
for name in TOKEN VAULT LENDING LP GOV; do
  id=${!name}
  h=$(wasm_hash "$id")
  want=$(release_hash "$name")
  if [ "$h" = "$want" ]; then ok "$name code matches release (${h:0:16}…)"; else bad "$name code ${h:0:16}… is not the release (${want:0:16}…)"; fi
  v=$(view "$id" version)
  [ "$v" = 3 ] && ok "$name version() = 3" || bad "$name version() = ${v:--} (expected 3)"
done

echo
echo "3. Legacy withdrawal queue migrated"
q=$(view $VAULT legacy_queue_len)
[ "$q" = 0 ] && ok "vault legacy_queue_len = 0" || bad "vault legacy_queue_len = ${q:--} (expected 0)"
info "open withdrawals now stored per request: withdrawal_count = $(view $VAULT withdrawal_count)"

echo
echo "4. Parameters handed to governance"
for name in VAULT TOKEN LENDING LP; do
  g=$(view "${!name}" governance)
  [ "$g" = "$GOV" ] && ok "$name governance = governance contract" || bad "$name governance = ${g:--} (expected $GOV)"
done
fee=$(view $LP protocol_fee_bps)
[ "$fee" = 5 ] && ok "LP protocol fee reads 5 bps" || bad "LP protocol_fee_bps = ${fee:--} (expected 5)"

echo
echo "5. State preserved (compare with the 'before' record)"
snapshot > "$STATE_DIR/after.env"
if [ -f "$STATE_DIR/before.env" ]; then
  paste -d'|' "$STATE_DIR/before.env" "$STATE_DIR/after.env" | while IFS='|' read -r b a; do
    info "${b%%=*}: before ${b#*=}  after ${a#*=}"
  done
  info "Interest accrues by the second: borrowed and the rate may rise slightly, never fall."
else
  info "no before.env recorded; current values:"
  sed 's/^/        /' "$STATE_DIR/after.env"
fi

echo
echo "$PASS passed, $FAIL failed."
[ "$FAIL" = 0 ]
