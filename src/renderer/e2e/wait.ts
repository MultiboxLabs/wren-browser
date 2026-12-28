import { sleep } from "@/perf/frames";

/** Waits until `ready` answers with something, and gives it; fails with `otherwise` after `timeout`. */
export async function until<A>(ready: () => A | Promise<A>, otherwise: () => string, timeout = 5000) {
  for (const end = performance.now() + timeout; ;) {
    const found = await ready();
    if (found) return found;
    if (performance.now() > end) throw new Error(otherwise());
    await sleep(50);
  }
}
