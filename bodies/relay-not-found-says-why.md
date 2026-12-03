## What

I changed the relay's not-found error because it told agents to open Chrome even when Chrome was already open with the extension on, and that sent them down the wrong path instead of to the fix.

When `browser.open` or `browser.targets()` with `app: "relay"` finds no relay, the error now says what omp observed (no published relay endpoint, and whether the relay's native host launcher exists) and gives the repair for each case, instead of `No local omp browser relay found. Open Chrome with the omp extension, or configure browser.relayUrl.`:

| What omp sees | The error now says |
|---|---|
| No relay endpoint, no native host launcher | the launcher path is missing; `omp browser-relay install` sets the relay up and loads the extension into Chrome, restarting Chrome if it is running |
| No relay endpoint, launcher installed | Chrome may be closed, the extension off, or its native host failing to start; with Chrome open, `omp browser-relay install --no-chrome` re-registers the native host without touching Chrome, then reload the extension |

`docs/tools/browser.md` *Common recovery* says the same.

## Why

Every extension whose native host links publishes an endpoint record, so finding none does not mean Chrome is closed. In my sessions from Nov 1 to Dec 3, 17 relay opens failed this way in two sessions while Chrome ran with the extension enabled. The agents took the message at its word, drove Chrome by screen pixels, started a second Chrome and signed in again, while pressing the extension's Reload brought the relay back at once.

The extension retries its native host by itself (a host I killed came back in about 1.5 s), so what keeps Chrome open with no relay is a host Chrome cannot start, such as a launcher pointing at a moved omp or a missing manifest, or an extension that stopped retrying. Re-registering the host and reloading covers both. The hint carries `--no-chrome` because bare `install` quits and restarts Chrome when it does not see the extension loaded.

I check the launcher because it is the one file only `omp browser-relay install` writes, and reading it costs one stat on a path that is already failing. I didn't detect Chrome by listing processes: the relay does not rely on that signal and it differs per OS. Non-goals: waiting for a relay to appear, stale endpoint records, and the Windows-from-WSL message.

Review first: `openRelayHandle` in `tools/browser/registry.ts`; `relayNativeHostLauncher` in `relay/native-host-manifest.ts` reuses the installer's `launcherPath`.

## Testing

Each state was built in a scratch `HOME` with Chrome for Testing 157 loading the extension unpacked (headless), calling the browser tool's `open` and `targets` with `app: "relay"` on `main` and on this branch:

| State | `main` | Branch |
|---|---|---|
| Nothing installed, no Chrome | old message | "no native host at …" |
| Chrome with the extension linked | opens the tab | opens the tab |
| Same Chrome, launcher pointed at a missing omp, host killed | old message | "native host is installed"; `install --no-chrome` brought the relay back in 9-11 s, no reload (3 runs) |
| Same Chrome, its native host manifest deleted, host killed | old message | same; back in 2-10 s (3 runs) |
| Chrome quit, launcher installed | old message | "native host is installed" |

`browser.targets()` already fails with the same error in these states on `main` rather than returning `[]`.

The new case in `test/tools/browser-targets.test.ts` fails on `main`, which still gives the old message, and passes here; `bun test test/tools/browser-targets.test.ts test/tools/browser-relay-installs.test.ts`: 26 pass. `bun check` reports the same 111 type errors as its base commit, none in the touched files.

Not run: Windows and Linux Chrome, and a model A/B: an agent in these states can run bare `omp browser-relay install`, which quits the real Chrome on the machine it runs on.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
