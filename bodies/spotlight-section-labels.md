## What

I use Spotlight to shorten tool output, and some lines were ending up under the wrong label, so I made it keep the label with the line.

Of 94 shortened `bash` results from real sessions, 55 had lines under the wrong label before and 5 do after (659 lines -> 34).

Three files printed in one call, the wanted line in the second:

```
main                              this branch
== config/cache.yaml              == config/cache.yaml
… [4-181]                         … [4-111]
                                  == config/queue.yaml
                                  … [113-181]
shard_host_x_x_x: 268             shard_host_x_x_x: 268
retryLimit: 3                     retryLimit: 3
```

## Why

Agents put `echo "== $f"` between commands, and `head`/`tail` print `==> f <==`. The line picker kept a line without its label. As #23432 did for Git file headers, choosing a line now also reserves its label inside the existing budget, even when an earlier call already showed it.

Labels are recognised from the output alone; the command text is never read. A label opens with a run of `=`, `-` or `#`, and the first run that opens at least two lines is the output's label style. Runs of `#` and a bare `--` count only when nothing else qualifies, because printed Markdown, SQL and Lua use them too. `#` also needs text directly under most of its lines; a `# Title` ends its sections.

A label also ends the `git log` commit above it, so that commit's header no longer lands under an earlier label.

Not covered:

- test logs cut to failures, which can still drop labels: `go test -v` prints `=== RUN` lines that look the same
- labels that each open with a different run (`=====a`, `====b`), a second level of labels, and a style used once
- `##` labels over files with their own repeated runs, such as PEM blocks. Slightly worse than `main`: 74 of 100 generated outputs mislabelled, against 67

The risk is taking a document's heading for a label. In 1,356 other shortened results, 28 gained 33 label-like lines. 10 of those were document headings, at least two above another file's text. Output there grew by 0.04%.

Review `labelsOf`, `passage`, `sourcePassages` and `keepCommitHeaders` in `window.ts` first.

## Testing

- The same 94 results with synthetic line scores: 78 wrong before, 7 after (1,205 lines -> 71). What gives them without scores.
- 1,957 recorded `bash` results in session order, so already-seen lines collapse too: 54 wrong before, 5 after.
- 853 generated outputs mixing plain text, git logs, tables and diffs: 833 wrong before, 0 after.
- Labelled source files printed together, 450 score sets: 449 wrong before, 0 after.
- No result goes over its budget that did not on main, including 150 sections with 190-character labels.

`bun test packages/coding-agent/test/spotlight packages/coding-agent/test/spotlight-compaction.test.ts` (154 pass). The four label tests fail with the fix reverted.

Ran focused checks rather than the full workspace `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
