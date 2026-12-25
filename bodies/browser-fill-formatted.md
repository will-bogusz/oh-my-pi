## What

I made `tab.fill` and `tab.type` accept a field that only reformats what was typed, because the agent was told a card number failed when it was sitting in the box.

The call said "the field did not retain the requested value" and the rest of the cell never ran. Now it succeeds and prints the value as the page shows it.

| Asked for | The page shows | `main` | This PR |
|---|---|---|---|
| `4242424242424242` | `4242 4242 4242 4242` | error | ok, prints it |
| `415-555-0123` | `(415) 555-0123` | error | ok, prints it |
| `1234.5` | `$1,234.50` | error | ok, prints it |
| `1234.5` | `R$ 1.234,50` | error | ok, prints it |
| `save10` | `SAVE10` | error | ok, prints it |
| `1000` | `10.00` | error | error |
| `70000.00` | `7,000,000` | error | error |
| `50.00` | `(50.00)` | error | error |
| `4155550123` | `+41 55 550 12 3` | error | error |
| `12/2026` | `12/20/26` | error | error |

**The rule:** every letter and digit asked for is still there in order, with the sign and decimal point where they were. The page may only add or restyle separators, change letter case, add a currency or percent sign, or add zeros that leave the number equal (`.5` to `0.50`).

It covers `fill` and `type` on a tab, an element handle and a frame. Password, number and URL inputs, text areas, and typing onto text already in a field keep the exact check. Email inputs allow a change of case only.

## Why

The check came in with #21141, so a page that refuses or reverts input is no longer reported as a success. That still holds. But the error also reached fields that had taken the value, and an agent that believes it types again into a payment form.

Decisions:

- **Digits asked for with separators keep their groups.** That refuses `12/20/26` above, and also the harmless `+1 4155550123` shown as `+1 415 555 0123`.
- **A lone point before three digits is a decimal point; a lone comma groups.** `1234` shown as `1.234` stays an error. Shown as `1,234` it passes, which is wrong in a decimal-comma field that shifts digits into three decimals. Refusing it would break every US amount field.
- **An accepted value is printed unless it holds a configured secret.** This includes a value the cell read from a file, which `main`'s error never showed.
- **A custom element gets the value asked for.** When its form value did not follow the visible input, omp sets it to `1234567`, not `1,234,567`. If only the letter case changed, it gets the text shown.

Still an error: a page that drops something it was given (`1234.50` shown as `1,234.5`) or adds a digit (`+1` before a US number, `5/28` padded to `05/28`).

## Testing

A local page with Cleave, IMask, AutoNumeric, react-number-format, react-phone-input-2, libphonenumber and hand-written fields:

| | Value kept | Something added, moved or lost |
|---|---|---|
| `tab.fill`, managed Chromium, `main` | 1 of 25 pass | 21 of 21 refused |
| `tab.fill`, managed Chromium, this PR | 25 of 25 pass | 21 of 21 refused |
| `tab.fill`, relay extension in a disposable Chromium, this PR | 25 of 25 pass | 21 of 21 refused |

`tab.type` passed 24 of the 25 cases where the field kept the value, against 1 on `main`. The other is AutoNumeric, which puts `$` in the field on focus, so typing counts as adding to text already there. Handles and frames were run on a card field.

The two new tests fail on `main`'s source and pass here: `bun test test/tools/browser-interactions.test.ts test/tools/browser-forms.test.ts -t 'only formatted|asked for, not'`.

Tern and omp's WebKit tabs do not run this check and are unchanged.

Review first: `isFormattedValue` in `field-format.ts`, which holds the whole rule.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
