## What


I want omp's computer use to feel faster, so I made reading a Linux window ask about several elements at once instead of waiting for each one.

On Linux, `find()` on a 1,723-element Chrome window goes from 817 ms to 714 ms, and on gedit from 157 ms to 143 ms. It makes the same accessibility calls.

| App (toolkit) | Elements | `find()`, main → PR | `ax()`, main → PR |
|---|---|---|---|
| gedit 46 (GTK 3) | 480 | 157 → 143 ms (−8%) | 145 → 132 ms (−9%) |
| Dolphin 23.08 (Qt 5) | 509 | 302 → 265 ms (−12%) | 213 → 176 ms (−19%) |
| Python form (GTK 4.14) | 487 | 713 → 650 ms (−9%) | 409 → 360 ms (−8%) |
| Chrome 159 | 1,723 (`ax()` stops at 800) | 817 → 714 ms (−15%) | 367 → 312 ms (−14%) |

Percentages compare the builds pair by pair, since the machine was busy with other work. Dolphin was read by its AT-SPI id: on X11, both builds fail to match its window title.

## Why

#19521 sends the questions about one element together, but a read still waits for the last answer before asking about the next.

Once an element has listed its children, the next one is settled and certain to be visited. The read now asks about it as soon as its last question about the first is out, while that answer still comes.

- **Time limit: main's, per element.** Each element has 5 s for all its answers, from its start or from the end of the one before it, whichever is later. No answer about another element extends it.
- **Why not ask sooner.** Asking once the children are listed took 15 to 39% less time, but then the first element's later questions queue behind the next one's. A read that main finishes in 5.7 s timed out, and a limit loose enough for it let one silent element hold a read for 13 s.
- **Rejected: reading further ahead.** Guessing the next eight elements asks about some a budgeted `ax()` never reaches, and one that hung the application failed a read main completes.

`walk_raw` takes these reads in order and makes any missing one itself. macOS and Windows return none, so they read as before.

Review `walk_reads` in `linux/ax.rs` first, then where `read_element` drops `asking`.

## Testing

Main `3766207235c` against this change, optimised builds of the real `ax::query` and `ax::snapshot`, in a private X11 session on Ubuntu 24.04. The builds alternate on one window: 24 pairs, 72 reads per cell.

<details><summary>Ranges, and slow, hung and cut-short reads</summary>

Change per pair, median with its 95% interval. One gedit session came out much faster than later ones, so its row pools four other sessions, 64 pairs against main `af39403e89f`.

| App | `find()` | Pairs faster | `ax()` | Pairs faster |
|---|---|---|---|---|
| gedit, four sessions | −8% (−10 to −4) | 53/64 | −9% (−11 to −8) | 53/64 |
| Dolphin | −12% (−22 to +2) | 16/24 | −19% (−25 to −11) | 19/24 |
| GTK 4 form | −9% (−14 to −1) | 17/24 | −8% (−13 to −3) | 18/24 |
| Chrome | −15% (−18 to −9) | 22/24 | −14% (−21 to −10) | 21/24 |

A small AT-SPI application written for this:

| Case | Main | PR |
|---|---|---|
| 2 ms per call, 111 elements | 2.56 s | 2.53 s |
| 100 ms per call, 11 elements | 10.95 s | 10.95 s |
| Two rows, each with one 2.85 s answer | 5.71 s | 5.71 s |
| One element with two 2.85 s answers | `Timeout` after 5.00 s | `Timeout` after 5.00 s |
| First row never gives its bounds, second row answers each time after 4 s | `Timeout` after 5.00 s | `Timeout` after 5.00 s |
| Stops answering at element 40 | `Timeout` after 5.52 s | `Timeout` after 5.52 s |
| Read cancelled at 0.5 s | returns at 0.50 s | returns at 0.50 s |
| Budget of 3, the element past it hangs the application | 29 calls, tree returned | 29 calls, same tree |
| 32 of 33 children fail to read | 69 calls | 69 calls, same tree |
| Budget of 22 on a 20-level row beside seven wide ones | 206 calls | 206 calls, same tree |

</details>

- **Same output and calls:** on all four apps the results match byte for byte, refs included, and so do the number and kind of calls. So does the output of 56 `ax()` reads per app, cut at 14 budgets and 4 depths.
- **Same limit:** across 21 settings of an application that answers one call at a time (300 to 560 ms per call, three tree shapes), every read ends as on main, finished or timed out, to a tenth of a second.
- `a_walk_asks_about_the_next_element_while_one_still_answers` times out when elements are read one at a time, and fails when the next element is asked about before the last question about this one.
- `an_answer_about_the_next_element_does_not_extend_the_wait_for_this_one` runs `query()` on an element whose bounds come too late beside one that answers.
- `a_walk_never_asks_about_an_element_past_its_budget` fails if it asks for one more.
- `cargo test -p omp-natives --lib desktop::` on Linux: 523 passed, 54 ignored (they need their own display). Clippy passes on Linux, Windows and macOS.

Not run: LibreOffice, Wayland, macOS tests.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
