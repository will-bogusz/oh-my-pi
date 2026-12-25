## What

I made `read()` in eval cells return the whole page, because scripts were working on part of it with nothing saying the rest was missing.

`read("https://…")` in an eval cell now returns the whole page. On main it returned the first 300 lines or 50 KiB and the cell had no way to see the cut.

| In a Python or JS cell | main | this PR |
|---|---|---|
| `read(url + ":raw")`, 320 JSON lines | 300 lines | 320 |
| `read(url)`, the same page as reader text | cut at record 294 | all 320 |
| `read(url + ":1-900")`, 89 KB | 518 lines | 900 |
| `read(url + ":raw")`, one 51,204-byte line | 51,200 bytes | 51,204 |

What the agent sees from its own `read` calls is unchanged: 300 lines and the notice saying how to continue.

## Why

A model needs a preview; a script needs the data. The preview limit was applied to both, and scripts are deliberately sent no "Showing lines 1-300" notice because it would corrupt what they parse. So a cell parsed 300 of 320 records, succeeded, and reported the wrong total. Local files and `local://` paths already come back whole in eval.

`readUrlEntryResult` and the line-range path in `read.ts` now skip the limits when the call is marked `programmatic`, the flag eval already sets. These reads also no longer save a copy of the page to a file, since nothing was cut. The 50 MiB download cap stays. Printing a large page from a cell still spills to a file as before.

I left `tool.read()` of local files without `:raw` alone: that asks for the model's view of the file.

## Testing

Real Python and JS eval cells read the four pages above from a local server, on main and on this branch; both languages gave the table's numbers. The new test in `fetch-raw-mode.test.ts` fails without the fix:

```sh
bun test packages/coding-agent/test/tools/fetch-raw-mode.test.ts
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
