## What

I moved the computer guide out of the Eval tool description and onto the first-call channel the browser guide got in #18786, since with `computer.enabled` on every request was carrying about 9k tokens of guide whether the desktop got used or not.

| | main | this PR |
|---|---|---|
| Eval description, `computer` part | the whole guide | the guide's first line, which now says helpers are awaited (Python too) and shows the window filter, `computer.window({ app, title })` |
| When the guide reaches the model | before the first request | as the hidden first-call guide message at the next delivery point after the first computer call; again only if the context loses it or its text changes |
| `help://eval/computer` | the guide | the same guide, with that first line |

The computer prelude sets `firstCallDocumentation` to its whole guide, and `inlineDocumentation`, which had no other user, goes (noted under Breaking Changes). One guide message can now hold both browser and computer guides, so each prelude's section is checked on its own: resuming with computer disabled no longer resends the browser guide.

**Maintainer decision: this reverses #16918's choice to inline the guide.** Sessions that never call `computer` stop paying for it; one that does pays after its first call, as a mid-conversation cache write.

## Why

In the Haiku 5.5 runs below, the first request of a computer-enabled session drops from 26,068 to 16,819 prompt tokens. Related: #18563 makes inlining an opt-out setting; this drops it for everyone and keeps the guide one call away.

**Limits**
- Any first computer call (`capabilities()` and `close()` count) runs before the guide arrives, with only the system prompt's Computer Use block and the first line. With main's first line, 9 of 10 Haiku first cells failed (a title passed as the window id, or Python helpers not awaited); the new line took that to 0 of 10.
- Caching the guide per conversation instead of in a prefix shared across conversations cost about 1.5x main per run on these back-to-back short tasks, with 19% fewer prompt tokens.
- Advisors have no hidden-message channel, so they read `help://eval/computer` first. Sessions without `read` keep the guide inline, as on main.

## Testing

Haiku 5.5 (low thinking), 10 runs per arm on a Linux X11 desktop (Xvfb, AT-SPI) filling a GTK form; scored on the first three computer cells.

| | main | first-call guide, main's first line | this PR |
|---|---:|---:|---:|
| first computer cell ran | 10/10 | 1/10 | 10/10 |
| guide-rule violations (runs with the chance: `ax()` / `find()` / typing) | 0 (10/0/10) | 0 (10/0/9) | 0 (10/2/10) |
| prompt tokens, first request | 26,068 | 16,766 | 16,819 |
| prompt tokens per run (mean) | 168.7k | 166.7k | 136.3k |
| cost per run (mean) | $0.0033 | $0.0048 | $0.0050 |

No arm submitted quantity 3 (the GTK spin button kept 1 after `setValue("3")`), and every run of this PR's arm wrote JavaScript.

`test/eval-prelude-guides.test.ts` drives sessions with a mock model: the description holds only the first line, the guide follows the first computer batch once, and a resumed session keeps a browser guide sent beside the computer guide (fails without the per-section check). The guide, description, computer and prelude tests and `bun run check` pass.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
