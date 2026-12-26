## What

I moved the macOS SDK pin to 27.3 because Apple deleted the 27.2 package it pointed at, and added the Internet Archive's copy as a second download so the next deletion doesn't break the build again.

From empty caches on Linux, fetching `@macos_sdk` goes from `403 Forbidden` to a working SDK in 18 s.

- `_URL` in `sdk.bzl` becomes `_URLS`: Apple first, then the archive's capture of the same URL. One `_SHA256` covers both, so the archive can only serve Apple's exact bytes.
- The bump instructions say how to find or request a capture. The remaining edits are version mentions.

## Why

Every macOS binary is cross-built on Linux against this SDK, so without the package neither `natives-darwin-arm64` nor `natives-darwin-x64` builds, and `release_binary` needs both. `main` is still green, most likely because the `omp-ci` template has the old package cached. Its warm-up fetches the SDK too, so the next rebuild of the template (for a new Bun, Rust or Bazel version) fails, as does a macOS cross-build on any Linux machine without that cache.

This is the second time. Apple's update catalog lists one 27.x package at a time, and archived copies of the catalog show each one gone once its successor was out:

| Pinned SDK | Replaced by | Apple's URL today | Archive's copy matches the pinned hash |
|---|---|---|---|
| 27.0 | 27.2, posted Oct 29 | 403 | yes |
| 27.2 (`main`) | 27.3, posted Dec 14 | 403 | yes |
| 27.3 (this PR) | | 200 | yes |

344821012c0 fixed the first one by moving the pin alone, which lasts until Apple's next release. nixpkgs lists the same two sources for its Apple SDKs. I left out reading the newest URL from the catalog, since the SDK would then change without a commit.

**Cost:** the archive is slower (2 to 3 minutes against 18 s) and is used only when Apple's URL fails. A bump now needs a capture as well as the new URL. Until `omp-ci` is rebuilt after the merge, each macOS cross-build job downloads the 70 MB package. The first one on `main` also recompiles the macOS addons, since every macOS compile takes the SDK as an input.

## Testing

`bazel fetch --repo=@macos_sdk` with Bazel 9.2.0 on Linux x64, with empty output, repository and repo contents caches each time:

| Tree | Result |
|---|---|
| `main` | fails, `GET returned 403 Forbidden` |
| this PR | `MacOSX27.3.sdk` from Apple |
| this PR, Apple's URL altered to miss | `MacOSX27.3.sdk` from the archive |
| `main`'s 27.2 pin plus its archive copy | Apple's 403, then `MacOSX27.2.sdk` from the archive |

On the same machine, whose repository cache has no 27.2 package, `bazel build --nobuild` of both macOS addons on `main` stops in analysis with that 403. With this PR `natives-darwin-x64` builds in full. `natives-darwin-arm64` was built on another branch, which also changes macOS screen capture, from the same 27.3 URL and hash; it loads on macOS 26.1. Both are stamped SDK 27.3, minimum macOS 12.0.

`bun scripts/gen-bazel-lock.ts --check` passes. Not run: the `omp-ci` template build, which needs the CI team's key.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
