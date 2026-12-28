## What

I added the saved file's real size to the browser screenshot line, because agents were cropping that file with positions from the smaller image they had been shown. On the same crop tasks, the first crop landed on the wrong part of the page in 8 of 20 runs before and in none of 20 now. The model caught those itself and cropped again, so this saves a retry rather than fixing the final file.

```diff
-Screenshot 1365x768, full size saved to ~/shots/page.png.
+Screenshot 1365x768, full size 2730x1536 saved to ~/shots/page.png.
```

**Unchanged:** the line when both sizes are the same or no full-size file is kept, and the image and file themselves.

## Why

With `browser.screenshotDir`, or a `path` or `format` on the call, omp keeps the full capture. That file is usually larger than the image the model sees when the page's scale is above 1: twice the width and height on a 2x display, and 1706x960 against 1365x768 in omp's own Chromium, which defaults to 1.25. The line gave only the smaller size. The `computer` tool already prints both when they differ.

## Testing

- Claude Haiku 5.5 at low effort opened a page of twelve labelled boxes at 2x and cut one or three of them out of the saved screenshot, in 20 paired runs against main.
- In two more runs on main the first crop was cut short for another reason. Every run on main ended with the right crops; one run with the change left its three crops 56px too narrow. Time and tokens did not change measurably.
- The screenshot test compares the size in the line with the stored file's, and fails with the source change reverted: `bun test test/tools/browser-screenshot-emit.test.ts` in `packages/coding-agent`.
- `bun run check` passes. It skips its Rust half because this PR changes no Rust.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
