## What

I fixed the `omp-rpc` SDK tests because they had fallen behind what omp sends, so on `main` they failed or didn't compile.

The Rust and Python `omp-rpc` test suites pass again, and so do the Rust and Go smoke tests that run a real omp. Only tests change; the clients and the RPC protocol are the same as on `main`.

| Test | On `main` | Change |
|---|---|---|
| Rust `tests/smoke.rs` | does not compile, so `cargo test` fails for the whole crate | its `match` on `UserContent` handles `Audio` |
| Python `test_protocol.py` | fails with `cache_warming_end.method is required` | the sample event carries `method` |
| Rust `smoke_scripted_model`, Go `TestSmokeModel` | expect `1:note body` from a host URI read, omp returns `note body` | they expect `note body` |

## Why

Each test fell behind a deliberate change in omp, and no CI job runs the SDK suites, so nothing reported it:

- `70a428cdf55` added audio to user messages. The smoke test's `match` lists every kind of content, so it stopped compiling.
- `0501d518bdf` added a required `method` to the cache warming events. omp always sends it, so the Python client is right to require it and the sample was out of date.
- `f45b353eba5` made `sloppy` the default edit mode. The `1:` prefix belongs to `hashline` mode, where edits refer to lines by number, so a read no longer has it by default.

Running these suites in CI is not part of this PR.

Related: #21198, a Python lint change that adds the same `method` line.

## Testing

| Suite | `main` | This PR |
|---|---|---|
| Rust, `cargo test -- --include-ignored` (Linux) | compile error `E0004` in `smoke.rs` | 66 passed, both smoke tests among them |
| Python, `python3 -m pytest sdk/python/omp-rpc/tests` (macOS) | 1 failed, 113 passed | 113 passed |
| Go, `OMP_RPC_SMOKE=1 go test -run Smoke ./...` (macOS) | `TestSmokeModel` fails | 2 passed |

- For the read prefix, the Rust smoke test was run on both sides of `f45b353eba5`: the parent returns `1:note body` under a file header, the commit returns `note body`. On this branch, `PI_EDIT_VARIANT=hashline` brings the prefix back.
- A plain `cargo test` skips the Rust smoke tests. `smoke_real_server` calls no model, but omp needs some provider configured to start, so it ran with a placeholder `ANTHROPIC_API_KEY`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
