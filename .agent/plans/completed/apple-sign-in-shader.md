# Sign in with Apple aurora

A record of a completed plan. While a tab signs in with Apple, the window shows an aurora across its top, covering the seconds before macOS presents its sheet. `git log -p -- .agent/plans/completed/apple-sign-in-shader.md` has the plan itself.

- **Commit.** `180f32bb` `feat: enable native Sign in with Apple and show an aurora while waiting`.
- **Settled.**
  1. One overlay for each window, not one in the tab, so it can finish fading after the tab that asked has closed. The request drives it from start to end, with no timer guessing when the sheet appears. The sheet, its dimming and the sign-in stay macOS's and the site's.
  2. Northern lights across the top 34% of the window, 380px at most, which leaves the centre clear for the sheet. A border, wings and a landscape were tried first, and a faster wave was distracting.
  3. It fades in over 960 ms and out over 860 ms, and a retry carries on from the frame it was at. With Reduce Motion the sky is still and the fades take 200 ms.
  4. If WebGL can't start or loses its context, that request gets a CSS gradient.
- **Deferred.** Nothing was put off. No test brings up the native sheet, so a real sign-in, with a cancel and a retry during the fade, was left for the user to try.
