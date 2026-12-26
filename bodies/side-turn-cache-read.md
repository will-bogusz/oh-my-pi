## What

I changed how omp decides that a prompt cache has expired so that a recap or other side turn that read the whole cache counts as a use, because omp could compact a long session whose cache was still there.

Over 60 days of my transcripts (20K+ tokens, back within 30 minutes, no Codex), 23 resumes were expired on `main` but had a side turn that had read the whole cache within its lifetime. This rule would have called those warm. omp rewrote history on 4; of the other 19, 18 still read at least 80% of the old prompt on the next request.

It is infrequent, but costly: the cold-resume Spotlight pass rewrites history and the provider caches most of it again, 127K tokens in one session, 4.3 minutes after a recap had read the full cache.

A side turn's usage record now also says when it was sent, and the lifetime restarts from then, live and in a reopened session. It must use the same model, read all the last reply had cached, and cover 80% of its prompt. A model, thinking or speed switch, or a side turn that wrote its own entry, ends that until the next reply.

## Why

A read extends an entry's lifetime ([Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-caching), [OpenAI](https://developers.openai.com/api/docs/guides/prompt-caching#cache-lifetime)). 19 of the 23 were Gemini models, mostly through Devin, where no lifetime is declared and omp assumes five minutes. On Gemini, such resumes read the old prompt back 17 of 18 times, against 30 of 67 with no recent side turn.

The 80% floor is for providers that report no cache writes, where a reply can have cached more than it says.

**Also changes:** a changed system prompt or tool list waits for the cache to expire, so a side turn now delays that too.

**Not covered, as on `main`:** a side turn that settles after the conversation or another usage record moved on, `/btw` follow-ups, extension side turns that drop the tools or cap the output, any after a missed refresh or a side turn that wrote its own entry, and ones recorded before this change. Those only read as expired too early. A provider that keeps an entry per setting but reports no cache writes could still read as warm after a setting change omp does not record.

Related: #23263, #23276, which ask to count from the reply's end.

Supersedes #24480

## Testing

Replaying that session (requests answered locally, clock moved) with a recap 65 seconds after a turn and a return at 5.4 minutes, `main` reports the cache expired and queues the Spotlight pass; this branch reports it warm and queues nothing. Without the recap it still queues the pass.

`bun test packages/coding-agent/test/session/prompt-cache-status.test.ts`: the live and reopened case runs a recap that settles 20 minutes after it was sent and fails on `main`. Removing the size, floor, model, switch or miss condition fails its own case.

`bun check` stops on TS7016 errors in files this branch does not touch; the same errors are on `main`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
