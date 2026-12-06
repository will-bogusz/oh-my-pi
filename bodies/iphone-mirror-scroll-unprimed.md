## What

I stopped priming iPhone Mirroring scrolls after a takeover, because the primer made the next background scrolls move nothing; taps keep it.

After a takeover tap, the first background scroll moved the phone's Safari page 0 times in 6 on `main` and 19 times in 19 with this PR.

- `primed` (`macos/input.rs`) now runs the primer only for a left click. A scroll passes straight through and leaves the takeover mark pending, so the primer runs on the next tap instead. The primer itself and the wheel encoding are unchanged.

## Why

> **iPhone Mirroring context.** omp's background route for the phone posts events addressed to the mirror window. Since v19.1.1 (#17756), the first background tap or scroll after a takeover pointer call is preceded by a primer, because a background tap right after a takeover reached nothing.

The primer fixed taps, but `main` applies it to scrolls too: after a takeover tap, the first two background scrolls are dropped, while the tap after them lands. Probes on 2026-11-23 showed the same split (activating press then tap: 5/5 landed; then a scroll: 0/5 moved).

Related: #21923, which makes the same background scrolls move the whole distance asked for; the two change different functions.

**Limits.**

- The three misses in the table are one repetition: its takeover and first scroll were ordinary, then its second scroll, the tap and the next scroll reached nothing, with no probe events during them, and the next takeover tap worked again. I was typing on the Mac during that cell (5 of 10 takeovers waited 7-26 s for admission); the cause is not established.
- Not run: this sequence with #21923 merged on top, background scrolls with no takeover before them on this build, pausing and resuming the mirror connection, and a covered mirror window.

## Testing

Live on 2026-12-06 at 084ddab6234 (on `main` 8079c28c380; the head since changes only the CHANGELOG line): an iPhone (iOS 18.7) through iPhone Mirroring on macOS 26.1, a Safari page logging `scrollY` and each touch and wheel position. Takeover tap at (0.5w, 0.25h), background scrolls of +300 px at (0.5w, 0.7h):

| After a takeover tap | `main` 8079c28c380 | This PR |
|---|---|---|
| First scroll | 0/6 moved | 19/19 moved, every wheel at the scroll point |
| Second scroll | 0/6 | 8/9 |
| Tap after those scrolls (primer still pending) | 6/6 landed | 8/9 |
| Scroll after that tap | 6/6 | 8/9 |

The first-scroll row is 9 sequence repetitions plus 10 that stopped after it. Each scroll that moved, moved 128 px on both builds (`main` sends a scroll as one wheel event; #21923 sends the whole distance). Left out: one repetition on this PR that omp refused as `UserIntervened`, and on `main` the repetition where a burst of wheel events the harness did not send reached the mirror, with the three after it.

The existing primer test now checks that a scroll skips every primer check, invokes its scroll action once, returns that action's error and leaves the next tap primed. At this head `cargo test -p omp-natives desktop::` passes on macOS (771) and `rust-check` on macOS and Linux; priming scrolls again fails that test. `bun check` not run (Rust only).

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
