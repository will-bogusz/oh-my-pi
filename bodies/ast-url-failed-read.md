## What

Mined from session history, related to AST search failed fetch appearing as valid/successful but empty. Our AST search for a missing source file now reports the HTTP failure rather than `No matches found`.

## Why

A failed download and a valid empty file both provided zero bytes to the parser. The URL materializer now rejects failed and blocked fetches before writing a search target, using the same distinction as text search. Its error omits the query string and URL credentials. A successful empty response is still searchable.

## Testing

On main a loopback 404 returned zero matches alone. Alongside a file containing a hit, the result showed the hit and counted both files as searched. Both calls now report the fetch failure. A bot wall failed too, while 204 and empty 200 responses returned zero matches. Also checked a URL without a scheme: the error keeps the port and raw selector but omits user info.

`bun test packages/coding-agent/test/tools/{search-url-paths,grep-url-selectors,fetch-raw-mode}.test.ts`.

Ran focused checks rather than the full workspace `bun check`. Changelog attribution follows PR creation.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
