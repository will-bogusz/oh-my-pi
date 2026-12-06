## What

I changed the subagent roster to remember how far into the parent session file it has read, because it was re-reading and parsing the whole file after every subagent finished just to find Vibe child ids.

On a 446 MB session, a roster refresh after a subagent finishes now reads about 16.6 KB of the parent instead of all 446.6 MB (0.82–0.89 s → 0.09–0.33 s).

> **Roster context.** omp's list of a session's subagents (behind IRC, `agent://`, `history://` and the Agent Hub) is refreshed by scanning the session's artifacts directory. Vibe workers' transcripts must stay off it, and only the parent file's Vibe spawn entries say which those are.

The scan now keeps, per parent file, the Vibe child ids found and the offset read up to, and reads only past it. The offset is trusted while the file keeps its `dev`/`ino`, is at least that long and ends the read part with the same 64 bytes; session storage otherwise only appends in place and rewrites by rename.

**Decisions**
- Not the live session's in-memory entries: that ties the scan to `SessionManager` and other roots still need the disk.
- Not keeping the roster latch when a subagent finishes: that rescan parks the finished transcript so `agent://` and IRC still reach it.

**Non-goals.** A process's first scan still reads the parent once; the Agent Hub's first open still reads every child transcript; `changes.jsonl` is still visited (a header read, not a parent pass).

**Maintenance.** A new writer that edits a session file in place other than by appending would have to drop that file's `vibeChildIndexes` entry.

## Why

The refresh runs on every subagent launch, IRC to a parked agent, `agent://` and `history://` read, and Agent Hub open. A one-shot subagent unregisters when it finishes, so the next refresh finds the roster's latch stale and rescans, which streamed and parsed the whole parent file. On a Windows 10 machine with a 1.43 GB session, the omp process read 236 GB in 26.4 h in bursts after subagent launches and exits (per-file reads unavailable), with 3.7 s UI stalls.

## Testing

Bytes read from the parent while the roster refreshes, on a copy of a 446 MB session:

| Step | `main` | this PR |
|---|---|---|
| refresh after a subagent finished (×5) | 446.6 MB, 820–893 ms | 16.6 KB, 92–332 ms |
| roster scan with history hydration off, nothing changed (×2) | 446.6 MB, 824–987 ms | 16.4 KB, 94–368 ms |
| first scan of the process | 446.6 MB | 446.6 MB |

<details><summary>Harness</summary>

The session copy has 1,242 child transcripts (Bun 1.4.4, macOS, two runs per build). The harness registers five live subagents, calls `ensurePersistedRoster` (what each subagent launch calls), then unregisters them one by one, appending to the parent before each refresh. It counts bytes read from the parent through `Bun.file` streams and `fs.promises` handles. The 16 KB is mostly the session header read the scan already did.

</details>

- Two cases in `persisted-roster-latch.test.ts`: a refresh after a subagent finished reads less than the parent's old content and keeps an old and an appended Vibe child off the roster; a parent replaced by rename with the same length and ending is read afresh. Reverting the fix fails the first (279,392 bytes read); dropping the `dev`/`ino` check fails the second.
- The registry, Agent Hub, revive and Vibe test files pass. A live `omp -p` run (Haiku 5.5, 300 MB session, three batches of four subagents) read the parent through the index.
- `bun check` is unticked: `check:types` already fails on `main` in `session/session-move-notice.ts`; the changed files pass oxlint, oxfmt and the type check.

Not run: Windows; the reads use `FileHandle.read` and `fstat` `dev`/`ino`, as `peekFile` and the session writer do there.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
