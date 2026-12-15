## What

I wanted to be able to tell which agent clicked without putting a name tag next to the cursor, so I used the same colours you see in the agent hub.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/1bc4ee72-ea94-4b95-afc1-d9f77b4ae201">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/22afd1d4-557c-4514-8bfe-2ebdd4d3eb19">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/260ad256-7d37-4576-b278-c91e51397e96">
  <source width="440" srcset="https://github.com/user-attachments/assets/30925905-79dc-47d1-bd56-5ef94abc0432">
  <img width="455" alt="Before, every cursor used cyan. With the built-in dark theme the main cursor uses amber and three subagents use blue, green and yellow, on the heel and the click ring." src="https://github.com/user-attachments/assets/260ad256-7d37-4576-b278-c91e51397e96" />
</picture>

Only the heel and click ring change. Main uses the theme accent. Each subagent gets its task card colour, not a colour assigned to its role.

## Why

A desktop session can outlive a theme switch. The next computer run that can move the cursor picks up the new colour. Read-only runs, capability checks and calls with the cursor off don't allocate an agent colour or reset an existing cursor.

The choice here is whether to use the theme by default. I'd reuse the palette from #18987 rather than add a cursor setting. Native callers that don't set a colour still get cyan.

## Testing

On a private X11 display I ran the computer tool for Main and three subagents without a model. All four heel colours matched the hub pixel for pixel. Switching the same Main worker to the light theme changed the next click from amber to `#436868`. With the cursor off nothing appeared.

The figure uses the macOS cursor view rendered offscreen. Windows shares the X11 sprite renderer. I didn't run the theme switch on Windows.

All 21 native cursor tests passed. The new case in `packages/coding-agent/test/tools/computer.test.ts` passed and failed with the change reverted. Package typechecks still hit the same `session-move-notice.ts` error as `main`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
