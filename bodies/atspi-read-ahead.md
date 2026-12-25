## What


I want omp's computer use to feel faster, so I made reading a Linux window ask about several elements at once instead of waiting for each one.

On Linux, `find()` on a 1,723-element Chrome window goes from 636 ms to 483 ms, and on gedit from 128 ms to 98 ms. It makes the same accessibility calls as before.

| App (toolkit) | Elements | `find()`, main → PR | `ax()`, main → PR |
|---|---|---|---|
| gedit 46 (GTK 3) | 480 | 128 → 98 ms | 119 → 94 ms |
| Dolphin 23.08 (Qt 5) | 509 | 207 → 122 ms | 148 → 100 ms |
| Python form (GTK 4.14) | 487 | 634 → 437 ms | 332 → 241 ms |
| Chrome 159 | 1,723 | 636 → 483 ms | 297 → 205 ms |

Dolphin was read by its AT-SPI window id: on X11, main and this branch both fail to match its window title.

## Why

#19521 sends the questions about one element together, but a read still waits for the last answer before it asks about the next element.

Once an element has listed its children, the next one is settled: its first child, or the next element in the tree if it has none. The read is certain to visit that one, so it can ask while the first element's text, bounds and actions still come. Up to four elements overlap this way; eight brought no consistent gain.

- **Rejected: reading further ahead.** Guessing the next eight elements was faster (346 ms on that Chrome window), but it asks about elements a budgeted `ax()` never reaches. One that hangs the application then failed a read that main completes, and one tree shape cost 12 times main's calls.
- **Time limit.** An element read alone still has 5 s for all its answers. While elements overlap, their answers wait on each other's, so the 5 s run from the last answer to one of the read's own requests. An application that stops answering still costs one 5 s wait. Every read that finished on main in 21 slow-application settings also finished here; three that main gave up on finished too.

The tree walk itself is unchanged: `walk_raw` takes these reads in order and makes any missing one itself. macOS and Windows return none, so they read as before.

Review `walk_reads` in `linux/ax.rs` first.

## Testing

Main `3766207235c` against this change, optimised builds of the real `ax::query` and `ax::snapshot`, in a private X11 session on one Ubuntu 24.04 machine. The builds alternate on one open window: 10 pairs, 30 reads per cell, medians above.

<details><summary>Ranges (ms), and slow, hung and cut-short reads</summary>

| App | `find()` main | `find()` PR | `ax()` main | `ax()` PR |
|---|---|---|---|---|
| gedit | 121-162 | 95-133 | 117-165 | 90-109 |
| Dolphin | 191-401 | 113-149 | 136-177 | 88-114 |
| GTK 4 form | 510-713 | 370-555 | 252-390 | 176-275 |
| Chrome | 595-835 | 462-578 | 270-369 | 199-249 |

A small AT-SPI application written for this, answering one call at a time:

| Case | Main | PR |
|---|---|---|
| 2 ms per call, 111 elements | 2.49 s | 2.48 s |
| 100 ms per call, 11 elements | 10.95 s | 10.94 s |
| Stops answering at element 40 | `Timeout` after 5.56 s | `Timeout` after 5.52 s |
| Read cancelled at 0.5 s | returns at 0.50 s | returns at 0.50 s |
| Two rows, each with one 2.85 s answer | 5.71 s | 5.71 s |
| One element with two 2.85 s answers | `Timeout` after 5.00 s | `Timeout` after 5.00 s |
| Budget of 3, the element past it hangs the application | 29 calls, tree returned | 29 calls, same tree |
| 32 of 33 children fail to read | 69 calls | 69 calls, same tree |
| Budget of 22 on a 20-level row beside seven wide ones | 206 calls | 206 calls, same tree |

</details>

- **Same output and calls:** on all four apps the results match byte for byte, refs included, and so do the number and kind of calls. The output of 56 more `ax()` reads per app, cut at 14 node budgets and 4 depths, matches too.
- `a_walk_asks_about_the_next_element_while_one_still_answers` times out when elements are read one at a time.
- `a_walk_never_asks_about_an_element_past_its_budget` fails if a read asks for one element more.
- Two tests give the limit its events and times directly: answers extend it while two elements overlap, and not for one read alone.
- `cargo test -p omp-natives --lib desktop::` on Linux: 524 passed, 54 ignored (they need their own display). Clippy passes on Linux and Windows.

Not run: LibreOffice, Wayland, and any macOS build.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
