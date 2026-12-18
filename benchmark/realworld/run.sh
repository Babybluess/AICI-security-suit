#!/usr/bin/env bash
# Fetch every program pinned in manifest.txt and scan it with Ballast, then
# report findings per rule against the manual triage in triage.tsv.
#
#   benchmark/realworld/run.sh              # all programs
#   benchmark/realworld/run.sh drift phoenix  # only these
#
# Fetched code is only parsed, never built or executed. It goes to .cache/
# and raw results to results/, both git-ignored.
#
# Environment:
#   BALLAST   path to a ballast binary (default: build it with cargo --release)
#
# Requires: git, jq, and cargo unless BALLAST is set.

set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
MANIFEST="$HERE/manifest.txt"
TRIAGE="$HERE/triage.tsv"
CACHE="$HERE/.cache"
RESULTS="$HERE/results"

die() { echo "error: $*" >&2; exit 2; }
log() { echo "==> $*" >&2; }

for tool in git jq; do
  command -v "$tool" >/dev/null || die "$tool is required"
done

if [[ -z "${BALLAST:-}" ]]; then
  log "building ballast (release)"
  cargo build --quiet --release --locked --manifest-path "$ROOT/Cargo.toml" -p ballast-cli
  BALLAST="$ROOT/target/release/ballast"
fi
[[ -x "$BALLAST" ]] || die "BALLAST=$BALLAST is not executable"
BALLAST="$(cd "$(dirname "$BALLAST")" && pwd)/$(basename "$BALLAST")" # scans run from other dirs

# Manifest values end up in paths and git arguments: accept only safe shapes.
validate_row() {
  local name=$1 repo=$2 commit=$3 subdir=$4
  [[ $name =~ ^[a-z0-9][a-z0-9-]*$ ]] || die "bad name '$name'"
  [[ $repo =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] || die "$name: bad repository '$repo'"
  [[ $commit =~ ^[0-9a-f]{40}$ ]] || die "$name: commit must be a full 40-character SHA"
  [[ $subdir =~ ^[A-Za-z0-9_./-]+$ && $subdir != /* && $subdir != *..* ]] ||
    die "$name: bad path '$subdir'"
}

# git restricted to https, no prompts, no hooks, no submodules.
safe_git() {
  GIT_TERMINAL_PROMPT=0 git -c protocol.allow=never -c protocol.https.allow=always \
    -c core.hooksPath=/dev/null -c submodule.recurse=false "$@"
}

# Fetch one commit, checking out only the scanned folder. Skipped when the
# cache already holds that commit.
fetch() {
  local name=$1 repo=$2 commit=$3 subdir=$4
  local dir="$CACHE/$name"
  if [[ -f "$dir/.ballast-commit" && "$(<"$dir/.ballast-commit")" == "$commit" ]]; then
    return
  fi
  log "$name: fetching $repo@${commit:0:12}"
  rm -rf "$dir"
  mkdir -p "$dir"
  safe_git -C "$dir" init --quiet
  safe_git -C "$dir" remote add origin "https://github.com/$repo.git"
  safe_git -C "$dir" sparse-checkout set -- "$subdir"
  safe_git -C "$dir" fetch --quiet --depth 1 --filter=blob:none origin "$commit"
  safe_git -C "$dir" checkout --quiet --detach FETCH_HEAD
  [[ "$(safe_git -C "$dir" rev-parse HEAD)" == "$commit" ]] || die "$name: checked out the wrong commit"
  [[ -d "$dir/$subdir" ]] || die "$name: '$subdir' does not exist at $commit"
  echo "$commit" >"$dir/.ballast-commit"
}

# Scan one program and print its findings as TSV: program, file, line, rule.
# File paths are relative to the repository root, so triage entries match on
# any machine.
scan() {
  local name=$1 subdir=$2
  local out="$RESULTS/$name.json"
  if ! (cd "$CACHE/$name" && "$BALLAST" scan "$subdir" --format json --output "$out") 2>"$RESULTS/$name.err"; then
    log "$name: scan failed (see results/$name.err)"
    printf '%s\t-\t0\tSCAN-ERROR\n' "$name"
    return
  fi
  rm -f "$RESULTS/$name.err"
  jq -r --arg p "$name" '.[] | [$p, (.location.file | ltrimstr("./")), .location.line, .rule_id] | @tsv' "$out"
}

mkdir -p "$CACHE" "$RESULTS"
findings="$RESULTS/findings.tsv"
: >"$findings"
count=0
while read -r name repo commit subdir license framework _; do
  [[ -z ${name:-} || $name == \#* ]] && continue
  validate_row "$name" "$repo" "$commit" "$subdir"
  if (($# > 0)) && [[ " $* " != *" $name "* ]]; then
    continue
  fi
  fetch "$name" "$repo" "$commit" "$subdir"
  scan "$name" "$subdir" >>"$findings"
  count=$((count + 1))
done <"$MANIFEST"
((count > 0)) || die "no program matched: $*"

# Join findings with triage on (program, file, line, rule) and count per rule.
# Verdicts: fp (false positive), tp (real bug, report privately), accepted
# (true but intended, e.g. a documented risk). Anything else is untriaged.
summary="$RESULTS/summary.tsv"
awk -F'\t' -v OFS='\t' '
  FNR == NR {
    if ($0 !~ /^#/ && NF >= 5) verdict[$1 FS $2 FS $3 FS $4] = $5
    next
  }
  {
    v = verdict[$1 FS $2 FS $3 FS $4]
    if (v != "fp" && v != "tp" && v != "accepted") v = "untriaged"
    total[$4]++; by[$4, v]++
  }
  END {
    print "rule", "findings", "fp", "tp", "accepted", "untriaged"
    for (r in total) print r, total[r], by[r, "fp"] + 0, by[r, "tp"] + 0, by[r, "accepted"] + 0, by[r, "untriaged"] + 0
  }
' "$TRIAGE" "$findings" | { read -r header; echo "$header"; sort; } >"$summary"

log "$count programs scanned; findings in results/findings.tsv"
column -t -s $'\t' "$summary"
