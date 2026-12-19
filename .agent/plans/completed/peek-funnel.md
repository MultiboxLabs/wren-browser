# Peek opening and closing

## Progress and current state

- **Status.** Completed. Cleanup preserved the approved motion and added recovery after WebGL context loss.
- **Commit.** This plan accompanies the implementation and tests in a single commit.

## Goal

Bend the whole page between the link and the resting card. Preserve the page capture, shadow, rounded corners and Reduced Motion fade. Leave expansion, splits and tab behaviour alone.

## Implementation

Under `src/renderer/components/peek/`, `bend.ts` places the link and computes the shape at each instant. `motion.ts` measures the card, plays the animation and handles interruptions. `genie.ts` draws the card and shadow with a shared WebGL grid. The grid evaluates the curve once for each of 49 rows. `peek.css` controls the backdrop.

## Decisions and rounds

1. **Timing.** Separate springs let the edges lag behind. The first shared curve at 250 ms in and 200 ms out felt too fast. A single critically damped spring now settles in about 402 ms on entry and 378 ms on a full close. The backdrop takes 320 and 300 ms respectively, or 150 ms with Reduced Motion.
2. **Page and exit.** Keeping line heights fixed cropped the page near the link. Map the entire capture onto the moving frame. The far edge leads on entry. On dismissal preserve only the vertical lead already present so the page immediately moves towards the link.
3. **Interruptions.** Reverse from the last drawn position. If the live page has started to show, preserve the mix with the solid card on the first closing frame. Keep a closing animation or replacement Peek alive when the previous card unmounts.
4. **Edges.** Ease off the sideways bend near either side. Reducing the whole bend again in the outer tenth felt like a separate animation. The final curve eases the bend away as the card nears full size for every link. The centre travels up to 2% ahead of the change in size so an edge shared with the link still moves. Keep the link inside the canvas, including in narrow windows.
5. **Recovery.** Losing WebGL during entry could leave the live page and controls hidden. Stop the current drawing, restore the live UI and use the fade until the context returns. The next animation rebuilds the renderer.

## Verification

- From the top centre, the gap between the ends reaching 90% of their width change fell from 122 ms to 29 ms. At 97% the gap was 8 ms.
- Compared cleanup with round 8 across five sizes. All 13,877,780 row samples matched. Checked 70,805 reversals at the turn. A 24-frame headless WebGL comparison on a synthetic page matched byte for byte.
- Headless checks covered dismissal during reveal, immediate dismissal, replacement Peek, disappearance of the tab behind, canvas release, Reduced Motion and WebGL loss and restoration.
- Passed `bun run format`, `bun run check`, `bun run test:ts` (83 tests, including 13 for Peek) and `bun run test:e2e --scenario peeks --quick` (seven background behaviour checks).
