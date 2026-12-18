# Benchmark

Every `.rs` file under `corpus/` is a case. An expected finding is labelled on the line where it should be reported:

```rust
pub admin: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
```

A line can list several IDs separated by commas. A file with no labels is a clean case: every finding in it counts as a false positive.

```bash
cargo run -p ballast-cli -- bench -v
```

`-v` prints every false positive and false negative. `--min-precision` and `--min-recall` gate CI.

## Folders

- `vulnerable/`: programs with known bugs.
- `clean/`: programs of the same shape with the bugs fixed, used to measure false positives.
- `known-gaps/`: bugs the analyzer cannot catch yet. Kept so that recall stays honest.

## Adding cases from outside sources

Before copying code from another repository (sealevel-attacks, the Neodyme workshops, audit reports), check its license and credit the source at the top of the file. Prefer a reduced rewrite that keeps the bug pattern.
