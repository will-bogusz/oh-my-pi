## What

I fixed a bug on Windows where moving the agent cursor over a window made its annotations disappear.

<img width="800" alt="An agent cursor moves over a red annotation on Windows. On main it disappears; with this fix it stays visible under the arrow." src="https://github.com/user-attachments/assets/caac7194-f479-4501-b343-757080a1d3c7" />

Moving the cursor there first also prevented the annotation from opening. Both orders now work.

## Why

The cursor has its own Win32 window. The presenter treated it like another app covering the target, both at startup and while watching for changes.

Review `current` in `presenter/windows.rs` first. Only handles in the live cursor registry that Windows still attributes to this process get an exemption. Titles and styles aren't enough. The presenter still checks foreground, owner, geometry and other covering windows.

Related: #22965 (X11).

## Testing

Ran the native cursor driver, renderer and presenter in a focused Win32 fixture on Windows 11. Opened a red annotation and moved the cursor to its center, then tried the reverse order. On `3f8bb10314a3` the presenter closed or refused to open. On this branch it stayed active or opened successfully. The images are from the guest display, outside Windows capture filtering.

On both builds a separate nonactivating window in the same process titled `Pi agent cursor` still dismissed the annotation and blocked reopening. The target kept foreground and hit testing at the arrow returned the target.

The registry test and 11 motion and sprite tests passed in a focused Windows test binary. The registry test creates two identical native windows and checks that only the session's cursor gets an exemption, then drops the session cursor and checks removal.

Not run: full `bun check` or the JS addon. The fixture exercised the Rust windows directly.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
