# ai-auditor (step 4)

Reads findings from `ballast scan --format json`, cuts the code around each flagged line, and asks Claude whether it is a real bug, a false positive, or needs a human. The output is the same JSON with `triage` and `blocking` added.

```bash
pnpm triage --findings findings.json --repo <repo> --out triaged.json
```

Exit codes: `1` if a high/critical finding is still blocking after triage, `2` on errors.

## How it calls Claude

- Default model `claude-opus-5-5`; change it with `--model` or `BALLAST_AI_MODEL`. The design plans a cheaper model for triage; only switch once the eval set shows quality holds.
- Structured output (Zod), so results always match the schema.
- The system prompt is the same for every finding, so it is cached (prompt caching).
- Server-side fallback is on: if the model declines a request for safety reasons, the API reruns it on a fallback model.
- A high/critical finding the AI could not judge (error, refusal) stays blocking.

## Next

- Eval set: run on the benchmark and measure how many false positives triage removes without dropping true positives.
- Per-instruction audit agent with `read_file`, `grep` and `get_idl` tools.
- Exploit knowledge base (pgvector) added to the context.
