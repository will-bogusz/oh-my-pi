## What

The fix lets OpenAI compaction trim an oversized tool result even when tool or effort updates follow it, keeping requests within the token budget without dropping those updates. In our local Codex replay with both updates, the estimated request went from 20,322 tokens to 701 against a 4,096-token budget.

## Why

When a request is too large, OMP works backward from the end to shorten the last batch of tool results. In 19.6.1, a reasoning effort change after those results could stop the scan before it reached them. A newly enabled tool can now be declared in that same spot (#22931), with the same effect.

The scan now skips over `additional_tools` and `configuration_update` without changing them. A later user message still stops it. This is the compaction fix from #22725, without the competing tool declaration changes.

## Testing

- Built a GPT-6.3 Astra V2 request locally with a large result. With just a new tool, the estimate went from 20,316 to 656 tokens. With a later user message, the result stayed intact on both versions. No live request needed: the failure was in the local fit check.
- `bun test packages/agent/test/remote-compaction.test.ts -t 'keeps tool and effort updates'` fails on main and passes here. 205 tests passed across six compaction, caller and Codex test files.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
