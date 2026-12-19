# Peek closing fade

## Progress and current state

- Ready for visual review. A full close fades over the last 10% of the sweep, down from 25%. Early reversals keep their initial opacity.
- At half opacity in a 1000 by 800 box the centre case shrank from 172 by 114 to 117 by 58 points. At the top the widest row shrank from 165 to 113 points. Sampled 101 reversal positions for each of four links. Shape, duration, entry and Reduced Motion matched the previous version.
- Formatting, `bun run check`, 84 TypeScript tests and seven background Peek checks passed. Next, check centre and corner closes in Wren.

## Scope

Keep the spring, shape, entry and Reduced Motion unchanged. Shorten the distance over which the closing page fades in `src/renderer/components/peek/bend.ts`.
