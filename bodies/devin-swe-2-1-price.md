## What

Devin's model list carries no token price for SWE-2.1, so omp's session cost estimate read standard SWE-2.1 turns as $0; I gave it Devin's published price the same way SWE-2 already gets one.

Devin reports no token rate on any standard SWE-2.1 uid (`swe-2-1`, `swe-2-1-low` … `swe-2-1-max`), and omp fills a missing rate from a catalog card, which SWE-2.1 did not have. Devin's [models page](https://docs.devin.ai/desktop/models): "SWE-2.1 costs $0.50/1M input, $2.50/1M output, and $0.05/1M cache reads through January 30, 2027 (Pacific time). List pricing ($2.00 input, $10.00 output, and $0.20 cache reads per million tokens) applies afterward."

| SWE-2.1 cost estimate, per 1M tokens (input / output / cache read) | main | this PR |
|---|---|---|
| through 2027-01-30 Pacific | $0 / $0 / $0 | $0.50 / $2.50 / $0.05 |
| from 2027-01-31 08:00 UTC | $0 / $0 / $0 | $2.00 / $10.00 / $0.20 |
| SWE-2.1 Ultrafast (`/fast`), priced by Devin's list | $5 / $25 / $0.50 | unchanged |

The card applies only while Devin reports no rate for the row; a rate Devin does report, such as an account-specific one, stays as reported.

## Why

The change is one card in `packages/catalog/src/compat/rules/providers/devin.kdl`, beside SWE-2's and the same shape: a `cost-fallback` with the published price and a dated `list-price`. `rules.json` is regenerated. The effort uids are listed next to the logical id because a row that arrives without family metadata keeps its raw uid.

Non-goal: self-serve plans run SWE-2.1 free through 2026-12-08 Pacific, and the estimate does not model that offer. SWE-2 and SWE-2 Flash have the same kind of offer and their cards already carry the published token price through it; the comment above the cards now names SWE-2.1's date. Ultrafast gets no card because Devin's list reports its price.

Maintenance: when Devin changes the price or the end date, the card's numbers or `effective-from` change; a stale card shows as an estimate that disagrees with the models page.

Related: #18332, #19601.

## Testing

- `bun test packages/catalog/test/devin-discovery.test.ts`: the SWE-2 family pricing test gains a SWE-2.1 row (the logical id and a raw `swe-2-1-xhigh` uid) checking the promo price now, one millisecond before the cutoff, and list at the cutoff. With the card removed it fails on `swe-2-1`: input, output and cache read all read 0.
- Today's Devin model list, saved and rendered through discovery on main and on this branch: the SWE-2.1 row goes from `$0/0/0/0` to `$0.5/2.5/0.05/0`, its `/fast` lane stays `$5/25/0.5/0`, and the other 57 rows are identical. In that list all six SWE-2.1 Ultrafast uids carry a price and no standard SWE-2.1 uid does.
- One live `omp -p --mode json --model devin/swe-2-1:low` turn each way: main reported 6,592 input / 48 output tokens at $0; this branch reported 6,592 / 31 at $0.003374 (6,592 × $0.50/M + 31 × $2.50/M).

---

- [ ] `bun check` passes
- [ ] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
