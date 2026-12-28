## What

I made the Chrome extension clear "omp is working" from a page when the chat finishes, even if you closed the side panel meanwhile, because the page went on saying it until you closed the tab.

| you ask in the side panel, close it, and the chat finishes | `main` | this PR |
|---|---|---|
| the page | still shows the edge and "omp is working" with a Stop button | clean |
| opening the panel again | does not clear it | nothing to clear |
| the extension's own updates, once that chat has ended | never happen while the tab is open | happen at once |

While the chat still has work to do, nothing changes: the tag and its Stop button stay on the page with the panel closed, also between the turns of a `/loop`.

## Why

Only the panel that put the tag on a page ever took it off. Closing the panel mid-turn left nobody to do it, and a reopened panel does not know what an earlier one showed. The extension also counts such a tab as work in progress, and it never updates itself during work.

The extension's worker already runs the chat, so it now takes over for a closed panel. It clears the tag once the chat reports `session_settled`, meaning no turn is running and nothing is left that could start one, or once the chat's process exits. A question the chat is waiting on you to answer keeps the tag. If panels in two windows show the same tab, the last one to close decides.

- **A terminal session attached to the panel** has its tag cleared as soon as the last panel showing it closes. The worker does not hear from that session, and the tag's Stop button could not reach it. Switching the panel to another chat already does the same.
- **Not changed:** the extension still does not update while a side-panel chat is open, even an idle one. That is deliberate on `main`, since an update ends the chat's process. And if Chrome restarts the extension's worker itself, which ends its chats, a tag left by a closed panel still stays, as on `main`.

Related: #21820, which decides which chat a page's Stop and Open buttons reach.

## Testing

- Live in Chromium on Linux with the real extension, its native host and an `omp --mode rpc` chat on a scripted model. The panel is closed mid-turn and the turn then finishes. On `main` the page still says "omp is working" 4 s later, after the panel is reopened, and after the chat's process has ended, 5 of 5 runs. With this branch it is clear at each point, 5 of 5.
- The same with `/loop 3`: the tag is there during the second turn on both, 3 of 3 runs each. After the last turn it stays on `main` and clears here, 3 of 3 each.
- In the same setup, a newer extension build waits while a turn runs, while the panel is open and while an idle chat is open, on `main` and here. With no chat it is picked up within 2 s on both.
- One test drives the worker through a loop's turns with the panel closed, beside a terminal session shown by two panels that close one after the other. It fails without the change (`browser-relay-background-bootstrap.test.ts`).

Not run: Chrome on macOS or Windows. The change is in extension code that is the same on all three.

Review first: `worker/panel-activity.ts`, then the `setActivity` call in `panel/app.tsx`, which now names its chat.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
