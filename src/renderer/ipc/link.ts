// What carries a page's calls to the app, and the app's messages to it.

/** `wren`, or what Wren Components relays for a page in a tab (tab-page.ts). */
export type Link = {
  invoke<Answer>(call: string, args?: unknown): Promise<Answer>;
  on<Value>(event: string, listener: (value: Value) => void): () => void;
};

/** `wren` is there only in a web view the app gave messages. */
export const hasApp = typeof wren !== "undefined";
