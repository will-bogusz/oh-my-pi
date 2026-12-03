## What

I had an agent read a GraphQL response through `tab.request(id).body` and get `{ base64 }` back, so `JSON.parse` on it threw; GraphQL and NDJSON bodies now come back as text, and so does any body whose Content-Type declares a charset and whose bytes are valid UTF-8.

| Response | `main` | This PR |
|---|---|---|
| JSON as `application/graphql; charset=UTF-8` | `{ base64 }` | string |
| NDJSON as `application/x-ndjson` | `{ base64 }` | string |
| JSON as `application/vnd.example; charset=utf-8` | `{ base64 }` | string |
| PNG bytes as `image/png; charset=utf-8` | `{ base64 }` | `{ base64 }` |
| NUL-free protobuf as `application/x-protobuf` | `{ base64 }` | `{ base64 }` |

The Chromium request log (`isTextualBody` in `tools/browser/network.ts`) and the WebKit/Tern page capture (`textual` in `tools/browser/tern/page-capture.ts`) apply the same rule. A HAR with `content: "text"` now includes these bodies too, since it keys on the same `isText`.

## Why

`request(id)` decodes a body as text only for a fixed list of types. In a month of my sessions, one agent lost several parses and a page reload to a GraphQL answer labelled `application/graphql`.

The charset rule covers vendor types the list will never name. A declared charset alone is not trusted: the bytes must also decode as strict UTF-8, so a binary body a server mislabels stays base64.

Rejected: reading any valid UTF-8 body as text. A short protobuf or CBOR message is valid UTF-8 and would turn into a string. cmux has its own body path and is unchanged.

## Testing

A new case in `test/tools/browser-network.test.ts` serves the five rows above to headless Chromium and reads each body through `request(id)`. It fails on `main` (the three text rows come back as `{ base64 }`) and the file passes 8 of 8 on the branch, 10 runs of 10.

The Tern capture has no engine test in the suite. I ran `main`'s and the branch's capture installer inside real pages on omp's WebKit host and on Chromium with the same fixtures: `main` gave base64 for every row on both engines, and the branch gave text exactly for the three text rows.

Through the tool, an agent opened a fixture page whose GraphQL answer is labelled `application/graphql; charset=UTF-8` and reported two fields from the logged body, 5 runs per side, all correct:

| | `main` | This PR |
|---|---|---|
| Haiku 5.5: runs that got base64, mean tool calls, output tokens per run | 5/5, 2.4, 567 | 0/5, 2.0, 410 |
| GPT-6.1 Sol | 5/5, 2.8, 169 | 0/5, 2.8, 158 |

Both models decode the base64 here unprompted; the mined session parsed the body directly, which is what the regression test pins.

```sh
bun test packages/coding-agent/test/tools/browser-network.test.ts
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
