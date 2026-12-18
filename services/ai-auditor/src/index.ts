#!/usr/bin/env node
// ballast-ai triage --findings findings.json [--repo .] [--out triaged.json]
//
// Reads findings from `ballast scan --format json`, asks Claude to judge each
// one, and writes them back with a verdict. Exits 1 if any high/critical
// finding is still blocking after triage.

import Anthropic from "@anthropic-ai/sdk";
import { readFile, writeFile } from "node:fs/promises";
import { parseArgs } from "node:util";
import { z } from "zod";
import { BallastFinding } from "./schema.js";
import { triageAll } from "./triage.js";

const USAGE = "usage: ballast-ai triage --findings <file.json> [--repo <dir>] [--out <file.json>] [--model <id>]";

async function main(): Promise<number> {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: {
      findings: { type: "string" },
      repo: { type: "string", default: "." },
      out: { type: "string" },
      model: { type: "string", default: process.env.BALLAST_AI_MODEL ?? "claude-opus-5-5" },
      context: { type: "string", default: "25" },
    },
  });
  if (positionals[0] !== "triage" || !values.findings) {
    console.error(USAGE);
    return 2;
  }

  const findings = z
    .array(BallastFinding)
    .parse(JSON.parse(await readFile(values.findings, "utf8")));
  if (findings.length === 0) {
    console.log("no findings to triage");
    return 0;
  }

  const client = new Anthropic();
  const triaged = await triageAll(
    client,
    findings,
    { repoRoot: values.repo!, model: values.model!, contextLines: Number(values.context) },
    (done, total) => process.stderr.write(`\rtriaged ${done}/${total}`),
  );
  process.stderr.write("\n");

  const json = JSON.stringify(triaged, null, 2) + "\n";
  if (values.out) await writeFile(values.out, json);
  else process.stdout.write(json);

  const count = (v: string) => triaged.filter((t) => t.triage.verdict === v).length;
  const blocking = triaged.filter((t) => t.blocking).length;
  console.error(
    `true positive ${count("true_positive")}, false positive ${count("false_positive")}, ` +
      `needs review ${count("needs_review")}, errors ${count("error")}; blocking ${blocking}`,
  );
  return blocking > 0 ? 1 : 0;
}

main().then(
  (code) => process.exit(code),
  (e) => {
    console.error(e instanceof Error ? e.message : e);
    process.exit(2);
  },
);
