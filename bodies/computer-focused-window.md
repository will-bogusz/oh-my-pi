## What

One of my agents was told to stop if an app it was opening came in front of me, and it checked with `computer.focusedWindow()`, which returned null while that app sat in front, so the check could never fire.

On macOS, `windows()` marks the focused window by asking AppKit which app is frontmost (`NSWorkspace.frontmostApplication`). AppKit refreshes that value only from a run loop in the calling process, and omp's process runs none, so it keeps naming the app that was in front earlier in the session. Once you switch apps, `focusedWindow()` returns that app's window, or `null` when it has no listed window. This reads the front process from the window server instead (`skylight::front_pid`, which the macOS focus guard already uses), so the flag follows the app in front.

| Native `listWindows()` (what `focusedWindow()` reads), one sample a second over the same 15 minutes | `main` | this PR |
|---|---|---|
| focused window belongs to the app in front | 532 of 831 | 831 of 831 |
| the same, while an app other than the one in front at the start was in front | 0 of 299 | 298 of 298 |

The same flag picks the display for `computer.display("active")` and decides which calls the `foreground` takeover mode takes over, so both follow the app in front now too. A front app with no listed window still gives `null`.

## Why

The window server's front process is what the focus guard and takeover code already read, for this reason: its comment says it "does not depend on an `AppKit` run loop in this process observing activation changes". The window listing was the one place still on the cached value. Where the front-process SPI cannot be loaded, nothing is marked focused rather than falling back to the cached app, which would bring back the wrong answer this fixes.

## Testing

- Live on macOS, read-only: two processes, one loading an older `main` build's addon (its window listing reads the front app through the same `NSWorkspace` line) and one this branch's, each read `listWindows()` once a second next to `lsappinfo front` while the Mac's owner switched apps as usual (Chrome, Tern, RustDesk, Messages). Neither activates, raises or sends anything. `main` kept marking Chrome, in front when its probe started, through every switch.
- No unit test: the wrong value is AppKit's cache in a live process with no run loop, staged only by switching apps while a reader stays alive; the probe below does that. `key_window`'s tests still cover which of the front app's windows is marked.
- `scripts/rust-check` on macOS and Linux: clippy and rustfmt clean on the changed lines.

<details><summary>Rerun the probe</summary>

From a checkout with a built addon, run this, switch apps a few times, and compare the columns; `main` repeats the app that was in front when it started.

```ts
// bun probe.ts <path to packages/natives/native> <seconds>
const [dir, seconds] = process.argv.slice(2);
const session = (await import(`${dir}/desktop.js`)).createDesktopSession({});
for (let i = 0; i < Number(seconds); i++) {
	const focused = (await session.listWindows()).find(w => w.focused)?.app ?? null;
	const front = Bun.spawnSync(["sh", "-c", "lsappinfo info -only name $(lsappinfo front)"]).stdout.toString().trim();
	console.log(focused, "|", front);
	await Bun.sleep(1000);
}
```

</details>

---

- [ ] `bun check` passes (not run: the diff changes no TypeScript; Rust via `scripts/rust-check`)
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
