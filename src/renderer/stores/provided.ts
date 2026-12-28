import { type Context, useContext } from "react";

/** A context's value, for one that has none (null) out of its provider, where reading it is a mistake. */
export function useProvided<T>(context: Context<T | null>, outside: string): T {
  const value = useContext(context);
  if (value === null) throw new Error(`A context is read outside ${outside}`);
  return value;
}
