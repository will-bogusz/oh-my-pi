## What

I fixed the Windows takeover refusal so releasing a held button just after the deadline doesn't turn it into a bare timeout.

A button or modifier observed held within the final 5 s before admission expires now returns `UserIntervened`, even if it is released before the last poll. Nothing is sent either way. This changes the refusal reason, not the deadline or takeover timing.

## Why

The last poll could see only a release dated after the deadline and forget that held input had prevented admission. Keeping the most recent held observation avoids treating that as a deadline-only `Timeout`. Input seen before the deadline keeps its existing message; only a button or modifier observed held before the deadline and released before the final poll changes a deadline-only `Timeout` into `UserIntervened`.

Related: #20019, shipped in v19.4.5. This does not add interruption of a running takeover.

## Testing

The existing injected-clock admission test now covers a release exactly at the deadline, a release just after it but before the final poll, and an old held observation with a full quiet period before the deadline. Existing rows cover admission after an early release and deadline-only timeouts. Buttons and modifiers share the same held-state decision.

On Linux, all 7 activity tests passed with `cargo nextest run -p omp-natives --lib -E 'test(desktop::win32::activity::tests)'`. Reverting only the production fix made the admission regression fail with `Timeout` instead of `UserIntervened`.

The same 7 tests passed on Windows at `812910977721` in [the fork run](https://github.com/will-bogusz/oh-my-pi/actions/runs/47561106618); the production-only revert failed with the same error mismatch, and restoring the fix passed again. The Rust is identical at the current head.

Linux and Windows cross-target `rust-check` pass for this Rust diff.

Not run: full `bun check`; the change is Rust and prose only, so verification is scoped to the affected Rust code.

Review first: the held observation must expire after the quiet interval, rather than turning all later timeouts into `UserIntervened`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
