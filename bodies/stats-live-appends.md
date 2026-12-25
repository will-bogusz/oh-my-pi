## What

I want the stats dashboard to pick up what my running sessions write within a second, since on my Mac it sat up to five minutes behind while the Live chip said "just now".

On macOS, a request from a running session reached `omp stats` up to 5 min later (the next full resync) → within about 1 s.

| One session writing 20 entries, 1.4 s apart | `main` | This PR |
|---|---|---|
| Rows in `stats.db` within 15 s of the last write | 1 / 20 (the file's creation) | 20 / 20 |
| Lag per row | until the 5-min resync | 0.04–1.03 s, mean 0.57 s |

**Cost:** one `stat` per second for each transcript written in the last 24 h. An idle server uses 0.60% of a core with 2,000 such transcripts and 0.10% with 150, against 0.06% on `main` with 2,000. On macOS, writing sessions now cause up to one sync per second, of the changed files only.

## Why

A session opens its transcript once and appends through that descriptor. On macOS, Bun's recursive `fs.watch` reports no event for those writes, and live ingest only re-syncs files the watcher names.

`StatsLive` now also polls. Once a second it compares the mtime of each recent transcript with the one last handed to a sync, and syncs those that moved. Each full sync supplies the list from the mtimes it stored; the watcher adds new files.

- The watcher, its 800 ms debounce and its 5 s cap are unchanged. The poll skips a file the watcher has already queued, so where watch events arrive they almost always still decide. It also waits out a running sync and a failed one's retry, so it never replaces a full resync's retry.
- A failed sync clears the recorded mtimes of its files, so the poll offers them again instead of leaving them to the next full sync.
- Rejected: polling every transcript. Only recent ones can belong to a running session. A session resumed after a day idle is picked up by the next full sync, then polled.

Related: #16729 (headless live ingestion) runs on this loop.

**Review first:** `#poll` in `live.ts` and the three other places that set `#polled`: full-sync success, sync failure and the watcher's flush.

## Testing

- Live server from `main` and from this branch on an isolated config, event stream open, a writer appending through one open descriptor: the table above. The servers also followed real running sessions: in one sample of the 11 most recently written transcripts, this branch lacked only an entry under a second old, while `main` was missing entries from 9.
- `bun test packages/stats/test/live-external-writes.test.ts`: the new case has no watcher (no sessions directory at start), deletes one polled transcript, appends to another and advances one poll. With the `src` change reverted it never sees the append.
- Two targeted syncs failing back to back, the second replacing the first's retry: both files' rows arrived after the 10 s retry delay. A full resync that failed on a lock while a session kept writing still got its retry.
- `bun test` in `packages/stats`: 355 pass. `bun run check:ts` passes; no Rust changed.
- Not run: Linux and Windows. The poll is the same code there.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
