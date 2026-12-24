// The scenes of the performance run (run.tsx, still-scenes.ts), each marked
// as it starts and as it ends, `<scene>:start` and `<scene>:end`: the script
// reads what the app's processes use at each mark (scripts/run/usage.ts), and
// finds the marks in Chromium's trace in a run that records one
// (scripts/run/trace.ts). In a run that counts renders, a scene's end reports
// what React rendered in it (renders.ts).

import { perf } from "@/ipc";
import { takeRenders } from "./renders";

/** Runs `body` as the scene `name`, marked as it starts and as it ends, and answers what it answers. */
export async function scene<T>(name: string, body: () => Promise<T>): Promise<T> {
  await mark(`${name}:start`);
  takeRenders();
  const result = await body();
  const renders = takeRenders();
  if (renders) await perf.report({ kind: "renders", scene: name, counts: renders });
  await mark(`${name}:end`);
  return result;
}

function mark(name: string) {
  performance.mark(name);
  return perf.report({ kind: "mark", name });
}
