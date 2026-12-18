import { z } from "zod";

/** One finding as printed by `ballast scan --format json`. */
export const BallastFinding = z.object({
  rule_id: z.string(),
  severity: z.enum(["low", "medium", "high", "critical"]),
  title: z.string(),
  message: z.string(),
  location: z.object({
    file: z.string(),
    line: z.number(),
    column: z.number(),
  }),
});
export type BallastFinding = z.infer<typeof BallastFinding>;

/** What Claude returns for each finding (structured output). */
export const TriageVerdict = z.object({
  verdict: z
    .enum(["true_positive", "false_positive", "needs_review"])
    .describe("true_positive only if the code as shown is exploitable"),
  confidence: z.enum(["low", "medium", "high"]),
  reasoning: z.string().describe("Why, citing the exact lines that matter"),
  exploit_scenario: z
    .string()
    .describe("Concrete attacker steps if true_positive, otherwise an empty string"),
  suggested_fix: z
    .string()
    .describe("A minimal code change in diff form, or an empty string"),
});
export type TriageVerdict = z.infer<typeof TriageVerdict>;

export type TriagedFinding = BallastFinding & {
  triage: TriageVerdict | { verdict: "error"; error: string };
  /** Should this finding block the merge after triage? */
  blocking: boolean;
};
