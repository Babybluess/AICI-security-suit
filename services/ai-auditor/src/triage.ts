import Anthropic from "@anthropic-ai/sdk";
import { betaZodOutputFormat } from "@anthropic-ai/sdk/helpers/beta/zod";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { SYSTEM_PROMPT, findingPrompt } from "./prompts.js";
import {
  TriageVerdict,
  type BallastFinding,
  type TriagedFinding,
} from "./schema.js";

export type TriageOptions = {
  /** Repository root that finding paths are relative to. */
  repoRoot: string;
  /** Model id; see README for the cost trade-off. */
  model: string;
  /** Lines of context on each side of the flagged line. */
  contextLines: number;
};

const BLOCKING = new Set(["high", "critical"]);

/** Read the flagged file and return numbered lines around `line`. */
export async function snippetFor(
  repoRoot: string,
  file: string,
  line: number,
  context: number,
): Promise<string> {
  const abs = path.isAbsolute(file) ? file : path.join(repoRoot, file);
  const lines = (await readFile(abs, "utf8")).split("\n");
  const start = Math.max(1, line - context);
  const end = Math.min(lines.length, line + context);
  const out: string[] = [];
  for (let n = start; n <= end; n++) {
    out.push(`${n === line ? ">>" : "  "} ${String(n).padStart(4)} | ${lines[n - 1]}`);
  }
  return out.join("\n");
}

export async function triageFinding(
  client: Anthropic,
  finding: BallastFinding,
  opts: TriageOptions,
): Promise<TriageVerdict> {
  const snippet = await snippetFor(
    opts.repoRoot,
    finding.location.file,
    finding.location.line,
    opts.contextLines,
  );

  const response = await client.beta.messages.parse({
    model: opts.model,
    max_tokens: 16000,
    // On a safety decline, the API retries the same request on a fallback model.
    betas: ["server-side-fallback-2026-07-01"],
    fallbacks: "default",
    output_config: {
      effort: "medium",
      format: betaZodOutputFormat(TriageVerdict),
    },
    // The system prompt is the same for every finding: cache it.
    system: [{ type: "text", text: SYSTEM_PROMPT, cache_control: { type: "ephemeral" } }],
    messages: [
      {
        role: "user",
        content: findingPrompt({
          ruleId: finding.rule_id,
          severity: finding.severity,
          message: finding.message,
          file: finding.location.file,
          line: finding.location.line,
          snippet,
        }),
      },
    ],
  });

  if (response.stop_reason === "refusal") {
    throw new Error("the model declined to review this finding");
  }
  if (!response.parsed_output) {
    throw new Error(`no structured output (stop_reason: ${response.stop_reason})`);
  }
  return response.parsed_output;
}

/** Triage findings one by one. A finding the AI cannot judge stays blocking. */
export async function triageAll(
  client: Anthropic,
  findings: BallastFinding[],
  opts: TriageOptions,
  onProgress?: (done: number, total: number) => void,
): Promise<TriagedFinding[]> {
  const out: TriagedFinding[] = [];
  for (const f of findings) {
    const severe = BLOCKING.has(f.severity);
    try {
      const triage = await triageFinding(client, f, opts);
      out.push({ ...f, triage, blocking: severe && triage.verdict !== "false_positive" });
    } catch (e) {
      const error = e instanceof Error ? e.message : String(e);
      out.push({ ...f, triage: { verdict: "error", error }, blocking: severe });
    }
    onProgress?.(out.length, findings.length);
  }
  return out;
}
