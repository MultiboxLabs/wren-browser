import { expect, test } from "bun:test";
import type { Download } from "@/ipc";
import { withChanged } from "./downloads";

const download = (id: string, received: number) => ({ id, received }) as unknown as Download;

test("a change to one download leaves the rest the objects they were", () => {
  const [a, b] = [download("a", 1), download("b", 1)];
  const next = download("b", 2);
  const history = withChanged([a, b], [next, download("gone", 9)]);
  expect(history).toEqual([a, next]);
  expect(history[0]).toBe(a);
});
