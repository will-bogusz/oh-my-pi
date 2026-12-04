## What

I made `apps.open` find an app by the name it shows even when the bundle hides a direction mark in front of it, which is why `apps.open("WhatsApp")` failed on macOS.

WhatsApp's display name is `U+200E` + `WhatsApp`. `apps.list()` prints it and it reads as `WhatsApp`, but `apps.open("WhatsApp")` compared names exactly (case aside) and threw `InvalidTarget: application "WhatsApp" was not found`, leaving the bundle id as the only way in. Now, when no name matches as given, names are compared with invisible direction marks and the byte order mark removed (`U+061C`, `U+200E`, `U+200F`, `U+202A`–`U+202E`, `U+2066`–`U+2069`, `U+FEFF`):

| `apps.open(…)`, app listed as `U+200E` + `OmpLaneProbe` | `main` | this PR |
|---|---|---|
| `"OmpLaneProbe"` | `InvalidTarget` | opens it |
| the listed name, mark included | opens it | opens it |

IDs and paths still match exactly, and a name that matches as given resolves exactly as on `main`, ties and helpers included. The change is `unmarked_lowercase` and its fallback in `resolve_by` (`crates/natives/src/desktop/applications.rs`).

## Why

These marks are invisible wherever the name is shown, so nobody types them, and an app that ships one can't be opened by the name a person sees. In a month of my own sessions the first `apps.open("WhatsApp")` failed this way and every later call used `net.whatsapp.WhatsApp`.

Decisions:
- The fallback runs only when no name matches as given, so two apps named `Editor` and `U+200E` + `Editor` each still open by their own spelling.
- Only direction marks and the byte order mark go. Zero-width joiners and non-joiners are part of how some scripts and emoji are spelled, so a name that differs by one is a different name.
- `apps.list()` returns names as the bundle declares them: a listed name still resolves, and WhatsApp's `window.app` and window title carry the same mark, so changing only the listing would make them disagree.

Matching is shared code, so Windows and Linux names get the same fallback.

## Testing

- Live on macOS 26.1, through the native addon: a throwaway signed bundle in `~/Applications` whose `CFBundleDisplayName` is `U+200E` + `OmpLaneProbe`, 3 runs each. Opening `"OmpLaneProbe"`: the 19.4.2 release addon (`applications.rs` is identical on `main`) threw `InvalidTarget` 3 of 3, this branch opened it 3 of 3; the listed name, mark included, opens on both. On the same Mac, `apps.list({ query: "whatsapp" })` and `listWindows()` show WhatsApp's name, `window.app` and title starting with `U+200E`.
- `cargo test -p omp-natives --lib -- desktop::applications` passes. `names_match_without_their_invisible_direction_marks` fails with `main`'s comparison, and fails again if marks are stripped before an as-given match is looked for.
- `rust-check` on macOS, Linux and Windows.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
