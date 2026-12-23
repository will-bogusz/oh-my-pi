## What

I fixed `omp usage clients` so a client that stays busy no longer has its old requests counted in a recent window. With one request every 3 minutes for 48 hours, the last hour now shows 21 requests instead of all 961.

The auth broker merges each client's reports into 5-minute rows. A report now merges only into a row from its own fixed 5-minute bucket, instead of any row touched in the previous 5 minutes.

| Same 961 requests over 48 h | `main` | This PR |
| --- | --- | --- |
| Rows stored | 1 | 577 |
| Last hour | 961 requests | 21 |
| Last 24 h | 961 requests | 481 |
| Last 72 h | 961 requests | 961 |

There is no schema or API change. Rows already merged on `main` keep their inflated counts in recent windows until they age out of the window, because the original request times were not stored.

## Why

Each merge also moved the row's time forward to the newest request. A client that never paused for 5 minutes kept extending one row, so every window that included its latest request included its whole history. The constant's comment already promises at most one row per 5 minutes for each client and model.

Usage history avoids this with fixed hourly buckets (`recordUsageSnapshots`), and this uses the same rule. It looks the bucket up by time range rather than comparing against the newest row, so a report that arrives late still lands in its own bucket. A late report never moves the row's time backwards.

The cost is more rows for busy clients: up to 288 a day for each combination of install, app, provider and model when reports are written one at a time. Two broker processes writing to the same database at once can each add a row for the same bucket; all-time totals stay correct, while partial-bucket summaries can differ.

## Testing

- The table comes from replaying those requests through `recordClient` and `clientSummary`, the calls behind the broker's usage endpoints, on `main`'s store code and on this branch.
- The new test in `auth-storage-usage-history.test.ts` sends a request every 3 minutes for an hour. It checks that a 30-minute summary returns 11 of the 21 requests and that requests in the same bucket still merge. With the fix reverted, the summary returns 21 and the test fails.
- A second test sends requests at minutes 4, 5 and then 1. The late one joins the first bucket, and a summary since minute 4 still counts all three.
- `omp usage clients --days 1`, run on a fresh local store seeded with the same traffic, reports 961 requests with `main`'s store code and 480 with this branch's.
- `bun run check:ts` passes, as do the auth tests in `packages/ai`. The Rust checks were not run because no Rust changed.

`bun test packages/ai/test/auth-storage-usage-history.test.ts`

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
