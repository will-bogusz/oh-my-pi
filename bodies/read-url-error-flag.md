## What

I made a web `read` that fails show up as a failed call, because a 404 was being recorded as a page that loaded fine.

A `read` of a URL that returns an error status, cannot be reached or is blocked by a bot check is now recorded as a failed tool call. The text the model gets is the same, status and notes included.

| `read` of a page that answers 404 | main | this PR |
|---|---|---|
| Tool result | success | error |
| Card in the transcript | plain, like a loaded page | error |
| Text for the model | `Failed to fetch URL (HTTP 404)` | same |

## Why

Reading a missing file is an error, and `grep` and `ast_grep` already refuse a URL that failed to load. A failed page came back as a success, so session history, traces and compaction, which all go by the error flag, counted it as a page that loaded.

The flag comes from `isFailedReadUrlMethod`, the check `grep` uses. An empty but successful response (204) is still a success. In a list such as `a;b`, one failed URL does not fail the whole call, as with files today.

The "you have received this identical output 3 times" hint skipped error results. No `read` result set the flag before, so I removed that condition; otherwise a model retrying a dead URL would have lost the hint.

## Testing

I read a loaded page, a 404, the 404 with `:raw` and with a line range, and a list of both, through the real `read` tool on main and on this branch. Only the three failed reads changed, and only in the flag and the card.

The 503 and login-wall tests now assert the error flag and fail without the fix; the 204 test asserts there is none. A new test checks that the third identical failure still carries the hint:

```sh
bun test packages/coding-agent/test/tools/fetch-http-status.test.ts
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
