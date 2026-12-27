import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";
import { logFailureThen } from "@/utils/log";
import { follow, noBrowserYet } from "./follow";

let logged: ReturnType<typeof spyOn>;
beforeEach(() => {
  logged = spyOn(console, "error").mockImplementation(() => {});
});
afterEach(() => logged.mockRestore());

const silent = () => () => {};
const settled = () => new Promise((resolve) => setTimeout(resolve));

test("follow logs an ask that fails, and sets nothing", async () => {
  const set = mock();
  follow(() => Promise.reject(new Error("no")), silent, set);
  await settled();
  expect(set).not.toHaveBeenCalled();
  expect(logged).toHaveBeenCalledTimes(1);
});

test("follow lets go a failure its caller expects", async () => {
  follow(() => Promise.reject(new Error("no")), silent, mock(), noBrowserYet);
  await settled();
  expect(logged).not.toHaveBeenCalled();
});

test("logFailureThen logs, and answers in the call's place", async () => {
  expect(await Promise.reject(new Error("no")).catch(logFailureThen(() => 7))).toBe(7);
  expect(logged).toHaveBeenCalledTimes(1);
});
