## What

I changed how omp decides that a prompt cache has expired so that it also counts its own side calls, because those calls keep the cache alive and omp was compacting sessions whose cache was still there.

When you came back to a long session a few minutes after your last turn, omp could call the cache expired and run its cold-resume Spotlight pass. The pass rewrites history, so the provider had to write most of the conversation again.

On `main` the lifetime counts from the last reply or cache-warm refresh. A recap or composer prediction sent after that reply reads the same prefix, which is a use of the entry like any other, but omp did not count it.

Now a side turn that read everything the conversation has cached restarts the lifetime from when it was sent, and clears an earlier missed refresh. A shorter read changes nothing, since a side turn can miss for reasons of its own. The outcome is saved with the side turn's usage record, in the field cache-warm refreshes already use, so a reopened session counts it too.

## Why

Three recorded sessions, each trimmed about four minutes after a side turn had read the full cache:

| Last reply sent | Side turn read the cache | Pass removed | Next request wrote again |
| ---: | ---: | ---: | ---: |
| 5.3 min before | 4.3 min before | 162K tokens | 127K |
| 8.4 min before | 4.1 min before | 163K tokens | 228K |
| 5.8 min before | 3.7 min before | 43K tokens | 103K |

Anthropic and OpenAI both document that a read extends an entry's lifetime ([Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-caching), [OpenAI](https://developers.openai.com/api/docs/guides/prompt-caching#cache-lifetime)).

The check is on tokens read, not on which feature made the call: a side turn on another model, or one that read only the system prompt, does not count.

Related: #23263, #23276. Those are about counting from the reply's end instead of its send. This leaves that choice alone.

**Not changed:** the cache warmer keeps its refresh schedule, so it can refresh a little earlier than it now needs to. Side turns recorded before this change carry no outcome, so a session reopened from them behaves as on `main`.

## Testing

I loaded the first session above, sent a turn, ran a recap 65 seconds later and returned 5.4 minutes after the turn, with provider requests answered locally and the clock moved. `main` reported the cache expired and queued the Spotlight pass; this branch reported it warm and queued nothing. Without the recap, this branch still queues the pass.

`bun test packages/coding-agent/test/session/prompt-cache-status.test.ts` drives real side turns: a partial read, a full read, a read after a missed refresh, one on another model, and the reopened session. Three cases fail with the source change reverted.

`bun check` stops on TS7016 errors in `prelude-definition.ts` and `touch-hook` files this branch does not touch; the same errors are on `main`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
