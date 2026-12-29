## What

Typing into Windows 11 Notepad lost most of the text while omp reported it delivered, so I made `type()` put the text into Notepad's editor as one edit instead of sending keys.

| Text complete in Notepad, 10 runs each | `main` | this branch |
|---|---|---|
| `a/text>` after a first line | 2 | 10 |
| 600 characters | 0 | 10 |
| Text with line breaks | 4 | 10 |
| Empty document | 1 | 10 |
| `el.type()` | 2 | 10 |
| `computer.type()` | 3 | 10 |
| Two calls in a row | 0 | 10 |
| Two lines typed, saved with Ctrl+S, read from the file | 2 | 10 |
| One character; over a selection; emoji inside a line | 10 each | 10 each |

## Why

Notepad's spell check, on by default, throws away the keys waiting behind each change of its text. It has already read them by then, so the wait omp added for busy apps cannot see the loss. The docs listed this as a known limit.

The edit goes in at the caret or over the selection, where keys would go, with the message rich edit controls have for it (`EM_REPLACESEL`).

- **Order:** the edit would overtake keys and clicks still waiting in Notepad, so omp first waits until Notepad has read them, with the wait it already has. If it does not see that, it sends keys as before.
- **Only Notepad takes this route.** Other apps can depend on seeing each key, so they keep keys. So do a read-only editor and text containing a NUL.
- **Pausing between keys** also saved the text, but takes seconds on long text and rests on a guessed delay.
- If Notepad does not answer the edit, the call says the text is unconfirmed and sends no keys after it.
- If Notepad renames its editor, typing goes back to keys as on `main`, and the live test below fails.

## Testing

Windows 11 25H2 VM, Notepad 11.2501. Most rows were taken with Windows' foreground lock turned off. With the lock at its default and Notepad in front, 600 characters were complete 0 of 10 times on `main` and 10 of 10 here.

- **Order:** Ctrl+A or a click, then `type()` with no pause, through the window and the desktop, with Notepad idle and frozen for 200 ms: in order 160 of 160 times on both.
- **Place:** text for the find box, the replace box and a new tab landed there on both, 40 of 40. Text typed right after Ctrl+F with no pause is lost on both.
- Through the computer tool's own helpers, without a model, a 47-character note was cut short 5 of 5 times on `main` and complete 5 of 5 times here.

`cargo test -p omp-natives --lib takeover_typing_into_notepad_arrives_whole -- --ignored` opens Notepad on a signed-in Windows desktop. It passes here and fails with `input.rs` from `main`.

Not run: a Notepad version with Markdown formatting.

Review `notepad_editor` in `win32/input.rs` first.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
