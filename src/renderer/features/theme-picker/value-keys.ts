/**
 * What a key makes of a slider's `value`, from 0 to 1, as a slider's keys do:
 * the arrows a `step` at a time, and Home and End its ends. Null for any other.
 */
export function valueAfterKey(key: string, value: number, step: number): number | null {
  switch (key) {
    case "ArrowRight":
    case "ArrowUp":
      return value + step;
    case "ArrowLeft":
    case "ArrowDown":
      return value - step;
    case "Home":
      return 0;
    case "End":
      return 1;
    default:
      return null;
  }
}
