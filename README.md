# Ballast: AI security CI for Solana programs

Ballast (working name) checks Solana programs for security issues inside every pull request, in three layers: static rules, fuzzing and an AI auditor. A critical finding only blocks a merge when a proof-of-concept test shows it can be exploited.

The repo is at **steps 1–2 of the 8 steps** in [ROADMAP.md](ROADMAP.md): the benchmark, the analyzer CLI and the first 8 rules work; steps 3 and 4 have a first version; later steps are scaffolding only.

## Try it

Requires stable Rust (and Node 24 + pnpm for the AI part).

```bash
cargo run -p ballast-cli -- scan benchmark/corpus/vulnerable
```

```bash
cargo run -p ballast-cli -- bench -v
```

```bash
cargo run -p ballast-cli -- rules
```

End-to-end demo (rules, live edits, CI gate, SARIF, benchmark, unit tests), exits non-zero if any check fails:

```bash
scripts/demo.sh
```

To record it as a video with [VHS](https://github.com/charmbracelet/vhs), run `vhs scripts/demo.tape`; the MP4 is written to `demo-video/`.

`scan` options:

| Option | Meaning |
|---|---|
| `--format text\|json\|sarif` | Report format (default `text`) |
| `--output <file>` | Write to a file instead of stdout |
| `--fail-on <severity>` | Exit with code 1 if any finding is at or above this severity |
| `--root <dir>` | Base directory for paths in SARIF output |

Exit codes: `0` no finding at or above the threshold, `1` findings at or above the threshold, `2` the run failed.

### AI triage (step 4, first version)

```bash
pnpm install
```

```bash
cargo run -q -p ballast-cli -- scan benchmark/corpus/vulnerable --format json > findings.json
```

```bash
cd services/ai-auditor && pnpm triage --findings ../../findings.json --repo ../.. --out ../../triaged.json
```

Needs Claude API credentials: `ant auth login`, or set `ANTHROPIC_API_KEY` (see [.env.example](.env.example)). Every run is billed.

## Repository layout

```text
crates/
  ballast-core     IR (accounts, constraints, facts) and the Finding and Rule types
  ballast-parser   syn -> IR: Accounts structs, #[account(...)], facts from function bodies
  ballast-rules    8 rules, one file each in src/rules/
  ballast-sarif    SARIF 2.1.0 output for GitHub code scanning
  ballast-cli      the `ballast` binary: scan, rules, bench
benchmark/corpus   labelled cases: vulnerable/, clean/, known-gaps/
action/            GitHub Action (step 3)
services/
  ai-auditor       AI triage with the Claude API (step 4)
  poc-runner       runs PoCs on LiteSVM (step 5, no code yet)
  api              GitHub App + backend (step 6, no code yet)
  dashboard        web UI (step 6, no code yet)
docs/              architecture, rule list, phase-by-phase build guides (docs/README.md)
examples/          sample workflow for users, sample .ballast.yml
```

## Adding a rule

1. Create `crates/ballast-rules/src/rules/<rule_name>.rs` and implement `ballast_core::Rule`.
2. Register it in `all_rules()` in `crates/ballast-rules/src/lib.rs`.
3. Add a labelled case to `benchmark/corpus/vulnerable/` and a clean case to `benchmark/corpus/clean/`.
4. Describe it in [docs/rules.md](docs/rules.md) and run `cargo run -p ballast-cli -- bench -v`.

## Before pushing

```bash
cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test --all
```

CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) runs the commands above, the benchmark with precision ≥ 0.85 and recall ≥ 0.80, and a TypeScript typecheck.

## Current limitations

- The analysis works on the syntax tree only, with no type resolution and no data flow. The role of a raw account (authority, program, sysvar) is guessed from its field name.
- Manual checks inside handlers are not seen yet, so an account that is checked by hand in the function body can still be flagged.
- Mostly targets Anchor; native and Pinocchio programs are not supported yet.
- The current benchmark was written by the team and does not yet represent real-world code.
