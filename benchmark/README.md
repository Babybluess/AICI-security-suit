# Benchmark

Two parts:

- `corpus/`: small labelled cases, scored by `ballast bench` on every CI run.
- `realworld/`: real, audited programs pinned by commit, used to count false positives on code written by others. See [realworld/README.md](realworld/README.md).

## Labels

Every `.rs` file under `corpus/` is a case. An expected finding is labelled on the line where it should be reported:

```rust
pub admin: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
```

A line can list several IDs separated by commas. A file with no labels is a clean case: every finding in it counts as a false positive. Labels are strict: a malformed one (empty, lower case, trailing text) stops the run with an error instead of becoming a silent false negative.

A label states the truth about the code, not what the analyzer finds today. Never change a label to raise a score; change it only when the label itself was wrong, and say why in the commit message.

## Folders

- `vulnerable/`: one bug pattern per file that an implemented rule is meant to catch, including variants that hide it (renamed fields, `Box<..>`, `Option<..>`, helpers).
- `known-gaps/`: bugs the analyzer cannot catch yet: planned rule classes, native programs, economic attacks. They count in the total so recall stays honest, but not in the CI gate.
- `clean/`: the fixed counterpart of every vulnerable and known-gap case, **with the same file name**, plus a few standalone clean programs. Some fixes keep a pattern a rule cannot tell apart (for example a validated `remaining_accounts` read); they are kept on purpose to measure that weakness.

Each file starts with a short comment that explains the bug (or the fix) and its source.

## Running

```bash
cargo run -p ballast-cli -- bench -v                      # table, plus every mismatch
cargo run -p ballast-cli -- bench --format json -o out.json
cargo run -p ballast-cli -- bench --min-precision 0.85 --min-recall 0.80
```

Exit codes: 0 when the thresholds are met, 1 when one is not, 2 on an error (unreadable corpus, malformed label).

## Metrics

A finding matches a label only on the exact `(file, line, rule)`.

| Metric | Definition |
|---|---|
| TP / FP / FN | Matched findings / findings with no label / labels with no finding |
| precision | TP / (TP + FP) |
| recall (TPR) | TP / (TP + FN) |
| TN | Opportunities where the rule correctly stayed silent. An opportunity is a `(case, implemented rule)` pair where the case has no label for that rule. |
| FPR | Opportunities where the rule fired anyway / all opportunities |
| Youden's index | TPR − FPR, from −1 to 1; 0 is no better than chance ([OWASP Benchmark scoring](https://owasp.org/www-project-benchmark/?tab=scoring)). This is the single number used in the phase 7 comparison. |

Planned rules have no opportunities (they cannot fire), so their FPR is 0 and their Youden's index equals their recall. With nothing to count, precision and recall default to 1 and FPR to 0.

Scores are printed per rule, per folder, in total, and as `GATED`: every folder except `known-gaps/`. CI thresholds apply to `GATED`.

## JSON output

`--format json` writes one object with `schema_version` (bump it on any breaking change), `total`, `gated`, `per_rule`, `per_folder`, `gate` (`passed`, `failures`) and every `mismatches` entry. Paths are relative to the corpus and every collection is sorted, so two runs on the same commit produce identical files.

CI writes the result to `benchmark/results/<date>-<commit>.json` (git-ignored) and uploads it as an artifact on every run, including failed ones.

## Adding cases

1. Write the bug in its smallest real form: 15–60 lines, one bug pattern per file, the real root cause kept.
2. Add the fixed counterpart under `clean/` with the same file name.
3. Run `bench -v` and check that the only mismatches are the ones you expect.
4. Put the before/after scores in the PR description.

Third-party code enters only with a compatible license and a credit at the top of the file. [sealevel-attacks](https://github.com/coral-xyz/sealevel-attacks) and the [Neodyme workshop](https://github.com/neodyme-labs/neodyme-breakpoint-workshop) publish no license, so the cases based on them are rewritten from scratch: only the bug pattern is reused, and the source is credited.
