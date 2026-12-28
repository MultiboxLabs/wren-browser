/**
 * How far something shows past its end for how far it was taken past, giving
 * less the further it goes: at first by `give` of it, and never by `most`.
 */
export const rubberBand = (past: number, give: number, most: number) =>
  (past * give * most) / (most + give * Math.abs(past));

/**
 * How far something was taken past its end for how far it `shows` past it,
 * which is what `rubberBand` gave. `short`: how near to `most` it still counts.
 */
export function rubberBandTaken(shows: number, give: number, most: number, short: number) {
  const shown = Math.min(Math.abs(shows), most - short);
  return (Math.sign(shows) * most * shown) / (give * (most - shown));
}
