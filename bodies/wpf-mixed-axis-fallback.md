## What

I made a WPF scroll with both `dx` and `dy` go to the real wheel when one axis has nowhere to scroll through UI Automation, instead of failing because the other axis was already at its end.

| Mixed WPF scroll | `main` | this branch |
|---|---|---|
| One axis's container is at its end, the other requested axis has no scroll container under the point, nothing sent | `InputFailed`: already at the end | `BackgroundUnavailable`; by default the scroll reruns with a real wheel in takeover |
| The axis without a container comes first and the other axis steps | resolves | resolves (unchanged) |
| Every requested axis has a container, all at their end | `InputFailed` | `InputFailed` (unchanged) |

## Why

`scroll_at_point` picks a UI Automation scroll container per axis. An axis without one was skipped, and the axis whose container sat at its end marked the route eligible, so `ScrollRun::finish` reported "already at the end; nothing was sent" for the whole call. That error is final, so the takeover fallback never ran, though the real wheel can still reach what UI Automation cannot see, such as a horizontal viewer pinned at its right edge over a custom vertical `MouseWheel` handler. `docs/tools/computer.md` already sends a scroll with no container under the point to that fallback.

The scroll loop now notes a requested axis with no container, and `finish` refuses that case with its own `BackgroundUnavailable` reason. Once a step was sent nothing changes: rerunning the whole scroll as a real wheel would repeat the axis that already moved.

Limits: an axis whose Windows wheel setting is 0 is still skipped as on `main`, so a mixed scroll whose other axis is at its end still throws `InputFailed`; this change covers only the missing-container case. At the end of a plain vertical list with no horizontal container, a mixed scroll now takes over for a real wheel that may move nothing, where `main` answered `InputFailed`. A mixed scroll whose first axis moves a hosted non-WPF child under the point is still searched only through UI Automation on its second axis.

Related: #19870, #21893.

## Testing

- Live, on `windows-latest` at this head ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/48395907793)): a new row at the end of `wpf_mixed_scroll_scrolls_the_list_the_horizontal_axis_brings_under_the_point` leaves one list in the pager, scrolled to its end, so nothing scrolls horizontally, then sends the same mixed request. It gets `BackgroundUnavailable` with nothing sent and the offsets unchanged. With the marking line in `scroll_at_point` deleted, that row fails with `InputFailed` "already at the end" in the same run.
- That run also passed the other live WPF scroll fixture, all `desktop` unit tests, and `a_mixed_wpf_scroll_with_an_axis_without_a_container_falls_back_only_unsent`, which holds `finish`'s two new branches (unsent refuses, sent resolves); the all-at-the-end row stays in `wpf_scroll_deadline_and_offset_readback`.
- Reproduce from a focused terminal on a Windows desktop: `cargo test -p omp-natives --lib -- desktop::win32::tests::wpf_mixed_scroll_scrolls_the_list_the_horizontal_axis_brings_under_the_point --exact --ignored --nocapture`. Linux and Windows clippy and rustfmt passed.

Review first: `ScrollRun::finish` and where `scroll_at_point` sets `unserved`.

## Checklist

- [ ] `bun check` passes
- [ ] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
