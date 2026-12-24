import { expect, test } from "bun:test";
import { oneAtATime } from "./one-at-a-time";

test("each waits for the one before it to end", async () => {
  const inTurn = oneAtATime();
  const heard: string[] = [];
  const does = (name: string, ms: number) => async () => {
    heard.push(`${name} starts`);
    await Bun.sleep(ms);
    heard.push(`${name} ends`);
    return name;
  };
  expect(await Promise.all([inTurn(does("first", 10)), inTurn(does("second", 0))])).toEqual(["first", "second"]);
  expect(heard).toEqual(["first starts", "first ends", "second starts", "second ends"]);
});

test("one that fails tells who asked, and lets the next have its turn", async () => {
  const inTurn = oneAtATime();
  const failed = inTurn(() => Promise.reject(new Error("It went wrong.")));
  const next = inTurn(async () => "next");
  expect(failed).rejects.toThrow("It went wrong.");
  expect(await next).toBe("next");
});
