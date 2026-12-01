## What

I made `scroll` on a WPF window stop reporting success for a wheel the window dropped: in front, it now scrolls the list under the point and checks that it moved; where WPF has no background route, it hands the scroll to the fallback, which by default tries a real wheel.

> WPF drops posted and sent `WM_MOUSEWHEEL`, so `main`'s background wheel reported `ok` while nothing moved. UI Automation's `ScrollPattern` scrolls it, but brings a window behind others to the front.

| WPF, one notch, Win 10 / Win 11 | v19.0.1 | this branch (`4dd113f40f8`) |
|---|---|---|
| list in front, per mode (n=10) | false `ok` 10/10 / 10/10 | scrolled 10/10 / 10/10 |
| list behind, refuse (n=20) | false `ok` 20/20 / 20/20 | `BackgroundUnavailable` 20/20 / 20/20, nothing sent |
| list behind, default (n=20) | false `ok` 20/20 / 20/20 | takeover scrolled 0/20 / 10/20, rest `InputFailed`; no false `ok` |
| no container, refuse (n=30) | false `ok` 30/30 / 30/30 | `BackgroundUnavailable` 30/30 / 30/30 |

## Why

`delivery.rs` refused posted clicks and text to WPF but not the wheel.

- The background attempt uses `ScrollPattern` in front over a UIA scroll container, one step per wheel-setting increment; each axis re-hit-tests (`scroll_at_point`). Opt-in takeover may send a real wheel first.
- A step counts when the child under the point moves the requested way (at `4dd113f40f8`: 80/80 per OS; 80/80 resize-only changes stayed still, where percent moved on 70). Still after 500 ms: `InputFailed`; no child, wrong way, or UIA-observed cutoff after a send: `AxUnconfirmed`.
- With no eligible WPF step and nothing sent (behind, no container, Chromium/WebView2 child, WPF in a non-WPF window, wheel set to 0 on every axis), `BackgroundUnavailable` lets `computer.takeover` decide; a hosted non-WPF child keeps posting. A missing first axis can be skipped before a second succeeds.
- On this route, past the posted wheel's range (273 notches per axis): `InputFailed`; non-finite anywhere.

Limits: first axis moved, second finds no container: `AxUnconfirmed`, first axis applied, no takeover rerun. A fallback wheel can return `ok` without read-back. A subpixel last step can report no movement at an edge. Moving the window mid-step can falsely confirm movement; a fixed control reports `InputFailed`. A blocked provider can outlast the cutoff; the outer reply wait can report `Timeout`.

## Testing

`wpf_scrolls_go_through_ui_automation_in_front_and_report_what_moved` (ignored) drives each route live. `wpf_mixed_scroll_scrolls_the_list_the_horizontal_axis_brings_under_the_point` (ignored) puts two lists side by side in a horizontal viewer; the vertical step must scroll the one the horizontal step brought under the point.

Cells: v19.0.1 vs `4dd113f40f8`, 2×5 per mode; in-front trials moved neither focus nor pointer. GitHub-hosted windows-latest, `3fa23fb0d87` plus the two-list test and CI diagnostics: desktop units passed (242); two-list test 3/3. Reverting the re-hit failed, with the vertical step going to the first list and the horizontal assertion failing first (why that build skipped horizontal is unknown). The route test passed up to a since-dropped page-swap step.

Not covered live: a first axis that moves, then no container for the second.

`scripts/rust-check` passed on Linux and macOS (measured on v19.3.0, `828ffec8b12`). On ed5c9c16b8d, the combined natives tree's Windows `cargo xwin clippy -p omp-natives --all-targets --no-deps` adds 0 warning locations (13 on each side).

