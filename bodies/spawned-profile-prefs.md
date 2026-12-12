## What

I wanted a Chrome that omp starts from a path to get the same profile preferences as the Chrome omp manages, so it meets a page's `print()` or a sign-in the way managed Chrome does.

`browser.open({ app: "/path/to/Google Chrome" })` with no `--user-data-dir` starts that Chrome on omp's own profile for it. Managed and shared launches write two preferences into omp's profiles before Chrome starts: printing off (so `window.print()` returns at once instead of opening a preview that holds the page's script) and password-leak detection off (whose "Change your password" dialog swallows input after a sign-in form). This route never wrote them. It now does, through the same `seedOwnedProfilePreferences` the other launches call, right before the spawn.

Nothing else is written: a caller's `--user-data-dir`, a running or parked app omp reuses, and a CDP URL keep their profiles as they are. Like the other launches, it writes the `Default` profile, so a caller's `--profile-directory` is not covered.

## Why

Only one launch route skipped it; the docs already promised printing was off for managed Chromium and said a path-started browser still shows the preview, which was true only by omission.

## Testing

Headless Chrome for Testing 157 on this Mac, started through `acquireBrowser({ kind: "spawned", path, args: ["--headless=new"] })` with omp's profiles folder pointed at a temporary directory, Preferences read once the browser answered, n=1 each:

| | Preferences at open | leak detection | printing |
|---|---|---|---|
| `main` | absent | not set by omp | not set by omp |
| this PR | written | `false` | `false` |

```sh
bun test packages/coding-agent/test/tools/browser-attach.test.ts
```

The new test starts a copy of the Bun binary named `chromium` from a path; as it starts, it posts the Preferences it finds. On omp's own (temporary) profile both values are set, and fail with the `registry.ts` lines reverted; on a caller's `--user-data-dir` its own preferences are unchanged, and fail with the ownership check removed. As in managed launches, the preferences are written before the spawn, so a path that fails to start still leaves them in omp's profile. This measures the Preferences file omp writes, not the setting Chrome applies at runtime. Not run: a `print()` or sign-in in any browser, and Windows and Linux path launches (same code path).

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
