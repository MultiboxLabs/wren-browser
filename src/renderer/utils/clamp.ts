/** `value`, or the nearest to it from `least` to `most`, 0 to 1 unless told otherwise. */
export const clamp = (value: number, least = 0, most = 1) => Math.min(most, Math.max(least, value));
