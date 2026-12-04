## What

I made `browser.open` refuse a tab name a sibling subagent is already using, because two of my subagents gave their tabs the same name and one closed the other's signed-in tab halfway through a two-factor sign-in.

Tab names are one namespace across the agents on a thread of an omp process. On `main`, a subagent opening a name its sibling holds either takes over the sibling's page or, on another browser, is told to close the sibling's tab. Now the open is refused and says whose tab it is:

| `browser.open` of a name another agent's live tab holds | `main` | this PR |
|---|---|---|
| a sibling (any agent outside the opener's line), same browser | reuses the tab and navigates the sibling's page | `Tab "ssa" is open in another agent (ReportEdits); open your own tab under another name.` |
| a sibling, another browser | `… bound to a different browser (…). Close it first, …` | the same refusal |
| the opener's parent or subagent, any browser or options | reuses it, recycles it, or `Close it first` | unchanged |
| an agent whose relation to the opener isn't known (restored, revived, or launched without its spawner's key) | as above | unchanged |

A tab now records its opener's live session key (`instanceKey`). `claimTabName` in `tab-supervisor.ts` follows each agent's live spawners (a `parentId` whose current session key is the recorded `parentSessionKey`) as far as they go, and refuses when neither line holds the other and the two meet at a common ancestor or each reach a top-level agent. It runs before a WebKit install, on each read of the name in `openOnKind`, before a recycle or a backend fallback releases the name, and inside `acquireTab`'s per-name queue, so two opens racing for a free name can't both get through.

## Why

Before this change the second subagent got `Close it first`, closed the first one's tab, and the site locked the account; the task lost 12.7 minutes. That month, one other batch had three subagents open the same name within 71 seconds.

Decisions:
- Only agents the live spawners show on separate branches are refused. A link they can't confirm (a parked or revived parent, a restored subagent, a `/tan` child) leaves the open as on `main`; a registry id alone proves nothing, since ids are reused.
- Only `open` changes: `close({ name })` and `browser.tab(name)` act on whatever tab holds the name. Callers or tabs without an owner id (SDK) share names as before, and a subagent on a worker thread (`task.workerThreads`) keeps its own tabs, as on `main`.

Related: #21676 keeps the parent and subagent rules (whether a subagent may close and reopen its parent's tab, or a parent take its live subagent's), a separate decision that changes calls which work today.

## Testing

- Eval `browser` tool, Main and two sibling subagents on omp's headless Chromium, 3 runs each. A sibling opening the held name: on `main` it reused the tab 3 of 3 and the first agent's tab then showed the sibling's page; here it was refused 3 of 3 and the tab kept its page. A subagent reusing its parent's tab, its `user_agent` open recycling that tab, and the parent reusing its subagent's tab gave the same result line and page title on both, 3 of 3.
- `bun test packages/coding-agent/test/tools/browser-lifecycle-leak.test.ts`: a sibling's open queued in `acquireTab` behind the open that takes the name, and the other-browser rows through `browser.open` (siblings, including two under a restored agent, are refused; the holder's subagent, its parent and its restored subagent get `main`'s answer). The three sibling cases fail on `main`.
- `check:types` and the browser test files pass on macOS.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
