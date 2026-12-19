## What

Intended to solve forgetfulness in edge cases for retrieval post snapcompact.
In our three paired CLI replays, Opus 5.5 recovered 3/3 missing snapshot IDs on this branch and 0/3 on 19.8.2.

After SnapCompact, `grep` and `read` can recover earlier tool arguments and output at `history://current/archive`. The next user request and missing-file errors point there when both tools are active.

## Why

SnapCompact keeps the beginning and end of long outputs. If the original file is gone, the only copy of a value in the middle may be in the session journal. Reading that journal on demand avoids expanding every archive or turning on experimental context management.

The new view starts after the last `/clear` on the caller’s branch and stops before the retained tail. It omits prose, reasoning, notices, pruned output and other branches. Matches describe the past, not the current checkout. This doesn't change what `session://` can read. Related: #6154 concerns finding other saved sessions.

## Testing

An SDK run read a file, removed it, ran SnapCompact, then searched the archive and read the next line by number. It returned the original random ID. A separate six-process replay recovered results through three compactions and restarts without keeping their bodies in memory. After `/clear`, both tools rejected the archive. Recompacting exposed only the new results.

The CLI cases deliberately put each ID in text SnapCompact cut from a long result, a write argument or a revised record. The request didn't name the archive.

`bun test packages/coding-agent/test/internal-urls/history-protocol.test.ts packages/coding-agent/test/agent-session-snapcompact-reader.test.ts` exercises the scope and hints. 228 tests passed across 10 focused files, plus coding-agent type checks, lint and formatting on the changed TypeScript. Full `bun check` not run.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
