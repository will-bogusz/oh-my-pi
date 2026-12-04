## What

I gave DeepSeek V4.1 Flash its snapcompact archive as plain text instead of image frames, because it can barely read the frames.

Recall on real archived transcripts, on today's installed-font renderer: F1 .587 → .893, exact identifiers .300 → .893 (300 paired questions; identifiers on the 150 from omp sessions).

omp already sends a model without image input the archive's kept text; a new catalog rule, `snapcompact-text-archive`, sends DeepSeek V4.1 Flash that same view.

| DeepSeek V4.1 Flash | Before | Now |
|---|---|---|
| Archive it reads | `8on22-bw` frames at 1568px | the archive's kept text, up to 60% of its threshold |
| An older archive with frames but no kept text | its frames | its frames (unchanged) |
| Its own snapcompact pass | frames priced as images (994 tokens each) | each frame priced as the text it holds (~4k tokens), and the result judged by that text |
| Screenshots, `read` images, pasted images | images | unchanged |

Non-goals: other DeepSeek lines; snapcompact's opt-in imaging of tool results.

## Why

Measured 2026-12-03 on opencode-go, low effort, Menlo: 10 chunks of ~40k characters × 30 questions (5 from public oh-my-pi sessions, 5 SQuAD), all arms the same day.

| Archive as | input tok/call | output tok/call | F1 | exact identifiers |
|---|---|---|---|---|
| text | 10,284 | 3,876 | .893 | .893 |
| `8on22-bw` at 1568px (today) | 3,658 | 16,282 | .587 | .300 |
| 16x26 cells at 1092px (best layout found; 9 of 10 chunks answered) | 10,518 | 6,807 | .886 | .842 |

Pages − text: F1 −.306 [−.487, −.135], identifiers −.593 [−.747, −.453]; the pre-19.3.0 bitmap renderer gave −.385 and −.693. 16x26 ties text where it answered but bills as much input and ran out of output on one chunk.

Limits: one route on today's renderer (opencode-go; OpenRouter on the old renderer only); one rep.

Decisions:
- The rule covers the classified V4.1 Flash revision across hosts (82 bundled rows).
- It reuses the no-image-input path (`withoutFrames`, `#viewWithoutFrames`); omp's no-installed-font route falls to the next compaction method before an archive exists.
- The pre-request compaction check after a resume and the retry fit check on another compaction boundary now count the archive as its reader reads it; the retry check also let an oversize request through on `main` for models without image input.

## Testing

- Live, opencode-go: 60 archived turns, a codename at turn 10, `/compact` at a 40k threshold, then a question. This branch sent no images and the codename as text; `main` sent 5 frames. Both answered `ZEBRA-4417` (easy filler: this shows what is sent, not recall).
- Reader test: DeepSeek gets the archive's text and only the user's image; its first `/compact` after a resume commits; a resumed session compacts before its first request when the archive's text puts it over the trigger, and not when only its frames would; an archive without kept text still sends its frames, also when a text-only profile of the same model read it first.
- Trigger-room, dead-end and context-fit tests: the planner keeps 2 frames where image pricing plans 5, the dead-end rebuild 4 where it allows 5, and re-renders a CJK rescue that would land over the band (49.2k against 48k); DeepSeek behind a remote compaction no longer fits (55.8k as text, 60k window), Claude still does. Each line, reverted alone, fails its test.
- Affected files (327 pass), coding-agent snapcompact, compaction and context-fit suites (285), snapcompact (167), catalog (1,818). The same pass merged with #19620 in either order (they overlap in `session-maintenance.ts`).
- Typecheck, oxlint and oxfmt on the changed TypeScript pass, apart from type errors `main` has too.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)


