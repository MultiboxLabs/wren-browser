// Fills a string of the catalog's placeholders in, for the functions
// scripts/generate/strings.ts generates in src/renderer/strings.ts.

import { createElement, Fragment, type ReactNode } from "react";

/**
 * What a filled string is: text when every value is text, and a node when
 * one is a node, as Mini Wren's "Open in {target}" sets its target in bold.
 */
export type Filled<V> = V[keyof V] extends string | number ? string : ReactNode;

/**
 * `template` with each `{name}` in it replaced by `values[name]`. A number is
 * written as the system's language writes it, as "1,234", so a plural can
 * take its count as a number and show it so.
 */
export function fill<V extends object>(template: string, values: V): Filled<V> {
  const parts = template.split(/\{(\w+)\}/);
  const filled: ReactNode[] = parts.map((part, index) => {
    if (index % 2 === 0) return part;
    const value = values[part as keyof V] as ReactNode;
    return typeof value === "number" ? value.toLocaleString() : value;
  });
  if (filled.every((part) => typeof part === "string")) return filled.join("") as Filled<V>;
  return createElement(Fragment, null, ...filled) as Filled<V>;
}
