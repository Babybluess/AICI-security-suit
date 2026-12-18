# Real-world clean corpus

Hand-written clean cases are too easy. This folder measures false positives on audited or widely used programs written by other teams.

| File | What it is |
|---|---|
| `manifest.txt` | The programs: repository, pinned commit, folder, license, framework |
| `run.sh` | Fetches every program and scans it in one command |
| `triage.tsv` | The manual verdict on every finding |
| `.cache/`, `results/` | Fetched code and raw results (git-ignored) |

## Running

```bash
benchmark/realworld/run.sh              # every program
benchmark/realworld/run.sh drift helium # only these
BALLAST=target/release/ballast benchmark/realworld/run.sh   # reuse a built binary
```

Requires `git` and `jq`. The script:

- validates every manifest row (full commit SHA, safe names and paths) before using it;
- fetches only the pinned commit, over HTTPS, with git hooks and submodules disabled, and checks out only the scanned folder;
- only parses the fetched code with Ballast: it never builds or runs it;
- writes `results/<program>.json`, `results/findings.tsv` and `results/summary.tsv`, and prints the per-rule summary (findings, `fp`, `tp`, `accepted`, untriaged).

A program that fails to parse shows up as a `SCAN-ERROR` row instead of stopping the run.

## Triage

Every finding gets one line in `triage.tsv` (tab-separated): `program`, `file`, `line`, `rule`, `verdict`, `reviewer`, `reason`.

- `fp`: the code is safe; the reason says what makes it safe. This is the number to drive down.
- `tp`: a real bug. **Report it privately to the project first** (its `SECURITY.md` or `security.txt`); do not write it anywhere public, including this file, until it is fixed. Record it only after disclosure.
- `accepted`: the finding is true but the risk is intended and documented.

`claude-unconfirmed` in the `reviewer` column marks an AI first pass that a team member still has to confirm.

Line numbers are tied to the pinned commit. Moving a pin means re-triaging that program in the same PR.

## Adding a program

Pick audited, maintained programs under a permissive license (Apache-2.0 or MIT), and pin a full commit (`git ls-remote https://github.com/<owner>/<repo> HEAD`). Check the license again whenever you move a pin: some projects have relicensed (Orca moved away from Apache-2.0 in February 2025).

Programs considered and left out: Squads v4 (AGPL-3.0), Marinade (all rights reserved), Orca Whirlpools (relicensed), OpenBook v2 (partly GPL), Meteora DAMM v2 (noncommercial), Kamino klend (BUSL), Metaplex Core (Metaplex NFT license), Jito MEV programs (no license), `solana-program/system` (no on-chain program in the repo).
