## What

I made oversized WPF background scrolls fall back before they send anything, rather than spend the call stepping through the Windows wheel setting.

Within the raw wheel range, both a single-axis request above the expanded cap and a mixed request with either axis above it return `BackgroundUnavailable` with nothing sent; the default background fallback reruns the whole scroll as a real wheel.

## Why

A Windows wheel setting of 100 lines per notch turns three notches into 300 synchronous UI Automation steps. Each step sends input and waits for observable movement on the sole desktop worker.

The cap derives from `background_wheel`'s signed 16-bit wheel delta (32767 / 120 = 273), applying its maximum notch count to expanded steps rather than adding another setting. Both axes are prepared before dispatch; preparation errors are surfaced only after a container qualifies, preserving takeover fallback for ineligible routes. On an eligible route, raw range violations keep `InputFailed`, while valid requests above the expanded cap get `BackgroundUnavailable`. Rejecting rather than truncating preserves the requested distance for the fallback.

Limits: this does not make UI Automation calls asynchronous or fix mixed-axis routing when an axis has no container. Each axis has its own cap; page scrolling counts one step per notch. The bound and its rationale live next to `wheel_amount`.

Related: #19870.

## Testing

- Both new unit tests passed in an isolated macOS Rust probe using the exact decision functions and rows; removing the cap made both fail. The probe substitutes only UI Automation's enum variants, not scroll behavior, and does not exercise Windows dispatch.
- The rows cover at/over the cap, 100 lines per notch, both directions, page mode, zero/overflow, and a valid first axis with an oversized second axis. The existing live fixture's scroll-to-end request is scaled to stay within the expanded cap.
- Linux and Windows clippy/rustfmt passed. Windows test compilation passed with `cargo xwin test -p omp-natives --target x86_64-pc-windows-msvc --no-run`; this compiles, but does not execute, the Windows-only unit rows.
- Not run: a live Windows scroll; no Windows desktop was used. The unit rows are part of the Windows test target.

Review first: `wheel_axes` returns the complete bounded plan or an error before `scroll_at_point` starts dispatch. No CHANGELOG entry: this fixes unreleased behavior from #19870.

## Checklist

- [ ] `bun check` passes
- [ ] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
