## What

I told omp that GPT-5.6 and later keep a prompt cached for 30 minutes on OpenAI and the omp pass, because it assumed five and was compacting long sessions whose prompt was still cached.

When you came back to a long GPT session after more than five idle minutes, the status line showed the cache as expired and the cold-resume Spotlight pass rewrote history. The next request then paid to cache most of the conversation again.

| Idle for | `main` | This PR |
| --- | --- | --- |
| 5 to under 30 minutes | reported expired, cold-resume pass runs | reported warm, history left alone |
| 30 minutes or more | expired, pass runs | same |

GPT-5.5 and earlier keep what they had, as do bundled rows of every other provider.

## Why

No lifetime was declared for these models, and `promptCacheTtlMs` falls back to 300 seconds. [OpenAI documents](https://developers.openai.com/api/docs/guides/prompt-caching#cache-lifetime) a minimum of 30 minutes that each read extends.

`long` retention declares 30 minutes as well: at most the system prompt head gets 12 hours, and the conversation is what the pass would rewrite.

**Reach:** like Claude's lifetimes today, the value also applies behind a custom `baseUrl` on these two providers, and to gateways whose discovered GPT rows omp fills in from OpenAI's. I kept that because the two mistakes differ in cost: a wrong "warm" skips one compaction, a wrong "expired" rewrites a live prompt. `promptCache` in `models.yml` still overrides it.

Related: #23112, which asks for a setting to choose the lifetime. This declares the documented value for models that have one and adds no setting.

**If it breaks:** the number is a documented minimum, so a change upstream would show as a cold request where the status line says warm. It is one `prompt-cache` block in `classes/openai.kdl`.

## Testing

Live on the omp pass with GPT-6.3 Astra: a prompt written once and read again after 4, 7, 10, 12, 20, 28 and 29.5 idle minutes was read in full every time (at least two runs each, separate prompts). Claude Opus 5.6, the control, read at 4 minutes and missed at 7.

I replayed a recorded session that `main` compacted 13 minutes after its last turn, with the clock set to when the prompt was sent. `main` ran the pass; this branch did not. A session idle for nine hours still ran it on both.

The bundled OpenAI and Stencil rows are regenerated for this rule only. The catalog, idle-compaction and cache-status suites pass. I did not run the direct OpenAI endpoint; that half rests on its documentation.

`bun check` stops on TS7016 errors in files this branch does not touch; the same errors are on `main`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
