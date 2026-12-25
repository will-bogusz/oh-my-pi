## What

I made failed `lsp` calls count as failures, because looking up a symbol that isn't there was coming back to the agent as a success.

A failed `lsp` call now comes back as a failed tool call. Run as a shell command it exits 1 with its message on stderr, so `lsp … && next` stops there.

| `lsp` call | `main` | this PR |
|---|---|---|
| `references` on a symbol that isn't there | success, exit 0 | error, exit 1 |
| `references` or `diagnostics` on a file no server handles | success, exit 0 | error, exit 1 |
| `capabilities` or workspace `reload` when no server starts | success, exit 0 | error, exit 1 |
| `code_actions` with `apply: true` that applies nothing | success, exit 0 | error, exit 1 |
| `diagnostics` on a glob where some files have a server | success, exit 0 | same |
| `diagnostics` that finds errors in the code | success, exit 0 | same |

## Why

Most of these were already recorded as `success: false` in the result's details, but nothing passed that on to the agent or the shell. `LspTool.execute` now sets the error flag from that field. The rest recorded a success, so they now record a failure too: `diagnostics` with no server for any target, `capabilities` and `reload` with no working server, and a code action that was asked for but not applied. Listing code actions is unchanged.

Cursor sessions gain from this as well: they turned any `diagnostics` result without the error flag into "0 diagnostics", so a file nothing had checked looked clean.

The wording of each message is the same, but `lsp … > file` and `$(lsp …)` no longer capture a failure's text. Diagnostics cut off by the deadline still count as unverified, not failed. Not covered, and still exit 0: `diagnostics` on `*` when the project's own checker can't run, a glob that matches no files, and a rename the server returns no edits for.

Related: #16674, #22572

## Testing

Ran the calls above on `main`'s `lsp` code and on this branch, using clangd and a server that can't start. The first four rows went from success to error and the last two did not change. For the lookup and `diagnostics` rows I also ran `lsp … && echo REACHED` through `bash`: it stopped on the failures and ran on in the last two rows.

`bun test packages/coding-agent/test/tools/lsp-regressions.test.ts`: the missing-symbol, no-server, all-servers-failed and unmatched code-action cases fail with the fix reverted. One test there, `rename_file journals the import edits…`, also fails on `main` on macOS.

Ran focused checks rather than the full workspace `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
