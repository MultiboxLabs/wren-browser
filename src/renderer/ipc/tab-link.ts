// The transport Link for `wren://` pages running inside browser tabs
// (generated callers live in `relay.ts`). A tab has no `wren` WebView bridge,
// so Wren Components relays calls and events over a MessagePort
// (extensions/wren-components/bridge/, src/main/features/extensions/bridge.rs).
//
// The page posts `{ wren: "connect" }` to itself, and Wren Components' content
// script answers with `{ wren: "port" }` and a MessagePort. If the service
// worker restarts or disconnects, the content script sends
// `{ wren: "disconnected" }`; pending calls reject, the cached port clears,
// and active listeners or the next call reconnect automatically.

import { logFailure } from "@/utils/log";
import type { Link } from "./link";

/**
 * How long the page waits for Wren Components to answer a connection request
 * before failing. Only a page without the content script hits this timeout.
 */
const CONNECT_TIMEOUT = 2000;

type Pending = { resolve: (value: unknown) => void; reject: (error: Error) => void };

type Message =
  { wren: "disconnected" } | { id: number; value?: unknown; error?: string } | { event: string; value: unknown };

export type RelayedOptions = {
  timeoutMs?: number;
  target?: Pick<Window, "addEventListener" | "removeEventListener" | "postMessage"> & {
    location: { origin: string };
  };
};

export function relayed({ timeoutMs = CONNECT_TIMEOUT, target = window }: RelayedOptions = {}): Link {
  const pending = new Map<number, Pending>();
  const listeners = new Map<string, Set<(value: unknown) => void>>();
  let nextId = 1;
  let port: Promise<MessagePort> | undefined;

  const hasListeners = () => {
    for (const set of listeners.values()) {
      if (set.size > 0) return true;
    }
    return false;
  };

  const handleDisconnect = (disconnected: MessagePort) => {
    disconnected.close();
    port = undefined;
    const error = new Error("Wren Components disconnected.");
    for (const call of pending.values()) call.reject(error);
    pending.clear();
    if (hasListeners()) void connect().catch(logFailure);
  };

  const receive = (source: MessagePort, message: Message) => {
    if ("wren" in message) {
      if (message.wren === "disconnected") handleDisconnect(source);
      return;
    }
    if ("event" in message) {
      listeners.get(message.event)?.forEach((listener) => listener(message.value));
      return;
    }
    const call = pending.get(message.id);
    if (!call) return;
    pending.delete(message.id);
    if (message.error !== undefined) call.reject(new Error(message.error));
    else call.resolve(message.value ?? null);
  };

  const connect = () => {
    if (port) return port;
    const attempt = new Promise<MessagePort>((resolve, reject) => {
      const timer = setTimeout(() => {
        target.removeEventListener("message", answered);
        if (port === attempt) port = undefined;
        reject(new Error("Wren Components did not answer."));
      }, timeoutMs);
      function answered(event: Event) {
        const message = event as MessageEvent;
        if (message.source !== target || message.origin !== target.location.origin) return;
        if (message.data?.wren !== "port" || !message.ports[0]) return;
        clearTimeout(timer);
        target.removeEventListener("message", answered);
        const [given] = message.ports;
        given.onmessage = ({ data }) => receive(given, data as Message);
        resolve(given);
      }
      target.addEventListener("message", answered);
      target.postMessage({ wren: "connect" }, target.location.origin);
    });
    port = attempt;
    return attempt;
  };

  return {
    async invoke<Answer>(call: string, args?: unknown) {
      const given = await connect();
      const id = nextId++;
      return new Promise<Answer>((resolve, reject) => {
        pending.set(id, { resolve: resolve as (value: unknown) => void, reject });
        given.postMessage({ id, call, args: args ?? null });
      });
    },
    on<Value>(event: string, listener: (value: Value) => void) {
      void connect().catch(logFailure);
      const set = listeners.get(event) ?? new Set();
      listeners.set(event, set);
      const each = listener as (value: unknown) => void;
      set.add(each);
      return () => set.delete(each);
    }
  };
}
