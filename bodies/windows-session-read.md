## What

Loading a big session on Windows went through 64 KB reads and a timer-backed 1 ms sleep for every MiB, so I switched the loader to reads that grow to 1 MiB and a `setImmediate` yield, which takes about 40% off its load time on Windows with no clear change on macOS or Linux.

| Loader time for a 447 MB session (median, warm) | `main` | This PR |
|---|---|---|
| Windows 10 VM (4 vCPU), Bun 1.4.5 | 2,457 ms | 1,378 ms (-44%) |
| Windows 10 VM, Bun 1.4.6 canary | 1,440 ms | 911 ms (-37%) |
| Linux x64, Bun 1.4.5 | 1,109 ms | 1,119 ms |
| macOS arm64, Bun 1.4.5 | 741 ms | 757 ms |

Every run visited the same 97,566 entries.

`visitEntriesFromFileStream` (the resume path for sessions of 8 MiB or more, and the subagent roster and advisor cost scans) now reads with `FileHandle.read` into one reused buffer instead of `Bun.file().stream()`: 64 KB first, doubling to 1 MiB, so a scan that stops after a few records parses little. It stops at the file's size when opened, so records the visitor appends wait for the next load. Its once-per-MiB yield is `setImmediate`, as in `utils/sliced-work.ts`, instead of `Bun.sleep(0)`. Parsing, recovery and the byte and record caps are unchanged.

## Why

On Windows, `Bun.file().stream()` hands out 64 KB chunks (512 KB on macOS and Linux), so a 1.4 GB session costs about 22,000 thread-pool to event-loop hand-offs. `Bun.sleep(0)` there waits for a real timer tick, about 1 ms on Bun 1.4.x and 15.6 ms on 1.3.14, against about 1 µs on macOS and Linux. Both are per-chunk costs that a busy machine stretches further.

Reads stop at 1 MiB on purpose: 16 MiB reads made the Linux load 48% slower.

Bun's current canary already gives Windows 512 KB stream chunks (the canary row), but its `Bun.sleep(0)` still waits for the timer.

This steps off AGENTS.md's prefer-Bun rule for file reads and sleeps on purpose, since `Bun.file().stream()` and `Bun.sleep(0)` are the two costs; `collab/host.ts` already reads files in chunks with `FileHandle.read`.

Related: #20742 moves this reader behind `SessionStorage.readChunks`; this change stands alone on `main`, and the same read loop fits its file-storage `readChunks` if that lands first.

## Testing

- The table comes from the loader function copied into a standalone harness, `main`'s source against a 1 MiB `FileHandle.read` loop with the `setImmediate` yield, interleaved: an idle Windows 10 VM (3 rounds each), Linux and macOS (7 each). The branch also ramps its first four reads up from 64 KB.
- On the branch itself (macOS, Bun 1.4.4), `omp --export` of the 447 MB session writes byte-identical HTML on `main` and here; `loadEntriesFromFileStream` medians are within 15 ms of `main`, and a scan that stops after two records takes 0.2 ms against `main`'s 0.47 ms.
- New test: a record appended by the visitor is not visited, as on `main`; an unbounded read loop fails it. The stream tests whose fixtures span read chunks now span 1 MiB reads (a 3.6 MB multibyte journal ending without a newline, 2 MB malformed records), and the record-cap test counts reads through `onBytesConsumed` instead of spying on `Bun.file().stream()`.

```sh
bun test packages/coding-agent/test/session-loader-stream.test.ts
```

Not run: the branch's own build on Windows; the Windows rows are from the harness above.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
