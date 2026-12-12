## What

I wanted a checkbox with a long label to still say whether it's checked when the model prints `tab.observe()`.

A printed observation shows each element on one line, and eval output cuts every line at `tools.outputMaxColumns` (768 bytes by default). The states (`checked=false`, `required`, `disabled`) came last on the line, so a paragraph-long label or a long text-area value pushed them past the cut. They now come right after the role:

| | printed line for a checkbox with a 2,000-character label |
|---|---|
| `main` | `[1] checkbox "I agree to the terms. Lorem ipsum … con…` (cut at 766 characters, `checked=false` lost) |
| this PR | `[1] checkbox checked=false "I agree to the terms. Lorem ipsum … con…` |

Every row with states changes order the same way, whatever the label's length or script and whatever the cap; no text is shortened, and the returned observation (`.elements`) is unchanged. A cap with no room for the id, role and states plus the cut's `…` still cuts into the states.

## Why

The states are the part of the line the model acts on, and the cut fell on them because they came last. I also tried shortening long names with a count of what was cut: the printer cannot see the session's cap, measures characters where the cap counts UTF-8 bytes (two 200-character CJK fields still overflowed), and it rewrote rows that already fit. One fixed order needs neither.

## Testing

Headless Chromium on this Mac, one eval cell `print(await tab.observe())` on a page with a checkbox labelled with 2,000 characters, a required text area holding 1,280 characters, and a short checked checkbox, at the default cap, once on `main` and once on this branch:

| element | `main` | this PR |
|---|---|---|
| long-label checkbox | `[1] checkbox "I agree…` cut at 766, no states | `[1] checkbox checked=false "I agree…` cut at 766 |
| long text area | `[2] textbox "Notes" value="Long…` cut at 766, no states | `[2] textbox required multiline "Notes" value="Long…` cut at 766 |
| short checkbox | `[3] checkbox "Short" checked=true` | `[3] checkbox checked=true "Short"` |

```sh
bun test packages/coding-agent/test/eval/browser-prelude-facade.test.ts
```

A new case prints a short checkbox, a 2,000-character ASCII label and a text area with 210-character CJK name and value at the test session's 256-byte cap, and checks each line starts with its states; it fails with the prelude change reverted. The existing print-form row with states is updated to the new order, and the same test still checks that the observation's JSON is unchanged.

Not run: WebKit and Tern observations go through the same printer and were not run separately. Python cells print the observation as a dict, which this does not touch.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
