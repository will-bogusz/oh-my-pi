## What

I capped the two page caches in the browser profiles omp keeps between sessions at 100 MB each, because Chromium sizes them from free disk space and omp keeps a separate profile for every project and every `app` browser.

After browsing the same 48 sites six times, a project's profile was 1,069 MB before and 412 MB now.

| Sites revisited in one project | Profile before → now | Page load, change per page (95% interval) |
|---|---|---|
| 8 | 189 → 182 MB | −8 ms (−100 to 66) |
| 16 | 269 → 257 MB | −59 ms (−156 to 10) |
| 48 | 1,069 → 412 MB | **+180 ms** (65 to 337) |

**Cost:** the last row, where the median page went from 612 to 702 ms. Someone who keeps cycling through more sites than 100 MB holds downloads some of them again.

**Logins stay.** On a 1 GB profile signed in with `main`, the cookie, local storage, IndexedDB, cache storage and service worker all survived the switch. An existing 1 GB profile falls to 634 MB when the browser first starts, and to about 417 MB after browsing eight sites.

## Why

Nothing in omp limits or removes these profiles. On one Mac, the 16 profiles I could match to a project (11 projects) held 3.0 GB, and 74% of it was these two caches: downloaded responses (983 MB) and compiled scripts (1,257 MB). Another 529 small profiles held 2.1 GB, which this does not reduce. #15347 lists 693 MB of omp browser profiles on a Windows machine.

- `KEPT_PROFILE_CACHE_ARG` in `attach.ts` is Chromium's own `--disk-cache-size` switch, which limits each of the two caches separately.
- It goes to both browsers whose profile omp keeps: the project's shared one, and a Chromium opened from an `app` path. A caller's own `--disk-cache-size` wins, and a caller's own `--user-data-dir` or `--disk-cache-dir` is never capped.

**Why 100 MB:** 50 MB leaves a smaller profile (328 MB in the last row) but trended slower at 16 sites (+102 ms, −5 to 252). On that Mac, 100 MB would shrink 5 of the 16 profiles and leave the rest as they are.

**Not covered:** Chromium's own component downloads, and removing profiles of deleted projects. The profile folder is named by a hash and records no path, so omp cannot tell which project it belonged to.

## Testing

- `browser-attach.test.ts` and `browser-launch.test.ts` cover the cap for both browsers and a caller's own cache size or folder. Both fail with `src/` reverted.
- Sizes and load times: Chrome 159 on Linux with omp's own launch arguments, real sites, Chrome restarted each round. Two or three warm-up rounds, then 4 to 6 timed rounds per arm in rotated order.
- The login check ran through `omp -p`, `main` first and then this branch on the same profile.
- macOS had one run, on a throwaway profile: after fetching 180 MB of cacheable files the response cache stopped at 90.5 MB, and 150 MB of cache storage and 5 MB of IndexedDB were untouched. Windows was not run.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
