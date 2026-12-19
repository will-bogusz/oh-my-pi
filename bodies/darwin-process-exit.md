## What

Mined from session history, related to macOS shell operating differently than Bash for failure branch with exit 256. Our embedded shell now sees an external exit of 256 as 0 and 264 as 8, including before it chooses the next command.

## Why

On macOS, `waitid` can report more than the eight bits the shell gets from `waitpid`. Masking only the final tool result would leave `&&`, `PIPESTATUS` and background `wait` using the wrong value. Only normal exits change, not signals.

## Testing

Ran this on macOS under both the embedded shell and `/bin/bash`:

```bash
/usr/bin/awk 'BEGIN {exit 256}' && echo ok; /usr/bin/awk 'BEGIN {exit 264}' & wait $!
```

Before: no output, status 264. After: `ok`, status 8, as in Bash. Across seven comparisons with Bash, mismatches fell from four to zero, including a pipeline and foreground and background SIGTERM controls.

`cargo nextest run -p omp-shell --lib -E 'test(process_control::)'` (40 passed on macOS).

Ran focused checks rather than the full workspace `bun check`. Changelog attribution follows PR creation.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
