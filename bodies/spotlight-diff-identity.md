## What

Mined from session history, related to spotlight shortening Git diffs putting changes under the wrong filename. In our two-file patch, a change to `queue.ts` appeared under `cache.ts`. Spotlight now keeps a selected change with its own Git header, including both names of a rename.

## Why

The line picker could pay for a hunk without paying for its filename. Keeping every header would crowd out the changes. Instead the window counts a file's header when it selects a line from that file, even if an earlier call showed the header. The original diff is still available in full. This targets standard `diff --git` sections, not arbitrary patch fragments.

## Testing

Ran a real Git diff through the shaper with eight fixed scoring and input variants. Seven showed the changed line under another file on main, none did after the fix. All eight kept the line. The multi-file views cost 4–31 extra tokens. Also exercised a rename without hunks, a repeated header above a new change, and a following command's output under budget pressure.

`bun test packages/coding-agent/test/spotlight/{shape,wire}.test.ts`.

Ran focused checks rather than the full workspace `bun check`. Changelog attribution follows PR creation.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
