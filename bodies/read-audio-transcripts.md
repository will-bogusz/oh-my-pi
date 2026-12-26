## What

I wanted agents to be able to pull what's said in a recording with timestamps, so `read x.mp3:transcript` and `clip.mp4:transcript` transcribe with a model you're already logged in to that hears audio, with no download or setting.

If the model can listen, keep using `read x.mp3`. A transcript loses information: in a 23-second test, Astra heard a beep and the transcript didn't include it.

| Read | On a model without audio input, such as Claude |
|---|---|
| `talk.mp3` | Metadata, plus the selector and the model it would send the audio to, if available. No model call. |
| `talk.mp3:transcript` | Speech as `[mm:ss.s] text` lines. Times are approximate. |
| `clip.mp4:transcript` | Speech from the soundtrack. Read `clip.mp4:01:14.1` for the frame at that time. |
| `talk.mp3:10:00-12:00:transcript` | Just that clip, with times measured from the start of the file. |

## Why

On `main`, a model that gets metadata or a silent preview needs a workaround such as starting a separate agent to ask what was said (#22867). The suggestion appears on those results, not in the `read` tool description. It keeps the requested range.

- Only `:transcript` asks a model to transcribe. One read covers at most 20 minutes, including when the header omits the duration. Longer recordings need separate clip reads. Direct links ending in an audio or video extension work too.
- Uses `main`'s `AudioContent` and MP3 conversion. No provider, catalog or generated model changes.
- Shares routing, timeout, offline mode, cost cap and usage journal with image questions. `auto` can send audio to another provider. `images.questionRouting: active` restricts it to the current model and fails if it can't listen.
- A track peaking below -60 dB is treated as silent without a request. Very quiet speech can be missed and background noise can still lead to invented words.

Related: #22867 (speech only, not general audio or video questions). Supersedes #13826.

## Testing

`omp -p`, same synthetic MP3 and question, at most two `read` calls. The recording corrects a gate and time, gives a ticket color and includes a beep. No selector specified.

| Model | `main` | This PR |
|---|---|---|
| GPT-6.3 Astra on Codex | West, 9:50, violet, beep | Same, direct audio |
| Claude Opus 5.6 | Could not answer | Read the file, then `:transcript` via Astra. West, 9:50, violet. Said it couldn't tell what sound played. |

With `:transcript` in the tool description, Astra chose it and missed the beep. That's why the PR leaves the description alone. These are individual runs, not an accuracy benchmark.

`bun test packages/coding-agent/test/audio-video-understanding.test.ts` covers clip bounds, timestamps, silence, overlong input and no eligible model. Across that suite and the related media, image, paste and CLI suites: 87 passed, 1 skipped. Coding-agent type check, targeted lint and format passed. Full `bun check` not run; no Rust changes.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
