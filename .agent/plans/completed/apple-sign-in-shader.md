# Sign in with Apple aurora

## Progress and current state

- **Status** – Completed. The user approved round 12 and the cleanup preserved its appearance and timing.
- **Completed commits** – None. The user asked for commit preparation only.
- **Next step** – Review the working tree for staging, including the component split and this archived plan.

## Goal

Show an aurora while a tab is signing in with Apple. It should cover the wait before macOS presents the sheet, which the user observed can take three to five seconds. Leave the sheet, dimming, input and authentication to macOS and the site.

## Read first

- `src/main/ipc/tabs.rs` and `src/renderer/ipc/tabs.ts` carry `signingInWithApple` in both snapshots and updates.
- `src/renderer/state/tabs.ts` tracks requests across the window's spaces. `src/renderer/state/browser.tsx` exposes a boolean so the overlay only needs to react when the first request starts or the last ends.
- `src/renderer/pages/ui/app.tsx` mounts the overlay once per window. Under `src/renderer/components/apple-sign-in/`, `apple-sign-in.tsx` owns fades and fallback, `aurora.ts` owns drawing and resource lifetimes, and `shaders.ts` holds the three rendering passes. Peek and the aurora share `src/renderer/utils/webgl.ts`.

## Decisions and rounds

1. **Rounds 1–7.** The sheet is centred on the window. Moving the effect out of the tab lets it finish fading when the requesting tab closes. The request drives the effect throughout the wait and the sheet, with no timer guessing when the sheet appears. Closing the entire window also ends its renderer.
2. **Rounds 8–10.** The user preferred northern lights across the top after trying a border, wings and a landscape. The top 34% of the window, capped at 380 CSS pixels, keeps the centre clear. The shader folds a curtain of green, teal and pale rose light. Fixed-size density and light maps keep the integration cost independent of display resolution. The final pass draws at physical pixel size.
3. **Rounds 11–12.** The faster wave was distracting. Keep round 10's gentle drift and round 11's exit. Fade in over 960 ms and out over 860 ms. A retry continues from the current frame. Reduce Motion uses a still sky and 200 ms fades.
4. **Cleanup.** Separated React, WebGL and shader code. Switching Reduce Motion pauses and resumes the sky at the same point. Failed setup or context loss releases the drawing resources and leaves a CSS gradient for that request.

## Verification

- Passed `bun run format`, `bun run check`, the renderer build, `bun run test:ts` (70), `bun run test:cargo` (178) and `bun run test:e2e --quick` (227 checks across five scenarios). The background suite covers tab and Peek behaviour. It does not invoke the native sign-in sheet.
- Headless Chromium with simulated tab events matched the approved shader pixel for pixel at 18 times from 0 to 21 seconds and in two 4608 × 760 renders at 2×, before and during a simulated sheet.
- Tested cancellation, retry during exit, tab removal, resizing, Reduce Motion at startup and during sign-in, unavailable WebGL, failed allocation, failed linking, an incomplete framebuffer and context loss. The store tests cover overlapping requests across spaces.
- To verify on macOS, start a real sign-in, check the wait and sheet, then cancel and retry during the fade. Confirm the sheet remains responsive and the drift stays smooth on the native GPU.
