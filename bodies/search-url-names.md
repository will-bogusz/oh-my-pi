## What

I made searches across several web pages say which page each match came from, because they were showing cache file names instead.

Searching several web pages at once with `grep` or `ast_grep` returned matches under cache file names, so the agent could not tell which page a line came from. In one case the matches themselves were lost.

| Search | `main` | This PR |
|---|---|---|
| `a.ts` and `b.ts` on one site | matches under `## 2c3mb8nuk6l3e.ts` and `## 27c73nujqfxaw.ts` | matches under `# https://…/a.ts` and `# https://…/b.ts` |
| `data.json?q=.a` and `data.json?q=.b`, a match in each | only the second one's match | both, under `# https://…/data.json [1 of 2]` and `[2 of 2]` |

Names leave out credentials, query and fragment, like the existing `Cannot search <url>` error. Different pages that end up with one name are numbered in list order, as in the second row. Two URLs that redirect to one page still give one set of matches, under both names.

A page that fails to load still ends the search, exactly as on `main`.

## Why

Fetched pages are saved to a file so the native search can read them, and that file's name was what the result showed. `grep` already translates such names back for archive members (`bundle.zip:src/a.ts`); fetched pages now go through the same step. Parse issues, the 4 MB note and the terminal card's "in …" line use the URL too.

The file was named after the address the page came from, without the `?q=` jq filter, so a second filter over the same JSON overwrote the first one's result before the search ran.

`ast_grep` also put an edit anchor on the cached copy of a page. `grep` never did, and now neither does.

## Testing

Ran 33 lists through both tools' `execute` against a local server, on `main` and on this branch: several pages with and without matches, pages mixed with local files and archive members, line ranges, `:raw`, redirects, fragments, jq filters, failing pages, and a call cancelled during a fetch. The table is from those runs; failing and cancelled calls end with the same error on both.

`bun test test/tools/search-url-paths.test.ts` in `packages/coding-agent`: the three new cases fail with the source change reverted and pass with it.

Review first: the naming loop in `resolveToolSearchScope` (`path-utils.ts`), then where `grep.ts` and `ast-grep.ts` read `pageNames`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
