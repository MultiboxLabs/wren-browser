// Fills a string of the catalog's placeholders in, for the functions
// scripts/strings.ts generates in src/renderer/strings.ts.

import { createElement, Fragment, type ReactNode } from "react";

/**
 * What a filled string is: text when every value is text, and a node when
 * one is a node, as Mini Wren's "Open in {target}" sets its target in bold.
 */
export type Filled<V> = V[keyof V] extends string | number ? string : ReactNode;

/** `template` with each `{name}` in it replaced by `values[name]`. */
export function fill<V extends object>(template: string, values: V): Filled<V> {
  const parts = template.split(/\{(\w+)\}/);
  const filled: ReactNode[] = parts.map((part, index) =>
    index % 2 === 0 ? part : (values[part as keyof V] as ReactNode)
  );
  if (filled.every((part) => typeof part === "string" || typeof part === "number")) return filled.join("") as Filled<V>;
  return createElement(Fragment, null, ...filled) as Filled<V>;
}
