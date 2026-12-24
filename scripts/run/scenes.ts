// The scenes the performance run's page marks (src/renderer/perf/marks.ts):
// each by a mark as it starts, `<scene>:start`, and one as it ends,
// `<scene>:end`. The script keeps what it read at each mark, by its name,
// and reports each scene from what was read at its two.

/** Each scene marked in `marks`, in the order they started, with what was read at its start and its end; one not ended is left out. */
export function scenesOf<T>(marks: Map<string, T>) {
  const scenes: { scene: string; start: T; end: T }[] = [];
  for (const [name, start] of marks) {
    if (!name.endsWith(":start")) continue;
    const scene = name.slice(0, -":start".length);
    const end = marks.get(`${scene}:end`);
    if (end) scenes.push({ scene, start, end });
  }
  return scenes;
}
