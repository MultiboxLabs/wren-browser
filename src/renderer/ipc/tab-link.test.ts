import { describe, expect, test } from "bun:test";
import { relayed } from "./tab-link";

/** Minimal in-memory MessagePort pair + window stub for testing relayed(). */
function fakeWindow() {
  const listeners = new Set<EventListenerOrEventListenerObject>();
  const ports: MessagePort[] = [];
  const target = {
    location: { origin: "wren://migrate" },
    addEventListener(type: string, listener: EventListenerOrEventListenerObject) {
      if (type === "message") listeners.add(listener);
    },
    removeEventListener(type: string, listener: EventListenerOrEventListenerObject) {
      if (type === "message") listeners.delete(listener);
    },
    postMessage(data: unknown, origin: string) {
      if ((data as { wren?: string })?.wren !== "connect") return;
      if (origin !== "wren://migrate") return;
      if (respondWithPort) {
        const channel = new MessageChannel();
        ports.push(channel.port1);
        const event = {
          source: target,
          origin,
          data: { wren: "port" },
          ports: [channel.port2]
        } as unknown as MessageEvent;
        for (const listener of [...listeners]) {
          if (typeof listener === "function") listener(event);
          else listener.handleEvent(event);
        }
      }
    }
  };
  let respondWithPort = true;
  return {
    target,
    ports,
    setRespond(on: boolean) {
      respondWithPort = on;
    }
  };
}

describe("relayed", () => {
  test("rejects pending calls on disconnect and reconnects cleanly on the next call", async () => {
    const fake = fakeWindow();
    const link = relayed({ target: fake.target as never, timeoutMs: 100 });

    const seen: string[] = [];
    const unsubscribe = link.on<string>("migrate.progress", (value) => seen.push(value));

    const first = link.invoke<string>("migrate.run", { a: 1 });
    await Bun.sleep(10);
    expect(fake.ports).toHaveLength(1);

    // Simulate service worker disconnect while `first` is in flight.
    fake.ports[0].postMessage({ wren: "disconnected" });
    await expect(first).rejects.toThrow("Wren Components disconnected.");

    // Active listener triggers automatic reconnect.
    await Bun.sleep(10);
    expect(fake.ports).toHaveLength(2);
    fake.ports[1].postMessage({ event: "migrate.progress", value: "reconnected" });
    await Bun.sleep(10);
    expect(seen).toEqual(["reconnected"]);

    // Subsequent call works on the new port.
    fake.ports[1].onmessage = ({ data }) => {
      const { id } = data as { id: number };
      fake.ports[1].postMessage({ id, value: "ok" });
    };
    await expect(link.invoke<string>("migrate.context", {})).resolves.toBe("ok");

    unsubscribe();
    for (const port of fake.ports) port.close();
  });

  test("clears cached port after connect timeout so a later call can retry", async () => {
    const fake = fakeWindow();
    fake.setRespond(false);
    const link = relayed({ target: fake.target as never, timeoutMs: 25 });

    await expect(link.invoke("migrate.context", {})).rejects.toThrow("Wren Components did not answer.");

    fake.setRespond(true);
    const call = link.invoke<string>("migrate.context", {});
    await Bun.sleep(10);
    expect(fake.ports).toHaveLength(1);
    fake.ports[0].postMessage({ id: 1, value: "recovered" });
    await expect(call).resolves.toBe("recovered");

    for (const port of fake.ports) port.close();
  });
});
