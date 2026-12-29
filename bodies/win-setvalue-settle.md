## What

On Windows, setting a text field in Chrome or Edge told the model it had failed even though the value was in the page, so I made `setValue()` keep reading the field for up to 500 ms before it calls the write a failure.

| `setValue()` on a page control in the window in front, 15 writes each | `main` reported a failure | this branch |
|---|---|---|
| Text, email, text area, number and slider | 75 of 75 | 0 of 75 |
| Text field with a script that runs on each input | 5 | 0 |
| Text field whose script changes the value in that same input event | 15 | 15 |

Every value reached the page on both. A successful call takes about 33 ms instead of 8.

## Why

After a write, omp reads the control back once to catch apps that ignore or reformat it. Chromium answers the write before its page has applied it, so that one read still held the old value: `wrote 4 characters, but the field now reads "old"`. The error then tells the model to inspect the field before writing again.

The wait has the same limits as the one macOS number controls have: 500 ms, a read every 25 ms. It ends at the first matching read, so an app that answers at once is not slowed down.

- A page that rewrites the value within the same input event still fails, half a second later, and the error now quotes the value the field settled on.
- **Limit:** a page that rewrites the value later than that can pass. `main` failed there too, but only because it had read the old value.
- If the page removes the field while omp waits, the call reports `AxUnconfirmed`: the write may have taken effect, nothing shows that it did.

Background windows are unchanged: Chromium still refuses `setValue()` there.

## Testing

Windows 11 VM, Chrome 154 and Edge, a local page with one control of each kind. The same check through the computer tool's own helpers, without a model: `setValue()` threw 5 of 5 times on `main` with the new value in the field, and returned 5 of 5 times here.

A field whose script rewrites it 100 ms later passed 20 of 20 times here. A field its script replaces reported `AxUnconfirmed` 20 of 20 times.

`cargo test -p omp-natives --lib a_write_is_judged_by_the_value_it_settles_on` covers the three outcomes. The live WPF slider and combo box test still passes.

Review `confirm_settled` in `win32/ax.rs` first.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
