#!/usr/bin/env bash
# End-to-end demo of the ballast CLI, the first 8 rules and the benchmark.
# Run from the repo root: scripts/demo.sh   (set DEMO_PAUSE=0 to skip pauses)
set -uo pipefail
cd "$(dirname "$0")/.."

PAUSE="${DEMO_PAUSE:-1.2}"
bold=$'\e[1m'; cyan=$'\e[36m'; green=$'\e[32m'; red=$'\e[31m'; dim=$'\e[2m'; off=$'\e[0m'

section() { printf '\n%s━━ %s ━━%s\n' "$bold$cyan" "$1" "$off"; sleep "$PAUSE"; }
run() { printf '%s$ %s%s\n' "$bold" "$*" "$off"; "$@"; local rc=$?; printf '%s(exit %s)%s\n' "$dim" "$rc" "$off"; sleep "$PAUSE"; return 0; }
check() { if [ "$1" = "$2" ]; then printf '%s✔ %s%s\n' "$green" "$3" "$off"; else printf '%s✘ %s (expected %s, got %s)%s\n' "$red" "$3" "$2" "$1" "$off"; FAILED=1; fi; }
FAILED=0

section "0. Build the CLI"
run cargo build -q -p ballast-cli
export PATH="$PWD/target/debug:$PATH"
BALLAST=ballast
run ballast --version

section "1. The 8 rules"
run ballast rules
check "$("$BALLAST" rules | wc -l | tr -d ' ')" "8" "8 rules registered"

section "2. Each rule fires on its vulnerable case, on the labelled line"
for f in benchmark/corpus/vulnerable/0[1-8]_*.rs; do
  printf '\n%s%s%s\n' "$bold" "$f" "$off"
  grep -n "ballast-expect" "$f" | sed 's/^/  label  line /'
  "$BALLAST" scan "$f" | grep -E '^\S+:[0-9]+:' | sed 's/^/  found  /'
  sleep 0.4
done
sleep "$PAUSE"

section "3. Clean programs produce no findings"
run ballast scan benchmark/corpus/clean
check "$("$BALLAST" scan benchmark/corpus/clean --format json | grep -c rule_id)" "0" "0 findings in clean cases"

section "4. Live edit: fix the bug -> the finding disappears"
TMP=demo-tmp; rm -rf "$TMP"; mkdir -p "$TMP"
cp benchmark/corpus/vulnerable/01_missing_signer.rs "$TMP/case.rs"
run grep -n "pub admin:" "$TMP/case.rs"
run ballast scan "$TMP/case.rs"
before=$("$BALLAST" scan "$TMP/case.rs" --format json | grep -c '"SOL-AUTH-001"')
sed -i.bak "s/pub admin: AccountInfo<'info>,/pub admin: Signer<'info>,/" "$TMP/case.rs"
run grep -n "pub admin:" "$TMP/case.rs"
run ballast scan "$TMP/case.rs"
after=$("$BALLAST" scan "$TMP/case.rs" --format json | grep -c '"SOL-AUTH-001"')
check "$before->$after" "1->0" "SOL-AUTH-001 goes away when admin becomes Signer"

section "5. Live edit: remove a check -> the finding appears"
cp benchmark/corpus/clean/02_secure_oracle.rs "$TMP/oracle.rs"
run ballast scan "$TMP/oracle.rs"
sed -i.bak '/#\[account(owner = pyth_receiver::ID)\]/d' "$TMP/oracle.rs"
printf '%s(removed the line  #[account(owner = pyth_receiver::ID)])%s\n' "$dim" "$off"
run ballast scan "$TMP/oracle.rs"
check "$("$BALLAST" scan "$TMP/oracle.rs" --format json | grep -c '"SOL-OWN-002"')" "1" "SOL-OWN-002 appears without the owner check"

section "6. CI gate and SARIF output"
"$BALLAST" scan benchmark/corpus/vulnerable --fail-on high > /dev/null; rc=$?
printf '%s$ ballast scan benchmark/corpus/vulnerable --fail-on high%s\n' "$bold" "$off"
check "$rc" "1" "exit code 1 when high/critical findings exist"
"$BALLAST" scan benchmark/corpus/clean --fail-on low > /dev/null; rc=$?
check "$rc" "0" "exit code 0 on clean code"
"$BALLAST" scan benchmark/corpus/vulnerable --format sarif -o "$TMP/ballast.sarif"
n=$(python3 -c "import json;print(len(json.load(open('demo-tmp/ballast.sarif'))['runs'][0]['results']))")
printf '%s$ ballast scan benchmark/corpus/vulnerable --format sarif -o ballast.sarif%s\n' "$bold" "$off"
check "$n" "15" "SARIF 2.1.0 file with 15 results"
rm -rf "$TMP"
sleep "$PAUSE"

section "7. Benchmark (precision/recall, CI thresholds)"
run ballast bench --min-precision 0.85 --min-recall 0.80 -v

section "8. Unit tests"
printf '%s$ cargo test --all%s\n' "$bold" "$off"
cargo test --all 2>&1 | grep -E "^test [a-z_:]+ \.\.\. " ; sleep "$PAUSE"

if [ "$FAILED" = 0 ]; then printf '\n%sAll checks passed.%s\n' "$bold$green" "$off"; else printf '\n%sSome checks failed.%s\n' "$bold$red" "$off"; exit 1; fi
