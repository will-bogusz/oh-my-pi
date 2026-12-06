## What

I made a background scroll on iPhone Mirroring move the phone the whole distance asked for, by sending it as the short paced wheel events takeover scrolls already use.

A 300 px or 2,000 px background scroll moved a Safari page on the phone 128 px on `main`, and exactly 300 or 2,000 px with this PR, in both directions.

- `report_scroll` (`macos/input.rs`) aims the phone once, then posts the distance as wheel events of at most 30 px, 16 ms apart, checking the target before each one; `post_background_wheel` is split out of `background_scroll` for it. A zero scroll returns before aiming.
- Up to 200 events (`MAX_REPORT_WHEEL_EVENTS`): 6,000 px takes about 3.3 s of paced waits, while other sessions' input waits on the lease. Takeover keeps its 40.

## Why

> **iPhone Mirroring context.** The phone samples the Mac's pointer as HID reports, so omp's background route for it (`report_pointer`) posts events addressed to the mirror window. The phone scrolls whatever is under its own pointer, which a lone release first moves to the scroll point.

`main` sent the whole distance as one wheel event, and the phone moved its page by about one event's worth however large the event was.

**Limits.**

- Past 6,000 px some events carry more than 30 px, which the phone was not measured with; the docs say so. More events would hold other sessions' input another 0.5 s per 1,000 px.
- The first background scroll after a takeover tap was not run on this PR alone. On `main` it moved nothing (0 of 6), and this PR keeps `main`'s takeover primer, so I expect it to drop the same way until a separate fix for that primer (#21928) lands.
- The aiming release and the hover now go out together under one target check, before the 60 ms hold; on `main` the hover came after the hold and shared the wheel's check. Each wheel event now has its own check. The live numbers below are with this order.
- Pausing and resuming the mirror connection, and a covered mirror window, were not run.

## Testing

Live on 2026-12-06 at 6f81dd212ed (on `main` 8079c28c380; the head since changes a unit test and how the steps are generated, with the same events pinned by the unchanged tests): an iPhone (iOS 18.7) through iPhone Mirroring on macOS 26.1, a Safari page logging `scrollY`. Three background scrolls each; page pixels moved, median call time:

| `dy` | `main` 8079c28c380 | This PR |
|---|---|---|
| +300 | 128 ×3 | 300 ×3 (0.83 s) |
| +2,000 | 128 ×3 | 2,000 ×3 (1.89 s) |
| −300 | −127 ×3 | −300 ×3 (0.82 s) |
| −2,000 | −127 ×3 | −2,000 ×3 (1.88 s) |

The same 12 of 12 with the unprimed-scroll fix merged on top (fbce95c4afe). On that build, five `dy: −300` scrolls at the page's top and two `+300` at its bottom moved nothing and returned normally.

Unit tests pin the events sent (aim once, then checked 30 px steps 16 ms apart), a cancel between steps stopping the train, 6,000 and 6,001 px summing exactly, and a zero scroll aiming nothing. At this head `cargo test -p omp-natives desktop::` passes on macOS (773) and `rust-check` on macOS and Linux; a train that keeps sending after a cancel fails the cancel test. `bun check` not run (Rust and docs only).

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
