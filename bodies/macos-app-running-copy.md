## What

I made `computer.apps.open()` pick the copy of an app that's already running, because Discord keeps extra copies of itself on my Mac and opening it by name was getting refused.

On macOS, `computer.apps.open()` with an app's name or ID now opens the running copy when several copies of that app are installed and exactly one is running. `main` throws `InvalidTarget: application "…" is ambiguous`.

Copies count as one app only when they share an ID. Two running copies, no running copy, a running copy that is not an `.app`, or a different regular app with the same name still ask for a path.

## Why

Discord's updater runs the app from its own folder while the copy in `/Applications` stays idle, so on a Mac in that state every open by name or ID is refused, and the agent has to retry with one of the paths. The running copy is the one the user is in, and choosing it launches nothing new.

## Testing

Two copies of a small test app on macOS, one in `~/Applications` and one running from another folder, opened by name and by ID: `main` refused both, this PR returned the running copy's process and window for both.

`the_only_running_copy_of_an_app_is_the_one_named` fails with the choice removed, and covers the ties that still need a path. The 35 tests matching `applications` in `omp-natives` pass (`cargo nextest run -p omp-natives -E 'test(applications)'`).

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
