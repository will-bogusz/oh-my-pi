## What

Mined from session history, related to leaking of telemetry in edge cases. In our replay the entire first text block of a failed tool result reached the OpenTelemetry span status even with content capture off. Now the status says `tool_error` unless full capture is on.

## Why

The span's result attribute already follows the capture setting. The status message was a second copy, outside that check. A cancellation before execution can take the same path: its status now says `tool_aborted` instead of copying the cancellation reason. The caller still gets the result, summary still includes its bounded result and thrown exceptions are handled separately.

Related: #21485.

## Testing

Ran the agent loop with a failing tool and an in-memory exporter. With capture off or set to summary, a marker beyond the summary limit disappeared from the exported spans but stayed in the tool event. Full capture kept it. The two restricted cases failed on main, the full-capture control passed on both.

`bun test packages/agent/test/{otel,run-summary}.test.ts`.

Ran focused checks rather than the full workspace `bun check`. Changelog attribution follows PR creation.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
