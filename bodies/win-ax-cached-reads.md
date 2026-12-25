## What

I want omp's computer use to feel faster, so I made reading a Windows window ask for each element's details in one request instead of one at a time.

On Windows, `ax()` and `find()` read a window 2.1 to 2.8 times faster in six stock apps: Explorer goes from 937 ms to 361 ms, PowerShell ISE from 1,883 ms to 897 ms. On these responsive windows every read returned the same tree as on main.

| App (toolkit) | Elements | UI Automation calls per element, main → PR | `find()` ms on main, median [range] | `find()` ms with this PR |
|---|---|---|---|---|
| Explorer, 150 files | 233 | 28.8 → 4.0 | 937 [846-1151] | 361 [337-388] |
| PowerShell ISE (WPF) | 253 | 29.0 → 4.0 | 1883 [1704-2259] | 897 [848-1008] |
| Settings (UWP) | 193 | 29.0 → 4.0 | 569 [529-706] | 207 [177-255] |
| Notepad (WinUI) | 57 | 28.9 → 4.0 | 210 [179-252] | 81 [73-99] |
| System Information (Win32) | 143 | 29.1 → 4.0 | 784 [743-872] | 279 [259-315] |
| Character Map (Win32) | 27 | 28.9 → 4.0 | 135 [119-145] | 53 [49-58] |

The call column counts instrumented entries into the UI Automation client library during `find()`, without reads of data already fetched. The library makes some of them itself, so it is not a count of trips to the app.

## Why

UI Automation, the Windows accessibility API, takes each property or pattern as a separate request unless the caller batches them. omp asked for 14 facts one by one and listed every element's children twice, to count them and to walk them.

`Win32Ax::read_node` now asks for all 14 in one cache request and lists the children once. Nothing is kept between reads.

Children are still asked for one at a time, so no single request grows with an app's list. Fetching each child's properties while listing measured no faster.

**Changed when an app stops answering partway through an element:** main kept the fields it already had. Now that element's read fails:

- Below the window, `ax()` and `find()` skip it and count it as unread, as they already did when an element's first property failed.
- If it is the window's own element, the whole `ax()` or `find()` fails.
- A read of one element by ref, such as a click finding its position, fails too.

The missing fields are not asked for again: each request to a hung app waits out its own timeout. In a probe of one WPF control that froze while answering, main's calls for that element took 662 s and this PR's 65 s, one run each; that is one element, not a whole `find()`.

## Testing

- Windows 11 (26200) guest, main `3766207235c` against this change: eight alternating pairs of fresh processes, 16 measured reads per build and app. `ax()` gains the same as `find()`, and no ranges overlap.
- All 288 reads match between the builds: every `find()` node field except the ref, and the full `ax()` text.
- WPF controls that throw from their name, help text, type, bounds, enabled, focus, value or pattern getters, or report themselves gone, read the same with main's calls and the batched ones.
- One 20,000-line text box, whose text the batch fetches twice: 44 → 27 ms (Win32), 103 → 77 ms (WPF).
- `find_looks_a_control_up_once_and_reads_it_whole` counts the lookup messages a native button receives during `find()`. With main's reads it fails, 4 messages for 2 objects. It does not cover the property batching, which the call counts above show.
- `cargo test -p omp-natives --lib desktop::` on the guest: 389 passed. One cursor-art test failed with main's reads too, for source files the guest lacks. Windows `clippy` and `rustfmt` pass.

<details><summary>Time a window yourself, without a model</summary>

`bun read.mjs <addon>.node "<part of a window title>"`, once per build:

```js
import { createRequire } from "node:module";
import { resolve } from "node:path";
const [addon, title] = process.argv.slice(2);
const { DesktopSession } = createRequire(import.meta.url)(resolve(addon));
const session = new DesktopSession({});
const window = (await session.listWindows()).find(w => w.title.includes(title));
for (let i = 0; i < 5; i++) {
	const start = performance.now();
	const { visited } = await session.axFind(window.id, { limit: 5000 });
	console.log(visited, "elements", Math.round(performance.now() - start), "ms");
}
process.exit(0);
```

</details>

Not run: `bun check` (no TypeScript change), Windows 10, Windows on Arm.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
