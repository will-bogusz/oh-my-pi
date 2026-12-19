## What

Mined from session history, related to replacemant target unrelated miss and a more useful/performant recommendation. In our reproduction a failed search for `新規作成` suggested replacing the box border `┌──────┐`. The edit now declines to offer a ready-to-run retry for that match.

## Why

The distance counts character edits but the score divided by UTF-8 bytes. For three-byte characters a completely different line could score better than the cutoff. Both whole lines and shorter spans now use character counts. This changes the suggestion after a miss, not which edits are applied automatically.

## Testing

Replayed 43 edits with the released and rebuilt macOS addons. The first edit had the same on-disk result in all 43. With three unrelated Unicode lines beside a one-character typo in a larger line, the suggested retry now fixes the typo and leaves the other lines alone. This is a correctness check, not a timing claim.

`cargo nextest run -p omp-edit --test sloppy` (28 passed), including the border case and resubmitting a genuine near match.

Ran focused checks rather than the full workspace `bun check`. Changelog attribution follows PR creation.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
