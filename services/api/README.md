# api (step 6, no code yet)

GitHub App and backend.

Plan:

- TypeScript + Fastify. Receive `pull_request` webhooks, verify signatures, read `.ballast.yml`.
- Queue jobs on NATS JetStream; workers run the analyzer, AI auditor and poc-runner in a sandbox.
- Store results in Postgres and artifacts (SARIF, logs, PoCs) in S3.
- Report back to the PR through the Checks API and review comments with suggested changes.

Done when: installing the app is enough, with no workflow changes; p50 under 5 minutes.
