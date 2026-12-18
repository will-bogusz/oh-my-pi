## What

Once my Codex weekly allowance ran out, omp kept going on purchased credits without showing it anywhere; this brings the credit balance, and whether credits are paying, into the usage report and onto the usage screens.

Codex usage reports now carry the account's purchased credits: the exact balance, whether credits are paying for requests right now, and what stops them (an overage cap or the spend control), kept apart from saved resets.

| Surface | main | this PR |
|---|---|---|
| `omp usage`, ACP `/usage` | nothing about credits | `4,120.36 credits · paying for requests` beside the account, or `12 credits · overage cap reached` |
| `/usage` card and details | nothing | the accounts credits pay for or a cap stops (card); credits per account (details) |
| Status line `usage` segment | `7d 100%`, no hint the account still works | the balance, while credits pay for the active account |
| `omp usage --json`, broker and gateway `/v1/usage` | credits only inside `raw`, which all three drop | `credits` on the report |

<img width="1480" alt="Status line before and after: the credit balance appears while credits pay" src="https://github.com/user-attachments/assets/3ed91922-e3a2-4fee-aed1-b1cb4fc7737c" />

<img width="1880" alt="/usage card before and after" src="https://github.com/user-attachments/assets/bec91670-640e-4ef4-9aa3-c2d377cfc38c" />

<details><summary>/usage details, and the report field</summary>

<img width="1915" alt="/usage details before and after" src="https://github.com/user-attachments/assets/95837f44-0a68-4f02-8f40-17d15952e7c7" />

```ts
credits?: {
  balance: string | null;            // Codex's decimal string; null = not reported, never 0
  unit: "credits";
  funding: "included" | "credits" | "blocked" | "unknown";
  hasCredits?: boolean; unlimited?: boolean;
  overageLimitReached?: boolean; spendCapReached?: boolean;
  includedUsageAllowed?: boolean;    // rate_limit.allowed, before credits
}
```

</details>

Non-goals: account selection and routing are unchanged, and other providers are untouched. The one call for a maintainer is the `credits` shape above, which joins the broker wire contract.

## Why

omp already keeps a plan-exhausted Codex account usable while credits fund it, but the `credits` block lived only in `raw`, which the usage cache, the broker and `--json` strip. Nothing could say credits were paying, and callers saw only the verdict that override had already rewritten to "allowed".

- The provider decides `funding` with the same check as that override: only allowance exhaustion is funded, so a refusal for another reason, or a spend cap with no headroom and no verdict, reads `blocked`. Consumers read one field instead of rebuilding the rule.
- Credit-billed workspace seats have no included allowance, so they read `credits` until their spend cap stops them.
- The card and status line show credits only where they pay or a cap stops them, and the status line only for the active account's plan meter (not Spark).
- The Codex usage cache version moves to 2 so reports cached without `credits` refetch.

If Codex renames these fields, `credits` stops appearing and nothing else changes.

This carries #14795, stalled in conflicts, with its author credited: its field name, shape and review fixes, plus the funding verdict and the display. Related: #20473.

## Testing

Live, with no real account or model request: `omp` from `main` and from this branch, each with an isolated agent dir and two fake Codex logins, all HTTPS through a mitmproxy fixture serving `/wham/usage` for a Pro account at 100% weekly with credits and a Team account at 100% with none.

- `omp usage --json`: no `credits` on `main`; on the branch the exact `"4120.3600000000"`.
- Branch `auth-broker serve` and `auth-gateway serve`: `/v1/usage` carries `credits` without `raw`; a `main` client against that broker still validates it.
- `/usage` in Tern (screenshots), in a plain-terminal PTY and over ACP, plus the status line, each show the credits.
- `bun test` on the Codex usage, broker wire, gateway, usage cache, `usage-cli`, status-line and `/usage` dashboard tests: 277 pass; with the display change reverted, the new CLI and status-line cases fail.
- `oxlint` and `oxfmt --check` pass; `bun run check:types` reports only the `session-move-notice.ts` error `main` has, so `bun check` stays unticked.

Review first: `parseCredits` and `creditFunding` in `usage/openai-codex.ts`, then `summarizeUsageCredits` in `session/usage-display.ts`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
