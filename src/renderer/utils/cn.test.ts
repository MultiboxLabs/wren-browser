import { expect, test } from "bun:test";
import { cn } from "./cn";

// `cn` reads the theme's names from the CSS, and no list says them again.
test("the theme's sizes, corners and shadows each give way to a later one", () => {
  expect(cn("text-ui", "text-caption")).toBe("text-caption");
  // One in a component's own file, not index.css.
  expect(cn("text-ui", "text-dialog-title")).toBe("text-dialog-title");
  expect(cn("rounded-control", "rounded-surface-small")).toBe("rounded-surface-small");
  expect(cn("rounded-tab", "rounded-[7px]")).toBe("rounded-[7px]");
  expect(cn("duration-150", "duration-quick")).toBe("duration-quick");
  expect(cn("shadow-raised", "shadow-lifted")).toBe("shadow-lifted");
});

test("a text size is no colour, so both stay", () => {
  expect(cn("text-omnibox-row", "text-white")).toBe("text-omnibox-row text-white");
  expect(cn("text-white", "text-subtitle")).toBe("text-white text-subtitle");
});

test("one kind of glass and one tint win", () => {
  expect(cn("glass", "glass-clear")).toBe("glass-clear");
  expect(cn("glass-tint-red-500", "glass-tint-blue-500")).toBe("glass-tint-blue-500");
});
