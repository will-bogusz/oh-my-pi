## What

I made `browser.open` refuse a tab name another agent is already using, because two of my subagents gave their tabs the same name and one ended up closing the other's signed-in tab halfway through a two-factor sign-in.

Tab names are one namespace across the agents of an omp process. On `main`, a subagent opening a name a sibling holds either takes over the sibling's page or, on another browser, is told to close the sibling's tab. Now the open is refused and says whose tab it is:

| Second `browser.open` of a name another agent's live tab holds | `main` | this PR |
|---|---|---|
| a sibling, same browser | reuses the tab and navigates the sibling's page | `Tab "shared" is open in another agent (Holder); open your own tab under another name.` |
| a sibling, another browser | `… bound to a different browser (…). Close it first, …` | the same refusal |
| a subagent of the opener, same browser | reuses the parent's tab | unchanged |
| a subagent of the opener, another browser | `… Close it first, …` | `… Reopen it with the app and headed it was opened with, or open your own tab under another name.` |
| the opener's parent, while the subagent is still live | reuses the subagent's tab | refused |
| the opener has ended | name is free | unchanged |

A tab now records its opener's registry id (for the message) and live session key. `claimTabName` in `tab-supervisor.ts` allows the caller's own tab, an unowned one, or one an ancestor opened, following the spawner keys the agent registry records (`parentSessionKey`), since registry ids get reused. It runs inside `acquireTab`'s per-name queue, so two siblings opening at once can't both get through, and in `actions.ts` before anything launches, before an open closes the tab to reopen it, and before a failed WebKit, Tern or cmux attempt releases the name.

## Why

The refused agent did what the error said and closed the other agent's tab; the site locked the account and the task lost 12.7 minutes. That month, one other batch had three subagents open the same name within 70 seconds.

Decisions:
- A subagent can still open its parent's (or a further ancestor's) tab. Reuse never moves ownership, and `releaseTabsForOwner`'s doc and the "reuse preserves the original owner" test describe exactly that handoff, so I kept it. Whether it should need an explicit step is the one call I'd leave to you.
- A parent opening its live subagent's tab is refused: the subagent may still be using it, and it closes when the subagent ends anyway.
- Only `open` changes: `close({ name })` and `browser.tab(name)` act on whatever tab holds the name. Callers or tabs without an owner id (SDK) share names as before.

Related: #12912 (closed stale) refused every open across agents, the parent handoff included.

## Testing

- Eval `browser` prelude, a parent and two subagents as separate agents on headless Chromium (plus Chromium over CDP for the other-browser rows): `main` gave the left column, this branch the right.
- Live, Haiku, `omp -p`: two subagents spawned together both open `"shared"`, the second 12 s later. On `main` the first one's tab showed the second's page 3 of 3; here the second was refused and the first kept its page 3 of 3. A subagent opening its parent's `"shared"` reused it, 2 of 2 on each.
- `browser-lifecycle-leak.test.ts`: the queued sibling refusal and the other-browser rows (sibling, subagent, an agent whose parent's id was reused) fail on `main`.
- `check:ts` on Linux: no errors in the changed files; its other errors match `origin/main` there.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
