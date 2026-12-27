## What

I fixed `read` rejecting a clip that starts at zero because the shorter clip it suggests for a long recording, `:0-1200`, gave the agent a line-number error instead of audio.

| File on disk | `main` | This PR |
|---|---|---|
| `brief.mp3:0-7` | `Line selector 0 is invalid` | first seven seconds of audio |
| `tone.wav:0:30-1:00` | same error | audio from 30 to 60 seconds |
| `clip.mp4:1:00` | same error | frame at 60 seconds |

## Why

Before checking for a binary view, `read` tried to parse a line range. For a timestamp the last `:00` looked like a line number, with the rest still stuck to the filename. The binary view now uses the same parsed selector as the rest of the file read, after media times are resolved. A literal filename still wins. This doesn't change `local://` URL handling.

## Testing

- In `omp -p` on GPT-6.3 Astra through Codex, asked for `brief.mp3:0-7` on a 23-second synthetic recording. On `main` the read failed. Here Astra reported the first sentence and beep, not the correction after 8 seconds.
- On Claude Opus 5.6 the same read changed from the line error to metadata and the notice that the model takes no audio.
- Ran `ReadTool` on 130-second WAV and MP4 files with both model configurations. Five of ten selectors hit the line error on each on `main`, none here. `tone.wav:1:30-2:05` still gave Astra 90 to 125 seconds.
- `bun test packages/coding-agent/test/{audio-video-understanding,tools/read-video}.test.ts`: 13 passed. The coding-agent type check, targeted lint and formatting passed. Full `bun check` not run; no Rust changes.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
