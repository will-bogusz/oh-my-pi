## What

I made a WPF scroll with both `dx` and `dy` go to the real wheel when one axis has nowhere to scroll through UI Automation, instead of failing because the other axis was already at its end.

| Mixed WPF scroll | `main` | this branch |
|---|---|---|
| One axis's container is at its end, the other requested axis has no scroll container under the point (or a wheel setting of 0), nothing sent | `InputFailed`: already at the end | `BackgroundUnavailable`; by default the scroll reruns with a real wheel in takeover |
| The axis without a container comes first and the other axis steps | resolves | resolves (unchanged) |
| Every requested axis has a container, all at their end | `InputFailed` | `InputFailed` (unchanged) |

## Why

`scroll_at_point` picks a UI Automation scroll container per axis. An axis without one was skipped, and the axis whose container sat at its end marked the route eligible, so `ScrollRun::finish` reported "already at the end; nothing was sent" for the whole call. That error is final, so the takeover fallback never ran, though the real wheel can still reach what UI Automation cannot see, such as a horizontal viewer pinned at its right edge over a custom vertical `MouseWheel` handler. `docs/tools/computer.md` already sends a scroll with no container under the point to that fallback.

The scroll loop now notes a requested axis it could not serve (no container, or a 0 lines-or-characters setting, which the real wheel still scrolls), and `finish` refuses that case with its own `BackgroundUnavailable` reason. Once a step was sent nothing changes: rerunning the whole scroll as a real wheel would repeat the axis that already moved.

Limits: at the end of a plain vertical list with no horizontal container, a mixed scroll now takes over for a real wheel that may move nothing, where `main` answered `InputFailed`. A mixed scroll whose first axis moves a hosted non-WPF child under the point is still searched only through UI Automation on its second axis; that needs a live fixture and stays separate.

Related: #19870, #21893.

## Testing

- `a_mixed_wpf_scroll_with_an_axis_without_a_container_falls_back_only_unsent` drives `ScrollRun::finish` with one axis at its end and the other unserved: unsent gives `BackgroundUnavailable`, sent resolves. The all-at-the-end row stays in `wpf_scroll_deadline_and_offset_readback` ("end", `InputFailed`).
- On `windows-latest` at this head ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/48387166126)): the new test and all `desktop` unit tests passed, both live WPF scroll fixtures passed (single-axis at its end, header with no container, mixed re-hit), and with the new arm removed the new test failed. Reproduce: `cargo test -p omp-natives --lib a_mixed_wpf_scroll_with_an_axis_without_a_container_falls_back_only_unsent`.
- Linux and Windows clippy and rustfmt passed. Not run: a live window with one axis pinned and the other container-less; the loop sets `unserved` in the two places `continue` already skipped that axis.

Review first: `ScrollRun::finish` and the two places `scroll_at_point` sets `unserved`.

## Checklist

- [ ] `bun check` passes
- [ ] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
