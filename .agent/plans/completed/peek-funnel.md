# Peek opening and closing

A record of a completed plan. A peek's whole page bends between its link and the resting card as it opens and closes, keeping the page's picture, shadow, rounded corners and the Reduce Motion fade. `git log -p -- .agent/plans/completed/peek-funnel.md` has the plan itself.

- **Commit.** `3b507c1a` `fix: keep peek edges in sync when opening and closing`.
- **Settled.**
  1. One critically damped spring moves the card: about 402 ms to open and 378 ms for a full close. A spring for each edge let the edges lag, and a shared curve of 250 ms in and 200 ms out felt too fast. The backdrop takes 320 and 300 ms, or 150 ms with Reduce Motion.
  2. The whole capture maps onto the moving frame, as fixed line heights cropped the page near the link. The far edge leads on the way in.
  3. An interruption reverses from the position last drawn, and a closing or replacement peek outlives the card before it.
  4. The sideways bend eases away as the card nears full size. Easing it again in the outer tenth read as a second animation.
  5. If WebGL is lost, the live page and its controls come back, and the fade is used until the context returns.
- **Deferred.** Nothing.
