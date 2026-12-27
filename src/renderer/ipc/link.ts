// What carries a page's calls to the app, and the app's messages to it.

/** `wren`, or what Wren Components relays for a page in a tab (tab-link.ts). */
export type Link = {
  invoke<Answer>(call: string, args?: unknown): Promise<Answer>;
  on<Value>(event: string, listener: (value: Value) => void): () => void;
};

/** `wren` is there only in a web view the app gave messages. */
export const hasApp = typeof wren !== "undefined";

/** `wren`, straight to the main process. With no app, every call fails, and nothing is heard. */
export const appLink: Link = {
  invoke: (call, args) => (hasApp ? wren.invoke(call, args) : Promise.reject(new Error("There is no app."))),
  on: (event, listener) => (hasApp ? wren.on(event, listener) : () => {})
};
