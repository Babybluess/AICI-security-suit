# poc-runner (step 5, no code yet)

Runs AI-written PoC tests on LiteSVM to confirm that a finding is exploitable.

Plan:

- A Rust crate using `litesvm` (and `mollusk-svm` for instruction-level tests).
- Input: the built program (`.so`), the PoC test, the original finding. Output: pass/fail, logs, and the amount drained in the scenario.
- Runs in Firecracker or gVisor with no network and limits on CPU, memory and time.
- The AI gets up to 3 attempts to fix a test that fails to compile.
- Successful PoCs are proposed to the user's repo as regression tests.

Done when: at least 70% of critical findings on the benchmark have a working PoC.
