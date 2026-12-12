## What

I made a macOS background drag that nothing read back say so in its result, since it used to come back as done with no before-and-after comparison at all.

On macOS, a `computer` background drag that is sent with no slider or scroll bar value to read back (a middle-button drag, or a left drag on a splitter or stepper) now carries one sentence in its result: the drag was sent, nothing read back what it changed, read the target before retrying. Nothing new is read, sent or refused; the call still succeeds.

## Why

Background left drags from a slider or scroll bar read the value back since #19195 and fail when it did not move. A drag sent on that path with no value to read returns after the release with nothing compared (the drag-and-drop pasteboard check still runs), so a drag the app ignored looks the same as one that worked. The sentence uses the drag-note path #19195 added (`DesktopDragResult.note`), which `win.drag()` already prints in the run output, as #19509 did for a background move that gives no hover.

Non-goals: no read before and after the drag, which would have its own timing cost; takeover drags, holds, drags made as text selections, refused drags, and drags on Windows and Linux are unchanged.

## Testing

`cargo test -p omp-natives --lib -- a_background_hold_or_drag` on macOS: the existing test that runs a background middle-button hold and drag through `background_gesture` with a fake event poster now also asserts the drag leaves a note and the hold does not. It fails with the new `report_drag_note` call removed. Clippy and rustfmt pass on macOS and Linux.

Not run: a live drag. The sentence states only what the code establishes, that nothing read the outcome; nothing here claims it would have caught a particular failure. `bun check` was not run: the diff has no TypeScript.

---
- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
