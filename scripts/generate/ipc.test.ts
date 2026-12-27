import { describe, expect, test } from "bun:test";
import { client, relayClient, type Contract } from "./ipc";

const contract = (entries: Partial<Contract["entries"][number]>[], types: string[] = []): Contract => ({
  types,
  entries: entries.map((entry) => ({
    kind: "call",
    transport: "webview",
    name: "find.set",
    docs: "",
    params: [],
    value: "null",
    ...entry
  }))
});

describe("the client", () => {
  test("a call takes its arguments in order, and passes them as an object", () => {
    const params = [
      { name: "id", type: "number" },
      { name: "muted", type: "boolean" }
    ];
    expect(client(contract([{ name: "browser.setMuted", params }]))).toContain(
      'setMuted: (id: number, muted: boolean) => appLink.invoke<null>("browser.setMuted", { id, muted })'
    );
  });

  test("a message is heard by the name of its own with `on` before it, beside a call of that name", () => {
    const text = client(contract([{ name: "find.state" }, { kind: "event", name: "find.state", value: "Bar | null" }]));
    expect(text).toContain('state: () => appLink.invoke<null>("find.state", {  })');
    expect(text).toContain(
      'onState: (listener: (value: Bar | null) => void) => appLink.on<Bar | null>("find.state", listener)'
    );
  });

  test("client.ts emits plain WebView objects only and omits relay-only contracts", () => {
    const text = client(
      contract([
        { name: "find.end", transport: "webview" },
        { name: "migrate.run", transport: "both" },
        { name: "history.list", transport: "relay" }
      ])
    );
    expect(text).toContain("export const find = {");
    expect(text).toContain("export const migrate = {");
    expect(text).not.toContain("migrateCalls");
    expect(text).not.toContain("history");
  });

  test("relayClient generates self-contained relayed objects with only referenced types imported", () => {
    const text = relayClient(
      contract(
        [
          { name: "find.end", transport: "webview", value: "UnusedType" },
          { name: "migrate.run", transport: "both", value: "MigrateRun" },
          { name: "history.list", transport: "relay", params: [{ name: "query", type: "HistoryQuery" }] }
        ],
        [
          "export type UnusedType = string;",
          "export type MigrateRun = { id: number };",
          "export type HistoryQuery = { text: string };"
        ]
      )
    );
    expect(text).toContain('import type { HistoryQuery, MigrateRun } from "./client";');
    expect(text).not.toContain("UnusedType");
    expect(text).toContain('import { relayed } from "./tab-link";');
    expect(text).toContain('run: () => link.invoke<MigrateRun>("migrate.run"');
    expect(text).toContain('list: (query: HistoryQuery) => link.invoke<null>("history.list"');
    expect(text).not.toContain("find");
  });

  test("a comment of one line goes on one, and a longer one keeps its lines", () => {
    const text = client(
      contract(
        [{ docs: "Ends it." }, { name: "find.step", docs: "To the next.\nIt wraps." }],
        ["/**\n * A bar.\n */\nexport type Bar = {};"]
      )
    );
    expect(text).toContain("/** Ends it. */");
    expect(text).toContain("/** A bar. */");
    expect(text).toContain("/**\n * To the next.\n * It wraps.\n */");
  });
});
