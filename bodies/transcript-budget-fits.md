## What

I want agents to be able to look back through another agent's history, so I stopped one oversized message from hiding all the others.

Reading an agent's history with a size budget no longer comes back empty because one message is too big. That message is dropped and the ones that fit are shown.

`history://<id>?detail=full&budget=2000`, six messages, the first one 6,000 characters:

| | main | this PR |
|---|---|---|
| Messages shown | 0 of 6 | 5 of 6 |
| Caption | `6 records dropped from the middle to fit 2000 chars` | `1 record dropped to fit 2000 chars` |

## Why

To fit a budget, the view drops messages from the middle outwards and keeps prompts longest. If the first prompt is larger than the whole budget, nothing fits until that prompt goes, and it goes last, after everything else. A long pasted first prompt is a common way to start a session. The default detail level shortens every message, so this comes from asking for whole ones with `detail=full` or `detail=user:full`. `session://` and `archive` transcripts use the same view.

Messages that could not be shown even alone, counting the "dropped" markers beside them, are now left out first (`dropToFit` in `transcript-view.ts`). Everything else still drops from the middle outwards, agent work before prompts. The caption no longer says "from the middle", since that is not always where the gap is; the 16 characters that frees can occasionally let one more message fit.

## Testing

Read the same six-message history through the `read` tool with the first prompt at seven sizes from 500 to 6,000 characters. Up to 1,750 main and this branch keep the same messages; from 1,800 main shows none and this branch shows five.

The new test in `history-protocol.test.ts` fails without the fix:

```sh
bun test packages/coding-agent/test/internal-urls/history-protocol.test.ts
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
