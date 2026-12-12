## What

Changing tool definitions mid-conversation would cause previous reasoning to be discarded, so we're following [the approach Codex uses for Responses Lite](https://github.com/openai/codex/blob/cc02805fc5bdf6690c3aae14678d5785c55909f8/codex-rs/core/src/context/world_state/top_level_tools.rs#L268-L349): declare tools in the conversation from the first turn and append changes where they take effect.

On GPT-6.3 Astra, Codex reported dropping the first round's reasoning on 2 of 2 follow-ups before this change and 0 of 2 after. OMP still uses full Responses, with parallel calls.

## Why

Say a tool used to accept red or blue and now accepts amber or green. Editing the original list changes what came before the reasoning, so Codex discards it. Leaving the old list at the top and appending a correction kept the reasoning, but both Astra and Sol picked an obsolete color.

**Decision:** change how new sessions declare tools on the three verified Codex routes only. `planCodexRequest` sends `additional_tools` from turn one. Proxies, hosted tools and existing top-level sessions keep their layout.

Old definitions cost context. Removing a tool, changing its kind or exceeding 32 KiB of superseded definitions starts over with the current list. Only 16 revisions stay in memory per session. Restarting or forking without that state can still cost reasoning after a change.

Related: #18520 also appends newly added tools on Codex, but keeps the initial list at the top. #22578 targets the separate OpenAI Responses provider.

## Testing

- Live GPT-6.3 Astra, medium effort. Ask for three parallel `choose_color` calls, one per allowed color. Replace blue/red/yellow with amber/green/violet after round one. SSE replay went from `prefix_mismatch` on rounds 2 and 3 to none, with all nine calls correct. WebSocket chained both follow-ups and sent the change only once.
- GPT-6.2 Astra, GPT-6.2 Sol and GPT-6.3 Astra honored a forced tool, a strict schema replacement alongside an effort change, and a new tool name. No reported reasoning removals.
- `bun test packages/ai/test/openai-codex-responses-lite.test.ts -t 'Codex full Responses tool replay'`. The replacement and removal regressions fail on main. 2,452 tests passed across catalog, provider and caller coverage. All three package type checks passed.
- `bun check` stops on the same 27 browser relay type errors as the base.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
