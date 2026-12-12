## What

I kept seeing a correct write into a spreadsheet's Name Box come back as an error, so on macOS a text write into a field that names itself by its own text is now confirmed instead of thrown as possibly gone to another control.

Some fields take their accessible label from their content: a spreadsheet's Name Box, an editable combo box. After `setValue("E1")` such a field reads as `textfield "E1"`, its label changed, so the after-write check threw `AxUnconfirmed: the text was written, but e2 now reads as textfield "E1" after the write, so it may have gone to that control`. Now, after a write only, the element passes when it keeps the role it was checked with and its label and value both equal the final text the write's read-back confirmed. Only that read compares the value; the check before an action is unchanged, and so is a later action on the old ref: it still throws `StaleRef` and names the element's new ref.

## Why

In 54 recorded benchmark runs on v18.20.0, 13 writes ended with this error. In 9 the new label was exactly the typed text (`E1`, `C5:E5`). In the other 4, `type()` had inserted at the caret (`Controls.A1A1`); such an insertion now reports success, as in any other field, whether or not it was what the run meant to do. The error ends the rest of the call.

A field the app hands to another control still fails, since the new control's label is not the text written (Contacts' City field answering as "Street"), and so does one that changes role or whose value differs from its label. Number writes are unchanged. A secure field labelled by its own text fails at the write's read-back on both builds, before this check.

Limits: an element the app recycled for another field whose label and value both equal the text written would pass; the write's read-back still shows the element holds that text. The ref is not re-keyed, so the next action on the same ref (`setValue(x)` then `press("enter")`) still throws `StaleRef` with nothing sent. `focus()` worked with the new ref; Return was not tested.

## Testing

No-model script on this Mac against a small AppKit fixture window kept in the background (accessibility writes only, no keys or pointer; the window never became key, the app never active), through the natives addon built from `main` and from this branch, 10 trials per row:

| field | `main` | this PR |
|---|---|---|
| label is its own text, `setValue` | `AxUnconfirmed` 10/10 | ok 10/10 |
| label is its own text, `type()` at the caret (`A1` becomes `E1A1`) | `AxUnconfirmed` 10/10 | ok 10/10 |
| ordinary labelled field | ok 10/10 | ok 10/10 |
| label turns from "City" to "Street" on write | `AxUnconfirmed` 10/10 | `AxUnconfirmed` 10/10 |
| app appends instead of replacing | `AxFailed` 10/10 | `AxFailed` 10/10 |
| secure field labelled by its text | `AxFailed` 10/10 | `AxFailed` 10/10 |
| `focus()` on the old ref after the write | `StaleRef` 10/10 | `StaleRef` 10/10 |
| `focus()` on the ref that error names | ok 10/10 | ok 10/10 |

- `cargo nextest run -p omp-natives -E 'test(/desktop::/)'` on macOS: 774 passed. `a_write_whose_element_reads_as_another_control_afterwards_is_unconfirmed` gains three rows and changes one: the accepted write fails with the new branch removed, and the role-change, value-differs and label-differs rows each fail with their own comparison removed.
- `rust-check` passes on macOS, Linux and Windows.
- Not run: a real spreadsheet app, and a keyed Return after the write.
