## What


I made `commit.draft()` stop when it can't tell which repository is meant, because omp could commit unfinished edits to the wrong one.

An agent asked to commit in a second repository could commit the user's own unfinished edit in the session's repository instead. This happened when its eval cell changed directory and then called `commit.draft()`, which ignored the move without saying so. The draft is now refused when the two directories lead to different repositories, and the error names both.

Same result in Python (`os.chdir`) and JavaScript (`process.chdir`):

| The cell runs `chdir`, then `commit.draft()` | `main` | this PR |
|---|---|---|
| into another repository, a subdirectory of one, or a worktree | drafts the session's repository, no warning | refused: names both, asks for an absolute `repo` |
| the same, with a relative `repo` that means another repository from there | resolved from the session directory, no warning | refused the same way |
| into a repository, when the session directory is not in one | `Not inside a git repository` | refused: names the one it is in |
| within the session's repository, or to a directory in no repository | drafts the session's repository | unchanged |
| anywhere, with an absolute `repo` | drafts that repository | unchanged |

`repo` still defaults to the session directory's repository, as documented.

**The one decision:** refuse, or keep drafting the session's repository silently. Refusing means some calls that succeeded on `main` now need an absolute `repo`.

## Why

The wrong draft names a commit and a branch, not a path, so it looks normal. The agent's change is missing from it, so the agent selects what is there: the user's work.

- **Why not draft where the cell is?** I built that first. Overlapping cells share one process, so a cell that never moved could silently draft the repository another cell had moved to.
- **Cost:** a retry, also for a cell that never moved while an overlapping one did. In the runs below, six of eight refused agents succeeded on the second try and two stopped.
- **Not covered:** an agent that forgets `repo` and never changes directory. Also, a second Python cell resets the directory under a waiting one that had moved, whose draft is then the session's, as on `main`.

Related: #23375 suggests a `take()` call when a draft selects nothing, as a wrong-repository draft sometimes does.

Review first: the `draft` action in `commit/selective/prelude-definition.ts`, then `__omp_process_cwd__` in `eval/js/worker-core.ts`, which exists only where cells own the process directory.

## Testing

- The new test expects the refusal to name both repositories, and an absolute `repo` to work. It fails on `main` in both languages and passes here: `PI_PYTHON_INTEGRATION=1 bun test packages/coding-agent/test/commit-selective-prelude.test.ts`
- A script ran every row of the table through the real kernels in both languages. Overlapping cells were run in each order; only the Python case under *Not covered* still drafts silently.
- Short agent runs (Haiku 5.5 and GPT-6.1 Sol, low effort) were asked to commit one line in a second repository. The session's repository held an unfinished edit to a file of the same name. Of 12 runs per side, these drafted after a `chdir` without `repo`:

| | `main` | this PR |
|---|---|---|
| told to change directory: wrong commit / right commit / no commit | 3 / 2 / 1 of 6 | 0 / 3 / 2 of 5 |
| not told to: wrong commit / right commit / no commit | 3 / 0 / 0 of 3 | 0 / 3 / 0 of 3 |

All wrong commits were Haiku's. The two here without a commit were GPT-6.1 Sol's, and both reported the refusal. An earlier revision's runs included one wrong commit without any `chdir`, the first case under *Not covered*.

- One symlink case in `commit-selective-flow.test.ts` and the setup of `write-journal.test.ts` fail here and on `main` alike with my local native addon.

Not run: Windows and Linux.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
