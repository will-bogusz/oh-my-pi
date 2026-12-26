## What

I fixed the prompt that discovers a stored login was revoked, because omp could answer it with "No API key found" while another signed-in account was working fine.

It took two logins for one provider, with the revoked one stored first. The same omp session on `main` and here:

| When the revoked login is discovered | `main` | This PR |
|---|---|---|
| Two accounts, next prompt | `No API key found for anthropic. Use /login…`; sending it again works | the working account answers |
| Two accounts, first prompt after starting omp | same error | the working account answers |
| Three accounts, next prompt | the third account answers, skipping the second | the second account answers |
| Two accounts and `ANTHROPIC_API_KEY`, between two calls of a turn | one call goes to the API key | the working account answers |
| Session limited to accounts 1 and 2, account 3 outside its pool | account 3 is used | account 2 is used |

The session need not be using the revoked login: every resolve renews expired logins of that provider, so any revoked one stored earlier can trigger this. With the revoked login stored last, `main` already works.

## Why

omp lines up the accounts it may use by their position in the stored list. When a login's refresh comes back `invalid_grant`, that login is taken off the list and everything after it moves up one. The accounts still waiting to be tried kept their old positions, so the next one pointed past the end or at its neighbour.

Selection already remembers each account's row id, and uses it to check for blocks. Now it also looks the position up by that id right before trying an account, and skips an account that is gone. That covers several revoked logins at once, and an auth broker that has dropped a login since the client last looked, which failed the same way.

I did not simply select again when no key comes back: the three-account case gets a key on `main`, just from the wrong account. The order accounts are tried in does not change.

## Testing

- The table's prompts ran in `omp --mode rpc` against a local stand-in for Anthropic that rejects one login's refresh token. The limited session was run through the key lookup a request uses.
- `keeps the request on its account when an earlier login turns out to be revoked` gets the third account's token with the source change reverted.
- A client of a real local broker, whose first login the broker had just dropped, got no key on `main` with two accounts and the wrong account with three. Here it gets the second account both times.
- 600 random sequences of usage changes, limits, 401s, pins and idle gaps were served by the same accounts on `main` and here.
- The `packages/ai` auth, usage and OAuth tests pass (1,371 tests): `bun test test/auth-storage-oauth-refresh-race.test.ts` in `packages/ai` runs the new one.

Not run: the Rust half of `bun check`, since no Rust changed. `bun run check:ts` passes.

Review first: the three lines at the top of the candidate loop in `resolveOAuth` (`select.ts`).

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
